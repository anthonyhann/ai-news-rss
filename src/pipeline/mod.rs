use anyhow::{Context, Result};
use chrono::{Datelike, FixedOffset, TimeZone, Utc};
use reqwest::Client;
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::deals::DealEngine;
use crate::dedup::{new_story, story_source_from_item};
use crate::llm::{EventRelation, LlmProvider, MockLlm, OpenAiLlm, sync_brief_markdown};
use crate::models::RadarPayload;
use crate::models::{
    AgendaPack, CreatorPack, FeedPayload, OpportunityPack, RawItem, RunStats, Score, SourceKind,
    SourceSpec, Story, TasteMemo,
};
use crate::notify;
use crate::sources;
use crate::store::{Store, alert_from_story};

pub struct Pipeline {
    pub cfg: AppConfig,
    pub store: Store,
    pub client: Client,
    pub llm: Box<dyn LlmProvider>,
    pub deals: DealEngine,
    pub only_source: Option<String>,
}

impl Pipeline {
    pub async fn new(cfg: AppConfig, fixtures: bool) -> Result<Self> {
        let store = Store::open(cfg.db_path()).await?;
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .user_agent("ainews/0.1")
            .build()?;
        let llm: Box<dyn LlmProvider> = if cfg.llm_available() && !fixtures {
            Box::new(OpenAiLlm::from_config(&cfg.ai)?)
        } else {
            if !fixtures {
                tracing::warn!(
                    "LLM is not configured or unavailable; collection will use deterministic mock scoring"
                );
            }
            Box::new(MockLlm::new())
        };
        let deals = DealEngine::new(cfg.deals.request_timeout_seconds)?;
        Ok(Self {
            cfg,
            store,
            client,
            llm,
            deals,
            only_source: None,
        })
    }

