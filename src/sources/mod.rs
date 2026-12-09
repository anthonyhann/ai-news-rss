use anyhow::{Context, Result};
use base64::Engine as _;
use chrono::{DateTime, TimeZone, Utc};
use futures::stream::{self, StreamExt};
use reqwest::Client;
use scraper::{Html, Selector};
use serde_json::{Value, json};
use std::collections::HashSet;

use crate::config::AppConfig;
use crate::dedup::{normalize_url, simhash64};
use crate::models::{RawItem, SourceHealth, SourceKind, SourceSpec};

pub mod x;

pub async fn collect_all(
    cfg: &AppConfig,
    specs: &[SourceSpec],
    client: &Client,
) -> Vec<(SourceHealth, Vec<RawItem>)> {
    let selected: Vec<SourceSpec> = specs.iter().filter(|s| s.enabled).cloned().collect();
    stream::iter(selected)
        .map(|spec| {
            let cfg = cfg.clone();
            let client = client.clone();
            async move { collect_one(&cfg, &spec, &client).await }
        })
        .buffer_unordered(6)
        .collect()
        .await
}

pub async fn collect_one(
    cfg: &AppConfig,
    spec: &SourceSpec,
    client: &Client,
) -> (SourceHealth, Vec<RawItem>) {
    let now = Utc::now();
    let result = match spec.kind {
        SourceKind::Rss | SourceKind::Wechat | SourceKind::Arxiv | SourceKind::HuggingFace => {
            fetch_rss(spec, client).await
        }
        SourceKind::HackerNews => fetch_hackernews(spec, client).await,
        SourceKind::Reddit => fetch_reddit(spec, client).await,
        SourceKind::Github => fetch_github(spec, client).await,
        SourceKind::OssInsight => fetch_ossinsight(spec, client).await,
        SourceKind::Telegram => fetch_telegram(spec, client).await,
        SourceKind::Youtube => fetch_youtube(spec, client).await,
        SourceKind::X => x::fetch_x(cfg, spec).await,
        SourceKind::Polymarket => fetch_polymarket(spec, client).await,
        SourceKind::Fixture => Ok(vec![]),
    };
    match result {
        Ok(items) => {
            let health = SourceHealth {
                source_id: spec.id.clone(),
                name: spec.name.clone(),
                kind: spec.kind,
                tier: spec.tier,
                enabled: spec.enabled,
                ok: true,
                item_count: items.len(),
                error: None,
                checked_at: now,
            };
            (health, items)
        }
        Err(error) => {
            tracing::warn!(source = %spec.id, %error, "source failed");
            let health = SourceHealth {
                source_id: spec.id.clone(),
                name: spec.name.clone(),
                kind: spec.kind,
                tier: spec.tier,
                enabled: spec.enabled,
                ok: false,
                item_count: 0,
                error: Some(format!("{error:#}")),
                checked_at: now,
            };
            (health, vec![])
        }
    }
}

