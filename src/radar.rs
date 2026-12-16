use anyhow::{Context, Result};
use chrono::Utc;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use crate::models::{RadarCandidate, RadarEntityHeat, RadarPayload, SourceKind, Story};

const BASE_RESONANCE_STEP: f64 = 12.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct RadarConfig {
    pub schema_version: u32,
    pub window_days: i64,
    pub top_n: usize,
    pub max_resonance_bonus: f64,
    pub min_story_score: f64,
    pub entities: Vec<RadarEntity>,
}

impl Default for RadarConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            window_days: 7,
            top_n: 25,
            max_resonance_bonus: 36.0,
            min_story_score: 35.0,
            entities: Vec::new(),
        }
    }
}

impl RadarConfig {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("read radar config {}", path.display()))?;
        let mut config: Self = serde_yaml::from_str(&content)
            .with_context(|| format!("parse radar config {}", path.display()))?;
        if config.window_days <= 0 {
            config.window_days = 7;
        }
        if config.top_n == 0 {
            config.top_n = 25;
        }
        if config.max_resonance_bonus <= 0.0 {
            config.max_resonance_bonus = 36.0;
        }
        Ok(config)
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RadarEntity {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub aliases: Vec<String>,
}

struct MatchedStory<'a> {
    story: &'a Story,
    entities: Vec<&'a RadarEntity>,
    dimensions: BTreeSet<String>,
    source_names: Vec<String>,
    video_url: Option<String>,
}

pub fn build_radar_payload(stories: &[Story], config: &RadarConfig) -> RadarPayload {
    let mut matched = Vec::new();
    for story in stories.iter().filter(|story| story.status != "merged") {
        if story.score < config.min_story_score && story.priority < 80.0 {
            continue;
        }
        let text = story_text(story);
        let entities: Vec<&RadarEntity> = config
            .entities
            .iter()
            .filter(|entity| entity_matches(&text, entity))
            .collect();
        let dimensions = story_dimensions(story);
        let source_names = distinct_source_names(story);
        let video_url = find_video_url(story);
        matched.push(MatchedStory {
            story,
            entities,
            dimensions,
            source_names,
            video_url,
        });
    }

    let mut entity_dimensions: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut entity_story_count: HashMap<String, usize> = HashMap::new();
    for item in &matched {
        for entity in &item.entities {
            entity_dimensions
                .entry(entity.key.clone())
                .or_default()
                .extend(item.dimensions.iter().cloned());
            *entity_story_count.entry(entity.key.clone()).or_default() += 1;
        }
    }

    let mut candidates: Vec<RadarCandidate> = matched
        .iter()
        .map(|item| candidate_from_story(item, &entity_dimensions, config))
        .collect();
    candidates.sort_by(|a, b| {
        b.final_viral_score
            .total_cmp(&a.final_viral_score)
            .then(b.priority.total_cmp(&a.priority))
            .then(b.score.total_cmp(&a.score))
            .then(b.last_seen_at.cmp(&a.last_seen_at))
    });
    let video_candidates: Vec<RadarCandidate> = candidates
        .iter()
        .filter(|candidate| candidate.video_url.is_some())
        .take(12)
        .cloned()
        .collect();
    candidates.truncate(config.top_n);

    let mut entity_heat: Vec<RadarEntityHeat> = config
        .entities
        .iter()
        .filter_map(|entity| {
            let dimensions: Vec<String> = entity_dimensions
                .get(&entity.key)
                .map(|values| values.iter().cloned().collect())
                .unwrap_or_default();
            let story_count = *entity_story_count.get(&entity.key).unwrap_or(&0);
            (story_count > 0).then(|| RadarEntityHeat {
                key: entity.key.clone(),
                label: entity.label.clone(),
                story_count,
                dimension_count: dimensions.len(),
                heat_score: ((dimensions.len() as f64 * 25.0)
                    + (story_count as f64 * 5.0).min(25.0))
                .min(100.0),
                dimensions,
            })
        })
        .collect();
    entity_heat.sort_by(|a, b| {
        b.heat_score
            .total_cmp(&a.heat_score)
            .then(b.dimension_count.cmp(&a.dimension_count))
            .then(b.story_count.cmp(&a.story_count))
            .then(a.label.cmp(&b.label))
    });

    RadarPayload {
        schema_version: config.schema_version.max(1),
        generated_at: Utc::now(),
        window_days: config.window_days,
        total_collected: stories.len(),
        top_candidates: candidates,
        video_candidates,
        entity_heat,
    }
}