    pub async fn run(&self, fixtures: bool, with_brief: bool, slot: &str) -> Result<RunStats> {
        let started_at = Utc::now();
        let mut run = RunStats {
            id: Uuid::new_v4().to_string(),
            started_at,
            status: "running".into(),
            ..RunStats::default()
        };
        let disabled = self.store.failed_source_ids(5).await?;
        let specs: Vec<SourceSpec> = self
            .cfg
            .load_sources()
            .unwrap_or_default()
            .into_iter()
            .filter(|spec| {
                !disabled.contains(&spec.id)
                    && self
                        .only_source
                        .as_ref()
                        .map(|only| spec.id == *only || spec.kind.as_str() == only)
                        .unwrap_or(true)
            })
            .collect();
        self.store.upsert_sources(&specs).await?;
        let source_map: HashMap<String, (String, u8)> = specs
            .iter()
            .map(|s| (s.id.clone(), (s.name.clone(), s.tier)))
            .collect();

        let mut any_source_healthy = fixtures;
        let mut items = if fixtures {
            load_fixtures(&self.cfg.app.fixture_file)?
        } else {
            let collected = sources::collect_all(&self.cfg, &specs, &self.client).await;
            let mut all = Vec::new();
            for (health, fetched) in collected {
                any_source_healthy |= health.ok;
                self.store.record_source_health(&health).await?;
                all.extend(fetched);
            }
            sources::dedupe_items(all)
        };
        if !any_source_healthy && !specs.is_empty() {
            anyhow::bail!("all selected sources failed");
        }
        run.fetched = items.len();
        for item in &mut items {
            item.ensure_derived();
        }

        let mut new_stories = Vec::new();
        for item in &items {
            self.store.upsert_item(item).await?;
            let (source_name, tier) = source_map
                .get(&item.source_id)
                .cloned()
                .unwrap_or_else(|| (item.source_id.clone(), 3));
            let existing = self
                .store
                .find_item_story(
                    &item.canonical_url,
                    item.simhash,
                    &item.title,
                    self.cfg.pipeline.dedup_days,
                    self.cfg.pipeline.simhash_hamming,
                    self.cfg.pipeline.title_jaccard,
                )
                .await?;
            if let Some(mut story) = existing {
                if !story.sources.iter().any(|source| source.item_id == item.id) {
                    story
                        .sources
                        .push(story_source_from_item(item, &source_name, tier));
                    story.last_seen_at = item.fetched_at;
                    story.version += 1;
                    story.status = "updated".into();
                    if story.title_zh.is_empty() {
                        story.title_zh =
                            item.title_zh.clone().unwrap_or_else(|| item.title.clone());
                    }
                    if story.title_en.is_empty() {
                        story.title_en =
                            item.title_en.clone().unwrap_or_else(|| item.title.clone());
                    }
                    apply_story_priority(&mut story);
                    self.store.insert_story(&story).await?;
                }
                self.store
                    .link_item(&story.id, &item.id, 1.0, false)
                    .await?;
            } else {
                let mut story = new_story(item, &source_name, tier);
                fill_story_from_sources(&mut story);
                apply_story_priority(&mut story);
                new_stories.push(story.clone());
                self.store.insert_story(&story).await?;
                self.store.link_item(&story.id, &item.id, 1.0, true).await?;
            }
        }
        run.stories = new_stories.len();

        // Stage-2 hook: decisions are recorded through the LLM provider. The
        // deterministic URL/SimHash pass already prevents the common cases.
        let recent_for_merge = self.store.recent_stories(80, 0.0).await?;
        if !recent_for_merge.is_empty() {
            match self.llm.merge_events(&recent_for_merge).await {
                Ok(decisions) => {
                    for decision in decisions {
                        if decision.relation != EventRelation::SameEvent {
                            continue;
                        }
                        if let Some(target) = decision.target_story_id {
                            if let Err(error) =
                                self.store.merge_stories(&target, &decision.story_id).await
                            {
                                tracing::warn!(%error, "stage-2 merge failed");
                            }
                        }
                    }
                }
                Err(error) => tracing::warn!(%error, "stage-2 event merge skipped"),
            }
        }

        let pending = self
            .store
            .stories_needing_score(self.cfg.ai.max_items_per_run)
            .await?;
        let mut scored = 0usize;
        if !pending.is_empty() {
            match self.llm.score_stories(&pending).await {
                Ok(scores) => {
                    let score_map: HashMap<String, Score> = scores
                        .into_iter()
                        .map(|s| (s.story_id.clone(), s))
                        .collect();
                    for mut story in pending {
                        if let Some(mut score) = score_map.get(&story.id).cloned() {
                            apply_score_caps(&story, &mut score, &self.cfg);
                            fill_story_from_score(&mut story, &score);
                            self.store.save_score(&mut story, &score).await?;
                            scored += 1;
                        }
                    }
                }
                Err(error) => {
                    tracing::error!(%error, "LLM scoring failed; falling back to mock scores");
                    let mock = MockLlm::new();
                    if let Ok(scores) = mock.score_stories(&pending).await {
                        for mut story in pending {
                            if let Some(mut score) =
                                scores.iter().find(|s| s.story_id == story.id).cloned()
                            {
                                apply_score_caps(&story, &mut score, &self.cfg);
                                fill_story_from_score(&mut story, &score);
                                self.store.save_score(&mut story, &score).await?;
                                scored += 1;
                            }
                        }
                    }
                }
            }
        }
        run.scored = scored;

        let alert_candidates = self
            .store
            .recent_stories(
                self.cfg.pipeline.max_alerts_per_run * 10,
                self.cfg.pipeline.alert_score,
            )
            .await?;
        let mut alerts_sent = 0usize;
        for story in alert_candidates {
            if alerts_sent >= self.cfg.pipeline.max_alerts_per_run {
                break;
            }
            if story.confidence < self.cfg.pipeline.alert_confidence {
                continue;
            }
            let alert = alert_from_story(&story);
            let dedup_key = format!("{}:{}", alert.story_id, alert.material_hash);
            if self.store.was_alerted(&dedup_key, 24).await? {
                continue;
            }
            let receipts = notify::send_alert(&self.cfg.delivery, &alert).await;
            if receipts.is_empty() {
                tracing::info!(story = %story.id, "alert threshold met but no delivery channel enabled");
                continue;
            }
            for receipt in &receipts {
                self.store
                    .record_delivery(Some(&story.id), None, receipt, "alert", &dedup_key)
                    .await?;
            }
            alerts_sent += 1;
        }
        run.alerts = alerts_sent;

        let date = local_date();
        if with_brief {
            self.refresh_deals(fixtures).await?;
            let top = self
                .store
                .recent_brief_stories(40, self.cfg.pipeline.digest_score, 80.0)
                .await?
                .into_iter()
                .filter(story_has_ai_signal)
                .collect::<Vec<_>>();
            let action_plan = self.plan_actions_or_fallback(&date, &top).await?;
            self.store.save_action_plan(&date, &action_plan).await?;
            self.write_actions_public(&action_plan)?;
            let taste_memo = self.write_taste_memo_or_fallback(&date, &top).await?;
            let agenda_pack = self.write_agenda_pack_or_fallback(&date, &top).await?;
            let opportunity_pack = self
                .attach_active_deals(self.write_opportunity_pack_or_fallback(&date, &top).await?)
                .await?;
            let mut brief_count = 0usize;
            let mut briefs = Vec::new();
            let mut creator_pack: Option<CreatorPack> = None;
            let mut creator_pack_loaded = false;
            for lang in &self.cfg.pipeline.languages {
                let mut brief = self
                    .write_brief_or_fallback(&date, slot, lang, &top, Some(&action_plan))
                    .await?;
                if brief.creator_pack.is_none() {
                    if !creator_pack_loaded {
                        creator_pack = self.llm.write_creator_pack(&date, &brief, &top).await?;
                        creator_pack_loaded = true;
                    }
                    brief.creator_pack = creator_pack.clone();
                } else if !creator_pack_loaded {
                    creator_pack = brief.creator_pack.clone();
                    creator_pack_loaded = true;
                }
                brief.taste_memo = taste_memo.clone();
                brief.agenda_pack = agenda_pack.clone();
                brief.opportunity_pack = opportunity_pack.clone();
                apply_brief_priority(&mut brief, &top);
                sync_brief_markdown(&mut brief);
                self.store.save_brief(&brief).await?;
                self.write_brief_public(&brief)?;
                briefs.push(brief);
                brief_count += 1;
            }
            let _ = notify::send_digest(&self.cfg.delivery, &briefs).await;
            run.briefs = brief_count;
        }

        run.finished_at = Some(Utc::now());
        run.status = "success".into();
        self.store.save_run(&run).await?;
        self.export(&run).await?;
        Ok(run)
    }

