use anyhow::{Context, Result};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;
use std::net::IpAddr;
use std::path::Path;
use url::Url;

use crate::config::AppConfig;
use crate::models::DealItem;
use crate::store::Store;

#[derive(Debug, Clone, Deserialize)]
struct DealCatalog {
    #[serde(default)]
    deals: Vec<DealSeed>,
}

#[derive(Debug, Clone, Deserialize)]
struct DealSeed {
    id: String,
    provider: String,
    offer_type: String,
    #[serde(default = "default_priority")]
    priority: i64,
    title_zh: String,
    title_en: String,
    offer_zh: String,
    offer_en: String,
    eligibility_zh: String,
    eligibility_en: String,
    expiry_zh: String,
    expiry_en: String,
    official_url: String,
    source_name: String,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(default = "default_enabled")]
    enabled: bool,
    #[serde(default)]
    expires_at: Option<String>,
}

fn default_priority() -> i64 {
    50
}

fn default_enabled() -> bool {
    true
}

pub struct DealEngine {
    client: Client,
}

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct DealRefreshSummary {
    pub due: bool,
    pub checked: usize,
    pub active: usize,
    pub expired: usize,
    pub retired: usize,
    pub new_deals: Vec<DealItem>,
    pub errors: Vec<String>,
}

impl DealEngine {
    pub fn new(timeout_seconds: u64) -> Result<Self> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_seconds.max(10)))
            .user_agent("po-radar-deals/0.1")
            .build()?;
        Ok(Self { client })
    }

    pub async fn refresh_if_due(
        &self,
        cfg: &AppConfig,
        store: &Store,
    ) -> Result<DealRefreshSummary> {
        if !cfg.deals.enabled {
            return Ok(DealRefreshSummary::default());
        }
        if let Some(last) = store.last_deal_refresh().await?
            && Utc::now() - last < Duration::hours(cfg.deals.refresh_hours.max(1))
        {
            return Ok(DealRefreshSummary {
                due: false,
                ..DealRefreshSummary::default()
            });
        }
        self.refresh(cfg, store).await
    }

    pub async fn refresh(&self, cfg: &AppConfig, store: &Store) -> Result<DealRefreshSummary> {
        let catalog = load_catalog(&cfg.deals.catalog_file)?;
        let had_existing = store.deal_count().await? > 0;
        let mut summary = DealRefreshSummary {
            due: true,
            ..DealRefreshSummary::default()
        };
        let mut keep_ids = HashSet::new();

        for seed in catalog.deals.into_iter().filter(|seed| seed.enabled) {
            keep_ids.insert(seed.id.clone());
            summary.checked += 1;
            let existing = store.get_deal(&seed.id).await?;
            let (deal, error) = self.revalidate(&seed, existing.as_ref()).await;
            match deal.status.as_str() {
                "active" => summary.active += 1,
                "expired" => summary.expired += 1,
                _ => {
                    if let Some(error) = &error {
                        summary.errors.push(format!("{}: {error}", seed.id));
                    }
                }
            }
            let is_new = store.upsert_deal(&deal, error.as_deref()).await?;
            if is_new && had_existing && deal.status == "active" {
                summary.new_deals.push(deal);
            }
        }
        summary.retired = store.retire_deals_not_in(&keep_ids).await?;
        store.mark_deal_refresh(Utc::now()).await?;
        Ok(summary)
    }

    async fn revalidate(
        &self,
        seed: &DealSeed,
        existing: Option<&DealItem>,
    ) -> (DealItem, Option<String>) {
        let now = Utc::now();
        let expires_at = seed.expires_at.as_deref().and_then(parse_expiry);
        if expires_at.is_some_and(|expiry| expiry <= now) {
            return (
                seed_to_deal(
                    seed,
                    "expired",
                    Some(now),
                    expires_at,
                    "官方配置的截止时间已过，已停止展示。",
                    "The configured expiry has passed, so the offer is hidden.",
                ),
                None,
            );
        }
        if !is_public_https_url(&seed.official_url) {
            return (
                seed_to_deal(
                    seed,
                    "needs_verification",
                    None,
                    expires_at,
                    "官方链接未通过 HTTPS/公网地址校验。",
                    "The official link failed HTTPS/public-host validation.",
                ),
                Some("unsafe official_url".into()),
            );
        }

        let response = self
            .client
            .get(&seed.official_url)
            .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml")
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                let message = format!("official page request failed: {error}");
                return (
                    preserve_or_unverified(seed, existing, expires_at, &message),
                    Some(message),
                );
            }
        };

        let status = response.status();
        if status == reqwest::StatusCode::NOT_FOUND || status == reqwest::StatusCode::GONE {
            return (
                seed_to_deal(
                    seed,
                    "expired",
                    Some(now),
                    expires_at,
                    "官方页面返回 404/410，活动已标记失效。",
                    "The official page returned 404/410, so the offer is marked expired.",
                ),
                None,
            );
        }
        if !status.is_success() {
            let message = format!("official page returned HTTP {status}");
            return (
                preserve_or_unverified(seed, existing, expires_at, &message),
                Some(message),
            );
        }

        let body = match response.bytes().await {
            Ok(body) => body,
            Err(error) => {
                let message = format!("official page body failed: {error}");
                return (
                    preserve_or_unverified(seed, existing, expires_at, &message),
                    Some(message),
                );
            }
        };
        let sample = &body[..body.len().min(1_048_576)];
        let text = String::from_utf8_lossy(sample).to_ascii_lowercase();
        if contains_expired_language(&text) {
            return (
                seed_to_deal(
                    seed,
                    "expired",
                    Some(now),
                    expires_at,
                    "官方页面出现活动结束/失效提示，已停止展示。",
                    "The official page indicates the offer has ended, so it is hidden.",
                ),
                None,
            );
        }

        let keywords = seed
            .keywords
            .iter()
            .map(|keyword| keyword.trim().to_ascii_lowercase())
            .filter(|keyword| !keyword.is_empty())
            .collect::<Vec<_>>();
        let matched = keywords.is_empty() || keywords.iter().any(|keyword| text.contains(keyword));
        if matched {
            (
                seed_to_deal(
                    seed,
                    "active",
                    Some(now),
                    expires_at,
                    "官方页面可访问，命中优惠关键词；资格与截止时间仍以原文为准。",
                    "The official page is reachable and matched the offer keywords; eligibility and deadlines still follow the source.",
                ),
                None,
            )
        } else {
            let message = "official page reachable but offer keywords not found".to_string();
            (
                seed_to_deal(
                    seed,
                    "needs_verification",
                    None,
                    expires_at,
                    "官方页面可访问，但未命中优惠关键词，暂不展示。",
                    "The official page is reachable, but the offer keywords were not found, so it is hidden.",
                ),
                Some(message),
            )
        }
    }
}