pub async fn fetch_rss(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let url = spec.target_url().context("RSS source needs url")?;
    let response = client
        .get(url)
        .header("User-Agent", "ainews/0.1 (+https://github.com/ai-news-rss)")
        .send()
        .await?
        .error_for_status()?;
    let bytes = response.bytes().await?;
    let feed = feed_rs::parser::parse(bytes.as_ref())?;
    let now = Utc::now();
    let mut items = Vec::new();
    for entry in feed.entries.into_iter().take(spec.max_items) {
        let title = entry
            .title
            .map(|t| t.content)
            .unwrap_or_else(|| "Untitled".into());
        if title.trim().is_empty() {
            continue;
        }
        let url = entry
            .links
            .iter()
            .find(|link| link.rel.as_deref().is_none_or(|r| r == "alternate"))
            .map(|link| link.href.clone())
            .or_else(|| entry.links.first().map(|link| link.href.clone()))
            .unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        let html = entry
            .content
            .and_then(|c| c.body)
            .or_else(|| entry.summary.map(|s| s.content))
            .unwrap_or_default();
        let content = html_to_text(&html);
        let published_at = entry
            .published
            .or(entry.updated)
            .and_then(|d| DateTime::<Utc>::from_naive_utc_and_offset(d.naive_utc(), Utc).into())
            .unwrap_or(now);
        let author = entry
            .authors
            .first()
            .and_then(|p| p.name.clone())
            .unwrap_or_else(|| spec.name.clone());
        let tags: Vec<String> = entry
            .categories
            .iter()
            .map(|c| c.term.clone())
            .filter(|c| !c.is_empty())
            .take(5)
            .collect();
        let mut item = RawItem {
            id: format!("{}:{}", spec.id, entry.id),
            source_id: spec.id.clone(),
            kind: spec.kind,
            title: title.clone(),
            url: url.clone(),
            canonical_url: normalize_url(&url),
            author,
            published_at,
            fetched_at: now,
            content,
            excerpt: String::new(),
            lang: spec.lang.clone(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({
                "feed_name": spec.name,
                "category": spec.category,
                "tags": tags,
            }),
        };
        if spec
            .connector
            .get("fetch_full_text")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            if let Ok(response) = client.get(&url).send().await {
                if let Ok(html) = response.text().await {
                    if let Some(full) = extract_article(&html, &url) {
                        item.content = full;
                    }
                }
            }
        }
        item.ensure_derived();
        items.push(item);
    }
    Ok(items)
}