    pub async fn brief_only(&self, slot: &str) -> Result<RunStats> {
        let started_at = Utc::now();
        let date = local_date();
        self.refresh_deals(false).await?;
        let previous = self.store.last_run().await?.unwrap_or_default();
        let top = self
            .store
            .recent_brief_stories(40, self.cfg.pipeline.digest_score, 80.0)
            .await?
            .into_iter()
            .filter(story_has_ai_signal)
            .collect::<Vec<_>>();
        let action_plan = self.plan_actions_or_fallback(&date, &top).await?;
        self.store.save_action_plan(&date, &action_plan).await?;
        self.write_actions_public(&action_plan)?;
        let taste_memo = self.write_taste_memo_or_fallback(&date, &top).await?;
        let agenda_pack = self.write_agenda_pack_or_fallback(&date, &top).await?;
        let opportunity_pack = self
            .attach_active_deals(self.write_opportunity_pack_or_fallback(&date, &top).await?)
            .await?;
        let mut run = RunStats {
            id: Uuid::new_v4().to_string(),
            started_at,
            status: "running".into(),
            fetched: previous.fetched,
            stories: previous.stories,
            scored: previous.scored,
            ..RunStats::default()
        };
        let mut briefs = Vec::new();
        let mut creator_pack: Option<CreatorPack> = None;
        let mut creator_pack_loaded = false;
        for lang in &self.cfg.pipeline.languages {
            let mut brief = self
                .write_brief_or_fallback(&date, slot, lang, &top, Some(&action_plan))
                .await?;
            if brief.creator_pack.is_none() {
                if !creator_pack_loaded {
                    creator_pack = self.llm.write_creator_pack(&date, &brief, &top).await?;
                    creator_pack_loaded = true;
                }
                brief.creator_pack = creator_pack.clone();
            } else if !creator_pack_loaded {
                creator_pack = brief.creator_pack.clone();
                creator_pack_loaded = true;
            }
            brief.taste_memo = taste_memo.clone();
            brief.agenda_pack = agenda_pack.clone();
            brief.opportunity_pack = opportunity_pack.clone();
            apply_brief_priority(&mut brief, &top);
            sync_brief_markdown(&mut brief);
            self.store.save_brief(&brief).await?;
            self.write_brief_public(&brief)?;
            briefs.push(brief);
            run.briefs += 1;
        }
        let _ = notify::send_digest(&self.cfg.delivery, &briefs).await;
        run.finished_at = Some(Utc::now());
        run.status = "success".into();
        self.store.save_run(&run).await?;
        self.export(&run).await?;
        Ok(run)
    }

    async fn refresh_deals(&self, fixtures: bool) -> Result<()> {
        if fixtures || !self.cfg.deals.enabled {
            return Ok(());
        }
        match self.deals.refresh_if_due(&self.cfg, &self.store).await {
            Ok(summary) => {
                if !summary.due {
                    return Ok(());
                }
                tracing::info!(
                    checked = summary.checked,
                    active = summary.active,
                    expired = summary.expired,
                    retired = summary.retired,
                    "deals catalog refreshed"
                );
                for error in &summary.errors {
                    tracing::warn!(error, "deal revalidation warning");
                }
                for deal in summary
                    .new_deals
                    .iter()
                    .take(self.cfg.deals.max_alerts_per_refresh)
                {
                    let key = format!(
                        "deal:{}:{}",
                        deal.id,
                        deal.verified_at
                            .map(|value| value.to_rfc3339())
                            .unwrap_or_default()
                    );
                    if self.store.was_alerted(&key, 24 * 30).await? {
                        continue;
                    }
                    let receipts = notify::send_deal_alert(&self.cfg.delivery, deal).await;
                    if receipts.is_empty() {
                        continue;
                    }
                    for receipt in &receipts {
                        self.store
                            .record_delivery(None, None, receipt, "alert", &key)
                            .await?;
                    }
                }
            }
            Err(error) => tracing::warn!(%error, "deal refresh skipped"),
        }
        Ok(())
    }

    async fn attach_active_deals(
        &self,
        pack: Option<OpportunityPack>,
    ) -> Result<Option<OpportunityPack>> {
        let deals = self
            .store
            .active_deals(
                self.cfg.deals.max_deals,
                self.cfg.deals.revalidate_after_days,
            )
            .await?;
        let mut pack = pack.unwrap_or_default();
        pack.deals = deals;
        if pack.deals.is_empty() {
            pack.note_zh =
                "今天没有通过官方目录复检的合规羊毛。共享账号、改区、绕过付费墙等路径不会收录。"
                    .into();
            pack.note_en = "No lawful deal cleared the official catalog recheck today. Shared accounts, region switching and paywall bypasses are never included.".into();
        } else {
            pack.note_zh =
                "羊毛来自官方目录，并在生成简报前自动复检；资格、名额和截止时间仍以官方页面为准。"
                    .into();
            pack.note_en = "Deals come from the official catalog and are rechecked before the brief is generated. Eligibility, availability and deadlines still follow the official page.".into();
        }
        if pack.intel.is_empty() && pack.deals.is_empty() {
            Ok(None)
        } else {
            Ok(Some(pack))
        }
    }