fn load_catalog(path: &str) -> Result<DealCatalog> {
    let path = Path::new(path);
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("read deals catalog {}", path.display()))?;
    let catalog: DealCatalog = serde_yaml::from_str(&content)
        .with_context(|| format!("parse deals catalog {}", path.display()))?;
    Ok(catalog)
}

fn seed_to_deal(
    seed: &DealSeed,
    status: &str,
    verified_at: Option<DateTime<Utc>>,
    expires_at: Option<DateTime<Utc>>,
    verification_zh: &str,
    verification_en: &str,
) -> DealItem {
    DealItem {
        id: seed.id.clone(),
        provider: seed.provider.clone(),
        offer_type: seed.offer_type.clone(),
        status: status.into(),
        title_zh: seed.title_zh.clone(),
        title_en: seed.title_en.clone(),
        offer_zh: seed.offer_zh.clone(),
        offer_en: seed.offer_en.clone(),
        eligibility_zh: seed.eligibility_zh.clone(),
        eligibility_en: seed.eligibility_en.clone(),
        expiry_zh: expires_at
            .map(|value| format!("截止：{}", value.format("%Y-%m-%d")))
            .unwrap_or_else(|| seed.expiry_zh.clone()),
        expiry_en: expires_at
            .map(|value| format!("Expires: {}", value.format("%Y-%m-%d")))
            .unwrap_or_else(|| seed.expiry_en.clone()),
        verification_zh: verification_zh.into(),
        verification_en: verification_en.into(),
        risk_zh: "仅限公开合法优惠。请勿使用共享账号、改区、绕过付费墙或其他违反服务条款的方式。"
            .into(),
        risk_en: "Public, lawful offers only. Never use shared accounts, region switching, paywall bypasses or any method that violates the provider's terms."
            .into(),
        source_name: seed.source_name.clone(),
        source_url: seed.official_url.clone(),
        verified_at,
        expires_at,
        priority: seed.priority,
    }
}