pub async fn fetch_hackernews(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let base = "https://hacker-news.firebaseio.com/v0";
    let ids: Vec<u64> = client
        .get(format!("{base}/topstories.json"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let now = Utc::now();
    let ids: Vec<u64> = ids.into_iter().take(spec.max_items.max(1)).collect();
    let mut out = Vec::new();
    for id in ids {
        let Ok(response) = client.get(format!("{base}/item/{id}.json")).send().await else {
            continue;
        };
        let Ok(story) = response.json::<Value>().await else {
            continue;
        };
        let Some(title) = story.get("title").and_then(Value::as_str) else {
            continue;
        };
        let score = story.get("score").and_then(Value::as_u64).unwrap_or(0);
        if score < 60 {
            continue;
        }
        let published_at = story
            .get("time")
            .and_then(Value::as_i64)
            .and_then(|ts| Utc.timestamp_opt(ts, 0).single())
            .unwrap_or(now);
        let url = story
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("https://news.ycombinator.com/item?id={id}"));
        let mut content = story
            .get("text")
            .and_then(Value::as_str)
            .map(html_to_text)
            .unwrap_or_default();
        let kids: Vec<u64> = story
            .get("kids")
            .and_then(Value::as_array)
            .map(|v| v.iter().filter_map(Value::as_u64).take(3).collect())
            .unwrap_or_default();
        if !kids.is_empty() {
            content.push_str("\n\n--- Top Comments ---\n");
            for kid in kids {
                if let Ok(resp) = client.get(format!("{base}/item/{kid}.json")).send().await {
                    if let Ok(comment) = resp.json::<Value>().await {
                        if let Some(text) = comment.get("text").and_then(Value::as_str) {
                            content.push_str(&format!(
                                "[{}]: {}\n",
                                comment.get("by").and_then(Value::as_str).unwrap_or("anon"),
                                html_to_text(text).chars().take(500).collect::<String>()
                            ));
                        }
                    }
                }
            }
        }
        let mut item = RawItem {
            id: format!("{}:hn:{id}", spec.id),
            source_id: spec.id.clone(),
            kind: SourceKind::HackerNews,
            title: title.into(),
            url: url.clone(),
            canonical_url: normalize_url(&url),
            author: story
                .get("by")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .into(),
            published_at,
            fetched_at: now,
            content,
            excerpt: String::new(),
            lang: "en".into(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({
                "score": score,
                "descendants": story.get("descendants").and_then(Value::as_u64),
                "discussion_url": format!("https://news.ycombinator.com/item?id={id}"),
                "category": "community",
            }),
        };
        item.ensure_derived();
        out.push(item);
    }
    Ok(out)
}

pub async fn fetch_reddit(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let subreddit = spec
        .subreddit
        .clone()
        .or_else(|| {
            spec.connector
                .get("subreddit")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| "LocalLLaMA".into());
    let url = format!(
        "https://www.reddit.com/r/{subreddit}/hot.json?limit={}",
        spec.max_items
    );
    let response = client
        .get(&url)
        .header("User-Agent", "ainews/0.1")
        .send()
        .await?;
    if !response.status().is_success() {
        return fetch_rss(
            &SourceSpec {
                url: Some(format!("https://www.reddit.com/r/{subreddit}/hot/.rss")),
                kind: SourceKind::Rss,
                ..spec.clone()
            },
            client,
        )
        .await;
    }
    let value: Value = response.json().await?;
    let now = Utc::now();
    let mut out = Vec::new();
    for child in value
        .pointer("/data/children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let data = &child["data"];
        let Some(title) = data.get("title").and_then(Value::as_str) else {
            continue;
        };
        let score = data.get("score").and_then(Value::as_i64).unwrap_or(0);
        if score < 10 {
            continue;
        }
        let permalink = data
            .get("permalink")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let url = format!("https://www.reddit.com{permalink}");
        let published_at = data
            .get("created_utc")
            .and_then(Value::as_f64)
            .and_then(|ts| Utc.timestamp_opt(ts as i64, 0).single())
            .unwrap_or(now);
        let body = data
            .get("selftext")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let mut item = RawItem {
            id: format!(
                "{}:reddit:{}",
                spec.id,
                data.get("id").and_then(Value::as_str).unwrap_or("unknown")
            ),
            source_id: spec.id.clone(),
            kind: SourceKind::Reddit,
            title: title.into(),
            url: url.clone(),
            canonical_url: normalize_url(&url),
            author: data
                .get("author")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .into(),
            published_at,
            fetched_at: now,
            content: body.into(),
            excerpt: String::new(),
            lang: "en".into(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({
                "subreddit": subreddit,
                "score": score,
                "num_comments": data.get("num_comments"),
                "discussion_url": url,
                "category": "community",
            }),
        };
        item.ensure_derived();
        out.push(item);
    }
    Ok(out)
}

pub async fn fetch_polymarket(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let url = spec.target_url().unwrap_or(
        "https://gamma-api.polymarket.com/events?closed=false&order=volume24hr&ascending=false&limit=100",
    );
    let response = client
        .get(url)
        .header("User-Agent", "ainews/0.1 (+https://github.com/ai-news-rss)")
        .send()
        .await?
        .error_for_status()?;
    let value: Value = response.json().await?;
    let events = value
        .as_array()
        .or_else(|| value.get("events").and_then(Value::as_array))
        .cloned()
        .unwrap_or_default();
    let keywords = spec
        .connector
        .get("keywords")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(|value| value.to_ascii_lowercase())
                .collect::<Vec<_>>()
        })
        .filter(|keywords| !keywords.is_empty())
        .unwrap_or_else(|| {
            vec![
                "ai".into(),
                "openai".into(),
                "anthropic".into(),
                "gemini".into(),
                "nvidia".into(),
                "model".into(),
                "agent".into(),
            ]
        });
    let min_volume = spec
        .connector
        .get("min_volume_24h")
        .and_then(Value::as_f64)
        .unwrap_or(500.0);
    let now = Utc::now();
    let mut out = Vec::new();
    for event in events.into_iter().take(spec.max_items.max(20) * 4) {
        let title = event
            .get("title")
            .or_else(|| event.get("question"))
            .and_then(Value::as_str)
            .unwrap_or("Polymarket event");
        let slug = event
            .get("slug")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let description = event
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let haystack = format!("{title} {slug} {description}").to_ascii_lowercase();
        let volume = event
            .get("volume24hr")
            .or_else(|| event.get("volume24Hr"))
            .or_else(|| event.get("volume"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if volume < min_volume || !keywords.iter().any(|keyword| haystack.contains(keyword)) {
            continue;
        }
        let event_url = event
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("https://polymarket.com/event/{slug}"));
        let mut market_lines = Vec::new();
        if let Some(markets) = event.get("markets").and_then(Value::as_array) {
            for market in markets.iter().take(4) {
                let question = market
                    .get("question")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let outcomes = market
                    .get("outcomes")
                    .and_then(Value::as_str)
                    .and_then(|raw| serde_json::from_str::<Vec<String>>(raw).ok())
                    .unwrap_or_default();
                let prices = market
                    .get("outcomePrices")
                    .and_then(Value::as_str)
                    .and_then(|raw| serde_json::from_str::<Vec<String>>(raw).ok())
                    .unwrap_or_default();
                if question.is_empty() || outcomes.is_empty() || prices.is_empty() {
                    continue;
                }
                let odds = outcomes
                    .iter()
                    .zip(prices.iter())
                    .filter_map(|(outcome, price)| {
                        price
                            .parse::<f64>()
                            .ok()
                            .map(|price| format!("{outcome} {:.0}%", price * 100.0))
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                market_lines.push(format!("{question} — {odds}"));
            }
        }
        let content = if market_lines.is_empty() {
            description.to_string()
        } else {
            format!(
                "{description}\n\n--- Market probabilities ---\n{}",
                market_lines.join("\n")
            )
        };
        let event_id = event
            .get("id")
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_else(|| {
                if slug.is_empty() {
                    title.to_string()
                } else {
                    slug.to_string()
                }
            });
        let mut item = RawItem {
            id: format!("{}:polymarket:{}", spec.id, event_id),
            source_id: spec.id.clone(),
            kind: SourceKind::Polymarket,
            title: format!("Polymarket: {title}"),
            url: event_url.clone(),
            canonical_url: normalize_url(&event_url),
            author: "Polymarket".into(),
            published_at: now,
            fetched_at: now,
            content,
            excerpt: String::new(),
            lang: "en".into(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({
                "category": "prediction-market",
                "volume_24h": volume,
                "liquidity": event.get("liquidity"),
                "end_date": event.get("endDate"),
                "market_count": event.get("markets").and_then(Value::as_array).map(Vec::len),
                "discussion_url": event_url,
            }),
        };
        item.ensure_derived();
        out.push(item);
        if out.len() >= spec.max_items {
            break;
        }
    }
    Ok(out)
}

pub async fn fetch_github(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let owner = spec.owner.clone().or_else(|| {
        spec.connector
            .get("owner")
            .and_then(Value::as_str)
            .map(str::to_string)
    });
    let repo = spec.repo.clone().or_else(|| {
        spec.connector
            .get("repo")
            .and_then(Value::as_str)
            .map(str::to_string)
    });
    let (Some(owner), Some(repo)) = (owner, repo) else {
        return fetch_rss(
            &SourceSpec {
                url: Some("https://mshibanami.github.io/GitHubTrendingRSS/daily/all.xml".into()),
                kind: SourceKind::Rss,
                ..spec.clone()
            },
            client,
        )
        .await;
    };
    let mut request = client.get(format!(
        "https://api.github.com/repos/{owner}/{repo}/releases?per_page={}",
        spec.max_items
    ));
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        if !token.trim().is_empty() {
            request = request.bearer_auth(token);
        }
    }
    let releases: Vec<Value> = request
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let now = Utc::now();
    let mut out = Vec::new();
    for release in releases {
        let title = release
            .get("name")
            .and_then(Value::as_str)
            .or_else(|| release.get("tag_name").and_then(Value::as_str))
            .unwrap_or("GitHub release");
        let url = release
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        let body = release
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let published_at = release
            .get("published_at")
            .and_then(Value::as_str)
            .and_then(|v| DateTime::parse_from_rfc3339(v).ok())
            .map(|v| v.with_timezone(&Utc))
            .unwrap_or(now);
        let mut item = RawItem {
            id: format!(
                "{}:gh:{}",
                spec.id,
                release
                    .get("id")
                    .and_then(Value::as_i64)
                    .unwrap_or_default()
            ),
            source_id: spec.id.clone(),
            kind: SourceKind::Github,
            title: format!("{owner}/{repo}: {title}"),
            url: url.into(),
            canonical_url: normalize_url(url),
            author: owner.clone(),
            published_at,
            fetched_at: now,
            content: body.into(),
            excerpt: String::new(),
            lang: "en".into(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({
                "repo": format!("{owner}/{repo}"),
                "category": "open-source",
                "tag": release.get("tag_name"),
            }),
        };
        item.ensure_derived();
        out.push(item);
    }
    Ok(out)
}

pub async fn fetch_ossinsight(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let url = "https://api.ossinsight.io/v1/trends/repos/?period=past_24_hours&language=All";
    let response = client.get(url).send().await?;
    if !response.status().is_success() {
        return fetch_rss(
            &SourceSpec {
                url: Some("https://mshibanami.github.io/GitHubTrendingRSS/daily/all.xml".into()),
                kind: SourceKind::Rss,
                ..spec.clone()
            },
            client,
        )
        .await;
    }
    let value: Value = response.json().await?;
    let rows = value
        .pointer("/data/rows")
        .or_else(|| value.get("data"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let now = Utc::now();
    let mut out = Vec::new();
    for row in rows.into_iter().take(spec.max_items) {
        let repo = row
            .get("repo_name")
            .or_else(|| row.get("name"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if repo.is_empty() {
            continue;
        }
        let description = row
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("OSS Insight trending repository");
        let url = format!("https://github.com/{repo}");
        let mut item = RawItem {
            id: format!("{}:oss:{repo}", spec.id),
            source_id: spec.id.clone(),
            kind: SourceKind::OssInsight,
            title: format!("Trending: {repo}"),
            url: url.clone(),
            canonical_url: normalize_url(&url),
            author: "OSS Insight".into(),
            published_at: now,
            fetched_at: now,
            content: description.into(),
            excerpt: String::new(),
            lang: "en".into(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({"category": "open-source", "row": row}),
        };
        item.ensure_derived();
        out.push(item);
    }
    Ok(out)
}

pub async fn fetch_telegram(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let channel = spec
        .channel
        .clone()
        .or_else(|| {
            spec.connector
                .get("channel")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .context("Telegram source needs channel")?;
    let url = format!("https://t.me/s/{channel}");
    let html = client
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let document = Html::parse_document(&html);
    let post_sel = Selector::parse(".tgme_widget_message").unwrap();
    let text_sel = Selector::parse(".tgme_widget_message_text").unwrap();
    let link_sel = Selector::parse("a.tgme_widget_message_date").unwrap();
    let time_sel = Selector::parse("time").unwrap();
    let now = Utc::now();
    let mut out = Vec::new();
    for post in document.select(&post_sel) {
        let Some(text_node) = post.select(&text_sel).next() else {
            continue;
        };
        let text = text_node
            .text()
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_string();
        if text.is_empty() {
            continue;
        }
        let link = post
            .select(&link_sel)
            .next()
            .and_then(|a| a.value().attr("href"))
            .map(str::to_string)
            .unwrap_or_else(|| format!("https://t.me/{channel}"));
        let published_at = post
            .select(&time_sel)
            .next()
            .and_then(|t| t.value().attr("datetime"))
            .and_then(|v| DateTime::parse_from_rfc3339(v).ok())
            .map(|v| v.with_timezone(&Utc))
            .unwrap_or(now);
        let post_id = post
            .value()
            .attr("data-post")
            .unwrap_or("unknown")
            .replace('/', "-");
        let title = text
            .lines()
            .next()
            .unwrap_or("Telegram post")
            .chars()
            .take(120)
            .collect();
        let mut item = RawItem {
            id: format!("{}:tg:{post_id}", spec.id),
            source_id: spec.id.clone(),
            kind: SourceKind::Telegram,
            title,
            url: link.clone(),
            canonical_url: normalize_url(&link),
            author: channel.clone(),
            published_at,
            fetched_at: now,
            content: text,
            excerpt: String::new(),
            lang: spec.lang.clone(),
            title_zh: None,
            title_en: None,
            summary_zh: None,
            summary_en: None,
            score: None,
            simhash: 0,
            metadata: json!({"channel": channel, "category": "community"}),
        };
        item.ensure_derived();
        out.push(item);
        if out.len() >= spec.max_items {
            break;
        }
    }
    Ok(out)
}

pub async fn fetch_youtube(spec: &SourceSpec, client: &Client) -> Result<Vec<RawItem>> {
    let url = spec
        .target_url()
        .context("YouTube source needs channel feed URL")?;
    let feed_url = resolve_youtube_feed_url(spec, url, client).await?;
    let items = fetch_rss(
        &SourceSpec {
            url: Some(feed_url),
            kind: SourceKind::Rss,
            ..spec.clone()
        },
        client,
    )
    .await?;
    let transcript_enabled = spec
        .connector
        .get("transcript")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let comments_enabled = spec
        .connector
        .get("comments")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !transcript_enabled && !comments_enabled {
        return Ok(items);
    }
    let max_comments = spec
        .connector
        .get("max_comments")
        .and_then(Value::as_u64)
        .unwrap_or(6)
        .clamp(1, 20) as usize;
    let long_form_min_seconds = spec
        .connector
        .get("long_form_min_seconds")
        .and_then(Value::as_u64)
        .unwrap_or(900);
    let enriched = stream::iter(items.into_iter().enumerate().map(|(index, mut item)| async move {
        match fetch_youtube_details(
            &item.url,
            transcript_enabled,
            comments_enabled,
            max_comments,
        )
        .await
        {
            Ok(details) => {
                if !details.content.trim().is_empty() {
                    item.content = details.content;
                    item.excerpt = item.content.chars().take(1800).collect();
                    item.simhash = simhash64(&format!("{} {}", item.title, item.excerpt));
                }
                if let Some(metadata) = item.metadata.as_object_mut() {
                    metadata.insert("category".into(), json!("interview"));
                    metadata.insert("duration_seconds".into(), json!(details.duration));
                    metadata.insert("view_count".into(), json!(details.view_count));
                    metadata.insert("comment_count".into(), json!(details.comment_count));
                    metadata.insert("comments_sampled".into(), json!(details.comments_sampled));
                    metadata.insert(
                        "long_form".into(),
                        json!(details.duration.unwrap_or(0) >= long_form_min_seconds),
                    );
                }
            }
            Err(error) => {
                tracing::warn!(url = %item.url, %error, "YouTube enrichment failed; keeping RSS item");
            }
        }
        (index, item)
    }))
    .buffer_unordered(4)
    .collect::<Vec<_>>()
    .await;
    let mut enriched = enriched;
    enriched.sort_by_key(|(index, _)| *index);
    Ok(enriched.into_iter().map(|(_, item)| item).collect())
}

async fn resolve_youtube_feed_url(spec: &SourceSpec, url: &str, client: &Client) -> Result<String> {
    if url.contains("/feeds/videos.xml") || url.contains("channel_id=") || url.contains("/channel/")
    {
        if url.contains("/channel/") && !url.contains("/feeds/videos.xml") {
            if let Some(id) = url.split("/channel/").nth(1) {
                return Ok(format!(
                    "https://www.youtube.com/feeds/videos.xml?channel_id={}",
                    id.split(['/', '?']).next().unwrap_or_default()
                ));
            }
        }
        return Ok(url.to_string());
    }
    let handle = spec
        .connector
        .get("handle")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            url.split("/@").nth(1).map(|value| {
                value
                    .split(['/', '?'])
                    .next()
                    .unwrap_or_default()
                    .to_string()
            })
        })
        .filter(|value| !value.is_empty())
        .context("YouTube source needs channel_id, channel URL, or handle")?;
    let page_url = format!("https://www.youtube.com/@{handle}");
    let html = client
        .get(&page_url)
        .header("User-Agent", "Mozilla/5.0 (compatible; ainews/0.1)")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let channel_id = regex::Regex::new(r#""channelId":"(UC[a-zA-Z0-9_-]+)""#)?
        .captures(&html)
        .and_then(|captures| captures.get(1))
        .map(|value| value.as_str().to_string())
        .with_context(|| format!("could not resolve YouTube channel id for @{handle}"))?;
    Ok(format!(
        "https://www.youtube.com/feeds/videos.xml?channel_id={channel_id}"
    ))
}

struct YoutubeDetails {
    content: String,
    duration: Option<u64>,
    view_count: Option<u64>,
    comment_count: Option<u64>,
    comments_sampled: usize,
}

async fn fetch_youtube_details(
    url: &str,
    transcript: bool,
    comments: bool,
    max_comments: usize,
) -> Result<YoutubeDetails> {
    let temp = tempfile::tempdir()?;
    let pattern = format!("{}/%(id)s.%(ext)s", temp.path().display());
    let cookies_path = youtube_cookies_path(temp.path());
    let mut args = vec![
        "--skip-download".to_string(),
        "--dump-single-json".to_string(),
        "--no-warnings".to_string(),
        "--no-playlist".to_string(),
        "-o".to_string(),
        pattern.clone(),
    ];
    if transcript {
        args.extend(
            [
                "--write-auto-subs",
                "--write-subs",
                "--sub-langs",
                "en.*,zh.*",
                "--sub-format",
                "vtt",
            ]
            .into_iter()
            .map(str::to_string),
        );
    }
    if comments {
        args.extend([
            "--write-comments".to_string(),
            "--extractor-args".to_string(),
            format!("youtube:max_comments={max_comments},all,0"),
        ]);
    }
    args.push(url.to_string());
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(120),
        tokio::process::Command::new("yt-dlp").args(&args).output(),
    )
    .await
    .context("yt-dlp timed out")??;
    if !output.status.success() {
        anyhow::bail!(
            "yt-dlp failed with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
                .chars()
                .take(500)
                .collect::<String>()
        );
    }
    if let Some(path) = &cookies_path {
        args.push("--cookies".to_string());
        args.push(path.display().to_string());
    }
    let value: Value =
        serde_json::from_slice(&output.stdout).context("parse yt-dlp metadata JSON")?;
    let description = value
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let mut transcript_text = String::new();
    if transcript {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(temp.path())? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) == Some("vtt") {
                files.push(path);
            }
        }
        files.sort();
        for file in files.iter().take(2) {
            if let Ok(raw) = std::fs::read_to_string(file) {
                let cleaned = clean_vtt(&raw);
                if !cleaned.is_empty() {
                    transcript_text = cleaned;
                    break;
                }
            }
        }
    }
    let mut content = if transcript_text.is_empty() {
        description
    } else {
        transcript_text
    };
    let (comment_block, comments_sampled) = parse_youtube_comments(&value, max_comments);
    if !comment_block.is_empty() {
        content.push_str("\n\n--- Top Comments ---\n");
        content.push_str(&comment_block);
    }
    Ok(YoutubeDetails {
        content,
        duration: value.get("duration").and_then(Value::as_u64),
        view_count: value.get("view_count").and_then(Value::as_u64),
        comment_count: value.get("comment_count").and_then(Value::as_u64),
        comments_sampled,
    })
}

fn youtube_cookies_path(temp_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let raw = std::env::var("YOUTUBE_COOKIES_B64").ok()?;
    if raw.trim().is_empty() {
        return None;
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(raw.trim())
        .ok()?;
    let path = temp_dir.join("youtube-cookies.txt");
    std::fs::write(&path, decoded).ok()?;
    Some(path)
}

fn parse_youtube_comments(value: &Value, max_comments: usize) -> (String, usize) {
    let comments = value
        .get("comments")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut block = Vec::new();
    for comment in comments
        .iter()
        .filter(|comment| comment.get("parent").is_none_or(Value::is_null))
        .take(max_comments)
    {
        let text = comment
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .replace('\n', " ");
        if text.trim().is_empty() {
            continue;
        }
        let author = comment
            .get("author")
            .and_then(Value::as_str)
            .unwrap_or("viewer");
        let likes = comment
            .get("like_count")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        block.push(format!(
            "[{author} · {likes} likes] {}",
            text.chars().take(500).collect::<String>()
        ));
    }
    (block.join("\n"), block.len())
}

fn clean_vtt(raw: &str) -> String {
    let mut out = Vec::new();
    let mut previous = String::new();
    let tag_re = regex::Regex::new(r"<[^>]+>").expect("valid VTT tag regex");
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with("WEBVTT")
            || line.starts_with("Kind:")
            || line.starts_with("Language:")
            || line.contains("-->")
            || line
                .chars()
                .all(|c| c.is_ascii_digit() || c == ':' || c == '.' || c == '-')
        {
            continue;
        }
        let clean = tag_re.replace_all(line, "").to_string();
        if clean != previous && !clean.is_empty() {
            out.push(clean.clone());
            previous = clean;
        }
    }
    out.join(" ")
}

pub fn html_to_text(html: &str) -> String {
    if !html.contains('<') {
        return normalize_whitespace(html);
    }
    let without_scripts =
        regex::Regex::new(r"(?is)<script[^>]*>.*?</script>|<style[^>]*>.*?</style>")
            .expect("valid script stripping regex")
            .replace_all(html, " ");
    let document = Html::parse_fragment(&without_scripts);
    let root = document.root_element();
    let text = root.text().collect::<Vec<_>>().join(" ");
    normalize_whitespace(&text)
}

pub fn extract_article(html: &str, url: &str) -> Option<String> {
    let mut readability = dom_smoothie::Readability::new(html, Some(url), None).ok()?;
    let article = readability.parse().ok()?;
    let text = normalize_whitespace(&article.text_content);
    if text.len() > 80 { Some(text) } else { None }
}

fn normalize_whitespace(value: &str) -> String {
    let re = regex::Regex::new(r"\s+").unwrap();
    re.replace_all(value, " ").trim().to_string()
}

pub fn dedupe_items(items: Vec<RawItem>) -> Vec<RawItem> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(item.canonical_url.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_html_to_text() {
        assert_eq!(
            html_to_text("<p>Hello <b>world</b></p><script>ignore()</script>"),
            "Hello world"
        );
    }

    #[test]
    fn cleans_vtt_timestamps_and_duplicate_cues() {
        let raw = "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHello\n\n00:00:02.000 --> 00:00:03.000\nHello\n\n00:00:03.000 --> 00:00:04.000\nworld\n";
        assert_eq!(clean_vtt(raw), "Hello world");
    }

    #[test]
    fn keeps_top_level_youtube_comments_only() {
        let value = json!({
            "comments": [
                {"author": "alice", "text": "first useful objection", "like_count": 12, "parent": null},
                {"author": "bob", "text": "reply should not double count", "like_count": 4, "parent": "root"},
                {"author": "carol", "text": "second useful detail", "like_count": 8}
            ]
        });
        let (block, count) = parse_youtube_comments(&value, 6);
        assert_eq!(count, 2);
        assert!(block.contains("alice"));
        assert!(block.contains("carol"));
        assert!(!block.contains("reply should not double count"));
    }
}
