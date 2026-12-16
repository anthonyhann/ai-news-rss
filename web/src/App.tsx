import { useEffect, useMemo, useState } from "react";
import { loadBrief, loadFeed, loadRadar } from "./data";
import PoAvatar from "./PoAvatar";
import type {
  AgendaPack,
  Brief,
  BriefSummary,
  CreatorPack,
  DealItem,
  FeedPayload,
  Lang,
  OpportunityPack,
  RadarPayload,
  Story,
  TasteMemo,
} from "./types";

type View = "today" | "radar" | "briefs" | "deals" | "sources" | "alerts" | "archive" | "about";

const nav: Array<{ id: View; zh: string; en: string; glyph: string }> = [
  { id: "today", zh: "今日雷达", en: "Today", glyph: "◉" },
  { id: "radar", zh: "爆款雷达", en: "Signal Radar", glyph: "◎" },
  { id: "briefs", zh: "每日简报", en: "Briefs", glyph: "▤" },
  { id: "deals", zh: "羊毛雷达", en: "Deals", glyph: "✧" },
  { id: "sources", zh: "信源空间", en: "Sources", glyph: "⌁" },
  { id: "alerts", zh: "高分提醒", en: "Alerts", glyph: "✦" },
  { id: "archive", zh: "时光归档", en: "Archive", glyph: "◫" },
  { id: "about", zh: "关于 Po Radar", en: "About Po Radar", glyph: "?" },
];