    async fn plan_actions_or_fallback(
        &self,
        date: &str,
        top: &[Story],
    ) -> Result<crate::models::ActionPlan> {
        match self.llm.plan_actions(date, top).await {
            Ok(plan) => Ok(plan),
            Err(error) => {
                tracing::warn!(%error, "action planner failed; using deterministic fallback");
                MockLlm::new().plan_actions(date, top).await
            }
        }
    }

    async fn write_taste_memo_or_fallback(
        &self,
        date: &str,
        top: &[Story],
    ) -> Result<Option<TasteMemo>> {
        match self.llm.write_taste_memo(date, top).await {
            Ok(Some(memo)) => Ok(Some(memo)),
            Ok(None) => MockLlm::new().write_taste_memo(date, top).await,
            Err(error) => {
                tracing::warn!(%error, "taste memo failed; using deterministic fallback");
                MockLlm::new().write_taste_memo(date, top).await
            }
        }
    }

    async fn write_opportunity_pack_or_fallback(
        &self,
        date: &str,
        top: &[Story],
    ) -> Result<Option<OpportunityPack>> {
        match self.llm.write_opportunity_pack(date, top).await {
            Ok(Some(pack)) => Ok(Some(pack)),
            Ok(None) => MockLlm::new().write_opportunity_pack(date, top).await,
            Err(error) => {
                tracing::warn!(%error, "opportunity pack failed; using deterministic fallback");
                MockLlm::new().write_opportunity_pack(date, top).await
            }
        }
    }

    async fn write_agenda_pack_or_fallback(
        &self,
        date: &str,
        top: &[Story],
    ) -> Result<Option<AgendaPack>> {
        let stories = self.agenda_stories(top).await?;
        match self.llm.write_agenda_pack(date, &stories).await {
            Ok(Some(pack)) => Ok(Some(pack)),
            Ok(None) => MockLlm::new().write_agenda_pack(date, &stories).await,
            Err(error) => {
                tracing::warn!(%error, "agenda pack failed; using deterministic fallback");
                MockLlm::new().write_agenda_pack(date, &stories).await
            }
        }
    }

    async fn agenda_stories(&self, top: &[Story]) -> Result<Vec<Story>> {
        let recent = self.store.recent_stories_since(30, 1000).await?;
        let mut selected = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut push = |story: &Story, selected: &mut Vec<Story>| {
            if seen.insert(story.id.clone()) && selected.len() < 28 {
                selected.push(story.clone());
            }
        };
        for story in recent.iter().filter(|story| is_interview_story(story)) {
            push(story, &mut selected);
        }
        for story in top.iter().take(12) {
            push(story, &mut selected);
        }
        for story in recent.iter().filter(|story| is_cross_check_story(story)) {
            push(story, &mut selected);
        }
        for story in recent.iter().take(12) {
            push(story, &mut selected);
        }
        Ok(selected)
    }

    async fn write_brief_or_fallback(
        &self,
        date: &str,
        slot: &str,
        lang: &str,
        stories: &[Story],
        action_plan: Option<&crate::models::ActionPlan>,
    ) -> Result<crate::models::Brief> {
        match self
            .llm
            .write_brief(date, slot, lang, stories, action_plan)
            .await
        {
            Ok(brief) => Ok(brief),
            Err(error) => {
                tracing::warn!(%error, lang, "brief writer failed; using deterministic fallback");
                MockLlm::new()
                    .write_brief(date, slot, lang, stories, action_plan)
                    .await
            }
        }
    }

    pub async fn export(&self, run: &RunStats) -> Result<()> {
        let public_dir = self.cfg.public_dir();
        tokio::fs::create_dir_all(&public_dir).await?;
        let items = self
            .store
            .recent_stories(500, 0.0)
            .await?
            .into_iter()
            .filter(story_has_ai_signal)
            .collect::<Vec<_>>();
        let sources = self.store.source_health(500).await?;
        let deals = self
            .store
            .active_deals(100, self.cfg.deals.revalidate_after_days)
            .await?;
        let briefs = self.store.list_briefs(50).await?;
        for brief in self.store.recent_briefs(briefs.len()).await? {
            self.write_brief_public(&brief)?;
        }
        let action_plan = self
            .store
            .latest_action_plan()
            .await?
            .filter(|plan| plan.date == local_date());
        if let Some(plan) = &action_plan {
            write_json(&public_dir.join("actions.json"), plan).await?;
        }
        let payload = FeedPayload {
            schema_version: 1,
            generated_at: Utc::now(),
            total_items: items.len(),
            items,
            sources: sources.clone(),
            briefs,
            action_plan,
            deals: deals.clone(),
            run: run.clone(),
        };
        write_json(&public_dir.join("latest.json"), &payload).await?;
        write_json(&public_dir.join("deals.json"), &deals).await?;
        write_json(&public_dir.join("sources.json"), &sources).await?;
        let radar = self.radar_payload().await?;
        write_json(&public_dir.join("daily_signals.json"), &radar).await?;
        let runs_dir = public_dir.join("runs");
        tokio::fs::create_dir_all(&runs_dir).await?;
        write_json(&runs_dir.join("latest.json"), run).await?;
        Ok(())
    }