fn candidate_from_story(
    item: &MatchedStory<'_>,
    entity_dimensions: &HashMap<String, BTreeSet<String>>,
    config: &RadarConfig,
) -> RadarCandidate {
    let story = item.story;
    let mut resonance_ranked: Vec<(&RadarEntity, usize)> = item
        .entities
        .iter()
        .map(|entity| {
            let dimensions = entity_dimensions
                .get(&entity.key)
                .map(BTreeSet::len)
                .unwrap_or(0);
            (*entity, dimensions)
        })
        .collect();
    resonance_ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.label.cmp(&b.0.label)));

    let resonance_bonus = resonance_ranked
        .iter()
        .map(|(_, dimensions)| {
            (dimensions.saturating_sub(1) as f64 * BASE_RESONANCE_STEP)
                .min(config.max_resonance_bonus)
        })
        .fold(0.0_f64, f64::max);
    let priority_bonus = priority_bonus(story.priority);
    let final_viral_score = (story.score + priority_bonus + resonance_bonus).clamp(0.0, 100.0);
    let (tier, tier_label_zh, tier_label_en) = tier_for(final_viral_score);
    let resonance_tags = resonance_ranked
        .iter()
        .filter(|(_, dimensions)| *dimensions >= 2)
        .take(4)
        .map(|(entity, dimensions)| format!("{} × {}", entity.label, dimensions))
        .collect();
    let matched_entities = resonance_ranked
        .iter()
        .map(|(entity, _)| entity.key.clone())
        .collect();
    let source = story
        .sources
        .first()
        .map(|source| source.source_name.clone())
        .unwrap_or_else(|| "Po Radar".into());
    let url = story
        .sources
        .first()
        .map(|source| source.url.clone())
        .unwrap_or_default();

    RadarCandidate {
        story_id: story.id.clone(),
        title_zh: story.title_zh.clone(),
        title_en: story.title_en.clone(),
        summary_zh: story.summary_zh.clone(),
        summary_en: story.summary_en.clone(),
        url,
        video_url: item.video_url.clone(),
        source,
        source_count: item.source_names.len(),
        source_names: item.source_names.clone(),
        category: story.category.clone(),
        score: round1(story.score),
        priority: round1(story.priority),
        final_viral_score: round1(final_viral_score),
        tier: tier.into(),
        tier_label_zh: tier_label_zh.into(),
        tier_label_en: tier_label_en.into(),
        resonance_tags,
        matched_entities,
        last_seen_at: story.last_seen_at,
    }
}

fn story_text(story: &Story) -> String {
    let mut parts = vec![
        story.title_zh.clone(),
        story.title_en.clone(),
        story.summary_zh.clone(),
        story.summary_en.clone(),
        story.why_it_matters.clone(),
        story.why_it_matters_en.clone(),
        story.tags.join(" "),
    ];
    for source in &story.sources {
        parts.push(source.title.clone());
        parts.push(source.excerpt.clone());
    }
    parts.join(" ").to_lowercase()
}

fn entity_matches(text: &str, entity: &RadarEntity) -> bool {
    entity.aliases.iter().any(|alias| {
        let alias = alias.trim().to_lowercase();
        alias.chars().count() >= 2 && text.contains(&alias)
    })
}

fn story_dimensions(story: &Story) -> BTreeSet<String> {
    let mut dimensions: BTreeSet<String> = story
        .sources
        .iter()
        .map(|source| source_dimension(source.kind).to_string())
        .collect();
    if dimensions.is_empty() && !story.category.trim().is_empty() {
        dimensions.insert(story.category.to_lowercase());
    }
    dimensions
}

fn source_dimension(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::X => "X",
        SourceKind::Reddit => "Reddit",
        SourceKind::HackerNews => "Hacker News",
        SourceKind::Github | SourceKind::OssInsight => "GitHub",
        SourceKind::Arxiv | SourceKind::HuggingFace => "Research",
        SourceKind::Youtube => "YouTube",
        SourceKind::Telegram => "Telegram",
        SourceKind::Polymarket => "Prediction Market",
        SourceKind::Wechat => "WeChat",
        SourceKind::Rss => "News/Blog",
        SourceKind::Fixture => "Fixture",
    }
}

fn distinct_source_names(story: &Story) -> Vec<String> {
    let mut names = BTreeSet::new();
    for source in &story.sources {
        if !source.source_name.trim().is_empty() {
            names.insert(source.source_name.clone());
        }
    }
    names.into_iter().collect()
}

