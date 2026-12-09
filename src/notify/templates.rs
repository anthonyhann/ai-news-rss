use std::collections::HashSet;

use serde_json::{Value, json};

use crate::models::{ActionOption, Brief, CreatorAngle, TopSignal};

pub fn digest_subject(brief: &Brief) -> String {
    format!("Po Radar · {} · {}", slot_label(brief), brief.date)
}

pub fn feishu_digest_card(brief: &Brief) -> Value {
    let signals = signals(brief);
    let opportunity_ids = opportunity_intel_story_ids(brief);
    let has_intel = !opportunity_ids.is_empty();
    let remaining = signals_excluding(&signals, &opportunity_ids);
    let lead = if has_intel {
        None
    } else {
        signals.first().copied()
    };
    let quick = if has_intel {
        remaining.iter().take(3).copied().collect::<Vec<_>>()
    } else {
        signals.iter().skip(1).take(2).copied().collect::<Vec<_>>()
    };
    let quick_start = if has_intel { 1 } else { 2 };
    let summary = executive_summary(brief, &signals);
    let brief_url = public_brief_url();

    let mut elements = vec![
        json!({
            "tag": "markdown",
            "content": format!(
                "**{}** {}\n\n{}",
                greeting(brief),
                intro(brief, signals.len()),
                sources_line(brief)
            )
        }),
        json!({"tag": "hr"}),
        json!({
            "tag": "markdown",
            "content": format!("**{}**\n{}", section_label(brief, "60 秒版", "60-SECOND BRIEF"), summary)
        }),
    ];

    if let Some(agenda) = agenda_markdown(brief) {
        elements.push(json!({"tag": "hr"}));
        elements.push(json!({"tag": "markdown", "content": agenda}));
    }

    if let Some(opportunity) = opportunity_markdown(brief) {
        elements.push(json!({"tag": "hr"}));
        elements.push(json!({"tag": "markdown", "content": opportunity}));
    }

    if let Some(item) = lead {
        elements.push(json!({"tag": "hr"}));
        let tip_line = if user_tip(item, brief).is_empty() {
            String::new()
        } else {
            format!(
                "\n\n**{}** {}",
                section_label(brief, "今天可以怎么用", "TRY IT TODAY"),
                user_tip(item, brief)
            )
        };
        elements.push(json!({
            "tag": "markdown",
            "content": format!(
                "**{}**\n### [{}]({}) · **{:.0} {}**\n\n{}\n\n**{}** {}{}",
                section_label(brief, "今日头条", "TODAY'S LEAD"),
                title(item, brief),
                item.url,
                item.score,
                score_unit(brief),
                summary_text(item, brief),
                section_label(brief, "这跟你有什么关系", "WHAT THIS MEANS FOR YOU"),
                why(item, brief),
                tip_line
            )
        }));
    }

    if !quick.is_empty() {
        let rows = quick
            .iter()
            .enumerate()
            .map(|(index, item)| {
                format!(
                    "{:02} · [{}]({}) · **{:.0}**",
                    index + quick_start,
                    title(item, brief),
                    item.url,
                    item.score
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        elements.push(json!({
            "tag": "markdown",
            "content": format!(
                "**{}**\n{}",
                if has_intel {
                    section_label(brief, "更多信号", "MORE SIGNALS")
                } else {
                    section_label(brief, "再看两条", "TWO MORE")
                },
                rows
            )
        }));
    }

    if let Some(pack) = &brief.creator_pack {
        let angles = pack
            .angles
            .iter()
            .take(2)
            .enumerate()
            .map(|(index, angle)| {
                format!(
                    "{}. [{}]({})\n   - {}: {}\n   - {}: {}\n   - {}: {}",
                    index + 1,
                    creator_title(angle, brief),
                    angle.source_url,
                    section_label(brief, "开头钩子", "HOOK"),
                    creator_hook(angle, brief),
                    section_label(brief, "你的角度", "ANGLE"),
                    creator_angle(angle, brief),
                    section_label(brief, "适合形式", "FORMAT"),
                    creator_format(angle, brief)
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        if !angles.is_empty() {
            elements.push(json!({"tag": "hr"}));
            elements.push(json!({
                "tag": "markdown",
                "content": format!(
                    "**{}**\n{}",
                    section_label(brief, "今日可以写", "WHAT TO WRITE TODAY"),
                    angles
                )
            }));
        }
    }

    if let Some(taste) = taste_markdown(brief) {
        elements.push(json!({"tag": "hr"}));
        elements.push(json!({"tag": "markdown", "content": taste}));
    }

    if let Some(plan) = &brief.action_plan {
        if let Some(action) = &plan.top_action {
            let experiments = plan
                .experiments
                .iter()
                .take(2)
                .map(|experiment| format!("↳ {}", action_title(experiment, brief)))
                .collect::<Vec<_>>()
                .join("\n");
            elements.push(json!({"tag": "hr"}));
            elements.push(json!({
                "tag": "markdown",
                "content": format!(
                    "**{} · ToT**\n### {}\n{}\n\n{}\n\n`{}`",
                    section_label(brief, "今天可以做什么", "TODAY'S MOVE"),
                    action_title(action, brief),
                    action_why(action, brief),
                    experiments,
                    action_metrics(brief, action)
                )
            }));
        }
    }

    if let Some(url) = brief_url {
        let button_url = url.clone();
        let fallback_url = url.clone();
        elements.push(json!({
            "tag": "button",
            "text": {"tag": "plain_text", "content": section_label(brief, "看完整简报", "Open full brief")},
            "type": "primary",
            "behaviors": [{
                "type": "open_url",
                "default_url": button_url,
                "pc_url": url,
                "ios_url": url,
                "android_url": url
            }]
        }));
        elements.push(json!({
            "tag": "markdown",
            "content": format!(
                "{} {fallback_url}",
                section_label(
                    brief,
                    "按钮无法打开时，请复制此链接：",
                    "If the button does not open, copy this link:"
                )
            )
        }));
    }

    json!({
        "schema": "2.0",
        "config": {"wide_screen_mode": true},
        "header": {
            "template": "orange",
            "title": {"tag": "plain_text", "content": format!("Po Radar · {}", letter_label(brief))},
            "subtitle": {"tag": "plain_text", "content": format!("{} · {}", brief.date, slot_label(brief))}
        },
        "body": {"elements": elements}
    })
}

pub fn wecom_digest(brief: &Brief) -> String {
    let signals = signals(brief);
    let opportunity_ids = opportunity_intel_story_ids(brief);
    let has_intel = !opportunity_ids.is_empty();
    let remaining = signals_excluding(&signals, &opportunity_ids);
    let summary = executive_summary(brief, &signals);
    let mut out = String::new();
    out.push_str(&format!(
        "# Po Radar · {}\n{}\n\n**{}** {}\n\n{}\n\n",
        letter_label(brief),
        brief.date,
        greeting(brief),
        intro(brief, signals.len()),
        sources_line(brief)
    ));
    out.push_str(&format!(
        "**{}**\n{}\n\n",
        section_label(brief, "60 秒版", "60-SECOND BRIEF"),
        summary
    ));
    if let Some(agenda) = agenda_markdown(brief) {
        out.push_str(&agenda);
        out.push_str("\n\n");
    }
    if let Some(opportunity) = opportunity_markdown(brief) {
        out.push_str(&opportunity);
        out.push_str("\n\n");
    }
    if !has_intel {
        if let Some(item) = signals.first() {
            out.push_str(&format!(
                "**{} · {:.0} {}**\n[{}]({})\n{}\n\n**{}：** {}\n\n",
                section_label(brief, "今日头条", "TODAY'S LEAD"),
                item.score,
                score_unit(brief),
                title(item, brief),
                item.url,
                summary_text(item, brief),
                section_label(brief, "这跟你有什么关系", "WHAT THIS MEANS FOR YOU"),
                why(item, brief)
            ));
            if !user_tip(item, brief).is_empty() {
                out.push_str(&format!(
                    "**{}：** {}\n\n",
                    section_label(brief, "今天可以怎么用", "TRY IT TODAY"),
                    user_tip(item, brief)
                ));
            }
        }
    }

    let quick = if has_intel {
        remaining.iter().take(3).copied().collect::<Vec<_>>()
    } else {
        signals.iter().skip(1).take(2).copied().collect::<Vec<_>>()
    };
    if !quick.is_empty() {
        out.push_str(&format!(
            "**{}**\n",
            if has_intel {
                section_label(brief, "更多信号", "MORE SIGNALS")
            } else {
                section_label(brief, "再看两条", "TWO MORE")
            }
        ));
        let quick_start = if has_intel { 1 } else { 2 };
        for (index, item) in quick.iter().enumerate() {
            out.push_str(&format!(
                "{} · [{}]({}) · {:.0}\n",
                index + quick_start,
                title(item, brief),
                item.url,
                item.score
            ));
        }
        out.push('\n');
    }

    if let Some(pack) = &brief.creator_pack {
        let angles = pack
            .angles
            .iter()
            .take(2)
            .map(|angle| {
                format!(
                    "[{}]({})\n{}：{} · {}：{}",
                    creator_title(angle, brief),
                    angle.source_url,
                    section_label(brief, "开头", "Hook"),
                    creator_hook(angle, brief),
                    section_label(brief, "形式", "Format"),
                    creator_format(angle, brief)
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        if !angles.is_empty() {
            out.push_str(&format!(
                "**{}**\n{}\n\n",
                section_label(brief, "今日可以写", "WHAT TO WRITE TODAY"),
                angles
            ));
        }
    }

    if let Some(plan) = &brief.action_plan {
        if let Some(action) = &plan.top_action {
            out.push_str(&format!(
                "**{} · ToT**\n**{}**\n{}\n",
                section_label(brief, "今天可以做什么", "TODAY'S MOVE"),
                action_title(action, brief),
                action_why(action, brief)
            ));
            for experiment in plan.experiments.iter().take(2) {
                out.push_str(&format!("↳ {}\n", action_title(experiment, brief)));
            }
            out.push('\n');
        }
    }

    if let Some(url) = public_brief_url() {
        out.push_str(&format!(
            "[{}]({})\n",
            section_label(brief, "看完整简报", "Open full brief"),
            url
        ));
    }
    truncate_bytes(out, 3900)
}

pub fn telegram_digest(brief: &Brief) -> String {
    let signals = signals(brief);
    let opportunity_ids = opportunity_intel_story_ids(brief);
    let has_intel = !opportunity_ids.is_empty();
    let remaining = signals_excluding(&signals, &opportunity_ids);
    let summary = executive_summary(brief, &signals);
    let mut out = String::new();
    out.push_str(&format!(
        "<b>Po Radar · {}</b>\n<i>{} · {}</i>\n\n<b>{}</b> {}\n\n{}\n\n",
        letter_label(brief),
        brief.date,
        slot_label(brief),
        greeting(brief),
        intro(brief, signals.len()),
        sources_line(brief)
    ));
    out.push_str(&format!(
        "<b>{}</b>\n{}\n\n",
        section_label(brief, "60 秒版", "60-SECOND BRIEF"),
        summary
    ));
    if let Some(agenda) = agenda_telegram(brief) {
        out.push_str(&agenda);
        out.push_str("\n\n");
    }
    if let Some(opportunity) = opportunity_telegram(brief) {
        out.push_str(&opportunity);
        out.push_str("\n\n");
    }
    if !has_intel {
        if let Some(item) = signals.first() {
            out.push_str(&format!(
                "<b>{} · {:.0} {}</b>\n<a href=\"{}\">{}</a>\n{}\n\n<b>{}：</b> {}\n\n",
                section_label(brief, "今日头条", "TODAY'S LEAD"),
                item.score,
                score_unit(brief),
                escape_html(&item.url),
                escape_html(title(item, brief)),
                escape_html(summary_text(item, brief)),
                section_label(brief, "这跟你有什么关系", "WHAT THIS MEANS FOR YOU"),
                escape_html(why(item, brief))
            ));
            if !user_tip(item, brief).is_empty() {
                out.push_str(&format!(
                    "<b>{}：</b> {}\n\n",
                    section_label(brief, "今天可以怎么用", "TRY IT TODAY"),
                    escape_html(user_tip(item, brief))
                ));
            }
        }
    }

    let quick = if has_intel {
        remaining.iter().take(3).copied().collect::<Vec<_>>()
    } else {
        signals.iter().skip(1).take(2).copied().collect::<Vec<_>>()
    };
    if !quick.is_empty() {
        out.push_str(&format!(
            "<b>{}</b>\n",
            if has_intel {
                section_label(brief, "更多信号", "MORE SIGNALS")
            } else {
                section_label(brief, "再看两条", "TWO MORE")
            }
        ));
        let quick_start = if has_intel { 1 } else { 2 };
        for (index, item) in quick.iter().enumerate() {
            out.push_str(&format!(
                "{} · <a href=\"{}\">{}</a> · {:.0}\n",
                index + quick_start,
                escape_html(&item.url),
                escape_html(title(item, brief)),
                item.score
            ));
        }
        out.push('\n');
    }

    if let Some(pack) = &brief.creator_pack {
        let angles = pack
            .angles
            .iter()
            .take(2)
            .map(|angle| {
                format!(
                    "<a href=\"{}\">{}</a>\n{}: {} · {}: {}",
                    escape_html(&angle.source_url),
                    escape_html(creator_title(angle, brief)),
                    section_label(brief, "开头", "Hook"),
                    escape_html(creator_hook(angle, brief)),
                    section_label(brief, "形式", "Format"),
                    escape_html(creator_format(angle, brief))
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        if !angles.is_empty() {
            out.push_str(&format!(
                "<b>{}</b>\n{}\n\n",
                section_label(brief, "今日可以写", "WHAT TO WRITE TODAY"),
                angles
            ));
        }
    }

    if let Some(plan) = &brief.action_plan {
        if let Some(action) = &plan.top_action {
            out.push_str(&format!(
                "<b>{} · ToT</b>\n<b>{}</b>\n{}\n",
                section_label(brief, "今天可以做什么", "TODAY'S MOVE"),
                escape_html(action_title(action, brief)),
                escape_html(action_why(action, brief))
            ));
            for experiment in plan.experiments.iter().take(2) {
                out.push_str(&format!(
                    "↳ {}\n",
                    escape_html(action_title(experiment, brief))
                ));
            }
            out.push('\n');
        }
    }

    if let Some(url) = public_brief_url() {
        out.push_str(&format!(
            "<a href=\"{}\">{}</a>",
            escape_html(&url),
            section_label(brief, "看完整简报", "Open full brief")
        ));
    }
    truncate_bytes(out, 3900)
}

pub fn email_digest_html(primary: &Brief, secondary: Option<&Brief>) -> String {
    let zh_signals = signals(primary);
    let english = secondary.filter(|brief| brief.lang.starts_with("en"));
    let en_signals = english.map(signals).unwrap_or_default();
    let summary_zh = executive_summary_html(primary, &zh_signals);
    let summary_en = english
        .map(|brief| executive_summary_html(brief, &en_signals))
        .unwrap_or_else(|| {
            zh_signals
                .iter()
                .take(3)
                .enumerate()
                .map(|(index, item)| {
                    format!(
                        "<div style=\"padding:8px 0;border-top:1px solid #e8ded0;color:#51493f;font-size:13px;line-height:1.6;\"><span style=\"color:#d96849;font-family:monospace;font-size:10px;margin-right:8px;\">{:02}</span>{}</div>",
                        index + 1,
                        escape_html(&item.title_en)
                    )
                })
                .collect::<Vec<_>>()
                .join("")
        });
    let opportunity_ids = opportunity_intel_story_ids(primary);
    let has_intel = !opportunity_ids.is_empty();
    let remaining = signals_excluding(&zh_signals, &opportunity_ids);
    let lead = if has_intel {
        None
    } else {
        zh_signals.first().copied()
    };
    let quick = if has_intel {
        remaining.iter().take(3).copied().collect::<Vec<_>>()
    } else {
        zh_signals
            .iter()
            .skip(1)
            .take(2)
            .copied()
            .collect::<Vec<_>>()
    };
    let quick_start = if has_intel { 1 } else { 2 };
    let lead_html = lead.map(|item| {
        let english = matching_signal(&en_signals, item).unwrap_or(item);
        let tip_zh = if item.user_tip_zh.is_empty() {
            String::new()
        } else {
            format!(
                "<p style=\"margin:10px 0 0;padding:10px 12px;border-radius:12px;background:#e5ebdc;color:#596449;font-size:12px;line-height:1.6;\"><b>今天可以怎么用：</b> {}</p>",
                escape_html(&item.user_tip_zh)
            )
        };
        let tip_en = if english.user_tip_en.is_empty() {
            String::new()
        } else {
            format!(
                "<p style=\"margin:8px 0 0;padding:9px 11px;border-radius:11px;background:#edf1e7;color:#596449;font-size:11px;line-height:1.55;\"><b>Try it today:</b> {}</p>",
                escape_html(&english.user_tip_en)
            )
        };
        format!(
            "<div style=\"margin:22px 0;padding:20px;border-radius:18px 18px 18px 6px;background:#f7dfce;\">
               <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#9f432d;text-transform:uppercase;\">今日头条 · TODAY'S LEAD · {:.0} PTS</div>
               <h2 style=\"margin:8px 0;font-size:22px;line-height:1.25;letter-spacing:-.03em;color:#332d27;\"><a href=\"{}\" style=\"color:#332d27;text-decoration:none;\">{}</a></h2>
               <p style=\"margin:0;color:#675a4e;font-size:13px;line-height:1.65;\">{}</p>
               <p style=\"margin:12px 0 0;padding-top:10px;border-top:1px solid rgba(92,65,45,.14);color:#7b4d39;font-size:12px;line-height:1.6;\"><b>这跟你有什么关系：</b> {}</p>
               {}
               <div style=\"margin-top:16px;padding-top:14px;border-top:1px dashed rgba(92,65,45,.2);\">
                 <div style=\"font-size:9px;font-weight:800;letter-spacing:.12em;color:#9f432d;text-transform:uppercase;\">ENGLISH</div>
                 <h3 style=\"margin:6px 0 5px;font-size:16px;line-height:1.35;color:#332d27;\"><a href=\"{}\" style=\"color:#332d27;text-decoration:none;\">{}</a></h3>
                 <p style=\"margin:0;color:#675a4e;font-size:12px;line-height:1.6;\">{}</p>
                 {}
               </div>
             </div>",
            item.score,
            escape_html(&item.url),
            escape_html(signal_title(item, LangSide::Zh)),
            escape_html(signal_summary(item, LangSide::Zh)),
            escape_html(why(item, primary)),
            tip_zh,
            escape_html(&english.url),
            escape_html(signal_title(english, LangSide::En)),
            escape_html(signal_summary(english, LangSide::En)),
            tip_en
        )
    })
    .unwrap_or_default();
    let quick_html = if quick.is_empty() {
        String::new()
    } else {
        let rows = quick
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let english = matching_signal(&en_signals, item).unwrap_or(item);
                format!(
                    "<div style=\"padding:12px 0;border-top:1px solid #eee6da;\">
                       <div style=\"font-size:13px;line-height:1.5;\">
                         <span style=\"color:#d96849;font-family:monospace;font-size:10px;margin-right:7px;\">{:02}</span>
                         <a href=\"{}\" style=\"color:#332d27;text-decoration:none;font-weight:700;\">{}</a>
                         <span style=\"float:right;color:#c06645;font-weight:800;\">{:.0}</span>
                       </div>
                       <div style=\"margin:4px 0 0 27px;color:#8c8073;font-size:11px;line-height:1.5;\">{}</div>
                     </div>",
                    index + quick_start,
                    escape_html(&item.url),
                    escape_html(signal_title(item, LangSide::Zh)),
                    item.score,
                    escape_html(signal_title(english, LangSide::En))
                )
            })
            .collect::<Vec<_>>()
            .join("");
        format!(
            "<h3 style=\"margin:22px 0 4px;font-size:14px;color:#786c5f;\">{}</h3>{}",
            if has_intel {
                "更多信号 · MORE SIGNALS"
            } else {
                "再看两条 · TWO MORE"
            },
            rows
        )
    };
    let action_html = primary
        .action_plan
        .as_ref()
        .and_then(|plan| plan.top_action.as_ref())
        .map(|action| {
            let experiments_zh = primary
                .action_plan
                .as_ref()
                .map(|plan| {
                    plan.experiments
                        .iter()
                        .take(2)
                        .map(|experiment| {
                            format!(
                                "<div style=\"margin-top:5px;color:#596449;font-size:12px;\">↳ {}</div>",
                                escape_html(&experiment.title)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            let experiments_en = primary
                .action_plan
                .as_ref()
                .map(|plan| {
                    plan.experiments
                        .iter()
                        .take(2)
                        .filter(|experiment| !experiment.title_en.is_empty())
                        .map(|experiment| {
                            format!(
                                "<div style=\"margin-top:5px;color:#72805c;font-size:11px;\">↳ {}</div>",
                                escape_html(&experiment.title_en)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            format!(
                "<div style=\"margin-top:24px;padding:18px;border-radius:18px;background:#e5ebdc;\">
                   <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#72805c;text-transform:uppercase;\">今天可以做什么 · TODAY'S MOVE · ToT</div>
                   <h3 style=\"margin:7px 0 5px;font-size:17px;line-height:1.35;color:#332d27;\">{}</h3>
                   <p style=\"margin:0;color:#596449;font-size:12px;line-height:1.6;\">{}</p>{}
                   <div style=\"margin-top:14px;padding-top:12px;border-top:1px dashed rgba(89,100,73,.24);\">
                     <div style=\"font-size:9px;font-weight:800;letter-spacing:.12em;color:#72805c;text-transform:uppercase;\">ENGLISH</div>
                     <h3 style=\"margin:6px 0 4px;font-size:14px;line-height:1.4;color:#332d27;\">{}</h3>
                     <p style=\"margin:0;color:#596449;font-size:11px;line-height:1.55;\">{}</p>{}
                   </div>
                 </div>",
                escape_html(&action.title),
                escape_html(&action.why_now),
                experiments_zh,
                escape_html(action_title_en(action)),
                escape_html(action_why_en(action)),
                experiments_en
            )
        })
        .unwrap_or_default();
    let (brief_link, fallback_link) = public_brief_url()
        .map(|url| {
            (
                format!(
                    "<a href=\"{}\" style=\"display:inline-block;margin-top:24px;padding:11px 18px;border-radius:999px;background:#332d27;color:#fffdf8;text-decoration:none;font-size:12px;font-weight:700;\">看完整简报 · Open full brief →</a>",
                    escape_html(&url)
                ),
                format!(
                    "<p style=\"margin:10px 0 0;color:#a09383;font-size:10px;line-height:1.6;\">按钮无法打开时，请复制：<a href=\"{}\" style=\"color:#9f432d;\">{}</a></p>",
                    escape_html(&url),
                    escape_html(&url)
                ),
            )
        })
        .unwrap_or_default();
    let creator_html = primary
        .creator_pack
        .as_ref()
        .map(|pack| {
            let angles = pack
                .angles
                .iter()
                .take(2)
                .map(|angle| {
                    format!(
                        "<div style=\"padding:13px 0;border-top:1px solid #e8ded0;\">
                           <div style=\"font-size:9px;font-weight:800;letter-spacing:.1em;color:#9f432d;text-transform:uppercase;\">{} · {}</div>
                           <h3 style=\"margin:5px 0 6px;font-size:15px;line-height:1.4;color:#332d27;\"><a href=\"{}\" style=\"color:#332d27;text-decoration:none;\">{}</a></h3>
                           <p style=\"margin:0;color:#675a4e;font-size:11px;line-height:1.6;\"><b>开头：</b>{}</p>
                           <p style=\"margin:5px 0 0;color:#675a4e;font-size:11px;line-height:1.6;\"><b>角度：</b>{}</p>
                         </div>",
                        section_label(primary, "选题", "Angle"),
                        escape_html(creator_format(angle, primary)),
                        escape_html(&angle.source_url),
                        escape_html(creator_title(angle, primary)),
                        escape_html(creator_hook(angle, primary)),
                        escape_html(creator_angle(angle, primary))
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            format!(
                "<div style=\"margin:24px 0;padding:18px 20px;border-radius:18px;background:#fff4e3;\">
                   <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#9f432d;text-transform:uppercase;\">今日创作板 · CREATOR BOARD</div>
                   <h2 style=\"margin:7px 0 5px;font-size:19px;line-height:1.3;color:#332d27;\">{}</h2>
                   <p style=\"margin:0;color:#786c5f;font-size:11px;line-height:1.6;\">{}</p>
                   {}
                 </div>",
                escape_html(&pack.daily_theme_zh),
                escape_html(&pack.audience_tension_zh),
                angles
            )
        })
        .unwrap_or_default();
    let taste_html = taste_email_html(primary);
    let agenda_html = agenda_email_html(primary);
    let opportunity_html = opportunity_email_html(primary);
    let heading = match primary.slot.as_str() {
        "evening" => "晚上好，<br>今天再看三件事。",
        _ => "早上好，<br>今天先看这三件事。",
    };
    let heading_en = match primary.slot.as_str() {
        "evening" => "Good evening. Three things worth a second look.",
        _ => "Good morning. Three things worth your attention.",
    };
    let letter_en = match primary.slot.as_str() {
        "evening" => "EVENING LETTER",
        _ => "MORNING LETTER",
    };

    format!(
        "<!doctype html><html><body style=\"margin:0;padding:0;background:#f3ece2;font-family:'Avenir Next','PingFang SC','Noto Sans SC',Arial,sans-serif;color:#332d27;\">
          <table role=\"presentation\" width=\"100%\" cellspacing=\"0\" cellpadding=\"0\" style=\"background:#f3ece2;padding:28px 12px;\"><tr><td align=\"center\">
            <table role=\"presentation\" width=\"600\" cellspacing=\"0\" cellpadding=\"0\" style=\"width:100%;max-width:600px;background:#fffdf8;border:1px solid #e8ded0;border-radius:22px;overflow:hidden;\"><tr><td style=\"padding:30px 30px 26px;\">
              <div style=\"font-size:11px;letter-spacing:.12em;color:#a09383;text-transform:uppercase;\">Po Radar · {} / {} · {}</div>
              <h1 style=\"margin:8px 0 4px;font-size:30px;line-height:1.1;letter-spacing:-.045em;color:#332d27;\">{}</h1>
              <p style=\"margin:10px 0 0;color:#786c5f;font-size:13px;line-height:1.7;\">我替你读完全网高信号信源，只讲发生了什么、跟你有什么关系、今天能怎么用。<br><span style=\"font-size:12px;\">{} No model jargon. What happened, what it means for you, and what you can try today.</span></p>
              <div style=\"margin:22px 0;padding:18px 20px;border-radius:18px;background:#fbf3e6;\">
                <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#a09383;\">60 秒版 · 60-SECOND BRIEF</div>
                {}
                <div style=\"margin:14px 0 7px;padding-top:11px;border-top:1px solid #e8ded0;font-size:10px;font-weight:800;letter-spacing:.1em;color:#a09383;\">ENGLISH</div>
                {}
              </div>
              {}{}{}{}{}{}{}{}{}
              <p style=\"margin:22px 0 0;color:#a09383;font-size:10px;line-height:1.6;\">Po Radar · 全网高信号信源 · {}</p>
            </td></tr></table>
          </td></tr></table>
        </body></html>",
        escape_html(letter_label(primary)),
        letter_en,
        escape_html(&primary.date),
        heading,
        heading_en,
        summary_zh,
        summary_en,
        agenda_html,
        opportunity_html,
        lead_html,
        quick_html,
        creator_html,
        taste_html,
        action_html,
        brief_link,
        fallback_link,
        escape_html(&primary.date)
    )
}

fn signals(brief: &Brief) -> Vec<&TopSignal> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for item in brief.top_signals.iter() {
        if seen.insert(item.story_id.clone()) {
            out.push(item);
        }
    }
    for section in &brief.sections {
        for item in &section.items {
            if seen.insert(item.story_id.clone()) {
                out.push(item);
            }
        }
    }
    out.sort_by(|a, b| {
        b.priority
            .total_cmp(&a.priority)
            .then(b.score.total_cmp(&a.score))
    });
    out
}

fn signal_for_story_id<'a>(brief: &'a Brief, story_id: &str) -> Option<&'a TopSignal> {
    brief
        .top_signals
        .iter()
        .chain(
            brief
                .sections
                .iter()
                .flat_map(|section| section.items.iter()),
        )
        .find(|item| item.story_id == story_id)
}

fn opportunity_intel_story_ids(brief: &Brief) -> HashSet<&str> {
    brief
        .opportunity_pack
        .as_ref()
        .map(|pack| {
            pack.intel
                .iter()
                .map(|item| item.story_id.as_str())
                .filter(|id| !id.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn signals_excluding<'a>(
    signals: &[&'a TopSignal],
    excluded: &HashSet<&str>,
) -> Vec<&'a TopSignal> {
    signals
        .iter()
        .copied()
        .filter(|story| !excluded.contains(story.story_id.as_str()))
        .collect()
}

#[derive(Clone, Copy)]
enum LangSide {
    Zh,
    En,
}

fn matching_signal<'a>(pool: &[&'a TopSignal], item: &TopSignal) -> Option<&'a TopSignal> {
    pool.iter()
        .find(|candidate| candidate.story_id == item.story_id)
        .copied()
}

fn signal_title(item: &TopSignal, side: LangSide) -> &str {
    match side {
        LangSide::Zh if item.title_zh.is_empty() => &item.title_en,
        LangSide::Zh => &item.title_zh,
        LangSide::En if item.title_en.is_empty() => &item.title_zh,
        LangSide::En => &item.title_en,
    }
}

fn signal_summary(item: &TopSignal, side: LangSide) -> &str {
    match side {
        LangSide::Zh if item.summary_zh.is_empty() => &item.summary_en,
        LangSide::Zh => &item.summary_zh,
        LangSide::En if item.summary_en.is_empty() => &item.summary_zh,
        LangSide::En => &item.summary_en,
    }
}

fn action_title<'a>(action: &'a ActionOption, brief: &Brief) -> &'a str {
    if !is_zh(brief) && !action.title_en.is_empty() {
        &action.title_en
    } else {
        &action.title
    }
}

fn action_why<'a>(action: &'a ActionOption, brief: &Brief) -> &'a str {
    if !is_zh(brief) && !action.why_now_en.is_empty() {
        &action.why_now_en
    } else {
        &action.why_now
    }
}

fn action_title_en(action: &ActionOption) -> &str {
    if action.title_en.is_empty() {
        &action.title
    } else {
        &action.title_en
    }
}

fn action_why_en(action: &ActionOption) -> &str {
    if action.why_now_en.is_empty() {
        &action.why_now
    } else {
        &action.why_now_en
    }
}

fn executive_summary(brief: &Brief, signals: &[&TopSignal]) -> String {
    let mut items = brief
        .executive_summary
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>();
    if items.is_empty() {
        items = signals
            .iter()
            .take(3)
            .map(|item| {
                format!(
                    "{} · {:.0} {}",
                    title(item, brief),
                    item.score,
                    score_unit(brief)
                )
            })
            .collect();
    }
    items
        .iter()
        .enumerate()
        .map(|(index, item)| format!("{}. {}", index + 1, item))
        .collect::<Vec<_>>()
        .join("\n")
}

fn executive_summary_html(brief: &Brief, signals: &[&TopSignal]) -> String {
    let mut items = brief
        .executive_summary
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>();
    if items.is_empty() {
        items = signals
            .iter()
            .take(3)
            .map(|item| {
                format!(
                    "{} · {:.0} {}",
                    title(item, brief),
                    item.score,
                    score_unit(brief)
                )
            })
            .collect();
    }
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            format!(
                "<div style=\"padding:8px 0;border-top:1px solid #e8ded0;color:#51493f;font-size:13px;line-height:1.6;\"><span style=\"color:#d96849;font-family:monospace;font-size:10px;margin-right:8px;\">{:02}</span>{}</div>",
                index + 1,
                escape_html(item)
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn title<'a>(item: &'a TopSignal, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if item.title_zh.is_empty() {
            &item.title_en
        } else {
            &item.title_zh
        }
    } else if item.title_en.is_empty() {
        &item.title_zh
    } else {
        &item.title_en
    }
}

fn summary_text<'a>(item: &'a TopSignal, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if item.summary_zh.is_empty() {
            &item.summary_en
        } else {
            &item.summary_zh
        }
    } else if item.summary_en.is_empty() {
        &item.summary_zh
    } else {
        &item.summary_en
    }
}

fn why<'a>(item: &'a TopSignal, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if !item.why_it_matters.is_empty() {
            &item.why_it_matters
        } else {
            "这条信号可能改变接下来一段时间的产品或技术判断。"
        }
    } else if !item.why_it_matters_en.is_empty() {
        &item.why_it_matters_en
    } else {
        "This signal may change the next set of product or technology decisions."
    }
}

fn user_tip<'a>(item: &'a TopSignal, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if !item.user_tip_zh.is_empty() {
            &item.user_tip_zh
        } else {
            &item.user_tip_en
        }
    } else {
        &item.user_tip_en
    }
}

fn agenda_markdown(brief: &Brief) -> Option<String> {
    let agenda = brief.agenda_pack.as_ref()?;
    let theme = localized(brief, &agenda.theme_zh, &agenda.theme_en);
    let thesis = localized(brief, &agenda.thesis_zh, &agenda.thesis_en);
    let consensus = localized(brief, &agenda.consensus_zh, &agenda.consensus_en);
    let tension = localized(brief, &agenda.tension_zh, &agenda.tension_en);
    let impact = localized(brief, &agenda.impact_zh, &agenda.impact_en);
    let mut out = format!(
        "**{} · 30D**\n### {theme}\n{thesis}\n\n**{}：** {consensus}\n**{}：** {tension}\n**{}：** {impact}",
        section_label(brief, "30 天主题雷达", "30-DAY THEME RADAR"),
        section_label(brief, "共识", "Consensus"),
        section_label(brief, "分歧", "Tension"),
        section_label(brief, "对我们的影响", "Impact on us")
    );
    if !agenda.leader_signals.is_empty() {
        out.push_str(&format!(
            "\n\n**{}**\n{}",
            section_label(brief, "访谈雷达", "LEADER SIGNALS"),
            agenda
                .leader_signals
                .iter()
                .take(2)
                .map(|signal| {
                    format!(
                        "- [{} · {}]({})",
                        signal.speaker,
                        localized(brief, &signal.title_zh, &signal.title_en),
                        signal.source_url
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    if !agenda.bets.is_empty() {
        out.push_str(&format!(
            "\n\n**{}**",
            section_label(brief, "内容下注", "CONTENT BETS")
        ));
        for (index, bet) in agenda.bets.iter().take(2).enumerate() {
            out.push_str(&format!(
                "\n\n{}. **{}**\n{}：{}\n{}：{}\n{}：{}\n{}：{}",
                index + 1,
                localized(brief, &bet.title_zh, &bet.title_en),
                section_label(brief, "问题", "Question"),
                localized(brief, &bet.question_zh, &bet.question_en),
                section_label(brief, "我们的角度", "Our angle"),
                localized(brief, &bet.angle_zh, &bet.angle_en),
                section_label(brief, "要补的证据", "Proof to add"),
                localized(brief, &bet.proof_zh, &bet.proof_en),
                section_label(brief, "开头钩子", "Hook"),
                localized(brief, &bet.hook_zh, &bet.hook_en)
            ));
        }
    }
    Some(out)
}

fn agenda_telegram(brief: &Brief) -> Option<String> {
    let agenda = brief.agenda_pack.as_ref()?;
    let theme = localized(brief, &agenda.theme_zh, &agenda.theme_en);
    let thesis = localized(brief, &agenda.thesis_zh, &agenda.thesis_en);
    let impact = localized(brief, &agenda.impact_zh, &agenda.impact_en);
    let mut out = format!(
        "<b>{} · 30D</b>\n<b>{}</b>\n{}\n\n{}：{}",
        section_label(brief, "30 天主题雷达", "30-DAY THEME RADAR"),
        escape_html(theme),
        escape_html(thesis),
        section_label(brief, "对我们的影响", "Impact on us"),
        escape_html(impact)
    );
    for (index, bet) in agenda.bets.iter().take(2).enumerate() {
        out.push_str(&format!(
            "\n\n{}. <b>{}</b>\n{}：{}\n{} · <a href=\"{}\">{}</a>",
            index + 1,
            escape_html(localized(brief, &bet.title_zh, &bet.title_en)),
            section_label(brief, "问题", "Question"),
            escape_html(localized(brief, &bet.question_zh, &bet.question_en)),
            section_label(brief, "角度", "Angle"),
            escape_html(
                &bet.evidence
                    .first()
                    .map(|e| e.url.clone())
                    .unwrap_or_default()
            ),
            section_label(brief, "看一手素材", "Open source")
        ));
    }
    Some(out)
}

fn agenda_email_html(brief: &Brief) -> String {
    let Some(agenda) = brief.agenda_pack.as_ref() else {
        return String::new();
    };
    let theme = localized(brief, &agenda.theme_zh, &agenda.theme_en);
    let thesis = localized(brief, &agenda.thesis_zh, &agenda.thesis_en);
    let consensus = localized(brief, &agenda.consensus_zh, &agenda.consensus_en);
    let tension = localized(brief, &agenda.tension_zh, &agenda.tension_en);
    let impact = localized(brief, &agenda.impact_zh, &agenda.impact_en);
    let bets = agenda
        .bets
        .iter()
        .take(3)
        .map(|bet| {
            format!(
                "<div style=\"margin-top:12px;padding:13px 14px;border:1px solid #e8ded0;border-radius:13px;background:#fffdf8;\">
                   <h3 style=\"margin:0 0 5px;font-size:14px;line-height:1.4;color:#332d27;\">{}</h3>
                   <p style=\"margin:0;color:#7b4d39;font-size:11px;line-height:1.6;\"><b>问题：</b>{}</p>
                   <p style=\"margin:6px 0 0;color:#675a4e;font-size:11px;line-height:1.6;\"><b>角度：</b>{}</p>
                   <p style=\"margin:6px 0 0;color:#596449;font-size:10px;line-height:1.55;\"><b>要补的证据：</b>{}</p>
                   <p style=\"margin:6px 0 0;color:#a09383;font-size:9px;line-height:1.55;\"><b>形式：</b>{}</p>
                 </div>",
                escape_html(localized(brief, &bet.title_zh, &bet.title_en)),
                escape_html(localized(brief, &bet.question_zh, &bet.question_en)),
                escape_html(localized(brief, &bet.angle_zh, &bet.angle_en)),
                escape_html(localized(brief, &bet.proof_zh, &bet.proof_en)),
                escape_html(localized(brief, &bet.format_zh, &bet.format_en))
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<div style=\"margin:24px 0;padding:18px 20px;border-radius:18px;background:#edf1e7;border:1px solid #dce3d2;\">
           <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#72805c;text-transform:uppercase;\">30 天主题雷达 · 30-DAY THEME RADAR</div>
           <h2 style=\"margin:7px 0 5px;font-size:20px;line-height:1.3;color:#332d27;\">{}</h2>
           <p style=\"margin:0;color:#596449;font-size:12px;line-height:1.6;\">{}</p>
           <p style=\"margin:10px 0 0;color:#72805c;font-size:10px;line-height:1.55;\"><b>共识：</b>{}</p>
           <p style=\"margin:5px 0 0;color:#72805c;font-size:10px;line-height:1.55;\"><b>分歧：</b>{}</p>
           <p style=\"margin:6px 0 0;color:#9f432d;font-size:10px;line-height:1.55;\"><b>对我们的影响：</b>{}</p>
           {}
         </div>",
        escape_html(theme),
        escape_html(thesis),
        escape_html(consensus),
        escape_html(tension),
        escape_html(impact),
        bets
    )
}

fn opportunity_markdown(brief: &Brief) -> Option<String> {
    let pack = brief.opportunity_pack.as_ref()?;
    let note = localized(brief, &pack.note_zh, &pack.note_en);
    let mut out = format!(
        "**{}** {} · {}\n{}",
        section_label(brief, "情报与羊毛", "INTEL & DEALS"),
        pack.intel.len(),
        pack.deals.len(),
        note
    );
    if !pack.intel.is_empty() {
        out.push_str(&format!(
            "\n\n**{} · {} {}**",
            section_label(brief, "情报", "INTEL"),
            pack.intel.len(),
            section_label(brief, "条", "items")
        ));
        for item in pack.intel.iter().take(2) {
            let title = localized(brief, &item.title_zh, &item.title_en);
            let fact = localized(brief, &item.fact_zh, &item.fact_en);
            let judgment = localized(brief, &item.judgment_zh, &item.judgment_en);
            let verification = localized(brief, &item.verification_zh, &item.verification_en);
            let tip = signal_for_story_id(brief, &item.story_id)
                .map(|signal| user_tip(signal, brief))
                .unwrap_or("");
            let tip_line = if tip.is_empty() {
                String::new()
            } else {
                format!(
                    "\n{}：{}",
                    section_label(brief, "今天可以怎么用", "TRY IT TODAY"),
                    tip
                )
            };
            out.push_str(&format!(
                "\n\n**{}**\n{}\n{}：{}{}\n{} · [{}]({})",
                title,
                fact,
                section_label(brief, "Po 的判断", "PO'S READ"),
                judgment,
                tip_line,
                verification,
                if item.source_name.is_empty() {
                    section_label(brief, "原文", "SOURCE")
                } else {
                    &item.source_name
                },
                item.source_url
            ));
        }
    }
    if pack.deals.is_empty() {
        out.push_str(&format!(
            "\n\n**{} · 0 {}**\n{}",
            section_label(brief, "羊毛", "DEALS"),
            section_label(brief, "条", "items"),
            section_label(
                brief,
                "今天没有通过合规筛选的免费额度、试用或折扣。",
                "No free tier, trial or discount cleared the compliance check today."
            )
        ));
    } else {
        out.push_str(&format!(
            "\n\n**{} · {} {}**",
            section_label(brief, "羊毛", "DEALS"),
            pack.deals.len(),
            section_label(brief, "条", "items")
        ));
        for deal in pack.deals.iter().take(3) {
            let title = localized(brief, &deal.title_zh, &deal.title_en);
            let offer = localized(brief, &deal.offer_zh, &deal.offer_en);
            let eligibility = localized(brief, &deal.eligibility_zh, &deal.eligibility_en);
            let expiry = localized(brief, &deal.expiry_zh, &deal.expiry_en);
            let verification = localized(brief, &deal.verification_zh, &deal.verification_en);
            let risk = localized(brief, &deal.risk_zh, &deal.risk_en);
            out.push_str(&format!(
                "\n\n✦ **{}**\n{}\n{}：{} · {}：{}\n{} · [{}]({})\n{}",
                title,
                offer,
                section_label(brief, "资格", "ELIGIBILITY"),
                eligibility,
                section_label(brief, "截止", "EXPIRY"),
                expiry,
                verification,
                section_label(brief, "直达官方", "OPEN OFFICIAL"),
                deal.source_url,
                risk
            ));
        }
    }
    Some(out)
}

fn opportunity_telegram(brief: &Brief) -> Option<String> {
    let pack = brief.opportunity_pack.as_ref()?;
    let note = localized(brief, &pack.note_zh, &pack.note_en);
    let mut out = format!(
        "<b>{} · {} / {}</b>\n{}",
        section_label(brief, "情报与羊毛", "INTEL & DEALS"),
        pack.intel.len(),
        pack.deals.len(),
        escape_html(note)
    );
    if let Some(item) = pack.intel.first() {
        let title = localized(brief, &item.title_zh, &item.title_en);
        let fact = localized(brief, &item.fact_zh, &item.fact_en);
        let judgment = localized(brief, &item.judgment_zh, &item.judgment_en);
        let verification = localized(brief, &item.verification_zh, &item.verification_en);
        let tip = signal_for_story_id(brief, &item.story_id)
            .map(|signal| user_tip(signal, brief))
            .unwrap_or("");
        let tip_line = if tip.is_empty() {
            String::new()
        } else {
            format!(
                "\n{}：{}",
                section_label(brief, "今天可以怎么用", "TRY IT TODAY"),
                escape_html(tip)
            )
        };
        out.push_str(&format!(
            "\n\n<b>{} · 1</b>\n<b>{}</b>\n{}\n{}：{}{}\n{}\n<a href=\"{}\">{}</a>",
            section_label(brief, "情报", "INTEL"),
            escape_html(title),
            escape_html(fact),
            section_label(brief, "Po 的判断", "PO'S READ"),
            escape_html(judgment),
            tip_line,
            escape_html(verification),
            escape_html(&item.source_url),
            escape_html(if item.source_name.is_empty() {
                section_label(brief, "原文", "SOURCE")
            } else {
                &item.source_name
            })
        ));
    }
    if let Some(deal) = pack.deals.first() {
        let title = localized(brief, &deal.title_zh, &deal.title_en);
        let offer = localized(brief, &deal.offer_zh, &deal.offer_en);
        let eligibility = localized(brief, &deal.eligibility_zh, &deal.eligibility_en);
        let expiry = localized(brief, &deal.expiry_zh, &deal.expiry_en);
        let verification = localized(brief, &deal.verification_zh, &deal.verification_en);
        let risk = localized(brief, &deal.risk_zh, &deal.risk_en);
        out.push_str(&format!(
            "\n\n<b>{} · {}</b>\n✦ <b>{}</b>\n{}\n{}：{} · {}：{}\n{}\n{}：{}\n<a href=\"{}\">{}</a>",
            section_label(brief, "羊毛", "DEALS"),
            pack.deals.len(),
            escape_html(title),
            escape_html(offer),
            section_label(brief, "资格", "ELIGIBILITY"),
            escape_html(eligibility),
            section_label(brief, "截止", "EXPIRY"),
            escape_html(expiry),
            escape_html(verification),
            section_label(brief, "合规边界", "COMPLIANCE"),
            escape_html(risk),
            escape_html(&deal.source_url),
            section_label(brief, "直达官方", "OPEN OFFICIAL")
        ));
    } else {
        out.push_str(&format!(
            "\n\n<b>{}</b>\n{}",
            section_label(brief, "羊毛 · 0", "DEALS · 0"),
            section_label(
                brief,
                "今天没有通过合规筛选的免费额度、试用或折扣。",
                "No free tier, trial or discount cleared the compliance check today."
            )
        ));
    }
    Some(out)
}

fn opportunity_email_html(brief: &Brief) -> String {
    let Some(pack) = brief.opportunity_pack.as_ref() else {
        return String::new();
    };
    let note = localized(brief, &pack.note_zh, &pack.note_en);
    let intel_html = if pack.intel.is_empty() {
        format!(
            "<p style=\"margin:8px 0 0;color:#8c8073;font-size:11px;line-height:1.6;\">{}</p>",
            escape_html(section_label(
                brief,
                "今天没有足够扎实的情报，不硬凑。",
                "Not enough well-sourced intel today. No padding."
            ))
        )
    } else {
        pack.intel
            .iter()
            .take(2)
            .map(|item| {
                let title = localized(brief, &item.title_zh, &item.title_en);
                let fact = localized(brief, &item.fact_zh, &item.fact_en);
                let judgment = localized(brief, &item.judgment_zh, &item.judgment_en);
                let verification =
                    localized(brief, &item.verification_zh, &item.verification_en);
                let tip = signal_for_story_id(brief, &item.story_id)
                    .map(|signal| user_tip(signal, brief))
                    .unwrap_or("");
                let tip_html = if tip.is_empty() {
                    String::new()
                } else {
                    format!(
                        "<p style=\"margin:8px 0 0;padding:9px 11px;border-radius:10px;background:#e5ebdc;color:#596449;font-size:10px;line-height:1.55;\"><b>今天可以怎么用：</b>{}</p>",
                        escape_html(tip)
                    )
                };
                format!(
                    "<div style=\"margin-top:11px;padding:13px 14px;border:1px solid #eadbc8;border-radius:13px;background:#fffdf8;\">
                       <h3 style=\"margin:0 0 6px;font-size:14px;line-height:1.4;color:#332d27;\"><a href=\"{}\" style=\"color:#332d27;text-decoration:none;\">{}</a></h3>
                       <p style=\"margin:0;color:#675a4e;font-size:11px;line-height:1.6;\">{}</p>
                       <p style=\"margin:8px 0 0;padding-left:9px;border-left:2px solid #cd6f49;color:#7b4d39;font-size:11px;line-height:1.6;\"><b>Po 的判断：</b>{}</p>
                       {}
                       <p style=\"margin:7px 0 0;color:#a09383;font-size:9px;line-height:1.55;\">{} · <a href=\"{}\" style=\"color:#9f432d;\">{}</a></p>
                     </div>",
                    escape_html(&item.source_url),
                    escape_html(title),
                    escape_html(fact),
                    escape_html(judgment),
                    tip_html,
                    escape_html(verification),
                    escape_html(&item.source_url),
                    escape_html(if item.source_name.is_empty() {
                        section_label(brief, "查看原文", "OPEN SOURCE")
                    } else {
                        &item.source_name
                    })
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    let deal_html = if pack.deals.is_empty() {
        format!(
            "<p style=\"margin:8px 0 0;padding:12px;border:1px dashed #d8c8b2;border-radius:12px;color:#8c8073;font-size:11px;line-height:1.6;\">{}</p>",
            escape_html(section_label(
                brief,
                "今天没有通过合规筛选的免费额度、试用或折扣。共享账号、改区、绕过付费墙等路径一律不收录。",
                "No free tier, trial or discount cleared the compliance check today. Shared accounts, region switching and paywall bypasses are never included."
            ))
        )
    } else {
        pack.deals
            .iter()
            .take(4)
            .map(|deal| {
                let title = localized(brief, &deal.title_zh, &deal.title_en);
                let offer = localized(brief, &deal.offer_zh, &deal.offer_en);
                let eligibility =
                    localized(brief, &deal.eligibility_zh, &deal.eligibility_en);
                let expiry = localized(brief, &deal.expiry_zh, &deal.expiry_en);
                let verification =
                    localized(brief, &deal.verification_zh, &deal.verification_en);
                let risk = localized(brief, &deal.risk_zh, &deal.risk_en);
                format!(
                    "<div style=\"margin-top:11px;padding:13px 14px;border:1px solid #ead6b9;border-radius:13px;background:#fff7e8;\">
                       <div style=\"font-size:8px;font-weight:800;letter-spacing:.1em;color:#b07d2f;\">✦ 公开合法优惠 · LAWFUL OFFER</div>
                       <h3 style=\"margin:4px 0 6px;font-size:14px;line-height:1.4;color:#332d27;\"><a href=\"{}\" style=\"color:#332d27;text-decoration:none;\">{}</a></h3>
                       <p style=\"margin:0;color:#675a4e;font-size:11px;line-height:1.6;\">{}</p>
                       <p style=\"margin:7px 0 0;color:#786c5f;font-size:10px;line-height:1.55;\"><b>资格：</b>{}</p>
                       <p style=\"margin:4px 0 0;color:#786c5f;font-size:10px;line-height:1.55;\"><b>截止：</b>{}</p>
                       <p style=\"margin:7px 0 0;color:#a09383;font-size:9px;line-height:1.55;\">{}</p>
                       <p style=\"margin:7px 0 0;padding:7px 9px;border-radius:8px;background:#f7dfce;color:#9f432d;font-size:9px;line-height:1.55;\"><b>合规边界：</b>{}</p>
                       <a href=\"{}\" style=\"display:inline-block;margin-top:9px;padding:6px 10px;border-radius:999px;background:#332d27;color:#fffdf8;text-decoration:none;font-size:9px;font-weight:700;\">直达官方 · OPEN OFFICIAL →</a>
                     </div>",
                    escape_html(&deal.source_url),
                    escape_html(title),
                    escape_html(offer),
                    escape_html(eligibility),
                    escape_html(expiry),
                    escape_html(verification),
                    escape_html(risk),
                    escape_html(&deal.source_url)
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    format!(
        "<div style=\"margin:24px 0;padding:18px 20px;border-radius:18px;background:#fbf3e6;border:1px solid #eadbc8;\">
           <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#a95131;text-transform:uppercase;\">今日情报与羊毛 · INTEL & DEALS</div>
           <p style=\"margin:6px 0 0;color:#786c5f;font-size:10px;line-height:1.6;\">{}</p>
           <div style=\"margin-top:15px;font-size:9px;font-weight:800;letter-spacing:.1em;color:#a95131;\">情报 · INTEL · {} 条</div>
           {}
           <div style=\"margin-top:17px;font-size:9px;font-weight:800;letter-spacing:.1em;color:#b07d2f;\">羊毛 · DEALS · {} 条</div>
           {}
         </div>",
        escape_html(note),
        pack.intel.len(),
        intel_html,
        pack.deals.len(),
        deal_html
    )
}

fn taste_markdown(brief: &Brief) -> Option<String> {
    let memo = brief.taste_memo.as_ref()?;
    let mut out = format!(
        "**{}**\n{}",
        section_label(brief, "今日品味判断", "TODAY'S TASTE CALL"),
        if is_zh(brief) {
            &memo.summary_zh
        } else {
            &memo.summary_en
        }
    );
    if let Some(bet) = memo.bets.first() {
        let title = if is_zh(brief) {
            &bet.title_zh
        } else {
            &bet.title_en
        };
        let verdict = if is_zh(brief) {
            &bet.verdict_zh
        } else {
            &bet.verdict_en
        };
        let why = if is_zh(brief) {
            &bet.why_zh
        } else {
            &bet.why_en
        };
        out.push_str(&format!(
            "\n\n**{}** {} · {}\n{}",
            section_label(brief, "值得下注", "WORTH A BET"),
            title,
            verdict,
            why
        ));
    }
    if let Some(decline) = memo.declines.first() {
        let title = if is_zh(brief) {
            &decline.title_zh
        } else {
            &decline.title_en
        };
        let reason = if is_zh(brief) {
            &decline.reason_zh
        } else {
            &decline.reason_en
        };
        out.push_str(&format!(
            "\n\n**{}** {}\n{}",
            section_label(brief, "今天不跟", "DECLINED TODAY"),
            title,
            reason
        ));
    }
    let lessons = if is_zh(brief) {
        &memo.lessons_zh
    } else {
        &memo.lessons_en
    };
    if !lessons.is_empty() {
        out.push_str(&format!(
            "\n\n**{}**\n{}",
            section_label(brief, "留给下一次的经验", "LESSONS FOR NEXT TIME"),
            lessons
                .iter()
                .take(2)
                .map(|lesson| format!("- {lesson}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    Some(out)
}

fn taste_email_html(brief: &Brief) -> String {
    let Some(memo) = brief.taste_memo.as_ref() else {
        return String::new();
    };
    let summary = if is_zh(brief) {
        &memo.summary_zh
    } else {
        &memo.summary_en
    };
    let mut body = format!(
        "<div style=\"margin:24px 0;padding:18px 20px;border-radius:18px;background:#edf1e7;\">
           <div style=\"font-size:10px;font-weight:800;letter-spacing:.1em;color:#72805c;text-transform:uppercase;\">今日品味判断 · TODAY'S TASTE CALL</div>
           <h2 style=\"margin:7px 0 5px;font-size:19px;line-height:1.3;color:#332d27;\">{}</h2>",
        escape_html(summary)
    );
    if let Some(bet) = memo.bets.first() {
        body.push_str(&format!(
            "<p style=\"margin:12px 0 0;color:#596449;font-size:12px;line-height:1.6;\"><b>值得下注：</b> {} · {}</p>
             <p style=\"margin:5px 0 0;color:#596449;font-size:12px;line-height:1.6;\">{}</p>",
            escape_html(if is_zh(brief) { &bet.title_zh } else { &bet.title_en }),
            escape_html(if is_zh(brief) { &bet.verdict_zh } else { &bet.verdict_en }),
            escape_html(if is_zh(brief) { &bet.why_zh } else { &bet.why_en })
        ));
    }
    if let Some(decline) = memo.declines.first() {
        body.push_str(&format!(
            "<p style=\"margin:12px 0 0;padding-top:10px;border-top:1px solid #dce3d2;color:#72805c;font-size:11px;line-height:1.55;\"><b>今天不跟：</b> {} — {}</p>",
            escape_html(if is_zh(brief) { &decline.title_zh } else { &decline.title_en }),
            escape_html(if is_zh(brief) { &decline.reason_zh } else { &decline.reason_en })
        ));
    }
    let lessons = if is_zh(brief) {
        &memo.lessons_zh
    } else {
        &memo.lessons_en
    };
    if !lessons.is_empty() {
        body.push_str(&format!(
            "<p style=\"margin:12px 0 0;color:#72805c;font-size:11px;line-height:1.55;\"><b>经验：</b> {}</p>",
            escape_html(&lessons[0])
        ));
    }
    body.push_str("</div>");
    body
}

fn creator_title<'a>(angle: &'a CreatorAngle, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if angle.title_zh.is_empty() {
            &angle.title_en
        } else {
            &angle.title_zh
        }
    } else if angle.title_en.is_empty() {
        &angle.title_zh
    } else {
        &angle.title_en
    }
}

fn creator_hook<'a>(angle: &'a CreatorAngle, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if angle.hook_zh.is_empty() {
            &angle.hook_en
        } else {
            &angle.hook_zh
        }
    } else if angle.hook_en.is_empty() {
        &angle.hook_zh
    } else {
        &angle.hook_en
    }
}

fn creator_angle<'a>(angle: &'a CreatorAngle, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if angle.angle_zh.is_empty() {
            &angle.angle_en
        } else {
            &angle.angle_zh
        }
    } else if angle.angle_en.is_empty() {
        &angle.angle_zh
    } else {
        &angle.angle_en
    }
}

fn creator_format<'a>(angle: &'a CreatorAngle, brief: &Brief) -> &'a str {
    if is_zh(brief) {
        if angle.format_zh.is_empty() {
            &angle.format_en
        } else {
            &angle.format_zh
        }
    } else if angle.format_en.is_empty() {
        &angle.format_zh
    } else {
        &angle.format_en
    }
}

fn is_zh(brief: &Brief) -> bool {
    brief.lang.starts_with("zh")
}

fn localized<'a>(brief: &Brief, zh: &'a str, en: &'a str) -> &'a str {
    if is_zh(brief) {
        if zh.is_empty() { en } else { zh }
    } else if en.is_empty() {
        zh
    } else {
        en
    }
}

fn slot_label(brief: &Brief) -> &'static str {
    if is_zh(brief) {
        match brief.slot.as_str() {
            "evening" => "晚报",
            _ => "早报",
        }
    } else {
        match brief.slot.as_str() {
            "evening" => "Evening",
            _ => "Morning",
        }
    }
}

fn letter_label(brief: &Brief) -> &'static str {
    if is_zh(brief) {
        match brief.slot.as_str() {
            "evening" => "晚报",
            _ => "晨读信",
        }
    } else {
        match brief.slot.as_str() {
            "evening" => "Evening Letter",
            _ => "Morning Letter",
        }
    }
}

fn greeting(brief: &Brief) -> &'static str {
    if is_zh(brief) {
        match brief.slot.as_str() {
            "evening" => "晚上好。",
            _ => "早上好。",
        }
    } else {
        match brief.slot.as_str() {
            "evening" => "Good evening.",
            _ => "Good morning.",
        }
    }
}

fn intro(brief: &Brief, count: usize) -> String {
    if is_zh(brief) {
        format!("今天有 {} 个信号值得你停下来看看。", count.max(1))
    } else {
        format!("{} signals are worth pausing for today.", count.max(1))
    }
}

fn sources_line(brief: &Brief) -> &'static str {
    section_label(
        brief,
        "替你读完全网高信号信源，只讲人话：发生了什么、跟你有什么关系、今天能怎么用。",
        "I read the network's high-signal sources and keep it plain: what happened, what it means for you, and what you can try today.",
    )
}

fn score_unit(brief: &Brief) -> &'static str {
    if is_zh(brief) { "分" } else { "pts" }
}

fn action_metrics(brief: &Brief, action: &ActionOption) -> String {
    if is_zh(brief) {
        format!(
            "影响 {:.0} · 可行 {:.0} · 速度 {:.0} · 置信 {:.0}%",
            action.impact,
            action.feasibility,
            action.speed,
            action.confidence * 100.0
        )
    } else {
        format!(
            "Impact {:.0} · Feasible {:.0} · Speed {:.0} · Confidence {:.0}%",
            action.impact,
            action.feasibility,
            action.speed,
            action.confidence * 100.0
        )
    }
}

fn section_label(brief: &Brief, zh: &'static str, en: &'static str) -> &'static str {
    if is_zh(brief) { zh } else { en }
}

fn public_brief_url() -> Option<String> {
    let base = std::env::var("PUBLIC_SITE_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "https://anthonyhann.github.io/ai-news-rss".into());
    let base = base.trim_end_matches('/');
    Some(format!("{base}/#/briefs"))
}

fn truncate_bytes(value: String, limit: usize) -> String {
    if value.len() <= limit {
        return value;
    }
    let mut end = limit.saturating_sub(3);
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &value[..end])
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        ActionOption, ActionPlan, AgendaBet, AgendaEvidence, AgendaPack, BriefSection,
        CreatorAngle, CreatorPack, DealItem, IntelItem, LeaderSignal, OpportunityPack, TasteBet,
        TasteDecline, TasteMemo, TopSignal,
    };

    fn sample_brief() -> Brief {
        let signal = TopSignal {
            story_id: "s1".into(),
            title_zh: "OpenAI 发布新的多模态推理模型".into(),
            title_en: "OpenAI introduces a new multimodal reasoning model".into(),
            summary_zh: "新的模型支持更长上下文和工具调用。".into(),
            summary_en: "The model adds longer context and tool use.".into(),
            why_it_matters: "模型能力与工具调用正在合并。".into(),
            why_it_matters_en: "Model capabilities and tool use are converging.".into(),
            user_tip_zh: "拿一张工作截图，让新模型整理成三条待办，看看是否比现在快。".into(),
            user_tip_en:
                "Give the new model a work screenshot and ask for three action items, then compare the speed."
                    .into(),
            score: 93.0,
            url: "https://example.com/openai".into(),
            ..Default::default()
        };
        let second = TopSignal {
            story_id: "s2".into(),
            title_zh: "DeepSeek 下调 API 价格".into(),
            title_en: "DeepSeek cuts API prices".into(),
            summary_zh: "推理成本发生变化。".into(),
            summary_en: "Inference cost changes.".into(),
            why_it_matters: "值得做一次成本验证。".into(),
            user_tip_zh: "用你最近一次 API 账单估算，看看同样的任务能省多少钱。".into(),
            user_tip_en:
                "Use your latest API bill to estimate how much the same task would cost now.".into(),
            score: 88.0,
            url: "https://example.com/deepseek".into(),
            ..Default::default()
        };
        let action = ActionOption {
            title: "做一次 30 分钟验证".into(),
            title_en: "Run a 30-minute validation".into(),
            why_now: "先验证最小假设。".into(),
            why_now_en: "Validate the smallest assumption first.".into(),
            impact: 8.0,
            feasibility: 8.0,
            speed: 7.0,
            confidence: 0.72,
            evidence: vec!["https://example.com/openai".into()],
        };
        Brief {
            lang: "zh".into(),
            date: "2026-11-21".into(),
            slot: "morning".into(),
            executive_summary: vec!["OpenAI 发布新的多模态推理模型".into()],
            sections: vec![BriefSection {
                title_zh: "模型与产品".into(),
                title_en: "Models & Products".into(),
                items: vec![signal.clone()],
            }],
            top_signals: vec![signal, second],
            action_plan: Some(ActionPlan {
                date: "2026-11-21".into(),
                candidates: vec![],
                top_action: Some(action.clone()),
                experiments: vec![action],
                watchlist: vec!["关注社区反馈".into()],
                watchlist_en: vec!["Watch community feedback".into()],
                summary: String::new(),
                summary_en: String::new(),
                model: "test".into(),
            }),
            creator_pack: Some(CreatorPack {
                daily_theme_zh: "AI 工具正在从回答问题走向替你完成工作。".into(),
                daily_theme_en: "AI tools are moving from answering to doing the work.".into(),
                audience_tension_zh: "读者想知道这次更新到底能不能省时间。".into(),
                audience_tension_en: "Readers want to know whether this saves real time.".into(),
                angles: vec![CreatorAngle {
                    story_id: "s1".into(),
                    title_zh: "OpenAI 发布新的多模态推理模型".into(),
                    title_en: "OpenAI introduces a new multimodal reasoning model".into(),
                    hook_zh: "别急着换工具：先看它到底改变了哪一步。".into(),
                    hook_en: "Before switching tools, see what actually changed.".into(),
                    angle_zh: "从普通人一天的文档工作出发，而不是从参数出发。".into(),
                    angle_en: "Start with one real document task, not the model specs.".into(),
                    format_zh: "30 秒短视频 + 3 张图文卡".into(),
                    format_en: "30-second short video + 3-slide carousel".into(),
                    evidence_zh: "官方发布和原文链接。".into(),
                    evidence_en: "Official announcement and source link.".into(),
                    counterpoint_zh: "先用真实任务验证，不要只看演示。".into(),
                    counterpoint_en: "Test a real task before trusting the demo.".into(),
                    source_url: "https://example.com/openai".into(),
                }],
            }),
            taste_memo: Some(TasteMemo {
                summary_zh: "今天值得下注的是能用一个真实任务证明的工作方式变化。".into(),
                summary_en: "The worthwhile bet is a workflow change proved by one real task."
                    .into(),
                bets: vec![TasteBet {
                    story_id: "s1".into(),
                    title_zh: "OpenAI 发布新的多模态推理模型".into(),
                    title_en: "OpenAI introduces a new multimodal reasoning model".into(),
                    verdict_zh: "值得做，但先补自己的考场".into(),
                    verdict_en: "Worth doing, but add your own test first".into(),
                    why_zh: "这条题需要你的实测，而不是转述发布说明。".into(),
                    why_en: "This needs your own test, not a launch-post recap.".into(),
                    proof_zh: "补一次真实任务对比。".into(),
                    proof_en: "Add one real-task comparison.".into(),
                    caveat_zh: "如果无法实测，就降级为证据。".into(),
                    caveat_en: "If you cannot test it, demote it to evidence.".into(),
                }],
                declines: vec![TasteDecline {
                    title_zh: "没有自己考场的新模型首发速报".into(),
                    title_en: "Launch-day speed report without a test".into(),
                    reason_zh: "速度不是个人创作者的护城河。".into(),
                    reason_en: "Speed is not a solo creator's moat.".into(),
                }],
                lessons_zh: vec!["遮掉工具名后还成立，才是判断。".into()],
                lessons_en: vec!["A judgment survives after every tool name is removed.".into()],
            }),
            agenda_pack: Some(AgendaPack {
                date: "2026-11-21".into(),
                window_days: 30,
                theme_zh: "竞争焦点从模型参数转向推理成本与可靠性".into(),
                theme_en: "Competition is shifting from model parameters to inference cost and reliability".into(),
                thesis_zh: "过去 30 天的访谈与工程信号指向同一个方向。".into(),
                thesis_en: "Interviews and engineering signals from the past 30 days point in one direction.".into(),
                narrative_zh: "先看访谈，再用社区与工程信号交叉验证。".into(),
                narrative_en: "Start with interviews, then cross-check with community and engineering signals.".into(),
                consensus_zh: "稳定、便宜地跑起来比单次演示更重要。".into(),
                consensus_en: "Reliable and cheap operation matters more than a one-off demo.".into(),
                tension_zh: "访谈给出方向，社区仍在追问成本与责任。".into(),
                tension_en: "Interviews give direction; communities still ask about cost and responsibility.".into(),
                impact_zh: "对我们的影响：选题要落到工作流和账单。".into(),
                impact_en: "For us: ground topics in workflow and bills.".into(),
                leader_signals: vec![LeaderSignal {
                    speaker: "AI CEO".into(),
                    title_zh: "长访谈：推理成本".into(),
                    title_en: "Long interview: inference cost".into(),
                    claim_zh: "访谈中承认成本仍是主要限制。".into(),
                    claim_en: "The interview acknowledges cost remains a major limit.".into(),
                    source_name: "Interview".into(),
                    source_url: "https://example.com/interview".into(),
                    published_at: None,
                }],
                bets: vec![AgendaBet {
                    id: "s1".into(),
                    story_ids: vec!["s1".into()],
                    title_zh: "推理成本这一期怎么做".into(),
                    title_en: "How to make the inference-cost episode".into(),
                    question_zh: "AI 变慢或变贵时，问题到底出在哪一段？".into(),
                    question_en: "When AI gets slower or more expensive, which part is to blame?".into(),
                    thesis_zh: "成本不是模型参数，而是完整链路。".into(),
                    thesis_en: "Cost is not a parameter; it is the whole path.".into(),
                    why_now_zh: "访谈与工程信号同时出现。".into(),
                    why_now_en: "Interview and engineering signals are converging.".into(),
                    impact_zh: "帮读者算清一笔真实账单。".into(),
                    impact_en: "Help readers calculate one real bill.".into(),
                    angle_zh: "用同一任务跑三种推理配置。".into(),
                    angle_en: "Run one task through three inference configurations.".into(),
                    proof_zh: "补一次延迟与成本对照。".into(),
                    proof_en: "Add a latency and cost comparison.".into(),
                    format_zh: "6 分钟实测".into(),
                    format_en: "6-minute test".into(),
                    hook_zh: "别急着换模型，先看账单。".into(),
                    hook_en: "Before switching models, read the bill.".into(),
                    counterpoint_zh: "如果瓶颈来自网络，结论要改。".into(),
                    counterpoint_en: "If the bottleneck is the network, change the conclusion.".into(),
                    heat: 8.0,
                    credibility: 8.0,
                    fit: 9.0,
                    virality: 7.0,
                    evidence: vec![AgendaEvidence {
                        title_zh: "推理成本".into(),
                        title_en: "Inference cost".into(),
                        source_name: "Interview".into(),
                        url: "https://example.com/interview".into(),
                    }],
                }],
                declines: vec![TasteDecline {
                    title_zh: "没有实测的 CEO 金句合集".into(),
                    title_en: "CEO quote roundup without a test".into(),
                    reason_zh: "没有自己的工作流，就只是二次转述。".into(),
                    reason_en: "Without our own workflow, it is a second-hand recap.".into(),
                }],
                source_mix_zh: "访谈 + 工程 + 社区".into(),
                source_mix_en: "Interviews + engineering + community".into(),
                model: "test".into(),
            }),
            opportunity_pack: Some(OpportunityPack {
                intel: vec![IntelItem {
                    story_id: "s1".into(),
                    title_zh: "OpenAI 发布新的多模态推理模型".into(),
                    title_en: "OpenAI introduces a new multimodal reasoning model".into(),
                    fact_zh: "新模型支持更长上下文和工具调用。".into(),
                    fact_en: "The model adds longer context and tool use.".into(),
                    judgment_zh: "先看它是否减少一个真实工作步骤。".into(),
                    judgment_en: "Check whether it removes a real workflow step.".into(),
                    verification_zh: "已回到官方一手来源；关键数字仍以原文为准。".into(),
                    verification_en: "Checked against a first-party source; key figures still need to be read in the original.".into(),
                    source_name: "OpenAI".into(),
                    source_url: "https://example.com/openai".into(),
                }],
                deals: vec![DealItem {
                    title_zh: "新模型免费试用一个月".into(),
                    title_en: "One-month free trial for the new model".into(),
                    offer_zh: "官方提供一个月免费试用额度。".into(),
                    offer_en: "The official page offers one month of free trial usage.".into(),
                    eligibility_zh: "以官方活动页的账号、地区和资格要求为准。".into(),
                    eligibility_en: "Check the account, region and eligibility rules on the official page.".into(),
                    expiry_zh: "限时活动；具体截止时间以官方页面为准。".into(),
                    expiry_en: "Time-limited offer; confirm the exact deadline on the official page.".into(),
                    verification_zh: "已回到官方一手来源；领取前仍需复核。".into(),
                    verification_en: "Checked against a first-party source; recheck before claiming.".into(),
                    risk_zh: "仅限公开合法优惠。请勿使用共享账号、改区或绕过付费墙。".into(),
                    risk_en: "Public, lawful offers only. Never use shared accounts, region switching or paywall bypasses.".into(),
                    source_name: "OpenAI".into(),
                    source_url: "https://example.com/openai".into(),
                    ..Default::default()
                }],
                note_zh: "只收录公开合法、能回到来源的优惠。".into(),
                note_en: "Only publicly offered, lawful, source-backed offers are included.".into(),
            }),
            ..Default::default()
        }
    }

    #[test]
    fn a_template_contains_all_required_sections() {
        let brief = sample_brief();
        let card = feishu_digest_card(&brief);
        let rendered = card.to_string();
        assert!(rendered.contains("60 秒版"));
        assert!(!rendered.contains("今日头条"));
        assert!(rendered.contains("更多信号"));
        assert!(rendered.contains("看完整简报"));
        assert!(rendered.contains("今日可以写"));
        assert!(rendered.contains("今日品味判断"));
        assert!(rendered.contains("30 天主题雷达"));
        assert!(rendered.contains("竞争焦点从模型参数转向推理成本与可靠性"));
        assert!(rendered.contains("内容下注"));
        assert!(rendered.contains("情报与羊毛"));
        assert!(rendered.contains("新模型免费试用一个月"));
        assert!(rendered.contains("公开合法优惠"));
        assert!(!rendered.contains("\"tag\":\"action\""));
        assert!(rendered.contains("\"type\":\"open_url\""));
        assert!(rendered.contains("\"pc_url\""));
        assert!(rendered.contains("\"ios_url\""));
        assert!(rendered.contains("\"android_url\""));
        assert!(wecom_digest(&brief).contains("今天可以做什么"));
        assert!(telegram_digest(&brief).contains("<b>Po Radar"));
        assert!(wecom_digest(&brief).len() <= 4096);
        assert!(telegram_digest(&brief).len() <= 4096);
        let email = email_digest_html(&brief, None);
        assert!(email.contains("max-width:600px"));
        assert!(email.contains("OpenAI 发布新的多模态推理模型"));
        assert!(email.contains("OpenAI introduces a new multimodal reasoning model"));
        assert!(email.contains("CREATOR BOARD"));
        assert!(email.contains("TASTE CALL"));
        assert!(email.contains("30-DAY THEME RADAR"));
        assert!(email.contains("竞争焦点从模型参数转向推理成本与可靠性"));
        assert!(email.contains("INTEL & DEALS"));
        assert!(email.contains("LAWFUL OFFER"));
        assert!(email.contains("合规边界"));
        assert!(!email.contains("TODAY'S LEAD"));
        assert!(email.contains(&public_brief_url().unwrap()));
    }

    #[test]
    fn truncation_is_utf8_safe() {
        let value = truncate_bytes("中文内容".repeat(1000), 20);
        assert!(value.ends_with('…'));
        assert!(value.is_char_boundary(value.len() - '…'.len_utf8()));
    }

    #[test]
    fn english_evening_template_uses_english_chrome() {
        let mut brief = sample_brief();
        brief.lang = "en".into();
        brief.slot = "evening".into();
        let card = feishu_digest_card(&brief).to_string();
        assert!(card.contains("Evening Letter"));
        assert!(card.contains("Good evening."));
        assert!(card.contains("MORE SIGNALS"));
        assert!(!card.contains("TODAY'S LEAD"));
        assert!(card.contains("Check whether it removes a real workflow step."));
        assert!(card.contains("TRY IT TODAY"));
        assert!(card.contains("WHAT TO WRITE TODAY"));
        assert!(!card.contains("模型能力与工具调用正在合并。"));
        assert!(wecom_digest(&brief).contains("Good evening."));
        let mut zh = sample_brief();
        zh.slot = "evening".into();
        let email = email_digest_html(&zh, Some(&brief));
        assert!(email.contains("Good evening"));
        assert!(email.contains("晚上好"));
    }

    #[test]
    fn daily_report_keeps_lead_when_opportunity_is_absent() {
        let mut brief = sample_brief();
        brief.opportunity_pack = None;
        let card = feishu_digest_card(&brief).to_string();
        assert!(card.contains("今日头条"));
        assert!(card.contains("再看两条"));
        assert!(card.contains("这跟你有什么关系"));
        assert!(card.contains("今天可以怎么用"));
        assert!(!card.contains("更多信号"));
        let email = email_digest_html(&brief, None);
        assert!(email.contains("今日头条 · TODAY'S LEAD"));
    }

    #[test]
    #[ignore]
    fn write_bilingual_email_preview() {
        let path = std::env::var("PO_EMAIL_PREVIEW")
            .unwrap_or_else(|_| "/tmp/po-email-preview.html".into());
        let zh = sample_brief();
        let mut en = zh.clone();
        en.lang = "en".into();
        en.executive_summary = vec![
            "OpenAI introduces a new multimodal reasoning model (93 pts)".into(),
            "DeepSeek cuts API prices (88 pts)".into(),
        ];
        std::fs::write(path, email_digest_html(&zh, Some(&en))).unwrap();
    }
}