    pub async fn radar_payload(&self) -> Result<RadarPayload> {
        let config = crate::radar::RadarConfig::load(&self.cfg.radar.config_file)?;
        let stories = self
            .store
            .recent_stories_since(config.window_days, 1000)
            .await?;
        Ok(crate::radar::build_radar_payload(&stories, &config))
    }

    fn write_brief_public(&self, brief: &crate::models::Brief) -> Result<()> {
        let dir = self.cfg.public_dir().join("briefs");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}-{}-{}.json", brief.date, brief.slot, brief.lang));
        std::fs::write(&path, serde_json::to_vec_pretty(brief)?)?;
        Ok(())
    }

    fn write_actions_public(&self, plan: &crate::models::ActionPlan) -> Result<()> {
        std::fs::create_dir_all(self.cfg.public_dir())?;
        std::fs::write(
            self.cfg.public_dir().join("actions.json"),
            serde_json::to_vec_pretty(plan)?,
        )?;
        Ok(())
    }
}

fn fill_story_from_sources(story: &mut Story) {
    let primary = story.sources.first();
    let title = primary.map(|s| s.title.as_str()).unwrap_or("");
    if story.title_zh.is_empty() {
        story.title_zh = title.into();
    }
    if story.title_en.is_empty() {
        story.title_en = title.into();
    }
    let excerpt = primary.map(|s| s.excerpt.as_str()).unwrap_or("");
    if story.summary_zh.is_empty() {
        story.summary_zh = excerpt.chars().take(240).collect();
    }
    if story.summary_en.is_empty() {
        story.summary_en = excerpt.chars().take(240).collect();
    }
    if story.community.is_empty()
        && story.sources.iter().any(|s| {
            matches!(
                s.kind,
                SourceKind::HackerNews | SourceKind::Reddit | SourceKind::X
            )
        })
    {
        story.community = excerpt.chars().take(500).collect();
    }
}

fn apply_brief_priority(brief: &mut crate::models::Brief, stories: &[Story]) {
    let priorities: HashMap<&str, &Story> = stories
        .iter()
        .map(|story| (story.id.as_str(), story))
        .collect();
    let apply = |item: &mut crate::models::TopSignal| {
        if let Some(story) = priorities.get(item.story_id.as_str()) {
            item.priority = story.priority;
            item.priority_kind = story.priority_kind.clone();
        }
    };
    for item in &mut brief.top_signals {
        apply(item);
    }
    for section in &mut brief.sections {
        for item in &mut section.items {
            apply(item);
        }
        section.items.sort_by(|a, b| {
            b.priority
                .total_cmp(&a.priority)
                .then(b.score.total_cmp(&a.score))
        });
    }
    brief.top_signals.sort_by(|a, b| {
        b.priority
            .total_cmp(&a.priority)
            .then(b.score.total_cmp(&a.score))
    });
}

fn is_interview_story(story: &Story) -> bool {
    if matches!(
        story.category.to_ascii_lowercase().as_str(),
        "interview" | "podcast" | "talk" | "technical-expert" | "leader-post"
    ) {
        return true;
    }
    let text = format!(
        "{} {} {} {}",
        story.title_zh, story.title_en, story.summary_zh, story.summary_en
    )
    .to_ascii_lowercase();
    let names = [
        "elon",
        "musk",
        "altman",
        "sam altman",
        "dario",
        "amodei",
        "demis",
        "hassabis",
        "jensen",
        "huang",
        "karpathy",
        "mario",
        "nawfal",
        "lex fridman",
        "dwarkesh",
        "no priors",
        "latent space",
        "20vc",
        "all-in",
        "bg2",
        "a16z",
        "y combinator",
        "访谈",
        "对话",
        "播客",
    ];
    names.iter().any(|name| text.contains(name))
        || story.sources.iter().any(|source| {
            let source_text =
                format!("{} {}", source.source_name, source.author).to_ascii_lowercase();
            names.iter().any(|name| source_text.contains(name))
                || source.source_name.to_ascii_lowercase().contains("podcast")
        })
}

fn is_cross_check_story(story: &Story) -> bool {
    if matches!(
        story.category.to_ascii_lowercase().as_str(),
        "community" | "prediction-market" | "open-source" | "research"
    ) {
        return true;
    }
    story.sources.iter().any(|source| {
        matches!(
            source.kind,
            SourceKind::Reddit
                | SourceKind::HackerNews
                | SourceKind::Github
                | SourceKind::OssInsight
                | SourceKind::Arxiv
                | SourceKind::Polymarket
                | SourceKind::X
        )
    })
}

