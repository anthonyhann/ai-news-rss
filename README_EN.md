# Po Radar · AI News RSS

**English** | [中文](README.md)

[![CI](https://github.com/anthonyhann/ai-news-rss/actions/workflows/ci.yml/badge.svg)](https://github.com/anthonyhann/ai-news-rss/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.7.2-cd6f49.svg)](Cargo.toml)
[![Rust](https://img.shields.io/badge/Rust-1.98.1-orange.svg)](rust-toolchain.toml)
[![React](https://img.shields.io/badge/React-19-149eca.svg)](web/package.json)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)
[![Live](https://img.shields.io/badge/Live-Dashboard-d8ff65)](https://anthonyhann.github.io/ai-news-rss/)

Po Radar is a self-hosted intelligence desk for the AI ecosystem, hosted by
the original companion character **Po**. A Rust core collects and deduplicates
sources, scores them with an editor model, writes a bilingual brief, generates
a daily action plan, and delivers high-signal alerts. A React dashboard
publishes the same data as a static site or an axum-backed server.

The goal is not more information. The goal is fewer bad judgments and a
traceable path back to the original source.

> First-time setup starts with the [Configuration SOP](#configuration-sop),
> which covers secrets, sources, verification, and troubleshooting in order.

![Po Radar dashboard](docs/assets/dashboard.png)

## What's Fixed in 0.7.2: Repeated Brief Modules

- **Root cause**: recent live briefs have `model=mock-editor`, meaning the real LLM call failed and the deterministic fallback ran; old fallback copy reused one theme, angle and verdict for every story. Two more issues contributed: duplicate stories with the same URL were not deduped before Top selection, and Dwarkesh's YouTube channelId pointed to DocoBase, letting a non-AI video into the brief.
- **Story-specific fallback**: `mock_creator_pack`, `mock_taste_memo`, `mock_agenda_pack` and `plan_actions` now derive themes, angles, evidence, counterpoints and experiments from each story's title, summary and source.
- **Frontend guardrails**: creator board, taste memo and theme radar dedupe by URL first; archived briefs with repeated angles are replaced by story-specific fallback copy instead of the old fixed sentences.
- **AI detection fix**: `has_ai_signal` is token-aware, so “Britain” no longer matches “ai”; the Dwarkesh channel is now the AI interview feed.
- **Visible fallback notice**: the brief page now tells the reader when `mock-editor` was used because the LLM call failed.

Git tag: `v0.7.2`.

## What's Fixed in 0.7.1: Clip Candidate Coverage

- **Separate video candidates**: `daily_signals.json` now carries `video_candidates`, so the cloud worker still gets high-signal YouTube videos when the top topics are all blogs or news.
- **No duplicate downloads**: a video already included in the morning brief is not emitted twice; clip status is recorded in `storyboard.json`, and a failed video does not block the brief.

Git tag: `v0.7.1`.

## What's New in 0.7.0: All-Actions Resonance Radar and Media Desk

- **Single cloud engine**: collection, scoring, cross-platform resonance, morning brief media prep, storyboard generation and artifact upload all run in GitHub Actions. A local Mac is optional for debugging.
- **Cross-platform resonance**: `radar/config_sources.yaml` defines OpenAI, Anthropic, Google DeepMind, Nvidia, xAI, DeepSeek, Qwen, Agents, AI Coding, Inference and other entities. An entity appearing across X, Reddit, Hacker News, GitHub, YouTube, Research, News and Polymarket gets a resonance bonus.
- **Daily `daily_signals.json`**: `ainews radar` and every `export` produce daily_signals.json with S/A/B/C tiers, final viral score, editorial score, priority, resonance tags, sources and a YouTube URL when available; a separate `video_candidates` list keeps YouTube clips available even when the top topics are articles.
- **Dashboard page**: the new “Signal Radar” page (`#/radar`) filters by S/A/B/C and shows entities in resonance plus top topics.
- **Cloud media artifacts**: `.github/workflows/radar.yml` runs at 05:30 Asia/Shanghai, restores state, runs `ainews radar`, uses `media_worker/sync_and_fetch_media.py` with yt-dlp to inspect comments and high-like timestamps, downloads 12-second clips, and uploads a 30-day artifact.
- **Boundaries of all-Actions mode**: standard hosted runners have no GPU, so digital-human or Remotion-grade production still needs an external renderer or self-hosted runner. yt-dlp may be blocked by YouTube login/IP rules; per-video errors are recorded while the brief and storyboard still finish.

Git tag: `v0.7.0`.

## What's New in 0.6.4: CEO / Leader X Posts

- **A separate leader-post lane**: collects short-form X posts from @elonmusk, @sama, @sundarpichai, @satyanadella, @demishassabis, @AndrewYNg, @JeffDean, @karpathy, @ylecun, @drfeifei, @fchollet, @MarioNawfal and others, instead of waiting for a long interview.
- **Earlier first-hand signals**: a 7-day search window with a like threshold catches product hints, technical judgments, organisation changes and public arguments before media coverage.
- **A new priority tier**: direct CEO/leader posts get `priority=96`, below a full leader interview at `100`, and above technical experts at `90` and ordinary interviews at `82`; only posts scoring at least 60 keep that priority, so low-information replies such as “Cool” do not flood the top.
- **Complementary depth**: short posts provide the early signal; interviews provide the full argument. Both enter the daily brief and creator-board candidates.

Git tag: `v0.6.4`.

## What's New in 0.6.3: Technical-expert Watchlist

- **Technical-expert watchlist**: adds 18 hands-on technical experts including Lauren “Potato” Tan (@poteto), Jim Fan, Jason Wei, Tri Dao, Soumith Chintala, Chris Lattner, Nathan Lambert, Jason Liu and Harrison Chase.
- **Dedicated collector**: a new `x-ai-technical-experts` source searches their own posts over a 14-day window with a like threshold, so engineering notes, paper reads and Agent/inference/training lessons are not buried by media summaries.
- **Clear ranking**: direct expert posts get `priority=90` and the “Technical expert” label; their CEO/tech-leader interviews still receive `priority=100` and lead the dashboard, brief and notifications.

Git tag: `v0.6.3`.

## What's New in 0.6.2: Interview Priority

- **Leader interviews first**: first-party CEO/tech-leader long interviews get `priority=100`, recognised long-form interview sources get `92`, and general interviews get `82`. `score` remains a fact/editorial-quality measure; it no longer carries the ordering responsibility.
- **Priority through the whole pipeline**: the dashboard feed, brief candidates, brief sections, notifications and theme radar sort by priority first and score second. A strong interview can enter the brief even with a slightly lower score.
- **Visible labels**: “CEO / leader interview” and “Long interview” labels prevent ordinary X posts from being mistaken for first-party long-form conversations.
- **Coverage**: Elon Musk, Sam Altman, Dario Amodei, Demis Hassabis, Jensen Huang, Andrej Karpathy, Satya Nadella, Mario Nawfal and others, plus Lex Fridman, Dwarkesh, No Priors, Latent Space, All-In and 20VC sources.

Git tag: `v0.6.2`.

## What's Fixed in 0.6.1

- **Catalog stability**: r/singularity and r/LLMDevs are disabled by default because Reddit rate-limits them; BG2 is disabled until its YouTube handle resolves; 20VC now uses the verified `@20VC` handle.
- **YouTube sign-in check**: `yt-dlp` can use an optional `YOUTUBE_COOKIES_B64` for transcripts and comments. Without it, RSS titles and descriptions still flow and the run does not fail.
- **Release verification**: CI and Deploy Pages pass; a real collection fetched 996 items and 215 stories, with new-source failures isolated.

Git tag: `v0.6.1`.

## What's New in 0.6.0

- **30-day theme radar**: prioritises long interviews, podcasts, X 30-day leader search and long-form YouTube, then cross-checks Reddit, HN, Polymarket, GitHub, arXiv and news before reducing the window to one direction, consensus, tension and impact.
- **Taste framework applied**: each theme yields three content bets with the question, why now, our angle, proof to add, format, hook, what would falsify it and what to decline.
- **Interview-first and traceable**: added Lex Fridman, Dwarkesh, Latent Space, No Priors, a16z, Y Combinator, 20VC, All-In and BG2; YouTube now captures duration, views, transcript and comment samples, while X gains a 30-day leader search mode.
- **Wider source surface**: Polymarket AI markets, Techmeme, Yahoo Finance/Digg via Google News, arXiv cs.LG / cs.CL, and Reddit r/singularity / r/LLMDevs; optional TikTok/Instagram RSS-bridge entries remain disabled until configured.
- **New page and report layer**: the dashboard now carries a 30-day theme radar and leader signals; Markdown, Feishu, WeCom, DingTalk, Telegram and email render the theme, impact and content bets.

Git tag: `v0.6.0`.

## What's New in 0.5.0

- **Independent deal pipeline**: 25 official sources cover free tiers, student plans, trials and open-source licences. Deals no longer depend on the day's top 12 AI stories.
- **Dedicated `deals` table**: stores provider, offer type, status, official URL, expiry, first/last seen, verification time, priority and validation errors, enabling cross-day deduplication and lifecycle tracking.
- **Automatic rechecks**: refreshes at most twice a day (12-hour default) and detects HTTP 404/410, expired-page language, missing keywords and configured expiry dates. Failed checks hide the offer; a previously valid state may be retained for up to 72 hours.
- **New-deal alerts**: the initial catalog build never floods channels; later new active offers trigger at most three instant alerts per refresh, with the rest appearing in the daily brief.
- **Deals radar UI**: a `/deals` view with free-tier, student, trial and open-source filters, verification timestamps and compliance boundaries. The server also exposes `GET /api/v1/deals`.
- **CLI**: `ainews deals refresh` and `ainews deals list`.

Git tag: `v0.5.0`.

## What's Fixed in 0.4.1

- **More readable fallback reports**: when the model is rate-limited or unavailable, the deterministic template strips GitHub-release Markdown, collapses whitespace, truncates oversized summaries and turns `owner/repo: v0.30.0` into the cleaner `vllm v0.30.0`.
- **Stricter deal detection**: a generic “open source tool” article is no longer treated as a deal. The source must mention a free tier, trial, discount, student/education offer, or an explicit MIT/Apache/open-source licence.
- **Online sync**: the fix also flows into Markdown, the dashboard, Feishu, WeCom, DingTalk, Telegram and email templates.

Git tag: `v0.4.1`.

## What's New in 0.4.0

- **Intel and deals board**: every brief now carries up to two source-linked intel items and four lawful deals. Intel separates fact, Po's judgment and verification status; deals state the offer, eligibility, expiry, verification and compliance boundary.
- **Deduplicated daily report**: stories already covered by intel no longer repeat as “Today's Lead”; remaining stories are grouped under “More Signals”. Intel keeps the “Try it today” action and is written into the Markdown edition. Email, Feishu, WeCom, DingTalk and Telegram share the same editorial order.
- **Strict compliance filter**: only publicly offered, source-backed free tiers, trials, discounts, student/education offers, beta access and open-source licences are eligible. Shared accounts, shared VIP memberships, region switching, paywall bypasses, cracked tools, account top-ups and bulk registration are excluded.
- **Honest empty states**: when no reliable intel or lawful deal exists, the web app and push messages say so instead of inventing an offer.
- **Every channel in sync**: the web app, Feishu, WeCom, DingTalk, Telegram and email all render the new board. The server re-checks model output against known source URLs and prohibited terms, then falls back to deterministic generation if needed.

## What's New in 0.3.0

- **Taste judgment layer**: turns the `品味判断力` framework into a daily call on what to bet on, what is evidence-only, what to decline, what proof is missing, what would falsify the judgment and what lesson transfers.
- **Daily creator board**: turns the strongest signals into three publishable ideas, each with a hook, distinct angle, format, evidence, counterpoint and source link.
- **Plain-language layer**: every brief answers what happened, what it means for you and what you can try today, with jargon explained inline.
- **Stronger delivery**: the creator board and plain-language layer flow into the web app, Feishu, WeCom, DingTalk, Telegram and one merged bilingual email.
- **Resilient digest**: model timeout and retry settings are configurable; failed action or brief generation falls back to a deterministic report instead of stopping the day.
- **Varied fallbacks**: when the model is unavailable, creator angles still differ by story type, including voice cloning, inference infrastructure, open-source upgrades, research, pricing and agent workflows.
- **Reliable Pages deployment**: pushes to `main` materialize every brief from the `state` branch and wait for the Pages artifact before deployment.

## Meet Po

![Po, the companion editor](docs/assets/po.png)

Po uses the IP artwork supplied for this project: a tangerine plush body,
cream face and belly, coral inner ears and feet, and a small leaf on top. The
round silhouette and minimal dot eyes carry Nailong's Q-version softness, while
the companion-like warmth echoes the spirit of Teletubbies Po. Face crops are
used in the status pill and story rows; the full-body illustration appears on
the dashboard and in briefs, animated with breathing, floating, and soft
shadows.

### Soft Plush Citrus

- **Oatmilk `#F7F1E8`**: canvas and breathing room.
- **Tangerine `#F19A4B`**: Po, primary emphasis, and key CTAs.
- **Cream `#F8E8CA`**: face, belly, cards, and reading surfaces.
- **Coral `#D96849`**: feet, links, alerts, and scores.
- **Leaf `#8A9A4B`**: source health, community signal, and secondary states.

Motion is limited to four patterns: a 6-second character breath, a 6.5-second
float, a 210ms status reveal, and a 320ms card rise. No blue-purple gradients,
heavy glows, or large saturated fields. The interface stays tool-like while
keeping the warmth of a plush collectible.

## Why This Exists

AI news is fragmented across lab blogs, X, YouTube, Reddit, Hacker News,
GitHub, Telegram, WeChat RSS bridges, and newsletters. Most aggregators stop at
“here are more links.” Po Radar adds an editorial layer:

- **Deterministic first:** URL normalization, content hashes, and 64-bit
  SimHash remove exact and near-duplicate stories.
- **Model-assisted second:** a model classifies candidates as
  `same_event`, `follow_up`, or `different_event` before scoring.
- **Editorial scoring:** relevance, impact, novelty, credibility, community
  signal, and actionability produce a 0–100 score.
- **Bilingual output:** titles, summaries, and briefs are produced in Chinese
  and English.
- **Creator inspiration:** each signal becomes a concrete angle, hook, format,
  evidence block and counterpoint for AI bloggers and creators.
- **Action, not just reading:** a Tree-of-Thoughts planner proposes one top
  action, two experiments, and one watchlist item.
- **Portable state:** SQLite works locally, in Docker, and in a single-commit
  GitHub Actions `state` branch.

## Features

| Area | What is included |
|---|---|
| Sources | RSS/Atom, Techmeme, Yahoo Finance/Digg through Google News, Hacker News, Reddit, GitHub Releases, OSS Insight, Telegram, YouTube with transcripts/comments, arXiv, Polymarket, WeChat RSS bridges, X Lists + 30-day leader search + technical-expert search + 7-day leader posts; optional TikTok/Instagram RSS bridges |
| Deduplication | canonical URLs, SHA-256 content hashes, SimHash buckets, title Jaccard, model event merge |
| Scoring | 0–100 editorial rubric with hard caps for non-AI, rumors, missing links, and stale content |
| Briefs | Plain-language Chinese and English editions plus a creator board: each idea includes a hook, distinct angle, format, evidence and counterpoint |
| Intel & deals | Up to two intel items and four lawful deals per brief, backed by an independent official catalogue with automatic rechecks, expiry hiding, cross-day deduplication and new-deal alerts |
| Taste | Daily judgment on what to bet on, what is evidence-only and what to decline; separates facts from judgments and records transferable lessons |
| Theme radar | A 30-day synthesis of interviews, community, prediction markets and research into one direction, consensus/tension, impact and three actionable content bets |
| Signal radar | Cross-platform entity resonance scoring with S/A/B/C topics and `daily_signals.json`; cloud yt-dlp comment timing, 12-second clips, morning brief and storyboard artifacts |
| Resilience | Configurable model timeout/retries, deterministic digest fallback, and story-specific creator angles when the model is unavailable |
| Action plan | Tree-of-Thoughts generates 3–5 candidates ranked by impact, feasibility, speed and confidence; score summaries are visible in the brief |
| Alerts | score ≥ 90, confidence ≥ 0.80, 24-hour story deduplication, optional material follow-ups |
| Delivery | WeCom, Feishu, DingTalk, Telegram, email, web publication |
| Web | Today, Signal Radar, Briefs, Deals, Sources, Alerts, Archive, About; deals filter by type with verification timestamps; language-aware brief/archive lists, search, bookmarks, dark/light mode |
| Deployment | GitHub Actions + Pages, local CLI, Docker/Compose, axum API |
| Browser | Playwright worker for Actions/servers; ego-lite for a local logged-in browser |

### Tree-of-Thoughts Action Plan

Each daily brief keeps the candidate actions and their four-dimensional score
summary. The editor selects one primary action, two reversible experiments,
and one watch item; every recommendation links back to evidence. The UI exposes
the auditable scoring summary without revealing hidden reasoning.

![Po Radar action plan](docs/assets/action-plan.png)

### 30-Day Theme Radar

This is not a 30-day headline ranking. It starts with first-party long interviews and leader statements, then checks them against community arguments, prediction-market probabilities, GitHub/arXiv and product releases. The output is one direction, its consensus and tension, the impact on our audience, and three content bets that require a personal test or named judgment.

Every bet must state the question, thesis, why now, unique angle, proof to add, format, opening hook, falsifying counterpoint and source links. An interview quote is evidence, never a substitute for our own test or trade-off.

### Intel and Lawful Deals

The intel board is not another headline list. It pulls only from collected
stories, separates what happened from Po's judgment, and states how well the
claim is supported.

The deals board accepts only publicly offered, lawful, source-backed free
tiers, trials, discounts, student/education offers, beta access and
open-source licences. Each item states eligibility, deadline, verification and
compliance boundaries. Shared accounts, shared VIP memberships, region
switching, paywall bypasses, cracked software, account top-ups, bulk
registration and trial abuse never enter the brief. If no qualified offer
exists, the UI shows an honest empty state.

Deals are no longer extracted only from the top 12 news stories. They are
driven by `config/deals/official.yaml`, fetched and rechecked against the
official page, then stored in the SQLite `deals` table. Only `active`,
unexpired offers whose latest verification passed can enter the brief, the web
app or a push.

## Source Coverage

The seed catalog contains **131 logical sources**:

- 67 RSS/Atom feeds: AI labs, companies, researchers, developer tools, media, plus Techmeme and Yahoo Finance/Digg through Google News.
- 20 WeChat RSS-bridge feeds.
- 14 YouTube channels: interviews, podcasts and AI commentary (BG2 is disabled pending a stable handle).
- 13 Reddit subreddits (r/singularity and r/LLMDevs are disabled because Reddit rate-limits them).
- 2 public Telegram channels.
- 3 GitHub release feeds.
- Hacker News, OSS Insight, Polymarket AI markets and arXiv cs.AI / cs.LG / cs.CL.
- Four X connectors: the builder List, a 30-day leader-interview search, a 14-day technical-expert search and a 7-day CEO/leader-post search.
- Two optional TikTok/Instagram RSS-bridge feeds, disabled until bridge URLs are configured.
- Separately, 25 official deal sources: cloud free tiers, student programmes, AI API free tiers, vector-database free tiers and open-source licences.
- Hacker News, OSS Insight, arXiv, Polymarket, and four X connectors: a builder List, a 30-day leader-interview search, a 14-day technical-expert search and a 7-day CEO/leader-post search.

The X connector is one List, not one request per account. Put the builder
handles in `config/sources/x.yaml` and set `X_LIST_URL` to the List you create.
A List can contain 300+ accounts while still being collected as one browser
run. A second search connector covers 30-day leader interviews; a third
searches 14 days of hands-on posts from 18 technical experts including
@poteto, @DrJimFan, @_jasonwei, @tri_dao, @soumithchintala, @clattner_llvm,
@natolambert, @jxnlco and @hwchase17. A fourth searches 7 days of short CEO
and technical-leader posts.

The original product target was **370+ sources**. That is a catalog target:
add more official feeds, WeChat bridges, and X handles as your needs grow. It
does not mean firing 370 independent network requests every two hours.

TikTok and Instagram do not expose stable public RSS. Their entries in
`config/sources/social.yaml` are disabled by default; configure
`TIKTOK_RSS_BASE` / `INSTAGRAM_RSS_BASE` with a self-hosted bridge before
enabling them.

YouTube transcripts and comments depend on `yt-dlp`. If a GitHub Runner hits
the sign-in/bot check, Base64-encode a Netscape cookie file exported from a
logged-in browser and store it as `YOUTUBE_COOKIES_B64`; without it, YouTube
RSS titles and descriptions still flow and collection is not blocked.

## Architecture

```text
News Sources
  RSS / Techmeme / Yahoo Finance / Digg / HN / Reddit / GitHub / OSS Insight
  Polymarket / Telegram / YouTube (subtitles + comments) / arXiv / WeChat / X List + 30d search + leader posts
        │
        ▼
Stage 1: URL + content hash + SimHash + title Jaccard
        │
        ▼
Stage 2: model event merge (same_event / follow_up / different_event)
        │
        ▼
Score: 0–100 editorial rubric + deterministic hard caps
        │
        ├── score ≥ 60 → bilingual brief candidate
        └── score ≥ 90 + confidence ≥ 0.80 → alert
        │
        ▼
Editor model → plain-language brief + creator board + taste memo + intel/deals + Tree-of-Thoughts action plan
        │
30-day interview/community/market synthesis → theme radar + three content bets
        │
        ├── model timeout / suspicious output → deterministic fallback, compliance filter and varied creator board
        └── success → real-model bilingual brief
        │
        ▼
SQLite → static JSON / Pages / axum API / WeCom / Feishu / DingTalk / Telegram / email

Official Deals Catalog (25 sources)
        │
        ▼
HTTP recheck → 404/410, expired language, keywords, configured expiry
        │
        ▼
SQLite deals (active / expired / needs_verification)
        │
        └── active deals → brief / deal alerts / Deals page / GET /api/v1/deals
```

Key components:

- `src/sources/` connects and normalizes each source type.
- `src/dedup.rs` owns URL normalization, tokenization, SimHash, and Jaccard.
- `src/browser.rs` runs the Playwright or ego-lite X provider.
- `src/llm/` implements the OpenAI-compatible provider and mock provider.
- `src/pipeline/` coordinates collection, scoring, briefs, alerts, and export.
- `src/deals/` loads the official catalogue, rechecks pages, classifies offers and triggers new-deal alerts.
- `src/store/` owns SQLite schema, queries, source health, and merge state.
- `web/` is the React/Vite dashboard.
- `browser-worker/playwright-x.mjs` is the headless X List worker.

## Quick Start

Requirements: Rust 1.98.1+, Node.js 24+, pnpm 11+, and optionally Docker.

```bash
cp .env.example .env

# Run the complete pipeline with fixture data (no network or API key required)
cargo run -- run --fixtures --slot morning

# Build and preview the dashboard
pnpm --dir web install
pnpm --dir web build
pnpm --dir web preview

# Local API + dashboard
cargo run -- serve
```

Open:

- `http://127.0.0.1:4173/` for Vite preview.
- `http://127.0.0.1:8080/` for the axum server.

Useful commands:

```bash
cargo run -- doctor
cargo run -- sources count
cargo run -- sources check
cargo run -- sources reset x-ai-builders
cargo run -- collect --only openai-blog
cargo run -- deals refresh
cargo run -- deals list
cargo run -- brief --slot evening
cargo run -- export
```

## Configuration SOP

Goal: go from a fresh checkout to a working local pipeline with a real model,
X collection, Feishu delivery, and automated GitHub Actions deployment. Follow
the steps in order.

### 0. Configuration file map

| File or directory | Purpose | Commit? |
|---|---|---|
| `.env.example` | Names-only template for all secrets | Yes; never add real values |
| `.env` | Local secret values; loaded automatically by the CLI | No; ignored by Git |
| `config/app.toml` | Timezone, model budget, scoring thresholds, delivery switches, browser settings | Yes |
| `config/sources/*.yaml` | Source catalog grouped by RSS, community, YouTube, WeChat and X | Yes |
| `config/deals/official.yaml` | Official deal catalog: free tiers, student plans, trials and open-source licences | Yes |
| `config/prompts/*.md` | Scoring, dedup, editor, bilingual and action prompts | Yes |
| `.github/workflows/*.yml` | Collection, deal refresh, digest, Pages and CI schedules | Yes |

`.env`, `.env.*`, `cookies.json`, `storage-state*.json`, `*.pem`, and `*.key`
are ignored. GitHub Secrets remain encrypted in GitHub and never enter the
repository or Pages artifacts.

### 1. First-time setup

```bash
cp .env.example .env
chmod 600 .env
pnpm --dir web install
pnpm --dir browser-worker install
cargo run -- doctor
```

`doctor` should report Node, the Playwright worker, and `yt-dlp` as available.
`llm.configured=false` is expected until `LLM_API_KEY` is set.

### 2. LLM configuration

Edit `.env`:

```dotenv
LLM_BASE_URL=https://api.deepseek.com/v1
LLM_API_KEY=sk-YOUR_KEY
LLM_SCORING_MODEL=deepseek-chat
LLM_EDITOR_MODEL=deepseek-chat
```

Get `LLM_API_KEY` from the [DeepSeek console](https://platform.deepseek.com/api_keys):
create an API key and copy the `sk-...` value. The project is not tied to a
vendor; for another OpenAI-compatible endpoint, change the base URL and both
model names together.

The ARK Agent Plan OpenAI-compatible data plane is
`https://ark.cn-beijing.volces.com/api/plan/v3`. Using `/api/plan` directly
returns 404, while the ordinary `/api/v3` path returns 401 for a plan key.

GitHub-hosted runners must be able to reach the ARK China endpoint. When they
cannot, the run falls back to the mock scorer. Use a self-hosted runner or a
reachable OpenAI-compatible gateway for stable real-model runs.

```bash
cargo run -- doctor | jq '.llm'
```

`"configured": true` means the real model path is active. Without an API key,
collection still runs with `mock-editor`; do not treat those briefs as
production output.

Tune `max_items_per_run`, `max_editor_items`, `max_tokens_per_run`,
`request_timeout_seconds`, `request_attempts`, and `temperature` in `[ai]`
after the first successful run. If a brief generation times out, the digest
falls back to a deterministic template and still publishes.

### 3. X collection

1. Create or open the target AI-builder List in X **Lists** and add accounts.
2. Copy the list URL, for example `https://x.com/i/lists/1234567890123456789`.
3. Log in to `x.com` with an account that can access the List.
4. Open DevTools → Application → Storage → Cookies → `https://x.com`, then
   copy `auth_token` and `ct0`.
5. Add the values to `.env`:

```dotenv
X_LIST_URL=https://x.com/i/lists/1234567890123456789
TWITTER_AUTH_TOKEN=YOUR_AUTH_TOKEN
TWITTER_CT0=YOUR_CT0
TWITTER_PROXY=
```

Private Lists require cookies from an account with access. Expired cookies
produce `X browser session is not logged in`. Set `TWITTER_PROXY` only when
needed. Never commit or share the cookies.

```bash
cargo run -- collect --only x-ai-builders
cargo run -- sources check
```

X failures are isolated to the source and do not block RSS/HN/Reddit/GitHub.
`[browser]` in `config/app.toml` controls `max_scrolls`, `scroll_delay_ms`, and
`timeout_ms`; avoid overly aggressive values.

If the account has no X List, `X_LIST_URL` may be set to `https://x.com/home` to
collect the authenticated home timeline; the scoring layer filters non-AI
content afterwards.

Use `TWITTER_PROXY` only for local networks that need a proxy. Never store a
`127.0.0.1:7890`-style local address as a GitHub Actions Secret; the hosted
runner cannot reach it.

GitHub-hosted runners use a different egress IP from Easel. X can reject that
session; `X browser session is not logged in` usually means the runner/VPN
path is not accepted. Use a self-hosted runner, a network-reachable proxy, or
the official X API. The Easel login remains usable for local runs.

### 4. Feishu delivery

1. In the target Feishu group, open Settings → Group Bots → Add custom bot.
2. Copy the Webhook, for example
   `https://open.feishu.cn/open-apis/bot/v2/hook/YOUR_HOOK`.
3. The current adapter does not sign requests. Use a custom keyword or IP
   allowlist; `AI` is a practical keyword because alerts and briefs include it.
4. Add it to `.env`:

```dotenv
FEISHU_WEBHOOK_URL=https://open.feishu.cn/open-apis/bot/v2/hook/YOUR_HOOK
PUBLIC_SITE_URL=https://anthonyhann.github.io/ai-news-rss
```

`[delivery.feishu] enabled = true` is already set. For other channels, enable
their sections and provide the matching URL, token, or SMTP values.

Daily pushes use **A · Po Morning Letter**: a 60-second brief, intel and lawful
deals, today's lead or more signals, the ToT action, and a link to the full
brief. Stories already covered by intel are removed from “Today's Lead” and
remaining stories are grouped under “More Signals”. Feishu receives an
interactive card; WeCom and DingTalk receive Markdown; Telegram receives HTML;
email receives one merged bilingual 600px HTML edition. `PUBLIC_SITE_URL`
builds the “open full brief” links, can be overridden by a repository variable
in Actions, and falls back to this project's Pages URL.

Optional connectivity test:

```bash
set -a; . ./.env; set +a
curl -fsS -X POST "$FEISHU_WEBHOOK_URL" \
  -H 'Content-Type: application/json' \
  -d '{"msg_type":"text","content":{"text":"AI Po Radar configuration test"}}'
```

### 5. GitHub Actions Secrets

Never put real values in workflow YAML. Use the GitHub CLI; it prompts for each
value interactively:

```bash
gh secret set LLM_BASE_URL --repo anthonyhann/ai-news-rss
gh secret set LLM_API_KEY --repo anthonyhann/ai-news-rss
gh secret set LLM_SCORING_MODEL --repo anthonyhann/ai-news-rss
gh secret set LLM_EDITOR_MODEL --repo anthonyhann/ai-news-rss
gh secret set X_LIST_URL --repo anthonyhann/ai-news-rss
gh secret set TWITTER_AUTH_TOKEN --repo anthonyhann/ai-news-rss
gh secret set TWITTER_CT0 --repo anthonyhann/ai-news-rss
gh secret set FEISHU_WEBHOOK_URL --repo anthonyhann/ai-news-rss
```

Verify names only:

```bash
gh secret list --repo anthonyhann/ai-news-rss
```

Keep `TWITTER_PROXY` in the local `.env` only. GitHub-hosted runners cannot
reach a `127.0.0.1` proxy; use a self-hosted runner or a proxy address that the
runner can reach.

### 6. Sources, thresholds and prompts

Add a unique source ID in the relevant YAML file:

```yaml
sources:
  - id: example-ai-blog
    kind: rss
    name: Example AI Blog
    url: https://example.com/feed.xml
    tier: 2
    lang: en
    category: model
    max_items: 20
    enabled: true
```

Use `enabled: false` to keep a source in the catalog without collecting it.
After five consecutive failures a source is skipped; clear the counter after
fixing it:

```bash
cargo run -- sources reset example-ai-blog
```

Important `[pipeline]` settings:

- `digest_score`: minimum score for a brief, default 60.
- `alert_score` / `alert_confidence`: instant alert threshold, default 90 / 0.80.
- `max_alerts_per_run`: default 3.
- `dedup_days`, `simhash_hamming`, `title_jaccard`: cross-day dedup strictness.
- `languages`: brief languages.

Prompts live in `config/prompts/`. Changes to `score.md`, `dedup.md`,
`brief.md`, `agenda.md`, `opportunities.md` or `action.md` affect the next model
call; test with fixtures or a single source before a full run. `agenda.md`
requires first-party interviews, fact-checking, a consensus/tension split and
actionable content bets. `opportunities.md`
explicitly bans shared accounts, region switching, paywall bypasses, account
top-ups and bulk registration, and requires an empty deals array when no
reliable offer exists.

Deal settings live in `[deals]` in `config/app.toml`:

- `catalog_file`: official catalogue path, default `config/deals/official.yaml`.
- `refresh_hours`: minimum recheck interval, default 12 hours.
- `max_deals`: maximum deals in one brief, default 4.
- `max_alerts_per_refresh`: maximum instant alerts per refresh, default 3; the initial build never floods channels.
- `revalidate_after_days`: hide verification results older than this, default 7 days.

### 7. Verification order

```bash
# 1. Dependencies and configuration
cargo run -- doctor
cargo run -- sources count
cargo run -- sources check

# 2. One network source
cargo run -- collect --only openai-blog

# 3. Full collection and scoring
cargo run -- run --no-brief

# 4. Brief and action plan
cargo run -- brief --slot morning

# 5. Export and preview
cargo run -- export
cargo run -- radar
pnpm --dir web build
pnpm --dir web preview
```

Inspect `web/public/data/latest.json` and `actions.json` for `action_plan`,
briefs, and source links. For Actions, use `workflow_dispatch`: check Collect,
then Digest, then the Pages deployment.

### 8. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `configured=false` or `mock-editor` | Missing `LLM_API_KEY` or endpoint/model | Fill `.env`, run `doctor` |
| `X browser session is not logged in` | Expired cookies or no access to a private List | Refresh `auth_token` / `ct0` |
| X health failure while other sources work | X source isolated | Check List URL, cookies and proxy |
| No Feishu message | Missing Webhook, keyword/signature mismatch | Check `FEISHU_WEBHOOK_URL` and bot security |
| No brief | Nothing reached `digest_score`, or no model | Inspect run statistics and score logs |
| Source auto-disabled | Five consecutive failures | Fix source, run `sources reset` |
| Actions cannot write `state` | Missing `contents: write` or branch protection | Check workflow permissions |
| Local `.env` changes ignored | Not started from repo root or empty variables | Restart the command from root |

### 9. Security rules

- Put real values only in `.env` or GitHub Secrets.
- Check `git status` and `git diff` before committing; no `.env`, cookies,
  Webhook URLs, or API keys may appear.
- Prefer a dedicated X account or official API over personal-account cookies.
- Rotate `LLM_API_KEY`, X cookies, Feishu Webhook, and SMTP passwords regularly.
- Revoke a leaked key first, then update the corresponding Secret.

## Sources

Source files live in `config/sources/`:

- `official.yaml`: labs, AI companies, research groups, developer tools, media.
- `community.yaml`: Hacker News, Reddit, GitHub Releases, OSS Insight, Telegram.
- `youtube.yaml`: AI channels and optional transcript collection.
- `wechat.yaml`: WeChat RSS-bridge feeds.
- `x.yaml`: X List URL and seed handles.

Add a unique `id` for each source. Use `${ENV_VAR}` for private URLs. Do not
commit secrets.

WeChat Official Accounts do not expose a stable public scraping API. This
project consumes a self-hosted RSS bridge such as WeRSS or wechat2rss. If
`WECHAT_RSS_BASE` is missing, those sources fail health checks without
blocking other sources.

## X: Playwright and ego-lite

### Playwright

```bash
pnpm --dir browser-worker install
pnpm --dir browser-worker exec playwright install chromium
```

Set `X_LIST_URL`, `TWITTER_AUTH_TOKEN`, `TWITTER_CT0`, and optionally
`TWITTER_PROXY`. The worker injects the X cookies when available, or uses a
Playwright `storageState` / persistent profile. This is the path used by
GitHub Actions and servers.

### ego-lite

On a machine with a logged-in ego-lite browser:

```bash
ego-browser skill
EGO_BROWSER_ENABLED=1 cargo run -- collect
```

`provider = "auto"` selects ego-lite when `ego-browser` is installed and
`EGO_BROWSER_ENABLED=1`; otherwise it uses Playwright. ego-lite does not run in
GitHub Actions.

### Important

X automation rules and anti-bot systems change. Use a dedicated account or a
paid API where possible. A failed X collection is isolated as a source-health
failure; it does not block RSS/HN/Reddit/GitHub collection.

## GitHub Actions

- `.github/workflows/ci.yml` runs fmt, clippy, tests, web build, and worker
  syntax checks.
- `.github/workflows/deploy.yml` restores SQLite from the `state` branch,
  materializes every brief JSON file, and deploys Pages on pushes to `main`.
- `.github/workflows/collect.yml` collects and scores every two hours, then
  builds and deploys the static dashboard.
- `.github/workflows/deals.yml` independently refreshes the official deals
  catalog at 08:05 and 20:05 Asia/Shanghai, sends new-deal alerts, and saves the
  `state` branch before the digest runs.
- `.github/workflows/digest.yml` generates Chinese/English briefs, action plans
  and a creator board at 08:20 and 20:20 Asia/Shanghai. A model timeout falls
  back to a deterministic report and still deploys.
- `.github/workflows/radar.yml` builds the cross-platform resonance radar at
  05:30 Asia/Shanghai, runs the cloud yt-dlp comment/clip worker and uploads
  the `po-radar-media-YYYYMMDD` artifact.

Run a single-source smoke test, for example X only:

```bash
gh workflow run collect.yml --repo anthonyhann/ai-news-rss -f only=x-ai-builders
```

Run the daily resonance radar and cloud clipping:

```bash
gh workflow run radar.yml --repo anthonyhann/ai-news-rss -f clip_limit=5
```

Download the latest media artifact:

```bash
gh run download --repo anthonyhann/ai-news-rss --pattern 'po-radar-media-*'
```

`daily_signals.json` is also published to Pages at
`/data/daily_signals.json` and stored in the `state` branch with SQLite. The
“Signal Radar” page reads that same JSON. Standard GitHub-hosted runners are
enough for aggregation and light clipping; GPU digital-human rendering,
Remotion production or large transcodes still belong in an external renderer
or self-hosted runner.

The workflows use a **single-commit `state` branch** for SQLite. This keeps
the main branch and Git history small. The public repository gets standard
GitHub-hosted runner minutes for free, but LLM calls, X/Playwright proxies, and
YouTube network access may still cost money.

Required repository secrets are documented in `.env.example` and the workflow
files. Never commit `.env`, `cookies.json`, `data/`, or `web/public/data/`.

Secret acquisition, GitHub configuration, and verification are consolidated in
the **Configuration SOP** above. Real values belong only in `.env` or GitHub
Secrets; the repository tracks only the key-free `.env.example`.

## Docker

```bash
docker compose up -d --build
```

The runtime image is based on the official Playwright image so X automation and
`yt-dlp` are available. SQLite is stored in the `data/` volume. The dashboard
is served by `ainews serve`; the API is read-only except for the optional
admin trigger.

## Scoring and Editorial Rules

The 100-point rubric:

- Relevance to AI: 30
- Impact: 25
- Novelty: 15
- Source credibility: 15
- Community signal: 10
- Actionability: 5

Hard caps:

- Non-AI topic: 59
- Unverified rumor: 69
- No original link: 50
- Duplicate or older than seven days: 30
- KOL/media repost of a first-party release: 89

Alerts require score ≥ 90 and confidence ≥ 0.80. A story is not alerted again
within 24 hours unless the score materially changes. The brief keeps the
highest-signal stories and cites original URLs. The site does not republish
full articles or complete transcripts.

## Project Layout

```text
src/                 Rust pipeline, sources, LLM, store, server
radar/               Resonance config (entities, window, top N)
media_worker/        Cloud comment, clip and morning-brief worker
web/                 React/Vite dashboard
browser-worker/      Playwright X List worker
config/sources/      YAML source catalog
config/profiles/     editorial profiles and weights
config/prompts/      scoring, brief, dedup, intel/deals, and action prompts
migrations/          SQLite schema
tests/fixtures/      deterministic fixture data
scripts/             Actions state restore/save
.github/workflows/   CI, collection, deal refresh, digest
Dockerfile           Playwright-based server image
```

## Tests

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
pnpm --dir web build
pnpm --dir browser-worker exec node --check playwright-x.mjs
python3 -m unittest discover -s tests -p 'test_*.py'
docker build --check .
```

The fixture pipeline is deterministic: eight raw items produce seven stories
after deduplication, a 93-point top signal, and four bilingual briefs. Each
brief JSON includes `opportunity_pack`. Deal tests cover URL safety, expiry
parsing, duplicate upserts, expired-offer hiding and retirement of removed
catalog entries.

## Contributing

Please read [CONTRIBUTING.md](CONTRIBUTING.md) and
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Add sources through YAML, keep
secrets out of the repository, and include parser fixtures when changing a
connector.

## Security

Please do not open a public issue for secrets or exploitable vulnerabilities.
See [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE).