fn find_video_url(story: &Story) -> Option<String> {
    story
        .sources
        .iter()
        .map(|source| source.url.as_str())
        .find(|url| is_youtube_url(url))
        .map(str::to_string)
}

fn is_youtube_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("youtube.com/watch")
        || lower.contains("youtube.com/shorts/")
        || lower.contains("youtu.be/")
}

fn priority_bonus(priority: f64) -> f64 {
    if priority >= 100.0 {
        8.0
    } else if priority >= 96.0 {
        6.0
    } else if priority >= 90.0 {
        4.0
    } else if priority >= 82.0 {
        2.0
    } else {
        0.0
    }
}

fn tier_for(score: f64) -> (&'static str, &'static str, &'static str) {
    if score >= 85.0 {
        ("S", "S级 · 全网共振", "S · Cross-platform")
    } else if score >= 70.0 {
        ("A", "A级 · 高潜选题", "A · High potential")
    } else if score >= 55.0 {
        ("B", "B级 · 素材储备", "B · Material")
    } else {
        ("C", "C级 · 继续观察", "C · Watch")
    }
}

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::StorySource;
    use chrono::Utc;

    fn story(
        id: &str,
        title: &str,
        kind: SourceKind,
        category: &str,
        score: f64,
        priority: f64,
        url: &str,
    ) -> Story {
        Story {
            id: id.into(),
            primary_item_id: format!("{id}-item"),
            title_zh: title.into(),
            title_en: title.into(),
            summary_zh: title.into(),
            summary_en: title.into(),
            score,
            priority,
            category: category.into(),
            last_seen_at: Utc::now(),
            sources: vec![StorySource {
                item_id: format!("{id}-item"),
                source_id: format!("{id}-source"),
                source_name: format!("{id}-source"),
                kind,
                tier: 2,
                title: title.into(),
                url: url.into(),
                author: String::new(),
                published_at: Utc::now(),
                excerpt: title.into(),
                score: Some(score),
            }],
            ..Story::default()
        }
    }

    fn test_config() -> RadarConfig {
        RadarConfig {
            schema_version: 1,
            window_days: 7,
            top_n: 25,
            max_resonance_bonus: 36.0,
            min_story_score: 35.0,
            entities: vec![RadarEntity {
                key: "openai".into(),
                label: "OpenAI".into(),
                aliases: vec!["openai".into(), "gpt".into()],
            }],
        }
    }

    #[test]
    fn cross_platform_mentions_create_resonance_bonus() {
        let stories = vec![
            story(
                "x",
                "OpenAI launches a new agent workflow",
                SourceKind::X,
                "social",
                76.0,
                0.0,
                "https://x.com/openai/status/1",
            ),
            story(
                "hn",
                "OpenAI agent workflow discussion",
                SourceKind::HackerNews,
                "community",
                72.0,
                0.0,
                "https://news.ycombinator.com/item?id=1",
            ),
            story(
                "reddit",
                "OpenAI workflow reaction",
                SourceKind::Reddit,
                "community",
                66.0,
                0.0,
                "https://reddit.com/r/LocalLLaMA/1",
            ),
            story(
                "yt",
                "OpenAI long interview",
                SourceKind::Youtube,
                "interview",
                79.0,
                100.0,
                "https://www.youtube.com/watch?v=abc123",
            ),
        ];
        let payload = build_radar_payload(&stories, &test_config());
        let top = &payload.top_candidates[0];
        assert_eq!(top.tier, "S");
        assert_eq!(top.final_viral_score, 100.0);
        assert_eq!(
            top.video_url.as_deref(),
            Some("https://www.youtube.com/watch?v=abc123")
        );
        assert!(top.resonance_tags.iter().any(|tag| tag == "OpenAI × 4"));
        assert_eq!(payload.entity_heat[0].dimension_count, 4);
        assert_eq!(payload.video_candidates.len(), 1);
    }

    #[test]
    fn single_source_story_gets_no_resonance_bonus() {
        let stories = vec![story(
            "single",
            "OpenAI releases a model",
            SourceKind::Rss,
            "model",
            80.0,
            0.0,
            "https://example.com/openai",
        )];
        let payload = build_radar_payload(&stories, &test_config());
        let item = &payload.top_candidates[0];
        assert_eq!(item.final_viral_score, 80.0);
        assert_eq!(item.tier, "A");
        assert!(item.resonance_tags.is_empty());
    }
}