fn preserve_or_unverified(
    seed: &DealSeed,
    existing: Option<&DealItem>,
    expires_at: Option<DateTime<Utc>>,
    message: &str,
) -> DealItem {
    let now = Utc::now();
    if let Some(existing) = existing
        && existing.status == "active"
        && existing
            .verified_at
            .is_some_and(|verified| now - verified < Duration::hours(72))
    {
        let mut deal = existing.clone();
        deal.verification_zh = "最近一次复检失败，暂时保留上次有效状态；请以官方页面为准。".into();
        deal.verification_en = "The latest recheck failed; the previous verified state is retained temporarily. Confirm on the official page.".into();
        return deal;
    }
    seed_to_deal(
        seed,
        "needs_verification",
        None,
        expires_at,
        &format!("复检失败，暂不展示：{message}"),
        "Recheck failed, so the offer is hidden until the official page is reachable again.",
    )
}

fn contains_expired_language(text: &str) -> bool {
    [
        "offer has ended",
        "promotion has ended",
        "no longer available",
        "has expired",
        "已结束",
        "已过期",
        "活动结束",
        "停止发放",
    ]
    .iter()
    .any(|phrase| text.contains(phrase))
}

fn parse_expiry(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
        .or_else(|| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .ok()
                .and_then(|date| date.and_hms_opt(23, 59, 59))
                .map(|value| DateTime::from_naive_utc_and_offset(value, Utc))
        })
}

fn is_public_https_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw) else {
        return false;
    };
    if url.scheme() != "https" {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    if host.eq_ignore_ascii_case("localhost") || host.ends_with(".local") {
        return false;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(ip) => {
                !(ip.is_private()
                    || ip.is_loopback()
                    || ip.is_link_local()
                    || ip.is_multicast()
                    || ip.is_unspecified())
            }
            IpAddr::V6(ip) => {
                !(ip.is_loopback()
                    || ip.is_unique_local()
                    || ip.is_multicast()
                    || ip.is_unspecified())
            }
        };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed(url: &str) -> DealSeed {
        DealSeed {
            id: "test".into(),
            provider: "Test".into(),
            offer_type: "free_tier".into(),
            priority: 50,
            title_zh: "测试优惠".into(),
            title_en: "Test offer".into(),
            offer_zh: "测试".into(),
            offer_en: "Test".into(),
            eligibility_zh: "以官方为准".into(),
            eligibility_en: "Official terms".into(),
            expiry_zh: "以官方为准".into(),
            expiry_en: "Official terms".into(),
            official_url: url.into(),
            source_name: "Test".into(),
            keywords: vec!["free".into()],
            enabled: true,
            expires_at: None,
        }
    }

    #[test]
    fn rejects_non_public_or_non_https_urls() {
        assert!(!is_public_https_url("http://example.com"));
        assert!(!is_public_https_url("https://localhost/free"));
        assert!(!is_public_https_url("https://127.0.0.1/free"));
        assert!(is_public_https_url("https://example.com/free"));
    }

    #[test]
    fn expiry_parser_accepts_date_and_rfc3339() {
        assert!(parse_expiry("2026-12-31").is_some());
        assert!(parse_expiry("2026-12-31T23:59:59Z").is_some());
        assert!(parse_expiry("not-a-date").is_none());
    }

    #[test]
    fn catalog_seed_builds_active_deal() {
        let deal = seed_to_deal(
            &seed("https://example.com/free"),
            "active",
            Some(Utc::now()),
            None,
            "verified",
            "verified",
        );
        assert_eq!(deal.status, "active");
        assert_eq!(deal.source_url, "https://example.com/free");
        assert!(deal.risk_zh.contains("共享账号"));
    }

    #[tokio::test]
    async fn deal_store_dedupes_hides_expired_and_retires_removed_entries() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("state.sqlite3")).await.unwrap();
        let mut source = seed("https://example.com/free");
        source.id = "active-deal".into();
        let active = seed_to_deal(
            &source,
            "active",
            Some(Utc::now()),
            None,
            "verified",
            "verified",
        );
        assert!(store.upsert_deal(&active, None).await.unwrap());
        assert!(!store.upsert_deal(&active, None).await.unwrap());
        assert_eq!(store.active_deals(10, 7).await.unwrap().len(), 1);

        let mut expired_source = seed("https://example.com/expired");
        expired_source.id = "expired-deal".into();
        let expired = seed_to_deal(
            &expired_source,
            "expired",
            Some(Utc::now()),
            None,
            "expired",
            "expired",
        );
        store.upsert_deal(&expired, None).await.unwrap();
        assert_eq!(store.active_deals(10, 7).await.unwrap().len(), 1);

        let mut keep = HashSet::new();
        keep.insert(active.id.clone());
        assert_eq!(store.retire_deals_not_in(&keep).await.unwrap(), 0);
        assert_eq!(store.retire_deals_not_in(&HashSet::new()).await.unwrap(), 1);
        assert!(store.active_deals(10, 7).await.unwrap().is_empty());
    }
}