const LEADER_NAMES: &[&str] = &[
    "elon",
    "musk",
    "马斯克",
    "altman",
    "奥特曼",
    "dario",
    "amodei",
    "demis",
    "hassabis",
    "jensen",
    "huang",
    "黄仁勋",
    "karpathy",
    "李飞飞",
    "fei-fei",
    "satya",
    "nadella",
    "satyanadella",
    "zuckerberg",
    "mario",
    "nawfal",
    "ilya",
    "sutskever",
    "yann",
    "lecun",
    "andrew ng",
    "吴恩达",
    "poteto",
    "lauren tan",
    "土豆姐",
    "drjimfan",
    "jim fan",
    "_jasonwei",
    "jason wei",
    "tri_dao",
    "tri dao",
    "soumithchintala",
    "soumith chintala",
    "clattner_llvm",
    "chris lattner",
    "natolambert",
    "nathan lambert",
    "jxnlco",
    "jason liu",
    "hwchase17",
    "harrison chase",
    "jerryjliu0",
    "jerry liu",
    "omarsar0",
    "elvis saravia",
    "_akhaliq",
    "philschmid",
    "phil schmid",
    "osanseviero",
    "omar sanseviero",
    "cwolferesearch",
    "cameron wolfe",
    "arankomatsuzaki",
    "aran komatsuzaki",
    "giffmana",
    "lucas beyer",
    "sarahookr",
    "sara hooker",
];

const INTERVIEW_SOURCE_NAMES: &[&str] = &[
    "lex fridman",
    "dwarkesh",
    "latent space",
    "no priors",
    "a16z",
    "y combinator",
    "20vc",
    "all-in",
    "all in",
    "bg2",
    "acquired",
    "interview",
    "podcast",
    "访谈",
    "播客",
];

fn story_priority(story: &Story) -> Option<(f64, &'static str)> {
    let category = story.category.to_ascii_lowercase();
    let text = format!(
        "{} {} {} {}",
        story.title_zh, story.title_en, story.summary_zh, story.summary_en
    )
    .to_ascii_lowercase();
    let source_text = story
        .sources
        .iter()
        .map(|source| format!("{} {}", source.source_name, source.author))
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let is_interview = category == "interview" || category == "podcast";
    let has_leader = LEADER_NAMES
        .iter()
        .any(|name| text.contains(name) || source_text.contains(name));
    if is_interview {
        if has_leader {
            return Some((100.0, "leader_interview"));
        }
        if INTERVIEW_SOURCE_NAMES
            .iter()
            .any(|name| source_text.contains(name))
        {
            return Some((92.0, "long_form_interview"));
        }
        return Some((82.0, "interview"));
    }
    if category == "technical-expert" {
        return Some((90.0, "technical_expert"));
    }
    if category == "leader-post" || category == "leader" {
        if story.score > 0.0 && story.score < 60.0 {
            return None;
        }
        return Some((96.0, "leader_post"));
    }
    None
}

fn apply_story_priority(story: &mut Story) {
    match story_priority(story) {
        Some((priority, kind)) => {
            if priority >= story.priority {
                story.priority = priority;
                story.priority_kind = kind.into();
            }
        }
        None => {
            story.priority = 0.0;
            story.priority_kind.clear();
        }
    }
}

fn fill_story_from_score(story: &mut Story, score: &Score) {
    story.score = score.total;
    story.confidence = score.confidence;
    story.breakdown = score.breakdown();
    if let Some(title) = &score.title_zh {
        if !title.trim().is_empty() {
            story.title_zh = title.clone();
        }
    }
    if let Some(title) = &score.title_en {
        if !title.trim().is_empty() {
            story.title_en = title.clone();
        }
    }
    if let Some(summary) = &score.summary_zh {
        if !summary.trim().is_empty() {
            story.summary_zh = summary.clone();
        }
    }
    if let Some(summary) = &score.summary_en {
        if !summary.trim().is_empty() {
            story.summary_en = summary.clone();
        }
    }
    if let Some(tip) = &score.user_tip_zh {
        if !tip.trim().is_empty() {
            story.user_tip_zh = tip.clone();
        }
    }
    if let Some(tip) = &score.user_tip_en {
        if !tip.trim().is_empty() {
            story.user_tip_en = tip.clone();
        }
    }
    if story.why_it_matters.is_empty() {
        story.why_it_matters = fallback_why_it_matters(story, true);
    }
    if story.why_it_matters_en.is_empty() {
        story.why_it_matters_en = fallback_why_it_matters(story, false);
    }
    if story.summary_zh.is_empty() {
        story.summary_zh = story.title_zh.clone();
    }
    if story.summary_en.is_empty() {
        story.summary_en = story.title_en.clone();
    }
    apply_story_priority(story);
    story.status = "scored".into();
}

