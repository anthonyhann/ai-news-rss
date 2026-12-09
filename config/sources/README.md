# Source Catalog

The seed catalog currently contains **131 logical sources**:

- 67 RSS/Atom sources (labs, companies, researchers, developer tools, media; including Techmeme, Yahoo Finance via Google News and Digg via Google News)
- 20 WeChat RSS-bridge feeds
- 14 YouTube channels (interview and commentary channels; BG2 is disabled pending a stable handle)
- 13 Reddit subreddits (two new ones are disabled because Reddit rate-limits them)
- 2 Telegram public channels
- 3 GitHub release feeds
- Hacker News, OSS Insight, arXiv (cs.AI / cs.LG / cs.CL), Polymarket
- Four X connectors: the builder List, a 30-day interview search, a 14-day technical-expert search and a 7-day CEO/leader-post search
- Two optional TikTok/Instagram RSS-bridge feeds (disabled until bridge URLs are set)

The X List source is one connector, not one request per account. Put the
builder handles in `x.yaml` under `x_handles` and point `X_LIST_URL` at the
List you create. The connected List may contain 310+ accounts while still
costing one browser run. A second X connector uses search with a 30-day
`since:` window for long interviews and CEO/leader conversations. A third
connector uses a 14-day `since:` window for hands-on posts from 18 technical
experts, including @poteto, @DrJimFan, @_jasonwei, @tri_dao and @jxnlco. A
fourth connector uses a 7-day window for short CEO/leader posts, so early
product hints and first-hand judgments do not wait for a full interview.

The `370+` target in the original product brief is a catalog target. It is
reached by adding more official feeds, WeChat bridge feeds, and X handles; it
does not mean firing 370 independent network requests every two hours.

Source health is stored in SQLite. A source is automatically skipped after
five consecutive failures. Fix the source or clear its failure count before
re-enabling it.
