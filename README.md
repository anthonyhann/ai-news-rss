# Po Radar · AI News RSS

**中文** | [English](README_EN.md)

[![CI](https://github.com/anthonyhann/ai-news-rss/actions/workflows/ci.yml/badge.svg)](https://github.com/anthonyhann/ai-news-rss/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.7.2-cd6f49.svg)](Cargo.toml)
[![Rust](https://img.shields.io/badge/Rust-1.98.1-orange.svg)](rust-toolchain.toml)
[![React](https://img.shields.io/badge/React-19-149eca.svg)](web/package.json)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)
[![Live](https://img.shields.io/badge/Live-Dashboard-d8ff65)](https://anthonyhann.github.io/ai-news-rss/)

Po Radar 是一个自托管的 AI 情报台，由原创陪伴角色 **Po** 担任主编。Rust 核心负责采集、去重、评分、简报和推送；React/Vite 负责可视化；SQLite 保存跨天状态。它不追求“给你更多链接”，而是把全网高信号信息压缩成一份可追溯、可行动、可双语阅读的每日简报。

> 第一次部署建议直接阅读 [配置 SOP](#配置-sop)，按顺序完成密钥、信源、验收和排障。

![Po Radar dashboard](docs/assets/dashboard.png)

## 0.7.2 简报重复内容修复

- **根因定位**：线上最近几份简报的 `model` 为 `mock-editor`，说明真实大模型没有成功生成，系统走了确定性降级模板；旧模板把同一个主题、角度和判断套给所有故事。另有两个独立问题：同一 URL 的重复 story 没有在 Top 选择层去重；Dwarkesh 的 YouTube channelId 错配到 DocoBase，非 AI 视频进入候选。
- **降级不再复制粘贴**：`mock_creator_pack`、`mock_taste_memo`、`mock_agenda_pack` 和 `plan_actions` 现在从当天标题、摘要和主题派生，逐故事生成不同的切口、证据、反证和行动实验。
- **前端兜底同样去重**：创作板、品味判断、主题雷达都会先按 URL 去重；旧归档中检测到重复角度时会用按当天故事生成的新兜底，而不是固定句子。
- **AI 判定修正**：`has_ai_signal` 改为词级匹配，`Britain` 不再因为包含 `ai` 被当成 AI 内容；Dwarkesh 频道已修正为 AI 访谈频道。
- **透明提示**：当简报仍由 `mock-editor` 生成时，页面会明确提示“大模型调用失败，当前使用降级模板”，避免误以为是真实主编效果。

对应 Git tag：`v0.7.2`。

## 0.7.1 云端切片候选修复

- **独立视频候选**：`daily_signals.json` 增加 `video_candidates`，当 Top 选题全是博客/新闻时，云端 worker 仍能拿到高信号 YouTube 视频并按高赞评论时间戳切片。
- **未重复下载**：同一条视频若已进入早报，不再重复生成单独候选；切片状态会写入 `storyboard.json`，失败也会记录原因而不阻断整份早报。

对应 Git tag：`v0.7.1`。

## 0.7.0 全 GitHub Actions 共振雷达与媒体工作台

- **双擎合并为全 Actions**：采集、评分、共振计算、早报切片、storyboard 和 artifact 上传都在 GitHub Actions 完成；Mac 不再是必需节点，本地脚本只作为调试备用。
- **跨平台共振评分**：`radar/config_sources.yaml` 配置 OpenAI、Anthropic、Google DeepMind、Nvidia、xAI、DeepSeek、Qwen、Agents、AI Coding、Inference 等实体；同一实体在 X、Reddit、Hacker News、GitHub、YouTube、Research、News、Polymarket 等不同渠道出现时，按跨渠道数量加分。
- **每日 `daily_signals.json`**：`ainews radar` 和每次 `export` 都会生成 daily_signals.json，字段包含 S/A/B/C 级别、最终爆款分、编辑分、优先级、共振标签、来源列表和 YouTube 链接；另有独立 `video_candidates`，避免 Top 选题全是文章时云端切片拿不到视频。
- **网页面板**：新增“爆款雷达”页面（`#/radar`），按 S/A/B/C 过滤，查看跨平台共振实体和 Top 选题。
- **云端媒体产物**：`.github/workflows/radar.yml` 每天北京时间 05:30 恢复 state、运行 `ainews radar`，再由 `media_worker/sync_and_fetch_media.py` 用 yt-dlp 抓评论、定位高赞时间戳、下载 12 秒片段并上传 artifact（保留 30 天）。
- **全部 Actions 的边界**：标准 hosted runner 没有 GPU，无法做数字人或 Remotion 级重型渲染；yt-dlp 也可能因 YouTube 登录/IP 限制失败。脚本会记录单条错误并继续产出早报和 storyboard；需要重型渲染时再接外部渲染服务或自托管 Runner。

对应 Git tag：`v0.7.0`。

## 0.6.4 CEO/技术领袖 X 动态

- **新增领袖日常动态源**：单独采集 @elonmusk、@sama、@sundarpichai、@satyanadella、@demishassabis、@AndrewYNg、@JeffDean、@karpathy、@ylecun、@drfeifei、@fchollet、@MarioNawfal 等 CEO/技术领袖的 X 短帖，不再只等长访谈。
- **更早捕捉一手信号**：7 天窗口、点赞过滤、独立搜索源，优先收集产品预告、技术判断、组织变化和公开争论；这类内容往往早于媒体报道。
- **新的优先级层**：CEO/领袖直接动态为 `priority=96`，低于完整长访谈 `100`，高于技术专家 `90` 和普通访谈 `82`；只有编辑分达到 60 的动态保留该优先级，避免 “Cool” 这类低信息短帖刷屏。
- **与深度内容互补**：短帖负责“早知道”，长访谈负责“看完整判断”，两者都会进入当日简报和创作板候选。

对应 Git tag：`v0.6.4`。

## 0.6.3 技术专家观察名单

- **新增技术专家重点观测**：加入“土豆姐”Lauren Tan（@poteto）、Jim Fan、Jason Wei、Tri Dao、Soumith Chintala、Chris Lattner、Nathan Lambert、Jason Liu、Harrison Chase 等 18 位一线技术专家。
- **独立采集源**：新增 `x-ai-technical-experts`，用 14 天窗口和 `min_likes` 过滤，直接从专家本人账号搜集工程实践、论文解读、Agent/推理/训练经验，不依赖媒体转述。
- **清晰分级**：专家直接技术帖为 `priority=90`，标记为“技术专家”；他们参与的 CEO/技术领袖长访谈仍按 `priority=100` 处理，并在网页、简报和通知中前置。

对应 Git tag：`v0.6.3`。

## 0.6.2 访谈优先级

- **一线访谈置顶**：CEO/技术领袖长访谈获得 `priority=100`，认可长访谈源为 `92`，普通访谈为 `82`；`score` 继续表示事实与编辑质量，不再被迫承担“谁先出现”的职责。
- **排序贯穿全链路**：首页信息流、每日简报候选、简报表单、通知和主题雷达都先按 `priority` 排序，再看分数；优质访谈即使分数略低，也会进入简报候选。
- **可识别标签**：网页和简报显示“CEO/领袖长访谈”“长访谈”等标签，避免把普通 X 动态误判成一手长访谈。
- **覆盖对象**：Elon Musk、Sam Altman、Dario Amodei、Demis Hassabis、Jensen Huang、Andrej Karpathy、Satya Nadella、Mario Nawfal 等领袖，以及 Lex Fridman、Dwarkesh、No Priors、Latent Space、All-In、20VC 等长访谈源。

对应 Git tag：`v0.6.2`。

## 0.6.1 稳定性修复

- **源目录收敛**：r/singularity、r/LLMDevs 因 Reddit 限流默认关闭；BG2 的 YouTube handle 暂不可解析，默认关闭；20VC 改用确认可用的 `@20VC`。
- **YouTube 登录校验**：`yt-dlp` 支持可选的 `YOUTUBE_COOKIES_B64`，配置后抓取字幕/评论；未配置时继续保留 RSS 标题与摘要，不阻塞整次运行。
- **发布验证**：CI、Deploy Pages 通过；真实 Collect 抓取 996 条、215 个 story，新增源单源失败被隔离。

对应 Git tag：`v0.6.1`。

## 0.6.0 更新

- **30 天主题雷达**：不再只按当天高分排序，而是优先收集 CEO/技术领袖的长访谈、播客、X 30 天搜索和 YouTube 长视频，再用 Reddit、HN、Polymarket、GitHub、arXiv 和新闻交叉验证，最后归纳一个方向、共识、分歧和对我们的影响。
- **品味判断落地**：每个主题产出 3 个内容下注，必须回答“问题是什么、为什么是现在、我们的独特角度、要补的实测/证据、适合形式、开头钩子、什么会推翻它”，并明确这一轮放弃什么。
- **访谈优先与可追溯**：新增 Lex Fridman、Dwarkesh、Latent Space、No Priors、a16z、Y Combinator、20VC、All-In、BG2 等长访谈源；YouTube 同步抓取时长、观看、评论样本和字幕，X 新增 30 天领袖搜索模式。
- **更全的信源面**：新增 Polymarket AI 市场、Techmeme、Yahoo Finance/Digg（通过 Google News 索引）、arXiv cs.LG / cs.CL，以及 Reddit r/singularity、r/LLMDevs；TikTok/Instagram 保留可选 RSS Bridge 入口。
- **新页面与日报**：网页简报新增“30 天主题雷达”和访谈信号；Markdown、飞书、企业微信、钉钉、Telegram、邮件同步展示主题、影响和内容下注。

对应 Git tag：`v0.6.0`。

## 0.5.0 更新

- **独立羊毛采集管线**：新增 25 个官方优惠目录，覆盖免费额度、学生计划、试用和开源许可；不再依赖当日 AI 新闻 Top 12。
- **独立 `deals` 表**：记录 provider、offer_type、状态、官方链接、截止时间、首次/最近出现、复检时间、优先级和校验错误，支持跨天去重与失效归档。
- **自动复检**：每天最多刷新两次（默认 12 小时间隔），检测 HTTP 404/410、页面失效文案、关键词缺失和配置截止时间；检查失败时隐藏内容，最近 72 小时内可保留上次有效状态。
- **新羊毛告警**：首次建库不刷屏；后续新增的 active 羊毛最多即时推送 3 条，其余进入早晚报。
- **羊毛雷达页面**：新增 `/deals` 视图，按免费额度、学生计划、试用、开源许可筛选，显示复检时间和合规边界；服务器新增 `GET /api/v1/deals`。
- **CLI**：新增 `ainews deals refresh` 与 `ainews deals list`，可单独验收目录、状态和过期逻辑。

对应 Git tag：`v0.5.0`。

## 0.4.1 修复

- **降级日报更可读**：模型限流或不可用时，确定性模板会清理 GitHub release 的 Markdown 标记、折叠多余空白、截断超长摘要，并把 `owner/repo: v0.30.0` 转成更易读的 `vllm v0.30.0`。
- **羊毛判定更严格**：普通“开源工具介绍”不再自动算作羊毛；必须命中免费额度、试用、折扣、学生/教育优惠或明确的 MIT/Apache/开源许可证信号。
- **线上同步**：修复同时写入 Markdown、网页、飞书、企业微信、钉钉、Telegram 与邮件模板。

对应 Git tag：`v0.4.1`。

## 0.4.0 更新

- **情报与羊毛板块**：每份简报新增最多 2 条“情报”和最多 4 条“羊毛”。情报写清事实、Po 的判断与来源可追溯状态；羊毛写清提供什么、谁可以领、截止时间、核验状态和合规边界。
- **日报同步去重**：情报已覆盖的头条不再重复出现，剩余内容合并为“更多信号”；情报保留“今天可以怎么用”，并同步写入 Markdown 正文。邮件、飞书、企业微信、钉钉和 Telegram 使用同一编辑顺序。
- **严格合规过滤**：只收录公开合法、能回到来源的免费额度、试用、折扣、学生/教育优惠、公测资格或开源许可。共享账号、共享 VIP、改区、绕过付费墙、破解、代充、批量注册等灰产路径一律排除。
- **宁缺毋滥**：没有足够可靠的情报或许可证明确的羊毛时，页面与推送显示诚实的空状态，不为了填栏目编造优惠。
- **全渠道同步**：网页、飞书、企业微信、钉钉、Telegram 和邮件都会展示情报/羊毛；模型返回可疑链接或灰产内容时，服务端会二次清洗并回退到规则生成。

## 0.3.0 更新

- **品味判断层**：结合 `品味判断力` 的方法，每天区分“值得下注 / 只做证据 / 今天不跟”，并给出要补的证据、可能推翻判断的条件和可迁移经验。
- **每日创作板**：从当日高分信号中提炼 3 个可直接开写的选题，每个选题包含开头钩子、独特角度、适合形式、可引用素材、反方提醒和原始链接。
- **普通人解读层**：简报统一回答“发生了什么、这跟你有什么关系、今天可以怎么用”，技术术语在首次出现时用日常语言解释。
- **更强的分发能力**：创作板和解读层同时进入网页、飞书、企业微信、钉钉、Telegram 和邮件；邮件为单封中英合并版。
- **日报容错**：模型请求超时时间与重试次数可配置；行动建议或简报生成失败时自动降级为确定性模板，避免整天断更。
- **降级也有差异**：模型不可用时，创作板仍会按声音克隆、推理基础设施、开源升级、论文评测、价格变化和 Agent 工作流等类型生成不同角度。
- **Pages 可靠部署**：推送到 `main` 后自动从 `state` 分支物化全部简报并部署，部署前会等待 Pages artifact 可见。

## 陪伴角色 Po

![Po, the companion editor](docs/assets/po.png)

Po 采用项目提供的 IP 设定图：柑橘橙绒毛、奶油色脸和肚皮、珊瑚色耳内与脚掌，头顶还有一片叶子。圆润体量和极简豆豆眼承接奶龙式的 Q 感，也用“陪伴小伙伴”的亲和气质呼应天线宝宝小波的灵感。状态栏与信息流使用脸部特写，首页和简报使用全身像，以呼吸、轻浮和柔和阴影保持生命感。

### 软绒柑橘视觉系统

- **奶油燕麦 `#F7F1E8`**：页面画布与呼吸留白。
- **柑橘橙 `#F19A4B`**：Po、主强调与重要 CTA。
- **奶油白 `#F8E8CA`**：脸部、肚皮、卡片与正文阅读区。
- **珊瑚红 `#D96849`**：脚掌、链接、提醒与分数。
- **叶片绿 `#8A9A4B`**：信源健康、社区信号和次级状态。

动效只保留四种：角色 6 秒呼吸、6.5 秒轻浮、状态胶囊 210ms 展开、卡片 320ms 柔和进入。避免蓝紫渐变、强发光和大面积高饱和色，让工具保持可信度，同时保留绒毛玩具的温度。

## 为什么做这个项目

AI 信息散落在实验室博客、X、YouTube、Reddit、Hacker News、GitHub、Telegram、微信公众号 RSS 桥和 Newsletter 里。普通聚合器通常停在“这里还有更多链接”，Po Radar 增加了一层编辑判断：

- **先做确定性处理**：URL 规范化、内容哈希、64 位 SimHash，先清掉明显重复和近重复。
- **再做模型事件合并**：由模型判断 `same_event`、`follow_up`、`different_event`，避免把同一发布拆成多条。
- **主编评分**：相关性、影响力、新颖度、可信度、社区热度、可行动性共同形成 0–100 分。
- **双语简报**：标题、摘要和每日简报同时生成中文与英文版本。
- **创作灵感**：每条高信号信息提炼可写角度、钩子、形式、证据和反方提醒，直接服务 AI 博主与内容创作者。
- **输出行动**：用 Tree-of-Thoughts 生成今日 Top 1 行动、两个实验和一个观察项。
- **状态可迁移**：SQLite 既能本地运行，也能在 Docker 里运行，还能通过 GitHub Actions 的 `state` 分支保存。

## 功能

| 模块 | 已实现 |
|---|---|
| 信源 | RSS/Atom、Techmeme、Yahoo Finance/Digg（Google News 索引）、Hacker News、Reddit、GitHub Releases、OSS Insight、Telegram、YouTube（字幕+评论）、arXiv、Polymarket、微信公众号 RSS 桥、X List + 30 天领袖搜索 + 技术专家搜索 + 7 天领袖动态；TikTok/Instagram 可选 RSS Bridge |
| 去重 | 规范化 URL、SHA-256 内容哈希、SimHash 分桶、标题 Jaccard、模型事件合并 |
| 评分 | 0–100 编辑评分，含非 AI、传言、无原文链接、过期内容的硬上限 |
| 简报 | 面向普通 AI 用户的中英双语解读 + 每日创作板：发生了什么、跟你有什么关系、今天可以怎么用；每个选题附钩子、独特角度、适合形式、可引用素材和反方提醒 |
| 情报/羊毛 | 每日最多 2 条情报和 4 条公开合法优惠；独立官方目录、自动复检、过期隐藏、跨天去重与新羊毛告警；标注资格、截止时间、复检时间和合规边界 |
| 品味 | 按“什么值得下注、什么只能当证据、什么应该放弃”做每日判断，区分事实与判断，并沉淀可迁移经验 |
| 主题雷达 | 以 30 天为窗口，综合访谈、社区、预测市场和研究信号，输出一个主题、共识/分歧、对我们的影响和 3 个可执行内容下注 |
| 爆款雷达 | 跨平台实体共振评分，输出 S/A/B/C 选题与 `daily_signals.json`；全 Actions 云端 yt-dlp 评论定位、12 秒切片、早报与 storyboard artifact |
| 容错 | 模型超时/重试可配置，Digest 失败时自动降级生成；创作板按新闻类型生成差异化角度 |
| 行动 | 思维树生成 3–5 个候选行动，按影响、可行性、见效速度、置信度选择；候选评分在简报中公开可见 |
| 告警 | ≥90 分、置信度 ≥0.80、24 小时故事去重，支持实质性更新 |
| 推送 | 企业微信、飞书、钉钉、Telegram、邮件、网页发布 |
| Web | 今日雷达、爆款雷达、每日简报、羊毛雷达、信源健康、高分告警、归档、方法页；羊毛支持类型筛选与复检时间，简报/归档按语言去重、搜索、收藏、深浅色 |
| 部署 | GitHub Actions + Pages、本地 CLI、Docker/Compose、axum API |
| 浏览器 | Actions/服务器用 Playwright worker；本机已登录浏览器用 ego-lite |

### 思维树行动建议

每日简报不只给结论，还会保留候选行动与四维评分摘要。系统选择一个主行动、两个可逆实验和一个观察项，每条建议都能回到证据链接；界面只展示可审计的评分摘要，不暴露隐藏推理。

![Po Radar action plan](docs/assets/action-plan.png)

### 30 天主题雷达

它不是“过去 30 天新闻排行榜”，而是一条编辑判断：先看第一手长访谈和领袖原话，再用社区争论、预测市场概率、GitHub/arXiv 和产品发布检查这句话能否落地。最终只保留一个主题，输出共识、分歧、对我们的影响，以及 3 个需要个人考场才能成立的内容题。

每个内容题都要求同时写出：问题、判断、为什么是现在、我们的角度、要补的证据、形式、开头钩子、可能推翻它的反例和来源链接。访谈原话只能当证据，不能替代自己的实测和取舍。

### 情报与羊毛

“情报”不是另一份新闻摘要：它只从已采集的故事中提炼事实、对普通人的判断和来源状态，并明确哪些数字仍要回原文核对。

“羊毛”只接受公开、合法、来源可追溯的免费额度、试用、折扣、学生/教育优惠、公测资格或开源许可。每条都必须写清资格、截止时间、核验状态和合规边界；共享账号、共享 VIP、改区、绕过付费墙、破解、代充、批量注册、利用试用漏洞等路径不会进入简报。没有合格线索时显示空状态，不用可疑优惠凑数。

羊毛不是从新闻 Top 12 临时抽取，而是由 `config/deals/official.yaml` 的官方目录独立驱动。刷新任务会请求官方页面，检测 404/410、失效文案、关键词和配置截止时间，再写入 SQLite `deals` 表；只有 `active`、未过期且最近复检通过的条目才会进入简报、网页和推送。

## 信源覆盖

种子目录包含 **131 个逻辑信源**：

- 67 个 RSS/Atom：AI 实验室、公司、研究者、开发者工具、媒体，以及 Techmeme、Yahoo Finance/Digg 的 Google News 检索入口。
- 20 个微信公众号 RSS 桥接源。
- 14 个 YouTube 频道：访谈、播客和 AI 评论频道（BG2 待 handle 修复，默认关闭）。
- 13 个 Reddit 子版（r/singularity、r/LLMDevs 因 Reddit 限流默认关闭）。
- 2 个公开 Telegram 频道。
- 3 个 GitHub Release feed。
- Hacker News、OSS Insight、Polymarket AI 市场、arXiv cs.AI / cs.LG / cs.CL。
- 4 个 X 连接器：XBuilder List + 30 天领袖访谈搜索 + 14 天技术专家搜索 + 7 天 CEO/领袖动态搜索。
- 2 个可选 TikTok/Instagram RSS Bridge（默认关闭，需自建桥接）。
- 另有 25 个官方羊毛目录：云免费额度、学生计划、AI API 免费层、向量数据库免费层和开源许可。

X 的 List 连接器抓取的是一个 List，而不是一个账号一个请求。把目标 AI Builder 的 handles 放在 `config/sources/x.yaml`，将 `X_LIST_URL` 指向你创建的 X List 即可。一个 List 可以放入 300+ 个账号，但仍然只消耗一次浏览器采集。第二个连接器使用 X 搜索的 30 天 `since:` 窗口寻找 CEO/技术领袖的长访谈与对话；第三个连接器使用 14 天窗口重点观测 18 位一线技术专家；第四个连接器用 7 天窗口捕捉 CEO/技术领袖的日常短帖和一手信号。

原产品目标是 **370+ 信源**。这是一个目录目标：随着需要增加更多官方 feed、微信桥和 X handles。它不代表每两小时真的发起 370 个独立网络请求。

TikTok 和 Instagram 没有稳定的公开 RSS。`config/sources/social.yaml` 中的入口默认关闭；配置自建桥接（`TIKTOK_RSS_BASE` / `INSTAGRAM_RSS_BASE`）后再启用。

YouTube 字幕和评论依赖 `yt-dlp`。GitHub Runner 遇到登录/机器人校验时，把浏览器导出的 Netscape Cookie 做 Base64 后写入 `YOUTUBE_COOKIES_B64` Secret；未配置时仍保留 YouTube RSS 标题和简介，不会阻塞采集。

## 架构

```text
News Sources
  RSS / Techmeme / Yahoo Finance / Digg / HN / Reddit / GitHub / OSS Insight
  Polymarket / Telegram / YouTube (字幕+评论) / arXiv / WeChat / X List + 30d search + leader posts
        │
        ▼
Stage 1：URL + 内容哈希 + SimHash + 标题 Jaccard
        │
        ▼
Stage 2：模型事件合并（same_event / follow_up / different_event）
        │
        ▼
Score：0–100 编辑评分 + 确定性硬上限
        │
        ├── ≥60 分 → 进入双语简报候选
        └── ≥90 分且置信度 ≥0.80 → 即时告警
        │
        ▼
Editor model → 人话解读 + 每日创作板 + 品味判断 + 情报/羊毛 + 思维树行动建议
        │
30-day interview/community/market synthesis → 主题雷达 + 3 个内容下注
        │
        ├── 模型超时/可疑内容 → 确定性降级简报、合规过滤与差异化创作板
        └── 正常完成 → 真实模型双语简报
        │
        ▼
SQLite → 静态 JSON / Pages / axum API / 企业微信 / 飞书 / 钉钉 / Telegram / 邮件

Official Deals Catalog (25 sources)
        │
        ▼
HTTP 复检 → 404/410、失效文案、关键词、截止时间
        │
        ▼
SQLite deals（active / expired / needs_verification）
        │
        └── active deals → 简报 / 羊毛告警 / Deals 页面 / GET /api/v1/deals
```

主要目录：

- `src/sources/`：各来源连接器和统一 RawItem。
- `src/dedup.rs`：URL 规范化、分词、SimHash、Jaccard。
- `src/browser.rs`：Playwright / ego-lite X provider。
- `src/llm/`：OpenAI-compatible provider、mock provider、提示词契约。
- `src/pipeline/`：采集、评分、简报、告警、导出。
- `src/deals/`：官方羊毛目录加载、HTTP 复检、状态判定和新羊毛告警。
- `src/store/`：SQLite schema、查询、信源健康、合并状态。
- `web/`：React/Vite 仪表盘。
- `browser-worker/playwright-x.mjs`：无头 X List worker。

## 快速开始

环境要求：Rust 1.98.1+、Node.js 24+、pnpm 11+；Docker 可选。

```bash
cp .env.example .env

# 用 fixture 跑完整链路，不需要网络和 API Key
cargo run -- run --fixtures --slot morning

# 构建并预览网页
pnpm --dir web install
pnpm --dir web build
pnpm --dir web preview

# 本地 API + 静态站
cargo run -- serve
```

访问：

- `http://127.0.0.1:4173/`：Vite preview。
- `http://127.0.0.1:8080/`：axum server。

常用命令：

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
cargo run -- radar
```

## 配置 SOP

目标：从空仓库开始，完成本地可运行、真实模型可用、X 可采集、飞书可推送、GitHub Actions 可部署。建议严格按顺序执行。

### 0. 配置文件地图

| 文件或目录 | 作用 | 是否提交 |
|---|---|---|
| `.env.example` | 所有密钥名称的模板 | 提交，不能填真实值 |
| `.env` | 本地真实密钥，CLI 启动时自动加载 | 不提交，已被 Git 忽略 |
| `config/app.toml` | 时区、模型预算、评分阈值、推送开关、浏览器参数 | 提交 |
| `config/sources/*.yaml` | 信源目录；按 RSS、社区、YouTube、微信、X 分类 | 提交 |
| `config/deals/official.yaml` | 官方羊毛目录；免费额度、学生计划、试用、开源许可 | 提交 |
| `config/prompts/*.md` | 评分、去重、主编、双语、行动建议提示词 | 提交 |
| `radar/config_sources.yaml` | 跨平台实体共振、时间窗口和 Top N 配置 | 提交 |
| `.github/workflows/*.yml` | 采集、羊毛刷新、简报、Pages 和 CI 调度 | 提交 |

`.env`、`.env.*`、`cookies.json`、`storage-state*.json`、`*.pem`、`*.key` 已被 `.gitignore` 排除。GitHub Secrets 以加密形式保存在 GitHub，不会进入仓库或 Pages 静态文件。

### 1. 首次初始化

```bash
cp .env.example .env
chmod 600 .env
pnpm --dir web install
pnpm --dir browser-worker install
cargo run -- doctor
```

`doctor` 应显示 Node、Playwright worker、`yt-dlp` 可用，并列出信源数量。刚初始化时 `llm.configured=false` 是正常的，配置下文的 `LLM_API_KEY` 后会变为 `true`。

### 2. 配置 LLM

编辑 `.env`：

```dotenv
LLM_BASE_URL=https://api.deepseek.com/v1
LLM_API_KEY=sk-YOUR_KEY
LLM_SCORING_MODEL=deepseek-chat
LLM_EDITOR_MODEL=deepseek-chat
```

获取 `LLM_API_KEY`：登录 [DeepSeek 开放平台](https://platform.deepseek.com/api_keys) → 创建 API Key → 复制 `sk-...`。项目不绑定厂商，也可以换用任意 OpenAI-compatible 接口，只要同时修改 `LLM_BASE_URL` 和两个模型名。

ARK Agent Plan 的 OpenAI-compatible 数据面是 `https://ark.cn-beijing.volces.com/api/plan/v3`；直接使用 `/api/plan` 会返回 404，使用普通 `/api/v3` 会返回 401。

如果使用 GitHub-hosted Runner，请确认 Runner 所在网络能访问 ARK 中国区域端点；无法访问时运行会降级为 mock scorer。需要稳定真实模型时，使用自托管 Runner 或可访问的 OpenAI-compatible 网关。

验证：

```bash
cargo run -- doctor | jq '.llm'
```

看到 `"configured": true` 即配置成功。没有 `LLM_API_KEY` 时，采集仍会运行，但评分和简报使用 `mock-editor`，不能当作生产结果。

可在 `config/app.toml` 的 `[ai]` 调整成本：`max_items_per_run`、`max_editor_items`、`max_tokens_per_run` 和 `temperature`。建议先用默认值跑通，再根据 token 账单收紧。

`request_timeout_seconds` 和 `request_attempts` 控制模型请求的耐心程度。日报生成失败时会自动降级为确定性模板并继续写出静态数据，避免单个模型超时导致整天断更。

### 3. 配置 X 采集

1. 在 X 的 **Lists** 中新建或打开目标 AI Builder 列表，把需要追踪的账号加入列表。
2. 复制列表 URL，例如 `https://x.com/i/lists/1234567890123456789`。
3. 用有权限访问该列表的账号登录 `x.com`。
4. 打开浏览器开发者工具 → Application → Storage → Cookies → `https://x.com`，复制 `auth_token` 和 `ct0`。
5. 在 `.env` 中填写：

```dotenv
X_LIST_URL=https://x.com/i/lists/1234567890123456789
TWITTER_AUTH_TOKEN=YOUR_AUTH_TOKEN
TWITTER_CT0=YOUR_CT0
TWITTER_PROXY=
```

私有列表必须使用同一账号的 Cookie；Cookie 失效后会报 `X browser session is not logged in`。如需代理，填写 `TWITTER_PROXY`。不建议把 Cookie 交给第三方，也不要提交到仓库。

验证：

```bash
cargo run -- collect --only x-ai-builders
cargo run -- sources check
```

X 单源失败只会记录健康状态，不会阻断 RSS/HN/Reddit/GitHub。可在 `config/app.toml` 的 `[browser]` 调整 `max_scrolls`、`scroll_delay_ms`、`timeout_ms`；不要盲目增大，以免触发风控。

如果账号没有现成的 X List，也可以把 `X_LIST_URL` 设为 `https://x.com/home`，worker 会采集该登录账号的首页时间线，再由 AI 评分层过滤非 AI 内容。

`TWITTER_PROXY` 应只在本地需要代理时填写；不要把 `127.0.0.1:7890` 这类本机地址配置成 GitHub Actions Secret，Runner 无法访问它。

GitHub-hosted Runner 的出口 IP 与 Easel 本机不同，X 可能拒绝该会话。若 Actions 返回 `X browser session is not logged in`，请使用自托管 Runner、目标网络可达的代理或官方 X API；Easel 登录态可直接用于本机运行。

### 4. 配置飞书推送

1. 进入飞书目标群 → 设置 → 群机器人 → 添加自定义机器人。
2. 复制 Webhook，例如 `https://open.feishu.cn/open-apis/bot/v2/hook/YOUR_HOOK`。
3. 当前适配器不发送签名。安全设置请选择“自定义关键词”或 IP 白名单；推荐关键词填 `AI`，因为高分提醒和简报正文都包含该词。
4. 写入 `.env`：

```dotenv
FEISHU_WEBHOOK_URL=https://open.feishu.cn/open-apis/bot/v2/hook/YOUR_HOOK
PUBLIC_SITE_URL=https://anthonyhann.github.io/ai-news-rss
```

`config/app.toml` 已设置 `[delivery.feishu] enabled = true`。启用其他渠道时，分别设置对应 `enabled = true` 并配置 `.env` 中的 URL、Token 或 SMTP 参数。

简报统一采用 **A · Po 晨读信**：60 秒摘要 → 情报/羊毛 → 今日头条/更多信号 → ToT 今日行动 → 完整简报入口。情报已覆盖的头条会自动去重，不会在“今日头条”重复出现；剩余信号合并为“更多信号”。飞书发送交互卡片，企业微信/钉钉发送 Markdown，Telegram 发送 HTML，邮件发送中英合并在同一封的 600px 响应式 HTML。`PUBLIC_SITE_URL` 用于生成卡片与邮件里的“看完整简报”链接；Actions 中可用仓库变量覆盖，未设置时回落到本项目 Pages 地址。

可选连通性测试：

```bash
set -a; . ./.env; set +a
curl -fsS -X POST "$FEISHU_WEBHOOK_URL" \
  -H 'Content-Type: application/json' \
  -d '{"msg_type":"text","content":{"text":"AI Po Radar 配置测试"}}'
```

### 5. 同步 GitHub Actions Secrets

不要把真实值写进 workflow YAML。使用 GitHub CLI，命令会交互式提示输入值：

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

检查名称（只显示名称和时间，不显示值）：

```bash
gh secret list --repo anthonyhann/ai-news-rss
```

`TWITTER_PROXY` 只写入本机 `.env`。GitHub-hosted Runner 无法访问 `127.0.0.1` 代理；需要代理时请使用自托管 Runner 或指向 Runner 可访问的代理地址。

### 6. 配置信源、阈值与提示词

新增信源时，在 `config/sources/` 对应 YAML 中加入唯一 `id`：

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

`tier` 越小可信度越高；暂时不用的信源设 `enabled: false`，不要删除目录。连续失败 5 次的信源会自动跳过，修复后用以下命令清除失败计数：

```bash
cargo run -- sources reset example-ai-blog
```

编辑阈值在 `config/app.toml` 的 `[pipeline]`：

- `digest_score`：进入简报的最低分，默认 60。
- `alert_score` / `alert_confidence`：即时提醒阈值，默认 90 / 0.80。
- `max_alerts_per_run`：单次最多提醒数，默认 3。
- `dedup_days`、`simhash_hamming`、`title_jaccard`：跨天去重严格度。
- `languages`：简报语言列表。

提示词在 `config/prompts/`。修改 `score.md`、`dedup.md`、`brief.md`、`agenda.md`、`opportunities.md` 或 `action.md` 会影响下一次模型调用；建议先在 fixture 或单源采集中验证，再跑全量。`agenda.md` 规定必须优先使用一手访谈、事实先过关、区分共识与分歧，并输出可执行的内容下注；`opportunities.md` 明确禁止共享账号、改区、绕过付费墙、代充、批量注册等灰产路径，并要求没有可靠线索时返回空数组。

羊毛配置在 `config/app.toml` 的 `[deals]`：

- `catalog_file`：官方目录路径，默认 `config/deals/official.yaml`。
- `refresh_hours`：最短复检间隔，默认 12 小时。
- `max_deals`：每份简报最多展示条数，默认 4。
- `max_alerts_per_refresh`：单次刷新最多即时告警条数，默认 3；首次建库不会批量推送。
- `revalidate_after_days`：超过该天数的复检结果不再展示，默认 7 天。

### 7. 启动与验收

按以下顺序验证，避免一上来就消耗完整模型预算：

```bash
# 1. 依赖与配置
cargo run -- doctor
cargo run -- sources count
cargo run -- sources check

# 2. 单源网络采集
cargo run -- collect --only openai-blog

# 3. 全量采集 + 评分
cargo run -- run --no-brief

# 4. 生成简报和行动建议
cargo run -- brief --slot morning

# 5. 导出静态数据并预览
cargo run -- export
pnpm --dir web build
pnpm --dir web preview
```

检查 `web/public/data/latest.json` 和 `actions.json` 是否包含 `action_plan`、简报和来源链接。GitHub Actions 调试时使用 `workflow_dispatch`，先看 Collect 日志，再触发 Digest，最后检查 Pages 页面。

### 8. 故障排查

| 现象 | 原因 | 处理 |
|---|---|---|
| `configured=false` 或输出 `mock-editor` | 未设置 `LLM_API_KEY`，或端点/模型为空 | 填写 `.env` 后运行 `doctor` |
| `X browser session is not logged in` | Cookie 过期或账号无权访问私有列表 | 重新获取 `auth_token` / `ct0` |
| X 源健康检查失败但其他源正常 | X 单源被隔离 | 检查 List URL、Cookie、代理 |
| 飞书无消息 | Webhook 缺失、关键词/签名不匹配 | 检查 `FEISHU_WEBHOOK_URL` 和机器人安全设置 |
| 没有简报 | 没有条目达到 `digest_score`，或未配置模型 | 查看运行统计和评分日志 |
| 信源被自动停用 | 连续失败 5 次 | 修复来源后执行 `sources reset` |
| Actions 无法写 `state` 分支 | workflow 权限不足或 state 分支保护 | 检查 `contents: write` 和分支规则 |
| 本地改了 `.env` 不生效 | 不在仓库根目录启动，或变量为空 | 在项目根目录重启命令 |

### 9. 安全规则

- 只把真实值放在 `.env` 或 GitHub Secrets，不写进 README、issue、日志和截图。
- 提交前检查 `git status` 和 `git diff`，确认没有 `.env`、Cookie、Webhook 或 API Key。
- 不要复用个人主账号 Cookie；优先使用专用账号或官方 API。
- 定期轮换 `LLM_API_KEY`、X Cookie、飞书 Webhook 和 SMTP 密码。
- 怀疑泄露时立即撤销旧密钥，再重新设置 Secret。

## 信源目录

信源文件在 `config/sources/`：

- `official.yaml`：实验室、AI 公司、研究机构、开发工具和媒体。
- `community.yaml`：Hacker News、Reddit、GitHub Releases、OSS Insight、Telegram。
- `youtube.yaml`：AI 频道和可选字幕采集。
- `wechat.yaml`：微信公众号 RSS 桥。
- `x.yaml`：X List 地址和种子 handles。

每个信源保留唯一 `id`。私密 URL 用 `${ENV_VAR}`，不要把密钥提交到仓库。

微信公众号没有稳定的直接公开接口。本项目只消费你自建的 RSS 桥（WeRSS、wechat2rss 等）。`WECHAT_RSS_BASE` 未配置时，这些信源会出现在健康检查失败列表，但不会阻塞其他来源。

## X：Playwright / ego-lite

### Playwright

```bash
pnpm --dir browser-worker install
pnpm --dir browser-worker exec playwright install chromium
```

在 `.env` 中设置 `X_LIST_URL`、`TWITTER_AUTH_TOKEN`、`TWITTER_CT0`，以及可选的 `TWITTER_PROXY`。worker 会注入 X cookies，也支持 Playwright `storageState` 或持久化 profile。这是 GitHub Actions 和服务器使用的路径。

### ego-lite

在本机已有登录态时：

```bash
ego-browser skill
EGO_BROWSER_ENABLED=1 cargo run -- collect
```

`provider = "auto"` 会在 `ego-browser` 存在且 `EGO_BROWSER_ENABLED=1` 时走 ego-lite，否则走 Playwright。ego-lite 使用你本机的浏览器登录态，不进入 GitHub Actions。

### 重要提醒

X 的自动化规则和风控会变化。生产环境建议使用专用小号或付费 API。X 采集失败会被隔离为单源健康失败，不会阻断 RSS/HN/Reddit/GitHub 的采集。

## GitHub Actions

- `.github/workflows/ci.yml`：fmt、clippy、test、前端构建、worker 语法检查。
- `.github/workflows/deploy.yml`：代码推送到 `main` 后从 `state` 分支恢复 SQLite，重新物化全部简报 JSON 并部署 Pages。
- `.github/workflows/collect.yml`：每 2 小时采集 + 评分，然后构建并部署静态站。
- `.github/workflows/deals.yml`：北京时间 08:05 / 20:05 独立刷新官方羊毛目录、复检状态并发送新羊毛告警，再保存 `state` 分支。
- `.github/workflows/digest.yml`：北京时间 08:20 / 20:20 生成中英双语简报、行动建议和每日创作板；模型超时会降级并继续部署。
- `.github/workflows/radar.yml`：北京时间 05:30 生成跨平台共振雷达，运行云端 yt-dlp 评论/切片 worker，并上传 `po-radar-media-YYYYMMDD` artifact。

手动做单源 Smoke Test（例如只验证 X）：

```bash
gh workflow run collect.yml --repo anthonyhann/ai-news-rss -f only=x-ai-builders
```

触发每日爆款雷达与切片（全部在 GitHub Actions 完成）：

```bash
gh workflow run radar.yml --repo anthonyhann/ai-news-rss -f clip_limit=5
```

下载最近一次媒体产物：

```bash
gh run download --repo anthonyhann/ai-news-rss --pattern 'po-radar-media-*'
```

`daily_signals.json` 也会发布到 Pages 的 `/data/daily_signals.json`，并随 SQLite 一起写入 `state` 分支；网页的“爆款雷达”页读取同一个 JSON。标准 GitHub-hosted runner 只负责聚合和轻量切片；GPU 数字人、Remotion 成片或大文件转码仍应接独立渲染服务或自托管 Runner。

工作流使用 **单提交 `state` 分支**保存 SQLite，避免主分支和历史仓库膨胀。公开仓库的 GitHub-hosted runner 分钟免费，但 LLM 调用、X/Playwright 代理和 YouTube 网络仍可能产生费用。

所需 Secrets 见 `.env.example` 和各 workflow 文件。永远不要提交 `.env`、`cookies.json`、`data/` 或 `web/public/data/`。

Secrets 的获取、写入和验收步骤统一见上方 **配置 SOP**。所有真实值只放在 `.env` 或 GitHub Secrets；仓库只保留无密钥的 `.env.example`。

## Docker

```bash
docker compose up -d --build
```

运行镜像基于官方 Playwright image，保留 X 自动化和 `yt-dlp` 能力。SQLite 保存在 `data/` volume，仪表盘由 `ainews serve` 提供，API 除可选 admin trigger 外均为只读。

## 评分与编辑规则

100 分制：

- AI 相关性：30
- 影响力：25
- 新颖度：15
- 来源可信度：15
- 社区热度：10
- 可行动性：5

硬上限：

- 非 AI 主题：59
- 未验证传言：69
- 无原始链接：50
- 重复或超过 7 天：30
- KOL/媒体转述官方发布：89

即时告警要求 ≥90 分且置信度 ≥0.80。同一 story 24 小时内默认不重复告警，除非分数发生实质性变化。简报只保留高信号内容并引用原文；站点不转载全文或完整字幕。

## 目录结构

```text
src/                 Rust pipeline、sources、LLM、store、server
radar/               共振评分配置（实体、窗口、Top N）
media_worker/        Actions 云端评论抓取、切片与早报 worker
web/                 React/Vite 仪表盘
browser-worker/      Playwright X List worker
config/sources/      YAML 信源目录
config/profiles/     编辑 profile 和权重
config/prompts/      评分、简报、去重、情报/羊毛、行动提示词
migrations/          SQLite schema
tests/fixtures/      确定性 fixture 数据
scripts/             Actions state restore/save
.github/workflows/   CI、采集、羊毛刷新、简报
Dockerfile           Playwright server image
```

## 测试

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
pnpm --dir web build
pnpm --dir browser-worker exec node --check playwright-x.mjs
python3 -m unittest discover -s tests -p 'test_*.py'
docker build --check .
```

Fixture 链路是确定性的：8 条原始信息去重后得到 7 个 story，最高分 93，生成 4 份中英双语简报；`opportunity_pack` 会随简报 JSON 输出。羊毛测试覆盖 URL 安全性、截止日期解析、重复写入、过期隐藏和目录移除后的归档。

## 贡献

请阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 和 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。新增信源优先通过 YAML 完成；修改连接器时请补充 fixture；不要把密钥提交到仓库。

## 安全

不要用公开 issue 报告密钥或可利用漏洞。请阅读 [SECURITY.md](SECURITY.md)。

## License

MIT，详见 [LICENSE](LICENSE)。