fn fallback_why_it_matters(story: &Story, zh: bool) -> String {
    let title = if zh {
        let value = if story.title_zh.trim().is_empty() {
            story.title_en.trim()
        } else {
            story.title_zh.trim()
        };
        value.chars().take(48).collect::<String>()
    } else {
        let value = if story.title_en.trim().is_empty() {
            story.title_zh.trim()
        } else {
            story.title_en.trim()
        };
        value.chars().take(72).collect::<String>()
    };
    let text = format!(
        "{} {} {} {}",
        story.title_zh, story.title_en, story.summary_zh, story.summary_en
    )
    .to_ascii_lowercase();
    let has = |terms: &[&str]| terms.iter().any(|term| text.contains(term));
    if zh {
        if has(&["agent", "workflow", "智能体", "工作流"]) {
            format!(
                "「{title}」可能改变一段真实工作流：先看它替人接手了哪一步，以及哪一步仍要人工确认。"
            )
        } else if has(&["gpu", "inference", "latency", "vllm", "算力", "推理"]) {
            format!(
                "「{title}」会影响 AI 的速度或成本：重点看它让哪一段变快、变便宜，以及是否影响你的账单。"
            )
        } else if has(&["price", "pricing", "价格", "成本", "降价"]) {
            format!(
                "「{title}」可能改变使用成本：先算一笔自己的账，确认价格、配额和限制是否真的更划算。"
            )
        } else if has(&["model", "gpt", "claude", "gemini", "模型", "多模态"]) {
            format!(
                "「{title}」带来的是模型能力变化：先判断多出来的能力能不能改善你的一个真实任务。"
            )
        } else if has(&["release", "launch", "发布", "上线", "开源", "open source"]) {
            format!("「{title}」是一次新发布：重点看它是否解决了旧用法里的时间、成本或可靠性问题。")
        } else {
            format!("「{title}」值得留意：先判断它会不会改变你正在用的工具、成本或工作方式。")
        }
    } else if has(&["agent", "workflow", "智能体", "工作流"]) {
        format!(
            "「{title}」 may change a real workflow. Find the step it takes over and the step that still needs human review."
        )
    } else if has(&["gpu", "inference", "latency", "vllm", "算力", "推理"]) {
        format!(
            "「{title}」 may affect AI speed or cost. Check which step gets faster or cheaper, and whether it changes your bill."
        )
    } else if has(&["price", "pricing", "价格", "成本", "降价"]) {
        format!(
            "「{title}」 may change the cost of use. Run your own numbers for price, quotas and limits."
        )
    } else if has(&["model", "gpt", "claude", "gemini", "模型", "多模态"]) {
        format!(
            "「{title}」 is a model-capability change. Check whether the extra capability improves one real task."
        )
    } else if has(&["release", "launch", "发布", "上线", "开源", "open source"]) {
        format!(
            "「{title}」 is a new release. Check whether it solves a real time, cost or reliability problem."
        )
    } else {
        format!(
            "Worth a look: 「{title}」. Decide whether it changes the tools, costs or workflows you already use."
        )
    }
}

fn apply_score_caps(story: &Story, score: &mut Score, cfg: &AppConfig) {
    let text = format!(
        "{} {} {}",
        story.title_zh,
        story.title_en,
        story
            .sources
            .iter()
            .map(|s| s.excerpt.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    )
    .to_ascii_lowercase();
    let ai = crate::llm::has_ai_signal(&text);
    let official = story.sources.iter().any(|s| s.tier == 1);
    let independent = story.sources.len() >= 2;
    let mut cap: f64 = 100.0;
    if !ai {
        cap = cap.min(59.0);
    }
    if !official && !independent && score.confidence < cfg.pipeline.alert_confidence {
        cap = cap.min(69.0);
    }
    if story.sources.is_empty() || story.sources.iter().all(|s| s.url.is_empty()) {
        cap = cap.min(50.0);
    }
    if !official && score.total > 89.0 {
        cap = cap.min(89.0);
    }
    score.total = score.total.min(cap).clamp(0.0, 100.0);
}

fn story_has_ai_signal(story: &Story) -> bool {
    let text = format!(
        "{} {} {} {} {}",
        story.title_zh,
        story.title_en,
        story.summary_zh,
        story.summary_en,
        story
            .sources
            .iter()
            .map(|source| format!("{} {}", source.source_name, source.excerpt))
            .collect::<Vec<_>>()
            .join(" ")
    );
    crate::llm::has_ai_signal(&text)
}

fn load_fixtures(path: impl AsRef<Path>) -> Result<Vec<RawItem>> {
    let content = std::fs::read_to_string(path.as_ref())
        .with_context(|| format!("read fixtures {}", path.as_ref().display()))?;
    let mut items: Vec<RawItem> = serde_json::from_str(&content)?;
    let now = Utc::now();
    for item in &mut items {
        if item.fetched_at.timestamp() == 0 {
            item.fetched_at = now;
        }
        item.ensure_derived();
    }
    Ok(items)
}

async fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let bytes = serde_json::to_vec_pretty(value)?;
    tokio::fs::write(path, bytes).await?;
    Ok(())
}