function routeFromHash(): View {
  const hash = window.location.hash.replace(/^#\/?/, "");
  return (nav.find((item) => item.id === hash)?.id ?? "today") as View;
}

function App() {
  const [feed, setFeed] = useState<FeedPayload | null>(null);
  const [loading, setLoading] = useState(true);
  const [view, setView] = useState<View>(routeFromHash());
  const [lang, setLang] = useState<Lang>(() => (localStorage.getItem("po-radar-lang") as Lang) || "zh");
  const [dusk, setDusk] = useState(() => localStorage.getItem("po-radar-theme") === "dusk");
  const [query, setQuery] = useState("");
  const [minScore, setMinScore] = useState(0);
  const [bookmarks, setBookmarks] = useState<Set<string>>(() => {
    try {
      return new Set(JSON.parse(localStorage.getItem("po-radar-bookmarks") || "[]"));
    } catch {
      return new Set();
    }
  });
  const [selectedBrief, setSelectedBrief] = useState<Brief | null>(null);
  const [radar, setRadar] = useState<RadarPayload | null>(null);
  const [briefError, setBriefError] = useState<string | null>(null);
  const [statusOpen, setStatusOpen] = useState(false);
  const [traceOpen, setTraceOpen] = useState(false);

  useEffect(() => {
    loadFeed().then((data) => {
      setFeed(data);
      setLoading(false);
    });
    loadRadar().then(setRadar);
  }, []);

  useEffect(() => {
    const onHash = () => setView(routeFromHash());
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);

  useEffect(() => {
    localStorage.setItem("po-radar-lang", lang);
    localStorage.setItem("po-radar-theme", dusk ? "dusk" : "oat");
    document.documentElement.dataset.theme = dusk ? "dusk" : "oat";
  }, [lang, dusk]);

  useEffect(() => {
    localStorage.setItem("po-radar-bookmarks", JSON.stringify([...bookmarks]));
  }, [bookmarks]);

  useEffect(() => {
    if (!selectedBrief || !feed || selectedBrief.lang === lang) return;
    const localized = feed.briefs.find(
      (brief) =>
        brief.date === selectedBrief.date &&
        brief.slot === selectedBrief.slot &&
        brief.lang === lang,
    );
    if (!localized) {
      setSelectedBrief(null);
      return;
    }
    let canceled = false;
    loadBrief(localized.path).then((data) => {
      if (canceled) return;
      if (data) {
        setSelectedBrief(data as Brief);
        setBriefError(null);
      } else {
        setSelectedBrief(null);
        setBriefError(
          lang === "zh"
            ? "简报正文加载失败。等待下一次静态数据同步后再试。"
            : "The brief body could not be loaded. Try again after the next static-data sync.",
        );
      }
    });
    return () => {
      canceled = true;
    };
  }, [feed, lang, selectedBrief]);

  const items = useMemo(() => {
    const list = feed?.items ?? [];
    const q = query.trim().toLowerCase();
    return list
      .filter((story) => {
        if (story.score < minScore) return false;
        if (!q) return true;
        const text = `${story.title_zh} ${story.title_en} ${story.summary_zh} ${story.summary_en} ${(story.tags ?? []).join(" ")}`.toLowerCase();
        return text.includes(q);
      })
      .sort((a, b) => (b.priority ?? 0) - (a.priority ?? 0) || b.score - a.score);
  }, [feed, query, minScore]);

  const top = items[0];
  const alerts = items.filter((story) => story.score >= 90);
  const sources = feed?.sources?.length ? feed.sources : deriveSources(feed?.items ?? []);
  const t = (zh: string, en: string) => (lang === "zh" ? zh : en);

  const navigate = (next: View) => {
    window.location.hash = `#/${next}`;
    setView(next);
    setStatusOpen(false);
  };

  const openBrief = async (summary: BriefSummary) => {
    const data = await loadBrief(summary.path);
    if (data) {
      setSelectedBrief(data as Brief);
      setBriefError(null);
      navigate("briefs");
    } else {
      setSelectedBrief(null);
      setBriefError(t("简报正文加载失败，请稍后重试。", "The brief body could not be loaded. Please try again."));
      navigate("briefs");
    }
  };

  const toggleBookmark = (id: string) => {
    setBookmarks((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  return (
    <div className="app-shell">
      <aside className="spaces-rail">
        <button className="po-brand" onClick={() => navigate("today")}>
          <PoAvatar size="sm" />
          <span>
            <strong>Po Radar</strong>
            <small>Po · your companion editor</small>
          </span>
        </button>

        <button className="new-space" onClick={() => navigate("today")}>
          <span>＋</span> {t("新建空间", "New space")}
        </button>

        <div className="rail-label">{t("我的空间", "MY SPACES")}</div>
        <nav className="spaces-nav">
          {nav.map((item) => (
            <button
              key={item.id}
              className={`space-nav-item ${view === item.id ? "active" : ""}`}
              onClick={() => navigate(item.id)}
            >
              <span className="space-glyph">{item.glyph}</span>
              <span>{lang === "zh" ? item.zh : item.en}</span>
              {item.id === "alerts" && alerts.length > 0 && <em>{alerts.length}</em>}
              {item.id === "deals" && (feed?.deals?.length ?? 0) > 0 && <em>{feed?.deals?.length}</em>}
            </button>
          ))}
        </nav>

        <div className="rail-bottom">
          <div className="rail-pulse">
            <span className="soft-dot" />
            <span>{t("每 2 小时轻轻扫描一次", "A gentle scan every 2h")}</span>
          </div>
          <button className="rail-theme" onClick={() => setDusk(!dusk)}>
            {dusk ? "☼" : "◐"} {dusk ? t("奶油柑橘", "Cream citrus") : t("暖夜", "Warm night")}
          </button>
        </div>
      </aside>

      <main className="po-main">
        <header className="po-topbar">
          {feed && (
            <StatusPill
              feed={feed}
              open={statusOpen}
              traceOpen={traceOpen}
              onToggle={() => {
                setStatusOpen(!statusOpen);
                if (statusOpen) setTraceOpen(false);
              }}
              onTrace={() => setTraceOpen(!traceOpen)}
              lang={lang}
              t={t}
            />
          )}
          <div className="top-actions">
            <button className="round-control" onClick={() => setLang(lang === "zh" ? "en" : "zh")}>
              {lang === "zh" ? "EN" : "中"}
            </button>
            <button className="round-control" onClick={() => setDusk(!dusk)} aria-label="Toggle theme">
              {dusk ? "☼" : "◐"}
            </button>
          </div>
        </header>

        {loading || !feed ? (
          <div className="po-loading">
            <PoAvatar size="lg" />
            <span>{t("Po 正在整理今天的信号…", "Po is gathering today's signals…")}</span>
          </div>
        ) : (
          <>
            {view === "today" && (
              <Today
                feed={feed}
                items={items}
                top={top}
                lang={lang}
                query={query}
                setQuery={setQuery}
                minScore={minScore}
                setMinScore={setMinScore}
                bookmarks={bookmarks}
                toggleBookmark={toggleBookmark}
                openBrief={openBrief}
                navigate={navigate}
                t={t}
              />
            )}
            {view === "briefs" && (
              <Briefs
                feed={feed}
                selected={selectedBrief}
                onOpen={openBrief}
                onClose={() => {
                  setSelectedBrief(null);
                  setBriefError(null);
                }}
                error={briefError}
                lang={lang}
                t={t}
              />
            )}
            {view === "radar" && <RadarPage radar={radar} lang={lang} t={t} />}
            {view === "deals" && <Deals deals={feed.deals ?? []} lang={lang} t={t} />}
            {view === "sources" && <Sources sources={sources} lang={lang} t={t} />}
            {view === "alerts" && (
              <Alerts items={alerts} lang={lang} bookmarks={bookmarks} toggleBookmark={toggleBookmark} t={t} />
            )}
            {view === "archive" && <Archive feed={feed} onOpen={openBrief} lang={lang} t={t} />}
            {view === "about" && <About lang={lang} t={t} />}
          </>
        )}
      </main>
    </div>
  );
}

function StatusPill(props: {
  feed: FeedPayload;
  open: boolean;
  traceOpen: boolean;
  onToggle: () => void;
  onTrace: () => void;
  lang: Lang;
  t: (zh: string, en: string) => string;
}) {
  const { feed, open, traceOpen, onToggle, onTrace, lang, t } = props;
  const activeSources = feed.sources.filter((source) => source.item_count > 0).length || feed.sources.length;
  const state =
    feed.action_plan ? t("今天的简报已经准备好了", "Today's brief is ready")
      : feed.run.status === "success" ? t("扫描完成，等你打开简报", "Scan complete, ready when you are")
        : t("正在整理今天的信号", "Gathering today's signals");
  return (
    <div className={`status-wrap ${open ? "is-open" : ""}`}>
      <button className="status-pill" onClick={onToggle} aria-expanded={open}>
        <PoAvatar size="xs" />
        <span className="status-spark" />
        <span className="status-copy">
          <strong>{t("Po 正在阅读", "Po is reading")} {activeSources} {t("个信源", "sources")}</strong>
          <small>{state}</small>
        </span>
        <span className="status-toggle">{open ? "−" : "+"}</span>
      </button>
      {open && (
        <div className="status-tray">
          <div className="tray-head">
            <div>
              <span className="eyebrow">{t("今日清单", "TODAY / TASK LIST")}</span>
              <strong>{t("我已经替你做了这些事", "What I did for you")}</strong>
            </div>
            <span className="tray-date">{new Date(feed.generated_at).toLocaleDateString(lang === "zh" ? "zh-CN" : "en-US")}</span>
          </div>
          <div className="task-row">
            <span className="task-check">✓</span>
            <span>{t("读取信源", "Read sources")}</span>
            <b>{feed.run.fetched}</b>
          </div>
          <div className="task-row">
            <span className="task-check">✓</span>
            <span>{t("打分与去重", "Scored and deduped")}</span>
            <b>{feed.run.scored}</b>
          </div>
          <div className="task-row">
            <span className={`task-check ${feed.briefs.length ? "" : "muted"}`}>{feed.briefs.length ? "✓" : "…"}</span>
            <span>{t("准备双语简报", "Prepare bilingual briefs")}</span>
            <b>{feed.briefs.length}</b>
          </div>
          <button className="trace-toggle" onClick={onTrace}>
            {traceOpen ? "−" : "+"} {t("展开编辑脉络", "Expand editorial trace")}
          </button>
          {traceOpen && (
            <div className="trace-log">
              <p>{t("只展示可审计的编辑信息，不展示隐藏推理。", "Only auditable editorial signals are shown; hidden reasoning is not exposed.")}</p>
              <code>fetch → dedup → score → brief → action</code>
              <span>{t("模式", "Mode")} · {feed.run.status} · {feed.run.id.slice(0, 8)}</span>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function Today(props: {
  feed: FeedPayload;
  items: Story[];
  top?: Story;
  lang: Lang;
  query: string;
  setQuery: (v: string) => void;
  minScore: number;
  setMinScore: (v: number) => void;
  bookmarks: Set<string>;
  toggleBookmark: (id: string) => void;
  openBrief: (summary: BriefSummary) => void;
  navigate: (view: View) => void;
  t: (zh: string, en: string) => string;
}) {
  const { feed, items, top, lang, query, setQuery, minScore, setMinScore, bookmarks, toggleBookmark, openBrief, navigate, t } = props;
  const latestBrief = feed.briefs.find((brief) => brief.lang === lang);
  const action = feed.action_plan?.top_action;
  const sourceCount = feed.sources.length;
  const pageSize = 40;
  const [visibleCount, setVisibleCount] = useState(pageSize);

  useEffect(() => {
    setVisibleCount(pageSize);
  }, [query, minScore]);

  const visibleItems = items.slice(0, visibleCount);
  const communityCount = items.filter((story) => story.sources.some((source) => ["hackernews", "reddit", "x"].includes(source.kind))).length;
  const topTags = [...new Set(items.flatMap((story) => story.tags ?? []))].slice(0, 4);
  return (
    <div className="page-stack">
      <section className="today-hero">
        <div className="hero-copy">
          <div className="hero-kicker">
            <span className="mini-pill">✳ {t("今天值得知道什么", "WHAT MATTERS TODAY")}</span>
            <span>{new Date(feed.generated_at).toLocaleDateString(lang === "zh" ? "zh-CN" : "en-US")}</span>
          </div>
          <h1>{t("早上好。先看真正重要的。", "Good morning. Start with what matters.")}</h1>
          <p className="hero-subtitle">
            {t(
              `我把 ${sourceCount} 个信源的声音收拢成一页，帮你留出判断和行动的空间。`,
              `I gathered the voices of ${sourceCount} sources into one page, leaving room for judgment and action.`,
            )}
          </p>
          {top ? (
            <div className="top-signal">
              <div className="top-signal-meta">
                <span className="score-chip">{top.score.toFixed(0)}</span>
                {(top.priority ?? 0) >= 80 && (
                  <span className="priority-tag">{priorityKindLabel(top.priority_kind, t)}</span>
                )}
                <span>{top.sources?.[0]?.source_name ?? "Po"}</span>
                <span className="soft-dot" />
                <span>{timeAgo(top.last_seen_at, lang)}</span>
              </div>
              <h2>{localTitle(top, lang)}</h2>
              <p>{localSummary(top, lang)}</p>
              <div className="hero-actions">
                {top.sources?.[0]?.url && (
                  <a className="primary-button" href={top.sources[0].url} target="_blank" rel="noreferrer">
                    {t("读原文", "Read source")} <span>↗</span>
                  </a>
                )}
                {latestBrief && (
                  <button className="soft-button" onClick={() => openBrief(latestBrief)}>
                    {t("打开简报", "Open brief")}
                  </button>
                )}
              </div>
            </div>
          ) : (
            <div className="empty-note">{t("今天的信号还在路上。", "Today's signals are still on their way.")}</div>
          )}
        </div>
        <div className="hero-avatar-panel">
          <PoAvatar size="xl" />
          <div className="avatar-caption">
            <span className="soft-dot" />
            {t("Po 今天也在替你读", "Po is reading so you don't have to")}
          </div>
          <div className="avatar-mood">{t("心情：暖融融地专注", "mood: warm and curious")}</div>
        </div>
      </section>

      <section className="metric-strip">
        <MetricCard label={t("今日信号", "Signals today")} value={feed.total_items} accent="peach" glyph="◉" />
        <MetricCard label={t("值得提醒", "Worth a nudge")} value={items.filter((story) => story.score >= 90).length} accent="butter" glyph="✦" />
        <MetricCard label={t("社区回声", "Community echoes")} value={communityCount} accent="sage" glyph="⌁" />
        <MetricCard label={t("最近采集", "Last collect")} value={feed.run.fetched || "—"} accent="citrus" glyph="↻" />
      </section>

      <section className="ideas-section">
        <SectionHead kicker={t("灵感表面", "IDEAS SURFACE")} title={t("今天可以带走的三个小东西", "Three small things to take with you")} />
        <div className="idea-grid">
          <div className="idea-card idea-peach">
            <span className="idea-icon">✳</span>
            <span className="eyebrow">{t("今天的线索", "THE THREAD")}</span>
            <h3>{topTags.length ? topTags.join(" · ") : t("等待更多信号", "Waiting for more signal")}</h3>
            <p>{t("从不同来源反复出现的词，往往比单条新闻更接近真实变化。", "Words that recur across sources often reveal change better than a single headline.")}</p>
          </div>
          <div className="idea-card idea-sage">
            <span className="idea-icon">↗</span>
            <span className="eyebrow">{t("一个小动作", "ONE SMALL MOVE")}</span>
            <h3>{action?.title ?? t("先打开今日简报", "Open today's brief")}</h3>
            <p>{action?.why_now ?? t("行动建议会在下一次 digest 后出现。", "The action plan appears after the next digest.")}</p>
            {latestBrief && <button className="text-button" onClick={() => openBrief(latestBrief)}>{t("看看为什么", "See why")} →</button>}
          </div>
          <div className="idea-card idea-citrus">
            <span className="idea-icon">◌</span>
            <span className="eyebrow">{t("社区温度", "COMMUNITY WEATHER")}</span>
            <h3>{communityCount} {t("条讨论正在发热", "conversations are warm")}</h3>
            <p>{t("Po 会把 HN、Reddit 和 X 的不同声部放在同一条故事旁边。", "Po places HN, Reddit and X voices beside the same story.")}</p>
            <button className="text-button" onClick={() => navigate("alerts")}>{t("查看高分提醒", "See alerts")} →</button>
          </div>
        </div>
      </section>

      <section className="content-grid">
        <div className="feed-column">
          <SectionHead kicker={t("为你留下的信号", "KEPT FOR YOU")} title={t("值得花时间的事", "Things worth your time")} />
          <div className="po-toolbar">
            <div className="po-search">
              <span>⌕</span>
              <input value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("搜索标题、标签或摘要…", "Search titles, tags or summaries…")} />
            </div>
            <label className="score-range">
              <span>{t("最低分", "Min score")}</span>
              <input type="range" min="0" max="100" step="5" value={minScore} onChange={(event) => setMinScore(Number(event.target.value))} />
              <b>{minScore}</b>
            </label>
          </div>
          {items.length === 0 ? (
            <div className="empty-note">{t("没有符合当前过滤条件的信号。", "No signals match the current filters.")}</div>
          ) : (
            <div className="signal-list">
              {visibleItems.map((story, index) => (
                <StoryCard
                  key={story.id}
                  story={story}
                  rank={index + 1}
                  lang={lang}
                  bookmarked={bookmarks.has(story.id)}
                  onBookmark={() => toggleBookmark(story.id)}
                  t={t}
                />
              ))}
              {visibleCount < items.length && (
                <button className="load-more" onClick={() => setVisibleCount((count) => count + pageSize)}>
                  {t(
                    `再看 ${Math.min(pageSize, items.length - visibleCount)} 条`,
                    `Show ${Math.min(pageSize, items.length - visibleCount)} more`,
                  )}
                  <span>↓</span>
                </button>
              )}
            </div>
          )}
        </div>
        <aside className="side-stack">
          <ActionCard feed={feed} lang={lang} t={t} />
          <SourcePulse sources={feed.sources} lang={lang} t={t} />
          <div className="soft-note">
            <PoAvatar size="sm" />
            <p>{t("先看发生了什么，再看这跟你有什么关系，最后看今天能怎么用。每一条结论都能回到原文。", "See what happened, what it means for you, and what you can try today. Every claim links back to its source.")}</p>
          </div>
        </aside>
      </section>
    </div>
  );
}

function StoryCard(props: {
  story: Story;
  rank: number;
  lang: Lang;
  bookmarked: boolean;
  onBookmark: () => void;
  t: (zh: string, en: string) => string;
}) {
  const { story, rank, lang, bookmarked, onBookmark, t } = props;
  const warm = story.score >= 90 ? "hot" : story.score >= 75 ? "warm" : "cool";
  return (
    <article className="signal-card">
      <div className="signal-avatar-column">
        <span className="signal-rank">{String(rank).padStart(2, "0")}</span>
        <PoAvatar size="sm" />
      </div>
      <div className="signal-body">
        <div className="signal-topline">
          <span className={`score-chip ${warm}`}>{story.score.toFixed(0)}</span>
          {(story.priority ?? 0) >= 80 && (
            <span className="priority-tag">{priorityKindLabel(story.priority_kind, t)}</span>
          )}
          <span>{story.sources?.[0]?.source_name ?? "Po source"}</span>
          <span className="soft-dot" />
          <span>{timeAgo(story.last_seen_at, lang)}</span>
          <button className={`bookmark-button ${bookmarked ? "on" : ""}`} onClick={onBookmark} aria-label="Bookmark">
            {bookmarked ? "★" : "☆"}
          </button>
        </div>
        <h3>{localTitle(story, lang)}</h3>
        <p className="signal-summary">{localSummary(story, lang)}</p>
        {localizedStoryWhy(story, lang) && (
          <div className="why-bubble">
            <span className="bubble-label">{t("这跟你有什么关系", "WHAT THIS MEANS FOR YOU")}</span>
            <p>{localizedStoryWhy(story, lang)}</p>
          </div>
        )}
        {localizedStoryTip(story, lang) && (
          <div className="why-bubble tip-bubble">
            <span className="bubble-label">{t("今天可以怎么用", "TRY IT TODAY")}</span>
            <p>{localizedStoryTip(story, lang)}</p>
          </div>
        )}
        <div className="signal-tags">
          {(story.tags ?? []).slice(0, 4).map((tag) => <span key={tag}>{tag}</span>)}
          {story.confidence != null && <span className="confidence-tag">{t("置信", "conf")} {Math.round(story.confidence * 100)}%</span>}
        </div>
        <div className="signal-links">
          {story.sources?.slice(0, 2).map((source) => (
            <a key={source.item_id} href={source.url} target="_blank" rel="noreferrer">
              {source.source_name} ↗
            </a>
          ))}
        </div>
      </div>
    </article>
  );
}

function priorityKindLabel(kind: string | undefined, t: (zh: string, en: string) => string) {
  switch (kind) {
    case "leader_interview":
      return t("CEO/领袖长访谈", "CEO / leader interview");
    case "long_form_interview":
      return t("长访谈", "Long interview");
    case "technical_expert":
      return t("技术专家", "Technical expert");
    case "leader_post":
      return t("CEO/领袖动态", "CEO / leader post");
    default:
      return t("一线访谈", "First-party");
  }
}

function ActionCard({ feed, lang, t }: { feed: FeedPayload; lang: Lang; t: (zh: string, en: string) => string }) {
  const plan = feed.action_plan;
  const action = plan?.top_action;
  const actionTitle = action ? localizedActionText(action.title, action.title_en, lang) : "";
  const actionReady = Boolean(action) && (lang === "zh" || Boolean(actionTitle));
  const missingEnglish = lang === "en" && Boolean(action) && !actionTitle;
  return (
    <div className="side-card action-side-card">
      <div className="side-card-heading">
        <div>
          <span className="eyebrow">{t("思维树行动", "TREE OF THOUGHTS")}</span>
          <h3>{t("今天做一件小事", "One small move today")}</h3>
        </div>
        <span className="tot-badge">ToT</span>
      </div>
      {action && actionReady ? (
        <>
          <p className="action-title">{localizedActionText(action.title, action.title_en, lang)}</p>
          <p className="action-why">{localizedActionText(action.why_now, action.why_now_en, lang)}</p>
          <div className="action-metrics">
            <span>{t("影响", "impact")} {action.impact.toFixed(0)}</span>
            <span>{t("可行", "feasible")} {action.feasibility.toFixed(0)}</span>
            <span>{t("速度", "speed")} {action.speed.toFixed(0)}</span>
            <span>{t("置信", "conf")} {Math.round(action.confidence * 100)}%</span>
          </div>
          {plan?.experiments?.slice(0, 2).map((experiment) => (
            <div className="action-mini" key={experiment.title}>
              <span>↳</span>
              <span>{localizedActionText(experiment.title, experiment.title_en, lang)}</span>
            </div>
          ))}
          {localizedWatchlist(plan, lang)[0] && (
            <div className="action-watch">{t("观察", "Watch")} · {localizedWatchlist(plan, lang)[0]}</div>
          )}
        </>
      ) : (
        <>
          <p className="action-title">{missingEnglish ? "English action copy is not available yet" : t("行动建议正在路上", "The action plan is on its way")}</p>
          <p className="action-why">
            {missingEnglish
              ? "This archived plan predates the bilingual action edition. Switch to 中文 for the original action."
              : t("digest 任务会把最高分信号变成 Top 1 行动、两个实验和一个观察项。", "The digest turns top signals into one action, two experiments and a watch item.")}
          </p>
        </>
      )}
      <button className="text-button" onClick={() => window.location.hash = "#/briefs"}>
        {t("看完整行动脉络", "See the full trace")} →
      </button>
    </div>
  );
}

function SourcePulse({ sources, lang, t }: { sources: FeedPayload["sources"]; lang: Lang; t: (zh: string, en: string) => string }) {
  const top = [...sources]
    .sort((a, b) => Number(b.item_count > 0) - Number(a.item_count > 0) || a.tier - b.tier || a.name.localeCompare(b.name))
    .slice(0, 5);
  return (
    <div className="side-card source-side-card">
      <div className="side-card-heading">
        <div>
          <span className="eyebrow">{t("信源天气", "SOURCE WEATHER")}</span>
          <h3>{t("它们今天有声音", "Who spoke today")}</h3>
        </div>
        <span className="tot-badge">{sources.length}</span>
      </div>
      {top.length === 0 ? (
        <p className="muted-copy">{t("还没有信源健康数据。", "No source health data yet.")}</p>
      ) : (
        top.map((source) => (
          <div className="source-row" key={source.source_id}>
            <span className={`soft-dot ${source.ok ? "ok" : source.error ? "bad" : "idle"}`} />
            <div>
              <strong>{source.name}</strong>
              <small>{source.kind} · T{source.tier}</small>
            </div>
            <span className="source-count">{source.item_count || "—"}</span>
          </div>
        ))
      )}
    </div>
  );
}

function Briefs(props: {
  feed: FeedPayload;
  selected: Brief | null;
  onOpen: (b: BriefSummary) => void;
  onClose: () => void;
  error: string | null;
  lang: Lang;
  t: (zh: string, en: string) => string;
}) {
  const { feed, selected, onOpen, onClose, error, lang, t } = props;
  const localizedBriefs = feed.briefs.filter((brief) => brief.lang === lang);
  if (selected) {
    const briefLanguage: Lang = selected.lang === "en" ? "en" : "zh";
    const creatorPack =
      selected.creator_pack && hasVariedCreatorAngles(selected.creator_pack)
        ? selected.creator_pack
        : fallbackCreatorPack(selected);
    const tasteMemo =
      selected.taste_memo && hasVariedTasteBets(selected.taste_memo)
        ? selected.taste_memo
        : fallbackTasteMemo(selected, creatorPack);
    const agendaPack =
      selected.agenda_pack && hasVariedAgendaPack(selected.agenda_pack)
        ? selected.agenda_pack
        : fallbackAgendaPack(selected);
    const opportunityPack = selected.opportunity_pack ?? fallbackOpportunityPack(selected);
    const showActionPlan =
      !!selected.action_plan &&
      (briefLanguage === "zh" ||
        Boolean(selected.action_plan.top_action?.title_en) ||
        Boolean(selected.action_plan.summary_en));
    const usedFallback = selected.model.toLowerCase().includes("mock");
    const displaySections = dedupeBriefSections(selected.sections);
    return (
      <div className="page-stack">
        <div className="brief-toolbar">
          <button className="soft-button" onClick={onClose}>← {t("返回简报", "Back to briefs")}</button>
          <span>{selected.date} · {briefSlot(selected.slot, briefLanguage)} · {selected.lang.toUpperCase()}</span>
        </div>
        {usedFallback && (
          <div className="brief-model-note" role="status">
            {t(
              "本轮大模型调用失败，当前简报使用确定性降级模板；各卡片已按当天故事生成不同切口，但深度会弱于真实主编。检查 GitHub Actions 的 LLM Secrets 与端点可达性后可恢复。",
              "The LLM call failed for this run, so this brief uses the deterministic fallback. Cards now vary by story, but depth is lower than a live editor. Check Actions LLM secrets and endpoint reachability to restore it.",
            )}
          </div>
        )}
        <article className="brief-paper">
          <div className="brief-paper-head">
            <div>
              <span className="eyebrow">{t("Po 编辑的简报", "PO'S BRIEF")}</span>
              <h2>{selected.date}<br /><span>{briefSlot(selected.slot, briefLanguage)}</span></h2>
            </div>
            <PoAvatar size="lg" />
          </div>
          <div className="brief-summary">
            {selected.executive_summary.map((line, index) => (
              <p key={`${line}-${index}`}><span>{String(index + 1).padStart(2, "0")}</span>{localizedBriefCopy(line, briefLanguage)}</p>
            ))}
          </div>
          <AgendaBoard pack={agendaPack} lang={briefLanguage} t={t} />
          <OpportunityBoard pack={opportunityPack} lang={briefLanguage} t={t} />
          {creatorPack.angles.length > 0 && (
            <CreatorBoard pack={creatorPack} lang={briefLanguage} t={t} />
          )}
          <TasteMemoBoard memo={tasteMemo} lang={briefLanguage} t={t} />
          {displaySections.map((section) => (
            <section className="brief-section" key={section.title_en}>
              <h3>{briefLanguage === "zh" ? section.title_zh : section.title_en}</h3>
              {section.items.map((item) => (
                <div className="brief-item" key={item.story_id}>
                  <div className="brief-item-head">
                    <strong>{briefLanguage === "zh" ? item.title_zh : item.title_en}</strong>
                    <span className="score-chip">{item.score.toFixed(0)}</span>
                  </div>
                  <p>{briefLanguage === "zh" ? item.summary_zh : item.summary_en}</p>
                  {localizedWhy(item, briefLanguage) && (
                    <div className="why-bubble">
                      <span className="bubble-label">{t("这跟你有什么关系", "WHAT THIS MEANS FOR YOU")}</span>
                      <p>{localizedWhy(item, briefLanguage)}</p>
                    </div>
                  )}
                  {localizedBackground(item, briefLanguage) && (
                    <div className="why-bubble context-bubble">
                      <span className="bubble-label">{t("先补一句背景", "QUICK CONTEXT")}</span>
                      <p>{localizedBackground(item, briefLanguage)}</p>
                    </div>
                  )}
                  {localizedTip(item, briefLanguage) && (
                    <div className="why-bubble tip-bubble">
                      <span className="bubble-label">{t("今天可以怎么用", "TRY IT TODAY")}</span>
                      <p>{localizedTip(item, briefLanguage)}</p>
                    </div>
                  )}
                  <div className="signal-links">
                    {item.sources?.slice(0, 2).map((source) => (
                      <a key={source.item_id} href={source.url} target="_blank" rel="noreferrer">{source.source_name} ↗</a>
                    ))}
                  </div>
                </div>
              ))}
            </section>
          ))}
          {selected.action_plan && showActionPlan && (
            <section className="action-panel">
              <div className="action-panel-heading">
                <span className="eyebrow">{t("今天的行动", "TODAY'S ACTION")}</span>
                <span className="tot-badge">ToT</span>
              </div>
              <h3>
                {selected.action_plan.top_action
                  ? localizedActionText(
                      selected.action_plan.top_action.title,
                      selected.action_plan.top_action.title_en,
                      briefLanguage,
                    )
                  : localizedText(
                      selected.action_plan.summary,
                      selected.action_plan.summary_en,
                      briefLanguage,
                    )}
              </h3>
              <p>
                {selected.action_plan.top_action
                  ? localizedActionText(
                      selected.action_plan.top_action.why_now,
                      selected.action_plan.top_action.why_now_en,
                      briefLanguage,
                    )
                  : ""}
              </p>
              {!!selected.action_plan.candidates?.length && (
                <div className="action-candidates">
                  <span className="eyebrow">
                    {t("候选行动与四维评分", "CANDIDATES & SCORES")}
                  </span>
                  {selected.action_plan.candidates.map((candidate, index) => (
                    <div className="candidate-row" key={`${candidate.title}-${index}`}>
                      <span className="candidate-index">{String(index + 1).padStart(2, "0")}</span>
                      <strong>{localizedActionText(candidate.title, candidate.title_en, briefLanguage)}</strong>
                      <span className="candidate-scores">
                        {t("影响", "impact")} {candidate.impact.toFixed(0)} ·{" "}
                        {t("可行", "feasible")} {candidate.feasibility.toFixed(0)} ·{" "}
                        {t("速度", "speed")} {candidate.speed.toFixed(0)} ·{" "}
                        {t("置信", "conf")} {Math.round(candidate.confidence * 100)}%
                      </span>
                    </div>
                  ))}
                </div>
              )}
              <div className="brief-action-grid">
                <div>
                  <span className="eyebrow">{t("两个实验", "TWO EXPERIMENTS")}</span>
                  {selected.action_plan.experiments.map((experiment) => (
                    <div className="action-mini" key={experiment.title}><span>↳</span><span>{localizedActionText(experiment.title, experiment.title_en, briefLanguage)}</span></div>
                  ))}
                </div>
                <div>
                  <span className="eyebrow">{t("保持观察", "WATCHLIST")}</span>
                  {localizedWatchlist(selected.action_plan, briefLanguage).map((item) => (
                    <div className="action-mini" key={item}><span>·</span><span>{item}</span></div>
                  ))}
                </div>
              </div>
              {selected.action_plan.top_action?.evidence?.[0] && (
                <a className="story-link" href={selected.action_plan.top_action.evidence[0]} target="_blank" rel="noreferrer">
                  {t("查看行动依据", "Open evidence")} ↗
                </a>
              )}
            </section>
          )}
          {selected.action_plan && !showActionPlan && (
            <section className="action-panel">
              <p className="empty-note">
                This archived English brief predates bilingual action plans. Switch to 中文 to read the original action.
              </p>
            </section>
          )}
        </article>
      </div>
    );
  }
  return (
    <div className="page-stack">
      <SectionHead kicker={t("简报归档", "BRIEF ARCHIVE")} title={t("每个时段，一页判断", "One page of judgment per cycle")} />
      {error && <div className="empty-note" role="alert">{error}</div>}
      {localizedBriefs.length === 0 ? (
        <div className="empty-note">{t("还没有简报。digest 任务运行后会出现在这里。", "No briefs yet. They appear after the digest runs.")}</div>
      ) : (
        <div className="brief-list">
          {localizedBriefs.map((brief) => (
            <button className="brief-card" key={`${brief.date}-${brief.slot}-${brief.lang}`} onClick={() => onOpen(brief)}>
              <span className="mini-pill">{localizedSlotShort(brief.slot, lang)}</span>
              <strong>{brief.date} · {briefSlot(brief.slot, lang)}</strong>
              <p>{localizedBriefCopy(brief.title, lang)}</p>
              <span className="text-button">{t("打开", "Open")} →</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

function Deals({ deals, lang, t }: { deals: DealItem[]; lang: Lang; t: (zh: string, en: string) => string }) {
  const [filter, setFilter] = useState("all");
  const categories = useMemo(() => {
    const counts = new Map<string, number>();
    for (const deal of deals) {
      const type = deal.offer_type || "other";
      counts.set(type, (counts.get(type) ?? 0) + 1);
    }
    const expiring = deals.filter(isExpiringSoon).length;
    return [
      { key: "all", count: deals.length },
      ...[...counts.entries()].map(([key, count]) => ({ key, count })),
      ...(expiring > 0 ? [{ key: "expiring", count: expiring }] : []),
    ];
  }, [deals]);
  const filtered = filter === "all"
    ? deals
    : filter === "expiring"
      ? deals.filter(isExpiringSoon)
      : deals.filter((deal) => (deal.offer_type || "other") === filter);
  return (
    <div className="page-stack">
      <SectionHead
        kicker={t("合法羊毛雷达", "LAWFUL DEAL RADAR")}
        title={t("只留公开、合法、可复检的优惠", "Only public, lawful and rechecked offers")}
      />
      <section className="deal-radar-hero">
        <div>
          <span className="eyebrow">{t("官方目录复检", "OFFICIAL CATALOG RECHECK")}</span>
          <h2>{deals.length}</h2>
          <p>{t("条活跃羊毛，按官方页面状态与截止时间筛选。", "active offers filtered by official page status and expiry.")}</p>
        </div>
        <div className="deal-radar-note">
          <span>✦</span>
          <p>{t("共享账号、改区、绕过付费墙、代充和批量注册不会进入这里。", "Shared accounts, region switching, paywall bypasses, top-ups and bulk registration never enter this list.")}</p>
        </div>
      </section>
      <div className="deal-filter-row" aria-label={t("羊毛类型筛选", "Deal type filters")}>
        {categories.map((category) => (
          <button
            key={category.key}
            className={`deal-filter ${filter === category.key ? "active" : ""}`}
            onClick={() => setFilter(category.key)}
          >
            {offerTypeLabel(category.key, t)}
            <b>{category.count}</b>
          </button>
        ))}
      </div>
      {filtered.length === 0 ? (
        <div className="empty-note">
          {t("当前没有通过官方复检的合规羊毛。没有可靠线索时不硬凑。", "No lawful deal has cleared the official recheck. We do not pad the list.")}
        </div>
      ) : (
        <div className="deal-listing-grid">
          {filtered.map((deal) => {
            const title = localizedText(deal.title_zh, deal.title_en, lang);
            const offer = localizedText(deal.offer_zh, deal.offer_en, lang);
            const eligibility = localizedText(deal.eligibility_zh, deal.eligibility_en, lang);
            const expiry = localizedText(deal.expiry_zh, deal.expiry_en, lang);
            const verification = localizedText(deal.verification_zh, deal.verification_en, lang);
            const risk = localizedText(deal.risk_zh, deal.risk_en, lang);
            return (
              <article className="deal-listing" key={deal.id ?? deal.source_url}>
                <div className="deal-listing-top">
                  <span className="deal-provider">{deal.provider || deal.source_name || "Po Radar"}</span>
                  <span className="deal-kind">{offerTypeLabel(deal.offer_type, t)}</span>
                  <span className="deal-verified">
                    {deal.verified_at
                      ? `${t("复检", "Verified")} ${timeAgo(deal.verified_at, lang)}`
                      : t("待复检", "Needs recheck")}
                  </span>
                </div>
                <h3>{title}</h3>
                <p className="deal-listing-offer">{offer}</p>
                <div className="deal-listing-meta">
                  <div>
                    <span>{t("谁可以领", "ELIGIBILITY")}</span>
                    <p>{eligibility}</p>
                  </div>
                  <div>
                    <span>{t("截止时间", "EXPIRY")}</span>
                    <p>{expiry}</p>
                  </div>
                </div>
                <p className="deal-listing-verification">{verification}</p>
                <p className="deal-risk"><b>{t("合规边界", "COMPLIANCE")} · </b>{risk}</p>
                {deal.source_url && (
                  <a className="primary-button deal-listing-link" href={deal.source_url} target="_blank" rel="noreferrer">
                    {deal.source_name || t("官方页面", "Official page")} <span>↗</span>
                  </a>
                )}
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}

function offerTypeLabel(value: string | undefined, t: (zh: string, en: string) => string) {
  switch (value) {
    case "free_tier":
      return t("免费额度", "Free tier");
    case "credits":
      return t("Credits", "Credits");
    case "trial":
      return t("试用", "Trial");
    case "student":
      return t("学生计划", "Student");
    case "open_source":
      return t("开源许可", "Open source");
    case "expiring":
      return t("即将截止", "Expiring soon");
    case "all":
      return t("全部", "All");
    default:
      return t("其他", "Other");
  }
}

function isExpiringSoon(deal: DealItem) {
  if (!deal.expires_at) return false;
  const expiry = new Date(deal.expires_at).getTime();
  if (Number.isNaN(expiry)) return false;
  const remaining = expiry - Date.now();
  return remaining > 0 && remaining <= 14 * 24 * 60 * 60 * 1000;
}

function CreatorBoard({ pack, lang, t }: { pack: CreatorPack; lang: Lang; t: (zh: string, en: string) => string }) {
  return (
    <section className="creator-board">
      <div className="creator-board-head">
        <span className="eyebrow">{t("今日创作板", "TODAY'S CREATOR BOARD")}</span>
        <h3>{localizedText(pack.daily_theme_zh, pack.daily_theme_en, lang)}</h3>
        <p>{localizedText(pack.audience_tension_zh, pack.audience_tension_en, lang)}</p>
      </div>
      <div className="creator-angle-grid">
        {pack.angles.slice(0, 3).map((angle, index) => {
          const title = localizedText(angle.title_zh, angle.title_en, lang);
          const hook = localizedText(angle.hook_zh, angle.hook_en, lang);
          const insight = localizedText(angle.angle_zh, angle.angle_en, lang);
          const format = localizedText(angle.format_zh, angle.format_en, lang);
          const evidence = localizedText(angle.evidence_zh, angle.evidence_en, lang);
          const counterpoint = localizedText(angle.counterpoint_zh, angle.counterpoint_en, lang);
          const copyText = [
            title,
            `${t("开头钩子", "Hook")}: ${hook}`,
            `${t("你的角度", "Angle")}: ${insight}`,
            `${t("适合形式", "Format")}: ${format}`,
            `${t("可引用素材", "Evidence")}: ${evidence}`,
            `${t("先别写死", "Verify first")}: ${counterpoint}`,
            angle.source_url,
          ].join("\n");
          return (
            <article className="creator-angle" key={`${angle.story_id}-${index}`}>
              <div className="creator-angle-top">
                <span className="creator-index">{String(index + 1).padStart(2, "0")}</span>
                <span className="creator-format">{format}</span>
              </div>
              <h4>{title}</h4>
              <div className="creator-field">
                <span>{t("开头钩子", "HOOK")}</span>
                <p>{hook}</p>
              </div>
              <div className="creator-field">
                <span>{t("你的角度", "YOUR ANGLE")}</span>
                <p>{insight}</p>
              </div>
              <div className="creator-field">
                <span>{t("可引用素材", "EVIDENCE")}</span>
                <p>{evidence}</p>
              </div>
              <div className="creator-field creator-counter">
                <span>{t("先别写死", "VERIFY FIRST")}</span>
                <p>{counterpoint}</p>
              </div>
              <div className="creator-actions">
                <button className="text-button" onClick={() => navigator.clipboard?.writeText(copyText)}>
                  {t("复制选题", "Copy idea")} ↗
                </button>
                {angle.source_url && (
                  <a href={angle.source_url} target="_blank" rel="noreferrer">
                    {t("看原始素材", "Open source")} ↗
                  </a>
                )}
              </div>
            </article>
          );
        })}
      </div>
    </section>
  );
}

function TasteMemoBoard({ memo, lang, t }: { memo: TasteMemo; lang: Lang; t: (zh: string, en: string) => string }) {
  return (
    <section className="taste-board">
      <div className="taste-board-head">
        <span className="eyebrow">{t("今日品味判断", "TODAY'S TASTE CALL")}</span>
        <h3>{localizedText(memo.summary_zh, memo.summary_en, lang)}</h3>
      </div>
      <div className="taste-bet-grid">
        {memo.bets.slice(0, 3).map((bet, index) => (
          <article className="taste-bet" key={`${bet.story_id}-${index}`}>
            <div className="taste-bet-top">
              <span className="creator-index">{String(index + 1).padStart(2, "0")}</span>
              <span className="taste-verdict">{localizedText(bet.verdict_zh, bet.verdict_en, lang)}</span>
            </div>
            <h4>{localizedText(bet.title_zh, bet.title_en, lang)}</h4>
            <div className="taste-field">
              <span>{t("为什么值得下注", "WHY IT IS WORTH A BET")}</span>
              <p>{localizedText(bet.why_zh, bet.why_en, lang)}</p>
            </div>
            <div className="taste-field">
              <span>{t("你要补的证据", "PROOF TO ADD")}</span>
              <p>{localizedText(bet.proof_zh, bet.proof_en, lang)}</p>
            </div>
            <div className="taste-field taste-caveat">
              <span>{t("什么会推翻它", "WHAT WOULD FALSIFY IT")}</span>
              <p>{localizedText(bet.caveat_zh, bet.caveat_en, lang)}</p>
            </div>
          </article>
        ))}
      </div>
      <div className="taste-bottom">
        <div>
          <span className="eyebrow">{t("今天不跟", "DECLINED TODAY")}</span>
          {memo.declines.length > 0 ? memo.declines.map((item, index) => (
            <div className="taste-decline" key={`${item.title_zh}-${index}`}>
              <strong>{localizedText(item.title_zh, item.title_en, lang)}</strong>
              <p>{localizedText(item.reason_zh, item.reason_en, lang)}</p>
            </div>
          )) : <p className="taste-empty">{t("今天没有明确放弃项，先不要为了更新而更新。", "No explicit decline today; do not publish just to fill the calendar.")}</p>}
        </div>
        <div>
          <span className="eyebrow">{t("留给下一次的经验", "LESSONS FOR NEXT TIME")}</span>
          <ol className="taste-lessons">
            {(lang === "zh" ? memo.lessons_zh : memo.lessons_en).slice(0, 4).map((lesson, index) => (
              <li key={`${lesson}-${index}`}>{lesson}</li>
            ))}
          </ol>
        </div>
      </div>
    </section>
  );
}

function AgendaBoard({ pack, lang, t }: { pack: AgendaPack; lang: Lang; t: (zh: string, en: string) => string }) {
  return (
    <section className="agenda-board" aria-labelledby="agenda-title">
      <div className="agenda-head">
        <div>
          <span className="eyebrow">{t("30 天主题雷达", "30-DAY THEME RADAR")}</span>
          <h3 id="agenda-title">{localizedText(pack.theme_zh, pack.theme_en, lang)}</h3>
          <p>{localizedText(pack.thesis_zh, pack.thesis_en, lang)}</p>
        </div>
        <span className="agenda-window">30D</span>
      </div>
      <div className="agenda-triptych">
        <div>
          <span>{t("正在形成共识", "CONSENSUS")}</span>
          <p>{localizedText(pack.consensus_zh, pack.consensus_en, lang)}</p>
        </div>
        <div>
          <span>{t("仍存在的分歧", "TENSION")}</span>
          <p>{localizedText(pack.tension_zh, pack.tension_en, lang)}</p>
        </div>
        <div className="agenda-impact">
          <span>{t("对我们的影响", "IMPACT ON US")}</span>
          <p>{localizedText(pack.impact_zh, pack.impact_en, lang)}</p>
        </div>
      </div>
      {pack.leader_signals.length > 0 && (
        <div className="leader-strip">
          <span className="eyebrow">{t("访谈与一手信号", "LEADER & FIRST-PARTY SIGNALS")}</span>
          <div className="leader-grid">
            {pack.leader_signals.slice(0, 4).map((signal, index) => (
              <a
                className="leader-signal"
                key={`${signal.source_url}-${index}`}
                href={signal.source_url}
                target="_blank"
                rel="noreferrer"
              >
                <strong>{signal.speaker || signal.source_name}</strong>
                <span>{localizedText(signal.title_zh, signal.title_en, lang)}</span>
                <small>{localizedText(signal.claim_zh, signal.claim_en, lang)}</small>
              </a>
            ))}
          </div>
        </div>
      )}
      <div className="agenda-bet-grid">
        {pack.bets.slice(0, 3).map((bet, index) => {
          const title = localizedText(bet.title_zh, bet.title_en, lang);
          const question = localizedText(bet.question_zh, bet.question_en, lang);
          const thesis = localizedText(bet.thesis_zh, bet.thesis_en, lang);
          const whyNow = localizedText(bet.why_now_zh, bet.why_now_en, lang);
          const impact = localizedText(bet.impact_zh, bet.impact_en, lang);
          const angle = localizedText(bet.angle_zh, bet.angle_en, lang);
          const proof = localizedText(bet.proof_zh, bet.proof_en, lang);
          const format = localizedText(bet.format_zh, bet.format_en, lang);
          const hook = localizedText(bet.hook_zh, bet.hook_en, lang);
          const counterpoint = localizedText(bet.counterpoint_zh, bet.counterpoint_en, lang);
          const copyText = [
            title,
            `${t("要回答的问题", "Question")}: ${question}`,
            `${t("判断", "Thesis")}: ${thesis}`,
            `${t("为什么是现在", "Why now")}: ${whyNow}`,
            `${t("我们的角度", "Our angle")}: ${angle}`,
            `${t("要补的证据", "Proof to add")}: ${proof}`,
            `${t("适合形式", "Format")}: ${format}`,
            `${t("开头钩子", "Hook")}: ${hook}`,
            `${t("什么会推翻它", "What would falsify it")}: ${counterpoint}`,
            bet.evidence.map((evidence) => evidence.url).join("\n"),
          ].join("\n");
          return (
            <article className="agenda-bet" key={`${bet.id}-${index}`}>
              <div className="agenda-bet-top">
                <span className="creator-index">{String(index + 1).padStart(2, "0")}</span>
                <span className="agenda-format">{format}</span>
              </div>
              <h4>{title}</h4>
              <p className="agenda-question">{question}</p>
              <p className="agenda-thesis">{thesis}</p>
              <div className="agenda-bet-field">
                <span>{t("我们的角度", "OUR ANGLE")}</span>
                <p>{angle}</p>
              </div>
              <div className="agenda-bet-pair">
                <div>
                  <span>{t("要补的证据", "PROOF TO ADD")}</span>
                  <p>{proof}</p>
                </div>
                <div>
                  <span>{t("为什么是现在", "WHY NOW")}</span>
                  <p>{whyNow}</p>
                </div>
              </div>
              <p className="agenda-hook"><b>{t("开头钩子", "Hook")} · </b>{hook}</p>
              <p className="agenda-counter"><b>{t("先别写死", "Verify first")} · </b>{counterpoint}</p>
              <p className="agenda-user-impact">{impact}</p>
              <div className="agenda-scores" aria-label={t("选题评分", "Topic scores")}>
                <span>{t("热度", "heat")} {Math.round(bet.heat)}</span>
                <span>{t("可信", "credibility")} {Math.round(bet.credibility)}</span>
                <span>{t("匹配", "fit")} {Math.round(bet.fit)}</span>
                <span>{t("传播", "virality")} {Math.round(bet.virality)}</span>
              </div>
              <div className="agenda-bet-actions">
                <button className="text-button" onClick={() => navigator.clipboard?.writeText(copyText)}>
                  {t("复制选题", "Copy brief")} ↗
                </button>
                {bet.evidence[0]?.url && (
                  <a href={bet.evidence[0].url} target="_blank" rel="noreferrer">
                    {t("看一手素材", "Open source")} ↗
                  </a>
                )}
              </div>
            </article>
          );
        })}
      </div>
      {pack.declines.length > 0 && (
        <div className="agenda-declines">
          <span className="eyebrow">{t("这一轮先不跟", "DECLINED THIS ROUND")}</span>
          {pack.declines.map((decline, index) => (
            <div key={`${decline.title_zh}-${index}`}>
              <strong>{localizedText(decline.title_zh, decline.title_en, lang)}</strong>
              <span>{localizedText(decline.reason_zh, decline.reason_en, lang)}</span>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

function fallbackAgendaPack(brief: Brief): AgendaPack {
  const seen = new Set<string>();
  const signals = uniqueBriefSignals([...brief.top_signals, ...brief.sections.flatMap((section) => section.items)])
    .filter((item) => {
      if (seen.has(item.story_id)) return false;
      seen.add(item.story_id);
      return true;
    })
    .sort((a, b) => b.score - a.score)
    .slice(0, 3);
  const leadZh = signals[0]?.title_zh || signals[0]?.title_en || "今天的高信号";
  const leadEn = signals[0]?.title_en || signals[0]?.title_zh || "today's highest-signal story";
  const bets = signals.map((item, index) => {
    const profile = fallbackCreatorAngle(item);
    const titleZh = item.title_zh || item.title_en;
    const titleEn = item.title_en || item.title_zh;
    return {
      id: item.story_id,
      story_ids: [item.story_id],
      title_zh: item.title_zh,
      title_en: item.title_en,
      question_zh: `围绕「${titleZh}」，这件事真正改变了谁的工作？`,
      question_en: `Around "${titleEn}", whose work does this actually change?`,
      thesis_zh: item.why_it_matters || item.summary_zh,
      thesis_en: item.why_it_matters_en || item.summary_en,
      why_now_zh: `「${titleZh}」已经出现在今天的信号里；现在写，才能比发布会通稿更早给出判断。`,
      why_now_en: `"${titleEn}" is already in today's signals; publish now to get ahead of launch coverage with a judgment.`,
      impact_zh: `对我们的影响：把「${titleZh}」翻译成一个具体工作流问题，写清成本、限制和验证方式。`,
      impact_en: `For us: turn "${titleEn}" into one concrete workflow question with cost, limits and a verification step.`,
      angle_zh: profile.angle_zh,
      angle_en: profile.angle_en,
      proof_zh: profile.evidence_zh,
      proof_en: profile.evidence_en,
      format_zh: profile.format_zh,
      format_en: profile.format_en,
      hook_zh: profile.hook_zh,
      hook_en: profile.hook_en,
      counterpoint_zh: profile.counterpoint_zh,
      counterpoint_en: profile.counterpoint_en,
      heat: Math.round(item.score / 10),
      credibility: item.sources?.some((source) => source.tier === 1) ? 9 : 6,
      fit: 8,
      virality: item.score >= 80 ? 8 : 6,
      evidence: (item.sources ?? []).slice(0, 2).map((source) => ({
        title_zh: item.title_zh,
        title_en: item.title_en,
        source_name: source.source_name,
        url: source.url,
      })),
    };
  });
  return {
    date: brief.date,
    window_days: 30,
    theme_zh: `从「${leadZh}」看：AI 的叙事正在从发布会转向真实使用与取舍`,
    theme_en: `From "${leadEn}": the AI narrative is shifting from launches to real usage and trade-offs`,
    thesis_zh: `今天的高信号更关心「${leadZh}」背后的成本、限制和真实工作流，而不只是又发布了什么。`,
    thesis_en: `Today's highest signals care about the cost, limits and real workflows behind "${leadEn}", not just another launch.`,
    narrative_zh: "优先看一手采访与长视频，再用社区、市场和研究信号交叉验证。",
    narrative_en: "Start with first-party interviews and long-form video, then cross-check with community, market and research signals.",
    consensus_zh: "竞争点从“能不能做”转向“谁能让它稳定、便宜地跑起来”。",
    consensus_en: "The question shifts from whether AI can do it to who can make it reliable and cheap.",
    tension_zh: "宏大叙事和真实限制之间仍有落差，尤其是权限、成本与责任。",
    tension_en: "There is still a gap between the grand narrative and real limits, especially permissions, cost and responsibility.",
    impact_zh: "对我们的影响：选题应从发布快讯升级为工作流、账单和创作方式的具体变化。",
    impact_en: "For us: move from launch briefs to concrete changes in workflow, bills and creative work.",
    leader_signals: [],
    bets,
    declines: [{
      title_zh: "没有个人考场的 CEO 金句合集",
      title_en: "A CEO quote roundup without our own test",
      reason_zh: "访谈原话只能当证据；没有自己的工作流、实测或取舍，就只是二次转述。",
      reason_en: "Interview quotes are evidence only; without our own workflow or trade-off it is a second-hand recap.",
    }],
    source_mix_zh: "访谈与长视频优先，社区、市场和研究负责交叉验证。",
    source_mix_en: "Interviews and long-form video lead; community, markets and research cross-check.",
  };
}

function OpportunityBoard({ pack, lang, t }: { pack: OpportunityPack; lang: Lang; t: (zh: string, en: string) => string }) {
  const intelCount = pack.intel.length;
  const dealCount = pack.deals.length;
  return (
    <section className="opportunity-board" aria-labelledby="opportunity-title">
      <div className="opportunity-head">
        <div>
          <span className="eyebrow">{t("今日情报与羊毛", "TODAY'S INTEL & DEALS")}</span>
          <h3 id="opportunity-title">
            {t("能用的信息，顺手可领的合法优惠", "Useful intel and lawful offers, without gray tricks")}
          </h3>
          <p>{localizedText(pack.note_zh, pack.note_en, lang)}</p>
        </div>
        <div className="opportunity-counts" aria-label={t("内容数量", "Item counts")}>
          <span><b>{intelCount}</b>{t("情报", " intel")}</span>
          <span><b>{dealCount}</b>{t("羊毛", " deals")}</span>
        </div>
      </div>

      <div className="opportunity-grid">
        <div className="opportunity-column">
          <div className="opportunity-label">
            <span className="opportunity-mark">◎</span>
            <span>{t("情报", "INTEL")}</span>
            <b>{intelCount} {t("条", "items")}</b>
          </div>
          {intelCount > 0 ? pack.intel.map((item, index) => (
            <article className="intel-card" key={`${item.story_id}-${index}`}>
              <div className="intel-topline">
                <span className="creator-index">{String(index + 1).padStart(2, "0")}</span>
                <span className={`source-badge ${item.source_url ? "is-linked" : ""}`}>
                  {item.source_url ? t("来源可追溯", "SOURCE LINKED") : t("待补来源", "SOURCE NEEDED")}
                </span>
              </div>
              <h4>{localizedText(item.title_zh, item.title_en, lang)}</h4>
              <p className="intel-fact">{localizedText(item.fact_zh, item.fact_en, lang)}</p>
              <div className="intel-judgment">
                <span>{t("Po 的判断", "PO'S READ")}</span>
                <p>{localizedText(item.judgment_zh, item.judgment_en, lang)}</p>
              </div>
              <div className="opportunity-source">
                {item.source_url ? (
                  <a href={item.source_url} target="_blank" rel="noreferrer">
                    {item.source_name || t("查看原文", "Open source")} ↗
                  </a>
                ) : (
                  <span>{t("暂无原文链接", "No source link")}</span>
                )}
                <small>{localizedText(item.verification_zh, item.verification_en, lang)}</small>
              </div>
            </article>
          )) : (
            <div className="opportunity-empty">
              {t("今天没有足够扎实的情报，不硬凑。", "Not enough well-sourced intel today. No padding.")}
            </div>
          )}
        </div>

        <div className="opportunity-column deal-column">
          <div className="opportunity-label">
            <span className="opportunity-mark deal-mark">✦</span>
            <span>{t("羊毛", "DEALS")}</span>
            <b>{dealCount} {t("条", "items")}</b>
          </div>
          {dealCount > 0 ? pack.deals.map((deal, index) => (
            <article className="deal-card" key={`${deal.source_url}-${index}`}>
              <div className="deal-topline">
                <span className="deal-gift">✦</span>
                <div>
                  <span className="deal-kicker">
                    {offerTypeLabel(deal.offer_type, t)} · {deal.provider || t("官方目录", "Official catalog")}
                  </span>
                  <h4>{localizedText(deal.title_zh, deal.title_en, lang)}</h4>
                </div>
              </div>
              <p className="deal-offer">{localizedText(deal.offer_zh, deal.offer_en, lang)}</p>
              <div className="deal-meta">
                <div>
                  <span>{t("谁可以领", "ELIGIBILITY")}</span>
                  <p>{localizedText(deal.eligibility_zh, deal.eligibility_en, lang)}</p>
                </div>
                <div>
                  <span>{t("截止时间", "EXPIRY")}</span>
                  <p>{localizedText(deal.expiry_zh, deal.expiry_en, lang)}</p>
                </div>
              </div>
              <p className="deal-verification">{localizedText(deal.verification_zh, deal.verification_en, lang)}</p>
              <p className="deal-risk">
                <b>{t("合规边界", "COMPLIANCE")} · </b>
                {localizedText(deal.risk_zh, deal.risk_en, lang)}
              </p>
              {deal.source_url ? (
                <a className="deal-link" href={deal.source_url} target="_blank" rel="noreferrer">
                  {deal.source_name || t("官方页面", "Official page")} · {t("查看官方页面", "Open official page")} ↗
                </a>
              ) : (
                <span className="deal-link is-disabled">{t("来源链接缺失", "Source link missing")}</span>
              )}
            </article>
          )) : (
            <div className="opportunity-empty deal-empty">
              <span className="empty-gift">✦</span>
              <strong>{t("今天没有合规羊毛", "No compliant deal today")}</strong>
              <p>{t("宁缺毋滥：共享账号、改区、绕过付费墙等灰产路径一律不收录。", "No padding with shared accounts, region switching or paywall bypasses.")}</p>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}

function fallbackOpportunityPack(brief: Brief): OpportunityPack {
  const seen = new Set<string>();
  const signals = [...brief.top_signals, ...brief.sections.flatMap((section) => section.items)]
    .filter((item) => {
      if (seen.has(item.story_id)) return false;
      seen.add(item.story_id);
      return true;
    })
    .sort((a, b) => b.score - a.score);
  const intel = signals
    .filter((item) => !isProhibitedOfferText(signalEvidence(item)))
    .slice(0, 2)
    .map((item) => {
      const source = item.sources?.find((candidate) => candidate.url);
      const verification = verificationCopy(source?.tier, item.sources?.length ?? 0);
      return {
        story_id: item.story_id,
        title_zh: cleanReportTitle(item.title_zh || item.title_en),
        title_en: cleanReportTitle(item.title_en || item.title_zh),
        fact_zh: cleanReportText(item.summary_zh || item.summary_en || item.title_zh),
        fact_en: cleanReportText(item.summary_en || item.summary_zh || item.title_en),
        judgment_zh: cleanReportText(item.why_it_matters || "先看它是否改变一个具体工作步骤；如果只是发布信息，先留在观察区。"),
        judgment_en: cleanReportText(item.why_it_matters_en || "Check whether it removes a concrete step from a real workflow. If it is only an announcement, keep watching."),
        verification_zh: verification.zh,
        verification_en: verification.en,
        source_name: source?.source_name ?? "",
        source_url: source?.url ?? "",
      };
    });
  const deals = signals.flatMap((item) => {
    const source = item.sources?.find((candidate) => candidate.url);
    if (!source?.url) return [];
    const evidence = signalEvidence(item);
    if (isProhibitedOfferText(evidence) || !isLegitimateOfferText(signalOfferSignal(item))) return [];
    const eligibility = offerEligibilityCopy(evidence, "zh");
    const expiry = offerExpiryCopy(evidence, "zh");
    const verification = verificationCopy(source.tier, item.sources?.length ?? 0);
    return [{
      title_zh: cleanReportTitle(item.title_zh || item.title_en),
      title_en: cleanReportTitle(item.title_en || item.title_zh),
      offer_zh: cleanReportText(item.summary_zh || item.title_zh),
      offer_en: cleanReportText(item.summary_en || item.title_en),
      eligibility_zh: eligibility,
      eligibility_en: offerEligibilityCopy(evidence, "en"),
      expiry_zh: expiry,
      expiry_en: offerExpiryCopy(evidence, "en"),
      verification_zh: verification.zh,
      verification_en: verification.en,
      risk_zh: "仅限公开合法优惠。请勿使用共享账号、改区、绕过付费墙或其他违反服务条款的方式。",
      risk_en: "Public, lawful offers only. Never use shared accounts, region switching, paywall bypasses or any method that violates the provider's terms.",
      source_name: source.source_name,
      source_url: source.url,
    }];
  }).slice(0, 4);
  return {
    intel,
    deals,
    note_zh: "只收录公开合法、能回到来源的免费额度、试用、折扣或开源许可；共享账号、改区、绕过付费墙等灰产路径一律不收。",
    note_en: "Only publicly offered, lawful, source-backed free tiers, trials, discounts and open-source licences are included. Shared accounts, region switching and paywall bypasses are never accepted.",
  };
}

const PROHIBITED_OFFER_TERMS = [
  "共享账号", "共享会员", "账号共享", "合租", "拼车", "改区", "土区", "跨区",
  "切换商店", "绕过付费墙", "绕过地区", "绕过限制", "破解", "盗版", "白嫖",
  "黑卡", "代充", "灰产", "薅羊毛脚本", "批量注册", "滥用试用", "shared account",
  "account sharing", "shared vip", "region switch", "bypass paywall", "bypass region",
  "geo-restriction bypass", "cracked", "pirated", "stolen account", "fake account",
  "referral fraud", "trial abuse",
];

const LEGITIMATE_OFFER_TERMS = [
  "free tier", "free plan", "free trial", "free credit", "free credits", "trial credits",
  "no cost", "at no cost", "open-source license", "open-source licence", "open source license",
  "open source licence", "released under the mit license", "released under the apache license",
  "mit license", "apache license",
  "beta access", "public beta", "waitlist", "student plan", "education plan", "discount",
  "coupon", "promo code", "limited-time offer", "free for a month", "free month",
  "free usage", "free version", "免费版", "免费套餐", "免费额度", "免费试用",
  "免费层", "免费使用", "限时免费", "免费领取", "公测", "内测", "开放试用", "开放注册",
  "学生优惠", "教育优惠", "学生版", "开源许可", "开源许可证", "限时折扣", "限时优惠",
  "优惠券", "折扣码", "体验金", "赠送", "首月免费", "一个月免费", "免费一个月",
];

function signalEvidence(item: Brief["sections"][number]["items"][number]) {
  return [
    item.title_zh,
    item.title_en,
    item.summary_zh,
    item.summary_en,
    item.why_it_matters,
    item.why_it_matters_en,
    item.user_tip_zh,
    item.user_tip_en,
    ...(item.sources ?? []).flatMap((source) => [source.title, source.excerpt ?? ""]),
  ].join(" ").toLowerCase();
}

function signalOfferSignal(item: Brief["sections"][number]["items"][number]) {
  return [
    item.title_zh,
    item.title_en,
    item.summary_zh,
    item.summary_en,
  ].join(" ").toLowerCase();
}

function cleanReportText(value: string) {
  return truncateReportText(
    value.replace(/\n/g, " ").replace(/[#*`]/g, " ").replace(/\s+/g, " ").trim(),
    320,
  );
}

function cleanReportTitle(value: string) {
  const cleaned = cleanReportText(value);
  const [repo, version] = cleaned.split(":");
  if (repo.includes("/") && version && /^[v\d]/i.test(version.trim())) {
    const name = repo.split("/").pop()?.trim();
    if (name) return truncateReportText(`${name} ${version.trim()}`, 120);
  }
  return truncateReportText(cleaned, 120);
}

function truncateReportText(value: string, limit: number) {
  const chars = [...value];
  return chars.length > limit ? `${chars.slice(0, limit).join("")}…` : value;
}

function hasAnyOfferTerm(text: string, terms: string[]) {
  return terms.some((term) => text.includes(term));
}

function isProhibitedOfferText(text: string) {
  return hasAnyOfferTerm(text.toLowerCase(), PROHIBITED_OFFER_TERMS);
}

function isLegitimateOfferText(text: string) {
  return hasAnyOfferTerm(text.toLowerCase(), LEGITIMATE_OFFER_TERMS);
}

function verificationCopy(tier: number | undefined, sourceCount: number) {
  if (tier === 1 && sourceCount > 1) {
    return {
      zh: "官方一手来源，并有其他来源交叉；关键细节仍以原文为准。",
      en: "First-party source with cross-coverage; key details still need to be checked in the original.",
    };
  }
  if (tier === 1) {
    return {
      zh: "已回到官方一手来源；关键数字和条款仍以原文为准。",
      en: "Checked against a first-party source; key figures and terms still need to be read in the original.",
    };
  }
  if (sourceCount > 1) {
    return {
      zh: "已附多个公开来源；细节仍需交叉复核。",
      en: "Multiple public sources are attached; details still need cross-checking.",
    };
  }
  return {
    zh: "已附单一公开来源；尚未获得第二来源验证。",
    en: "One public source is attached; it has not yet been independently corroborated.",
  };
}

function offerEligibilityCopy(evidence: string, lang: Lang) {
  if (hasAnyOfferTerm(evidence, ["student", "education", "学生", "教育"])) {
    return lang === "zh"
      ? "需使用官方认可的学生或教育身份，并按活动页完成验证。"
      : "Requires a student or education identity accepted by the provider and verification on the official offer page.";
  }
  if (hasAnyOfferTerm(evidence, ["open source", "open-source", "开源", "mit license", "apache license"])) {
    return lang === "zh"
      ? "需遵守对应开源许可证；商用、修改和再分发前请核对条款。"
      : "Subject to the applicable open-source licence; check the terms before commercial use, modification or redistribution.";
  }
  if (hasAnyOfferTerm(evidence, ["beta", "waitlist", "公测", "内测", "候补", "开放注册"])) {
    return lang === "zh"
      ? "需按官方流程申请或加入候补；名额、地区和账号资格可能受限。"
      : "Apply through the official process or waitlist; availability, region and account eligibility may be limited.";
  }
  return lang === "zh"
    ? "以官方活动页的账号、地区、期限和资格要求为准。"
    : "Check the account, region, deadline and eligibility requirements on the official offer page.";
}

function offerExpiryCopy(evidence: string, lang: Lang) {
  const limited = hasAnyOfferTerm(evidence, ["limited time", "deadline", "expires", "限时", "截止", "至202"]);
  if (limited) {
    return lang === "zh"
      ? "限时活动；具体截止时间以官方页面为准。"
      : "Time-limited offer; confirm the exact deadline on the official page.";
  }
  return lang === "zh"
    ? "原文未注明明确截止时间，领取前请查看官方页面。"
    : "No explicit deadline is stated in the source; check the official page before claiming.";
}

type BriefSignalLike = {
  story_id?: string;
  url?: string;
  title_zh?: string;
  title_en?: string;
  sources?: Array<{ url?: string }>;
};

function uniqueBriefSignals<T extends BriefSignalLike>(items: T[]): T[] {
  const seen = new Set<string>();
  return items.filter((item) => {
    const key = (
      item.url ||
      item.sources?.[0]?.url ||
      `${item.title_zh ?? ""}|${item.title_en ?? ""}|${item.story_id ?? ""}`
    )
      .trim()
      .toLowerCase();
    if (!key || seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

function dedupeBriefSections(sections: Brief["sections"]): Brief["sections"] {
  const seen = new Set<string>();
  return sections
    .map((section) => ({
      ...section,
      items: section.items.filter((item) => {
        const key = (
          item.url ||
          item.sources?.[0]?.url ||
          `${item.title_zh}|${item.title_en}|${item.story_id}`
        )
          .trim()
          .toLowerCase();
        if (!key || seen.has(key)) return false;
        seen.add(key);
        return true;
      }),
    }))
    .filter((section) => section.items.length > 0);
}

function fallbackCreatorPack(brief: Brief): CreatorPack {
  const seen = new Set<string>();
  const signals = uniqueBriefSignals([...brief.top_signals, ...brief.sections.flatMap((section) => section.items)])
    .filter((item) => {
      if (seen.has(item.story_id)) return false;
      seen.add(item.story_id);
      return true;
    })
    .sort((a, b) => b.score - a.score)
    .slice(0, 3);
  const lead = signals[0];
  const leadZh = lead?.title_zh || lead?.title_en || "今天的高信号";
  const leadEn = lead?.title_en || lead?.title_zh || "today's highest-signal story";
  return {
    daily_theme_zh: `今天值得写的不是「${leadZh}」这条新闻本身，而是它会不会改变普通人的一个真实 AI 工作流。`,
    daily_theme_en: `The story worth telling is not the headline "${leadEn}" itself, but whether it changes one real AI workflow.`,
    audience_tension_zh: `读者想知道：围绕「${leadZh}」的变化到底能省时间、少犯错，还是只是发布会的热闹？`,
    audience_tension_en: `Readers want to know whether the change around "${leadEn}" saves time and mistakes, or is just launch-day noise.`,
    angles: signals.map((item) => ({
      story_id: item.story_id,
      title_zh: item.title_zh,
      title_en: item.title_en,
      ...fallbackCreatorAngle(item),
      source_url: item.url,
    })),
  };
}

function fallbackTasteMemo(brief: Brief, creatorPack: CreatorPack): TasteMemo {
  const signals = uniqueBriefSignals([...brief.top_signals, ...brief.sections.flatMap((section) => section.items)]);
  const leadZh = signals[0]?.title_zh || signals[0]?.title_en || "今天的高信号";
  const bets = creatorPack.angles.slice(0, 3).map((angle) => ({
    story_id: angle.story_id,
    title_zh: angle.title_zh,
    title_en: angle.title_en,
    verdict_zh: (signals.find((item) => item.story_id === angle.story_id)?.score ?? 0) >= 85
      ? "值得下注，先做一个最小实测"
      : "值得做，但先补自己的考场",
    verdict_en: (signals.find((item) => item.story_id === angle.story_id)?.score ?? 0) >= 85
      ? "Worth a bet with one small test first"
      : "Worth doing, but add your own test first",
    why_zh: angle.angle_zh,
    why_en: angle.angle_en,
    proof_zh: angle.evidence_zh,
    proof_en: angle.evidence_en,
    caveat_zh: angle.counterpoint_zh,
    caveat_en: angle.counterpoint_en,
  }));
  return {
    summary_zh: signals.length
      ? `今天值得下注的不是「${leadZh}」这条发布本身，而是它能否被一个真实任务证明，并沉淀为可复用的方法。`
      : "今天没有足够素材，不为了更新而更新。",
    summary_en: signals.length
      ? "The bet today is not another launch headline, but a judgment that can be proved with a real task and corrected later."
      : "There is not enough material today; do not publish just to fill the calendar.",
    bets,
    declines: [{
      title_zh: "没有自己考场的新模型首发速报",
      title_en: "A launch-day speed report without your own test",
      reason_zh: "速度不是个人创作者的护城河；没有实测、限制或取舍，判断无法成立。",
      reason_en: "Speed is not a solo creator's moat; without a test, limitation or trade-off, there is no judgment.",
    }],
    lessons_zh: [
      "先核对第一句事实，再决定标题里的判断能不能下注。",
      "把工具名和版本号遮掉后仍然成立的，才是判断。",
      "放弃没有自己切面的热点，是在保护下一次被信任的额度。",
    ],
    lessons_en: [
      "Check the first factual claim before deciding whether the headline deserves a bet.",
      "A judgment is what remains after every tool name and version number is removed.",
      "Declining a hot topic without your own angle protects the credibility of the next piece.",
    ],
  };
}

function hasVariedCreatorAngles(pack: CreatorPack) {
  if (pack.angles.length < 2) return true;
  const signatures = new Set(
    pack.angles.map((angle) => `${angle.angle_zh.trim()}|${angle.angle_en.trim()}`),
  );
  return signatures.size === pack.angles.length;
}

function hasVariedTasteBets(memo: TasteMemo) {
  if (memo.bets.length < 2) return true;
  const signatures = new Set(
    memo.bets.map((bet) =>
      `${bet.why_zh.trim()}|${bet.proof_zh.trim()}|${bet.caveat_zh.trim()}`,
    ),
  );
  return signatures.size === memo.bets.length;
}

function hasVariedAgendaPack(pack: AgendaPack) {
  if (pack.bets.length < 2) return true;
  const betSignatures = new Set(
    pack.bets.map((bet) =>
      `${bet.question_zh.trim()}|${bet.why_now_zh.trim()}|${bet.impact_zh.trim()}`,
    ),
  );
  const leaderUrls = pack.leader_signals
    .map((signal) => signal.source_url.trim())
    .filter(Boolean);
  return (
    betSignatures.size === pack.bets.length &&
    new Set(leaderUrls).size === leaderUrls.length
  );
}

function fallbackCreatorAngle(item: Brief["sections"][number]["items"][number]) {
  const base = fallbackCreatorAngleBase(item);
  const titleZh = item.title_zh || item.title_en || "这条信号";
  const titleEn = item.title_en || item.title_zh || "this signal";
  const summaryZh = item.summary_zh && item.summary_zh !== item.title_zh
    ? cleanReportText(item.summary_zh).slice(0, 64)
    : "";
  const summaryEn = item.summary_en && item.summary_en !== item.title_en
    ? cleanReportText(item.summary_en).slice(0, 84)
    : "";
  const sourceName = item.sources?.[0]?.source_name || "";
  return {
    hook_zh: base.hook_zh,
    hook_en: base.hook_en,
    angle_zh: `${base.angle_zh} 具体切口：围绕「${titleZh}」${summaryZh ? `里的“${summaryZh}”` : ""}，只保留能被原文和一次实测验证的变化。`,
    angle_en: `${base.angle_en} Story focus: ${titleEn}${summaryEn ? ` — ${summaryEn}` : ""}.`,
    format_zh: base.format_zh,
    format_en: base.format_en,
    evidence_zh: `${base.evidence_zh}${sourceName ? ` 核对来源：${sourceName} 的原文、时间、限制和适用条件。` : ""}`,
    evidence_en: `${base.evidence_en}${sourceName ? ` Verify ${sourceName}: wording, date, limits and applicability.` : ""}`,
    counterpoint_zh: `${base.counterpoint_zh} 先针对「${titleZh}」做一次最小验证。`,
    counterpoint_en: `${base.counterpoint_en} Run one small test on "${titleEn}" first.`,
  };
}

function fallbackCreatorAngleBase(item: Brief["sections"][number]["items"][number]) {
  const text = `${item.title_zh} ${item.title_en} ${item.summary_zh} ${item.summary_en}`.toLowerCase();
  const has = (terms: string[]) => terms.some((term) => text.includes(term));
  if (has(["voice", "clone", "polly", "audio", "语音", "声音", "克隆"])) {
    return {
      hook_zh: `声音也能被复制了：${item.title_zh}，品牌和创作者先该检查什么？`,
      hook_en: `Voices can now be cloned: what should brands and creators check first with ${item.title_en}?`,
      angle_zh: "用同一段脚本做三方对比：真人录音、普通 TTS、声音克隆。重点讲授权、辨识度和品牌风险，而不是只展示“像不像”。",
      angle_en: "Compare the same script across a real recording, standard TTS and a cloned voice. Focus on consent, recognisability and brand risk.",
      format_zh: "60 秒三方对比 + 授权检查清单",
      format_en: "60-second comparison + consent checklist",
      evidence_zh: "引用原文的发布范围、授权条款和可用地区；如果原文没有，明确说“尚未确认”。",
      evidence_en: "Cite the release scope, consent terms and availability. If the source does not say, state that it is unconfirmed.",
      counterpoint_zh: "先确认声音克隆的授权和商用限制，不要让读者以为任何人的声音都能直接复制。",
      counterpoint_en: "Check consent and commercial-use limits first; do not imply anyone's voice can be cloned freely.",
    };
  }
  if (has(["latency", "gpu", "inference", "sagemaker", "endpoint", "vllm", "speculative", "scheduler", "serving", "延迟", "推理延迟", "推理服务", "算力", "投机解码", "调度"])) {
    return {
      hook_zh: `AI 变慢不一定是模型问题：${item.title_zh}，真正影响用户体验的是哪一段？`,
      hook_en: `Slower AI is not always a model problem: where does user experience actually break in ${item.title_en}?`,
      angle_zh: "把一次真实请求拆成延迟、成本和空闲资源三段，讲清楚运维指标怎样变成用户等待和账单。",
      angle_en: "Break one real request into latency, cost and idle resources, then show how infrastructure metrics become waiting time and bills.",
      format_zh: "60 秒录屏 + 一张延迟/成本对照卡",
      format_en: "60-second screen recording + latency/cost card",
      evidence_zh: "引用原文的延迟漂移、空闲 GPU 或优化指标；如果原文没有数字，不要补造。",
      evidence_en: "Cite latency drift, idle-GPU or optimisation figures from the source. If no number exists, do not invent one.",
      counterpoint_zh: "不同业务的瓶颈不同，先看自己的请求形态，不要把一个平台的指标当成通用结论。",
      counterpoint_en: "Bottlenecks differ by workload; treat one platform's metric as a clue, not a universal conclusion.",
    };
  }
  if (has(["github", "open source", "version", "migration", "开源", "版本", "迁移"])) {
    return {
      hook_zh: `别只看版本号：${item.title_zh}，升级后最可能踩坑的是哪一步？`,
      hook_en: `Don't just read the version number: where is the most likely upgrade trap in ${item.title_en}?`,
      angle_zh: "从一次升级或迁移出发，讲新版本解决了什么、哪些旧工作流会受影响，以及最小验证步骤。",
      angle_en: "Start from one upgrade or migration, explain what changed, which old workflows break and the smallest verification step.",
      format_zh: "3 张图文卡 + 升级检查清单",
      format_en: "3-slide carousel + upgrade checklist",
      evidence_zh: "引用 release note 中的具体变化、兼容性说明和迁移步骤；不要只复述版本号。",
      evidence_en: "Cite concrete release-note changes, compatibility notes and migration steps; do not just repeat the version number.",
      counterpoint_zh: "先确认你的部署环境和依赖是否在支持范围内，不要直接照搬别人的升级结论。",
      counterpoint_en: "Check whether your environment and dependencies are supported before copying someone else's upgrade result.",
    };
  }
  if (has(["paper", "benchmark", "arxiv", "research", "论文", "榜单", "评测"])) {
    return {
      hook_zh: `榜单说它更强：${item.title_zh}，但普通用户真正该看哪一项？`,
      hook_en: `The benchmark says it is stronger: what should a normal user actually check in ${item.title_en}?`,
      angle_zh: "把 benchmark 翻译成一个具体任务：测试条件是什么、baseline 是谁、哪些结论不能外推到真实场景。",
      angle_en: "Translate the benchmark into one concrete task: what was tested, what baseline was used, and what cannot be generalised.",
      format_zh: "图文拆解 + “能说明/不能说明”双栏卡",
      format_en: "Carousel + a two-column 'what it proves / what it doesn't' card",
      evidence_zh: "引用测试集、样本量、基线或具体指标；没有数据就不要下结论。",
      evidence_en: "Cite the dataset, sample size, baseline or metric. If the data is missing, do not draw a conclusion.",
      counterpoint_zh: "榜单不等于你的场景，先确认测试条件和基线是否公平。",
      counterpoint_en: "A leaderboard is not your use case; check the test conditions and baseline before trusting it.",
    };
  }
  if (has(["price", "pricing", "cost", "价格", "费用", "成本", "降价"])) {
    return {
      hook_zh: `${item.title_zh}：便宜了还是换了个收费方式？先算一笔自己的账。`,
      hook_en: `${item.title_en}: did it get cheaper, or did the pricing model change? Run your own numbers.`,
      angle_zh: "拿一个真实用量估算新旧成本，讲价格变化的适用条件和隐藏成本，而不是只复述“降价”。",
      angle_en: "Use one realistic usage profile to estimate old and new cost, then explain the conditions and hidden costs behind the headline.",
      format_zh: "30 秒口播 + 成本对比表",
      format_en: "30-second video + cost comparison table",
      evidence_zh: "引用原文的价格、配额和计费口径；把地区与隐藏成本单独列出来。",
      evidence_en: "Cite the price, quota and billing rules; list regional and hidden costs separately.",
      counterpoint_zh: "注意隐藏成本、配额和地区差异，别把宣传价当成最终账单。",
      counterpoint_en: "Watch for hidden costs, quotas and regional differences; the advertised price is not the final bill.",
    };
  }
  if (has(["model", "multimodal", "gpt", "claude", "gemini", "模型", "多模态"])
    && !has(["price", "pricing", "cost", "价格", "费用", "成本", "降价"])) {
    return {
      hook_zh: `又一个新模型：${item.title_zh}，但普通用户该拿它做什么？`,
      hook_en: `Another new model: what should a normal user actually do with ${item.title_en}?`,
      angle_zh: "用一个真实任务对比新旧模型，讲清楚多出来的能力是否改变工作流，而不是复述参数表。",
      angle_en: "Compare the old and new model on one real task, then show whether the extra capability changes a workflow instead of reciting a spec sheet.",
      format_zh: "60 秒实测 + 能力/成本对照卡",
      format_en: "60-second test + capability/cost comparison card",
      evidence_zh: "引用官方能力表与你的同任务对比；不要把官方 benchmark 当成你的结果。",
      evidence_en: "Cite the official capability table and your same-task comparison; do not treat the vendor benchmark as your result.",
      counterpoint_zh: "没有自己的任务和限制，这条就只能算发布信息。",
      counterpoint_en: "Without your own task and limitation, this remains launch information rather than judgment.",
    };
  }
  if (has(["agent", "workflow", "automation", "代理", "工作流", "自动化"])) {
    return {
      hook_zh: `AI 不只是会回答：${item.title_zh}，它到底替人做了哪一步？`,
      hook_en: `AI is not just answering anymore: which step does it actually take over in ${item.title_en}?`,
      angle_zh: "用一个真实工作流演示 AI 从“给建议”到“完成一步操作”的边界，并指出需要人工确认的地方。",
      angle_en: "Show one real workflow moving from advice to action, then mark the human-check points that remain.",
      format_zh: "60 秒工作流录屏 + 人工确认点",
      format_en: "60-second workflow recording + human-check points",
      evidence_zh: "引用原文中真实可执行的动作和限制；区分“演示可用”和“生产可用”。",
      evidence_en: "Cite the actions and limits shown in the source; separate demo-ready from production-ready.",
      counterpoint_zh: "先确认失败时谁负责、权限怎么收回，不要只展示成功的一次。",
      counterpoint_en: "Ask who is responsible when it fails and how permissions are revoked, not just what a successful run looks like.",
    };
  }
  return {
    hook_zh: `别急着换工具：${item.title_zh}，到底改变了哪一步？`,
    hook_en: `Before switching tools: what exactly changed with ${item.title_en}?`,
    angle_zh: "从普通人的一个真实任务出发，先讲发生了什么，再讲这次变化到底替你省了哪一步。",
    angle_en: "Start with one real task, explain what happened, then show which step it removes from a normal workflow.",
    format_zh: "30 秒口播 + 3 张图文卡",
    format_en: "30-second video + 3-slide carousel",
    evidence_zh: "优先引用原文里的发布时间、价格或具体能力变化，不要只引用二手转述。",
    evidence_en: "Cite the release date, price or concrete capability change from the source, not a second-hand summary.",
    counterpoint_zh: "先用一个真实任务验证，不要把官方演示当成所有人的结果。",
    counterpoint_en: "Test one real task first; do not treat the official demo as everyone's result.",
  };
}

function RadarPage({ radar, lang, t }: { radar: RadarPayload | null; lang: Lang; t: (zh: string, en: string) => string }) {
  const [tier, setTier] = useState<"ALL" | "S" | "A" | "B" | "C">("ALL");
  const candidates = radar?.top_candidates ?? [];
  const counts = candidates.reduce<Record<string, number>>((acc, item) => {
    acc[item.tier] = (acc[item.tier] ?? 0) + 1;
    return acc;
  }, {});
  const visible = candidates.filter((item) => tier === "ALL" || item.tier === tier);
  const title = (item: RadarPayload["top_candidates"][number]) => {
    if (lang === "en") return item.title_en || item.title_zh;
    return item.title_zh || item.title_en;
  };
  const summary = (item: RadarPayload["top_candidates"][number]) => {
    if (lang === "en") return item.summary_en || item.summary_zh;
    return item.summary_zh || item.summary_en;
  };

  return (
    <div className="page-stack">
      <SectionHead
        kicker={t("跨平台共振", "CROSS-PLATFORM RESONANCE")}
        title={t("今天值得拍、值得写的爆款选题", "Topics worth producing today")}
      />
      {!radar || candidates.length === 0 ? (
        <div className="empty-note">
          {t(
            "还没有可用的 daily_signals.json。云端完成一次 radar export 后，这里会自动出现 S/A/B 选题。",
            "No daily_signals.json yet. S/A/B topics will appear after the next cloud radar export.",
          )}
        </div>
      ) : (
        <>
          <section className="radar-overview">
            <div className="radar-stat">
              <span>{t("已扫描", "Collected")}</span>
              <strong>{radar.total_collected}</strong>
              <small>{t(`过去 ${radar.window_days} 天`, `last ${radar.window_days} days`)}</small>
            </div>
            <div className="radar-stat radar-stat-hot">
              <span>{t("S 级共振", "S-tier")}</span>
              <strong>{counts.S ?? 0}</strong>
              <small>{t("值得优先制作", "produce first")}</small>
            </div>
            <div className="radar-stat">
              <span>{t("A 级高潜", "A-tier")}</span>
              <strong>{counts.A ?? 0}</strong>
              <small>{t("有明确切面", "strong angle")}</small>
            </div>
            <div className="radar-stat">
              <span>{t("最近更新", "Updated")}</span>
              <strong className="radar-date">{new Date(radar.generated_at).toLocaleDateString(lang === "zh" ? "zh-CN" : "en-US", { month: "short", day: "numeric" })}</strong>
              <small>{new Date(radar.generated_at).toLocaleTimeString(lang === "zh" ? "zh-CN" : "en-US", { hour: "2-digit", minute: "2-digit" })}</small>
            </div>
          </section>

          {radar.entity_heat.length > 0 && (
            <section className="radar-heat-section">
              <div className="eyebrow">{t("正在共振的实体", "ENTITIES IN RESONANCE")}</div>
              <div className="radar-heat">
                {radar.entity_heat.slice(0, 10).map((entity) => (
                  <span className="heat-chip" key={entity.key}>
                    <b>{entity.label}</b>
                    <small>{entity.dimension_count}{t(" 个渠道", " channels")} · {entity.story_count}{t(" 条", " stories")}</small>
                  </span>
                ))}
              </div>
            </section>
          )}

          <div className="radar-toolbar">
            <div className="radar-filters">
              {(["ALL", "S", "A", "B", "C"] as const).map((value) => (
                <button
                  key={value}
                  className={`radar-filter ${tier === value ? "active" : ""}`}
                  onClick={() => setTier(value)}
                >
                  {value === "ALL" ? t("全部", "All") : value}
                  {value !== "ALL" && counts[value] ? <em>{counts[value]}</em> : null}
                </button>
              ))}
            </div>
            <a className="text-button" href="./data/daily_signals.json" target="_blank" rel="noreferrer">
              {t("查看原始 JSON", "Raw JSON")} ↗
            </a>
          </div>

          <div className="radar-grid">
            {visible.map((item, index) => (
              <article className={`radar-card radar-tier-${item.tier.toLowerCase()}`} key={item.story_id}>
                <div className="radar-card-head">
                  <span className={`radar-tier tier-${item.tier.toLowerCase()}`}>{item.tier}</span>
                  <span className="radar-viral-score">{item.final_viral_score.toFixed(1)}</span>
                  <span className="radar-tier-label">{lang === "zh" ? item.tier_label_zh : item.tier_label_en}</span>
                  <span className="radar-rank">#{index + 1}</span>
                </div>
                <h3>
                  <a href={item.url} target="_blank" rel="noreferrer">
                    {title(item)} <span>↗</span>
                  </a>
                </h3>
                {summary(item) && <p>{summary(item)}</p>}
                <div className="radar-tags">
                  {item.resonance_tags.map((tag) => (
                    <span className="resonance-tag" key={tag}>{tag}</span>
                  ))}
                  {(item.source_names ?? [item.source]).slice(0, 3).map((name) => (
                    <span key={name}>{name}</span>
                  ))}
                  {item.video_url && <span className="video-tag">▶ YouTube</span>}
                </div>
                <div className="radar-card-foot">
                  <span>{t("编辑分", "Editorial")} {item.score.toFixed(0)}</span>
                  <span>{t("来源", "Sources")} {item.source_count}</span>
                  <span>{timeAgo(item.last_seen_at, lang)}</span>
                </div>
              </article>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

function Sources({ sources, lang, t }: { sources: FeedPayload["sources"]; lang: Lang; t: (zh: string, en: string) => string }) {
  return (
    <div className="page-stack">
      <SectionHead kicker={t("信源空间", "SOURCE SPACES")} title={t("哪些声音今天供血", "Which voices are feeding the radar")} />
      {sources.length === 0 ? (
        <div className="empty-note">{t("还没有信源健康数据。", "No source health data yet.")}</div>
      ) : (
        <div className="source-grid">
          {sources.map((source) => (
            <div className="source-card" key={source.source_id}>
              <div className="source-card-head">
                <span className={`soft-dot ${source.ok ? "ok" : source.error ? "bad" : "idle"}`} />
                <strong>{source.name}</strong>
                <span className="mini-pill">T{source.tier}</span>
              </div>
              <p>{source.kind} · {source.enabled ? t("启用", "enabled") : t("停用", "disabled")}</p>
              <div className="source-card-foot">
                <span>{source.item_count} {t("条", "items")}</span>
                <span>{source.ok ? t("有回应", "responding") : source.error ? t("需要看看", "needs a look") : t("未检查", "unknown")}</span>
              </div>
              {source.error && <small className="error-text">{source.error}</small>}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function Alerts({ items, lang, bookmarks, toggleBookmark, t }: { items: Story[]; lang: Lang; bookmarks: Set<string>; toggleBookmark: (id: string) => void; t: (zh: string, en: string) => string }) {
  return (
    <div className="page-stack">
      <SectionHead kicker={t("高分提醒", "HIGH-SCORE ALERTS")} title={t("只留下值得打断你的事", "Only what deserves to interrupt you")} />
      {items.length === 0 ? (
        <div className="empty-note">{t("目前没有 ≥90 分的提醒。", "No alerts at or above 90 right now.")}</div>
      ) : (
        <div className="signal-list">
          {items.map((story, index) => (
            <StoryCard key={story.id} story={story} rank={index + 1} lang={lang} bookmarked={bookmarks.has(story.id)} onBookmark={() => toggleBookmark(story.id)} t={t} />
          ))}
        </div>
      )}
    </div>
  );
}

function Archive({ feed, onOpen, lang, t }: { feed: FeedPayload; onOpen: (b: BriefSummary) => void; lang: Lang; t: (zh: string, en: string) => string }) {
  const localizedBriefs = feed.briefs.filter((brief) => brief.lang === lang);
  return (
    <div className="page-stack">
      <SectionHead kicker={t("时光归档", "ARCHIVE")} title={t("把每天的判断留在可回溯的地方", "Keep each day's judgment traceable")} />
      <div className="archive-shell">
        <div className="archive-head"><span>{t("日期", "Date")}</span><span>{t("时段", "Slot")}</span><span>{t("语言", "Lang")}</span><span>{t("摘要", "Summary")}</span></div>
        {localizedBriefs.map((brief) => (
          <button className="archive-row" key={`${brief.date}-${brief.slot}-${brief.lang}`} onClick={() => onOpen(brief)}>
            <span>{brief.date}</span><span>{briefSlot(brief.slot, lang)}</span><span>{brief.lang.toUpperCase()}</span><span>{localizedBriefCopy(brief.title, lang)}</span>
          </button>
        ))}
        {localizedBriefs.length === 0 && <div className="empty-note">{t("暂无归档。", "No archive yet.")}</div>}
      </div>
    </div>
  );
}

function About({ lang, t }: { lang: Lang; t: (zh: string, en: string) => string }) {
  return (
    <div className="page-stack about-page">
      <section className="about-hero">
        <div>
          <span className="eyebrow">{t("关于 Po Radar", "ABOUT PO RADAR")}</span>
          <h1>{t("工具有可靠性，也可以有体温。", "A tool can be reliable and warm.")}</h1>
          <p>{t("Po 是 Po Radar 的陪伴式主编：柑橘橙的绒毛身体、奶油色脸和肚皮、珊瑚色耳内与脚掌，头顶还有一片叶子。界面以 Po 的视觉语言为核心：圆润原语、柔软材质、拟人化陪伴和生成式表达。它不隐藏判断，也不假装自己是人。", "Po is Po Radar's companion editor: a tangerine plush body, cream face and belly, coral inner ears and feet, and a small leaf on top. The interface is built around Po's visual language: rounded primitives, warm materials, embodied companionship and generative expression. It does not hide judgment or pretend to be human.")}</p>
        </div>
        <PoAvatar size="xl" />
      </section>
      <div className="primitive-grid">
        {[
          ["01", t("陪伴式头像", "Embodied avatar"), t("Po 不是抽象 Logo，而是一个会呼吸、会轻轻漂浮的绒毛角色。", "Po is not an abstract logo, but a plush character that breathes and gently floats.")],
          ["02", t("状态胶囊", "Status pill"), t("把扫描、评分、简报状态放在一个可展开的温和入口里。", "A gentle, expandable home for scan, score and brief status.")],
          ["03", t("灵感表面", "Ideas surface"), t("把信号转成三个可以带走的小线索。", "Turn signals into three small ideas you can take with you.")],
          ["04", t("生成式空间", "Spaces"), t("导航不是层级菜单，而是一组可停留的情报空间。", "Navigation is a set of rooms, not a deep menu tree.")],
        ].map(([number, title, description]) => (
          <div className="primitive-card" key={number}>
            <span>{number}</span>
            <h3>{title}</h3>
            <p>{description}</p>
          </div>
        ))}
      </div>
      <section className="design-language">
        <SectionHead
          kicker={t("设计语言", "DESIGN LANGUAGE")}
          title={t("软绒柑橘：从 Po 延展出的五色系统", "Soft Plush Citrus: a five-color system derived from Po")}
        />
        <div className="palette-grid">
          {[
            [t("奶油燕麦", "Oatmilk"), "#F7F1E8"],
            [t("柑橘橙", "Tangerine"), "#F19A4B"],
            [t("奶油脸", "Cream"), "#F8E8CA"],
            [t("珊瑚红", "Coral"), "#D96849"],
            [t("叶片绿", "Leaf"), "#8A9A4B"],
          ].map(([name, color]) => (
            <div className="palette-swatch" key={color}>
              <span className="swatch-color" style={{ background: color }} />
              <div>
                <strong>{name}</strong>
                <small>{color}</small>
              </div>
            </div>
          ))}
        </div>
        <div className="motion-grid">
          {[
            ["01", t("呼吸", "Breathe"), t("6s 轻微起伏", "6s, subtle scale")],
            ["02", t("漂浮", "Float"), t("6.5s 上下 4px", "6.5s, 4px drift")],
            ["03", t("状态展开", "Status reveal"), t("210ms 轻快展开", "210ms, gentle reveal")],
            ["04", t("卡片进入", "Card rise"), t("320ms 柔和不弹跳", "320ms, soft rise")],
          ].map(([number, title, description]) => (
            <div className="motion-note" key={number}>
              <span>{number}</span>
              <strong>{title}</strong>
              <small>{description}</small>
            </div>
          ))}
        </div>
      </section>
      <div className="method-grid">
        <div className="method-card">
          <span className="eyebrow">{t("编辑规则", "EDITORIAL RULES")}</span>
          <h3>{t("先确定性，后模型", "Determinism first, model second")}</h3>
          <p>{t("URL、内容哈希和 SimHash 先处理重复；模型只处理真正模糊的事件关系。", "URLs, content hashes and SimHash handle the obvious; the model handles genuinely ambiguous event relationships.")}</p>
        </div>
        <div className="method-card">
          <span className="eyebrow">{t("阅读原则", "READING RULE")}</span>
          <h3>{t("分数不是事实", "Scores are not facts")}</h3>
          <p>{t("分数是编辑排序工具。90 分以上触发提醒，60 分以上进入简报，所有结论保留原文链接。", "Scores are editorial ranking tools. 90+ triggers an alert, 60+ enters the brief, and every claim keeps its source.")}</p>
        </div>
      </div>
    </div>
  );
}

function MetricCard({ label, value, accent, glyph }: { label: string; value: number | string; accent: string; glyph: string }) {
  return (
    <div className={`metric-card ${accent}`}>
      <span className="metric-glyph">{glyph}</span>
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}

function SectionHead({ kicker, title }: { kicker: string; title: string }) {
  return (
    <div className="section-head">
      <span className="eyebrow">{kicker}</span>
      <h2>{title}</h2>
    </div>
  );
}

function deriveSources(items: Story[]): FeedPayload["sources"] {
  const map = new Map<string, FeedPayload["sources"][number]>();
  for (const story of items) {
    for (const source of story.sources ?? []) {
      if (!map.has(source.source_id)) {
        map.set(source.source_id, {
          source_id: source.source_id,
          name: source.source_name,
          kind: source.kind,
          tier: source.tier,
          enabled: true,
          ok: true,
          item_count: 0,
          checked_at: story.last_seen_at,
        });
      }
      map.get(source.source_id)!.item_count += 1;
    }
  }
  return [...map.values()].sort((a, b) => a.tier - b.tier);
}

function localTitle(story: Story, lang: Lang) {
  return lang === "zh" ? story.title_zh || story.title_en : story.title_en || story.title_zh;
}

function localizedText(zh: string, en: string | undefined, lang: Lang) {
  return lang === "zh" ? zh || en || "" : en || zh;
}

function localizedBriefCopy(value: string, lang: Lang) {
  if (lang === "en") {
    return value.replace(/（(\d+)\s*分）/g, " ($1 pts)");
  }
  return value.replace(/\((\d+)\s*pts\)/g, "（$1 分）");
}

function localizedActionText(zh: string, en: string | undefined, lang: Lang) {
  return lang === "zh" ? zh || en || "" : en || "";
}

function localizedStoryWhy(story: Story, lang: Lang) {
  if (lang === "zh") return humanizeLegacyWhy(story.why_it_matters || "");
  return story.why_it_matters_en || genericWhy(story.score, "en");
}

function localizedStoryTip(story: Story, lang: Lang) {
  if (lang === "zh") return story.user_tip_zh || story.user_tip_en || genericTip(story.score, "zh");
  return story.user_tip_en || genericTip(story.score, "en");
}

function localizedTip(item: Brief["sections"][number]["items"][number], lang: Lang) {
  if (lang === "zh") return item.user_tip_zh || item.user_tip_en || genericTip(item.score, "zh");
  return item.user_tip_en || genericTip(item.score, "en");
}

function localizedBackground(item: Brief["sections"][number]["items"][number], lang: Lang) {
  if (lang === "en" && /[\u3400-\u9fff]/.test(item.background || "")) return "";
  return item.background || "";
}

function localizedWatchlist(plan: FeedPayload["action_plan"] | undefined, lang: Lang) {
  if (!plan) return [];
  if (lang === "zh") return plan.watchlist;
  return plan.watchlist_en ?? [];
}

function localizedWhy(item: Brief["sections"][number]["items"][number], lang: Lang) {
  if (lang === "zh") return humanizeLegacyWhy(item.why_it_matters);
  return item.why_it_matters_en || genericWhy(item.score, "en");
}

function humanizeLegacyWhy(value: string) {
  if (value === "官方一手信息，具备明确事件与较高影响。") {
    return "这是官方发布的新变化。重点是看它有没有让你现在用的工具更快、更便宜或更好用。";
  }
  if (value === "与 AI 相关，需结合来源和社区讨论判断。") {
    return "这条消息和 AI 有关，但先别急着下结论，看看真实用户怎么用。";
  }
  return value;
}

function genericWhy(score: number, lang: Lang) {
  if (lang === "zh") {
    return score >= 90
      ? "这是今天值得注意的新变化。先看它会不会让你正在用的 AI 工具更快、更便宜或更好用。"
      : "这条消息和 AI 有关，但先看真实用户反馈，再决定要不要跟进。";
  }
  return score >= 90
    ? "This is a notable change. Check whether it makes the AI tools you use faster, cheaper or easier."
    : "This is AI-related, but wait for real user feedback before deciding whether it matters to you.";
}

function genericTip(score: number, lang: Lang) {
  if (lang === "zh") {
    return score >= 90
      ? "挑一个你每天都会做的真实任务，花 10 分钟试一次，再和现在的做法对比。"
      : "打开原文看一眼，记下它会不会影响你正在用的工具；不会就先跳过。";
  }
  return score >= 90
    ? "Spend 10 minutes trying it on one real task you do every day, then compare it with your current approach."
    : "Open the source, note whether it affects the tools you already use, and skip it if it does not.";
}

function briefSlot(slot: string, lang: Lang) {
  const evening = slot === "evening";
  if (lang === "zh") return evening ? "晚报" : "早报";
  return evening ? "Evening" : "Morning";
}

function localizedSlotShort(slot: string, lang: Lang) {
  const evening = slot === "evening";
  if (lang === "zh") return evening ? "晚" : "早";
  return evening ? "PM" : "AM";
}

function localSummary(story: Story, lang: Lang) {
  return lang === "zh" ? story.summary_zh || story.summary_en : story.summary_en || story.summary_zh;
}

function timeAgo(value: string, lang: Lang) {
  const minutes = Math.max(0, Math.round((Date.now() - new Date(value).getTime()) / 60000));
  if (minutes < 60) return lang === "zh" ? `${minutes} 分钟前` : `${minutes}m ago`;
  const hours = Math.round(minutes / 60);
  if (hours < 24) return lang === "zh" ? `${hours} 小时前` : `${hours}h ago`;
  return lang === "zh" ? `${Math.round(hours / 24)} 天前` : `${Math.round(hours / 24)}d ago`;
}

export default App;