pub fn local_date() -> String {
    let tz = FixedOffset::east_opt(8 * 3600).unwrap();
    let now = tz.from_utc_datetime(&Utc::now().naive_utc());
    format!("{:04}-{:02}-{:02}", now.year(), now.month(), now.day())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::StorySource;

    fn story_with_url(url: &str, tier: u8) -> Story {
        Story {
            id: "test-story".into(),
            primary_item_id: "item".into(),
            title_zh: "OpenAI 发布新模型".into(),
            title_en: "OpenAI releases a new model".into(),
            summary_zh: "官方发布新的 AI 模型。".into(),
            summary_en: "An official AI model release.".into(),
            first_seen_at: Utc::now(),
            last_seen_at: Utc::now(),
            sources: vec![StorySource {
                item_id: "item".into(),
                source_id: "source".into(),
                source_name: "Source".into(),
                kind: SourceKind::Rss,
                tier,
                title: "OpenAI releases a new model".into(),
                url: url.into(),
                author: "OpenAI".into(),
                published_at: Utc::now(),
                excerpt: "An official AI model release.".into(),
                score: None,
            }],
            ..Story::default()
        }
    }

    fn high_score() -> Score {
        Score {
            story_id: "test-story".into(),
            relevance: 30.0,
            impact: 25.0,
            novelty: 15.0,
            credibility: 15.0,
            community: 5.0,
            actionability: 5.0,
            total: 95.0,
            confidence: 0.92,
            ..Score::default()
        }
    }

    #[test]
    fn non_ai_is_capped_below_sixty() {
        let mut story = story_with_url("https://example.com/css", 3);
        story.title_zh = "前端 CSS reset".into();
        story.title_en = "A frontend CSS reset".into();
        story.summary_zh = "新的浏览器样式重置。".into();
        story.summary_en = "A new browser CSS reset.".into();
        story.sources[0].title = "A frontend CSS reset".into();
        story.sources[0].excerpt = "A new browser CSS reset.".into();
        let mut score = high_score();
        apply_score_caps(&story, &mut score, &AppConfig::default());
        assert!(score.total <= 59.0);
    }

    #[test]
    fn ai_substring_does_not_bypass_non_ai_cap() {
        let mut story = story_with_url("https://example.com/video", 3);
        story.title_zh = "Life In Medieval Britain".into();
        story.title_en = "Life In Medieval Britain".into();
        story.summary_zh = "History of Britain.".into();
        story.summary_en = "History of Britain.".into();
        story.sources[0].title = story.title_en.clone();
        story.sources[0].excerpt = story.summary_en.clone();
        let mut score = high_score();
        apply_score_caps(&story, &mut score, &AppConfig::default());
        assert!(score.total <= 59.0);
    }

    #[test]
    fn official_release_can_cross_ninety() {
        let story = story_with_url("https://openai.com/model", 1);
        let mut score = high_score();
        apply_score_caps(&story, &mut score, &AppConfig::default());
        assert_eq!(score.total, 95.0);
    }

    #[test]
    fn missing_link_is_capped() {
        let story = story_with_url("", 1);
        let mut score = high_score();
        apply_score_caps(&story, &mut score, &AppConfig::default());
        assert!(score.total <= 50.0);
    }

    #[test]
    fn leader_interviews_receive_highest_editorial_priority() {
        let mut leader = story_with_url("https://youtube.com/watch?v=1", 2);
        leader.title_zh = "Elon Musk 长访谈：AI、算力与未来".into();
        leader.title_en = "Elon Musk long interview: AI and compute".into();
        leader.category = "interview".into();
        apply_story_priority(&mut leader);
        assert_eq!(leader.priority, 100.0);
        assert_eq!(leader.priority_kind, "leader_interview");

        let mut ordinary = story_with_url("https://youtube.com/watch?v=2", 2);
        ordinary.title_zh = "一期普通 AI 访谈".into();
        ordinary.title_en = "A general AI interview".into();
        ordinary.category = "interview".into();
        apply_story_priority(&mut ordinary);
        assert_eq!(ordinary.priority, 82.0);
        assert_eq!(ordinary.priority_kind, "interview");

        let mut newsletter = story_with_url("https://latent.space/podcast-note", 2);
        newsletter.title_zh = "Latent Space 的 Newsletter 摘要".into();
        newsletter.title_en = "A Latent Space newsletter digest".into();
        newsletter.sources[0].source_name = "Latent Space".into();
        newsletter.category = "newsletter".into();
        newsletter.priority = 92.0;
        newsletter.priority_kind = "long_form_interview".into();
        apply_story_priority(&mut newsletter);
        assert_eq!(newsletter.priority, 0.0);
        assert!(newsletter.priority_kind.is_empty());
    }

    #[test]
    fn technical_experts_are_watch_priority_and_their_interviews_are_top() {
        let mut expert_post = story_with_url("https://x.com/poteto/status/1", 2);
        expert_post.title_en = "How we are building Grok Bot".into();
        expert_post.category = "technical-expert".into();
        apply_story_priority(&mut expert_post);
        assert_eq!(expert_post.priority, 90.0);
        assert_eq!(expert_post.priority_kind, "technical_expert");

        let mut expert_interview = story_with_url("https://youtube.com/watch?v=3", 2);
        expert_interview.title_zh = "土豆姐谈 AI Agent 工程".into();
        expert_interview.category = "interview".into();
        apply_story_priority(&mut expert_interview);
        assert_eq!(expert_interview.priority, 100.0);
        assert_eq!(expert_interview.priority_kind, "leader_interview");
    }

    #[test]
    fn leader_x_posts_are_high_priority_but_below_interviews() {
        let mut post = story_with_url("https://x.com/sama/status/1", 2);
        post.title_en = "A new AI product direction".into();
        post.category = "leader-post".into();
        apply_story_priority(&mut post);
        assert_eq!(post.priority, 96.0);
        assert_eq!(post.priority_kind, "leader_post");

        let mut low_signal = story_with_url("https://x.com/elonmusk/status/2", 2);
        low_signal.title_en = "Cool".into();
        low_signal.category = "leader-post".into();
        low_signal.score = 48.0;
        low_signal.priority = 96.0;
        low_signal.priority_kind = "leader_post".into();
        apply_story_priority(&mut low_signal);
        assert_eq!(low_signal.priority, 0.0);
        assert!(low_signal.priority_kind.is_empty());
    }
}
