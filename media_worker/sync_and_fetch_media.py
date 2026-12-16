#!/usr/bin/env python3
"""Cloud media worker for Po Radar.

The cloud pipeline publishes daily_signals.json. This script runs in GitHub
Actions (or locally for debugging), selects the highest-signal topics,
extracts a timestamped clip from YouTube comments with yt-dlp, and writes a
Markdown brief plus a storyboard.json for downstream editing tools.
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import re
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

DEFAULT_FEED_URL = os.environ.get(
    "PO_RADAR_FEED_URL",
    "https://anthonyhann.github.io/ai-news-rss/data/daily_signals.json",
)
SHANGHAI_TZ = timezone(timedelta(hours=8))

YOUTUBE_HOST_RE = re.compile(
    r"(?:https?://)?(?:www\.)?(?:youtube\.com/(?:watch\?[^\s]*v=|shorts/)|youtu\.be/)([A-Za-z0-9_-]{6,})",
    re.IGNORECASE,
)
TIMESTAMP_RE = re.compile(r"(?<![\d:])(?:(\d{1,2}):)?(\d{1,2}):([0-5]\d)(?![\d:])")


def shanghai_now() -> datetime:
    return datetime.now(SHANGHAI_TZ)


def fetch_json(url: str, timeout: int = 30) -> dict[str, Any]:
    request = urllib.request.Request(
        url,
        headers={
            "User-Agent": "po-radar-media-worker/1.0",
            "Accept": "application/json",
        },
    )
    with urllib.request.urlopen(request, timeout=timeout) as response:
        payload = json.loads(response.read().decode("utf-8"))
    if not isinstance(payload, dict):
        raise ValueError("radar feed must be a JSON object")
    return payload


def load_radar(
    *,
    feed_url: str,
    feed_file: str | None,
    repo_dir: str | None,
    git_pull: bool,
) -> dict[str, Any]:
    if feed_file:
        return json.loads(Path(feed_file).expanduser().read_text(encoding="utf-8"))

    if repo_dir:
        repo = Path(repo_dir).expanduser()
        if git_pull:
            subprocess.run(
                ["git", "-C", str(repo), "pull", "--rebase"],
                check=True,
                timeout=120,
            )
        local_file = repo / "data" / "daily_signals.json"
        if local_file.exists():
            return json.loads(local_file.read_text(encoding="utf-8"))

    return fetch_json(feed_url)


def is_youtube_url(value: str) -> bool:
    return bool(value and YOUTUBE_HOST_RE.search(value))


def parse_timestamp_seconds(text: str) -> int | None:
    for match in TIMESTAMP_RE.finditer(text or ""):
        hours = int(match.group(1) or 0)
        minutes = int(match.group(2))
        seconds = int(match.group(3))
        if match.group(1) is not None and (minutes >= 60 or seconds >= 60):
            continue
        return hours * 3600 + minutes * 60 + seconds
    return None


def format_yt_timestamp(total_seconds: int) -> str:
    total_seconds = max(0, int(total_seconds))
    hours, remainder = divmod(total_seconds, 3600)
    minutes, seconds = divmod(remainder, 60)
    return f"{hours:02d}:{minutes:02d}:{seconds:02d}"


def pick_highlight(
    comments: list[dict[str, Any]],
    duration: int | float | None,
    clip_seconds: int = 12,
) -> dict[str, Any]:
    top_comments = sorted(
        (comment for comment in comments if isinstance(comment, dict)),
        key=lambda comment: _safe_int(comment.get("like_count")),
        reverse=True,
    )
    max_duration = _safe_int(duration) if duration else 0
    selected_comment = None
    start = None
    for comment in top_comments[:40]:
        text = str(comment.get("text") or "")
        found = parse_timestamp_seconds(text)
        if found is None:
            continue
        if max_duration and found >= max_duration:
            continue
        start = found
        selected_comment = comment
        break

    if start is None:
        start = min(30, max(0, max_duration - clip_seconds)) if max_duration else 30
    end = start + clip_seconds
    if max_duration and end > max_duration:
        end = max_duration
        start = max(0, end - clip_seconds)

    return {
        "start_seconds": int(start),
        "end_seconds": int(end),
        "comment": str(selected_comment.get("text") or "") if selected_comment else "",
        "comment_author": str(selected_comment.get("author") or "") if selected_comment else "",
        "comment_likes": _safe_int(selected_comment.get("like_count")) if selected_comment else 0,
        "matched_comment_timestamp": bool(selected_comment),
    }


def _safe_int(value: Any) -> int:
    try:
        return max(0, int(value or 0))
    except (TypeError, ValueError):
        return 0


def fetch_youtube_details(
    video_url: str,
    *,
    yt_dlp: str = "yt-dlp",
    timeout: int = 120,
    max_comments: int = 60,
) -> dict[str, Any]:
    cookies_path = youtube_cookies_path()
    command = [
        yt_dlp,
        "--skip-download",
        "--dump-single-json",
        "--write-comments",
        "--no-warnings",
        "--no-playlist",
        "--extractor-args",
        f"youtube:max_comments={max_comments},all,0",
        video_url,
    ]
    if cookies_path:
        command[1:1] = ["--cookies", str(cookies_path)]
    result = subprocess.run(
        command,
        check=True,
        capture_output=True,
        text=True,
        timeout=timeout,
    )
    stdout = result.stdout.strip()
    if not stdout:
        raise RuntimeError("yt-dlp returned empty metadata")
    try:
        return json.loads(stdout)
    except json.JSONDecodeError:
        for line in reversed(stdout.splitlines()):
            line = line.strip()
            if line.startswith("{"):
                return json.loads(line)
        raise


def download_clip(
    video_url: str,
    start_seconds: int,
    end_seconds: int,
    output_path: Path,
    *,
    yt_dlp: str = "yt-dlp",
    timeout: int = 180,
) -> Path:
    cookies_path = youtube_cookies_path()
    output_path.parent.mkdir(parents=True, exist_ok=True)
    section = (
        f"*{format_yt_timestamp(start_seconds)}-{format_yt_timestamp(end_seconds)}"
    )
    command = [
        yt_dlp,
        "-f",
        "bv*[height<=1080][ext=mp4]+ba[ext=m4a]/b[ext=mp4]/b",
        "--download-sections",
        section,
        "--force-keyframes-at-cuts",
        "--no-playlist",
        "--no-warnings",
        "-o",
        str(output_path),
        video_url,
    ]
    if cookies_path:
        command[1:1] = ["--cookies", str(cookies_path)]
    subprocess.run(
        command,
        check=True,
        capture_output=True,
        text=True,
        timeout=timeout,
    )
    if not output_path.exists():
        raise RuntimeError(f"yt-dlp finished without creating {output_path}")
    return output_path


def youtube_cookies_path() -> Path | None:
    raw = os.environ.get("YOUTUBE_COOKIES_B64", "").strip()
    if not raw:
        return None
    try:
        decoded = base64.b64decode(raw)
    except Exception:
        return None
    path = Path(tempfile.gettempdir()) / "po-radar-youtube-cookies.txt"
    path.write_bytes(decoded)
    path.chmod(0o600)
    return path


def _sort_topics(candidates: list[dict[str, Any]]) -> list[dict[str, Any]]:
    tier_rank = {"S": 0, "A": 1, "B": 2, "C": 3}
    return sorted(
        candidates,
        key=lambda item: (
            tier_rank.get(str(item.get("tier") or "C"), 9),
            -float(item.get("final_viral_score") or 0),
            -float(item.get("priority") or 0),
            -float(item.get("score") or 0),
        ),
    )


def select_topics(candidates: list[dict[str, Any]], limit: int) -> list[dict[str, Any]]:
    return _sort_topics(candidates)[: max(1, limit)]


def topic_key(item: dict[str, Any]) -> str:
    return str(item.get("story_id") or item.get("url") or "")


def select_clip_topics(payload: dict[str, Any], limit: int) -> list[dict[str, Any]]:
    candidates = payload.get("video_candidates")
    if not isinstance(candidates, list) or not candidates:
        top_candidates = payload.get("top_candidates")
        candidates = [
            item
            for item in (top_candidates if isinstance(top_candidates, list) else [])
            if item.get("video_url") or is_youtube_url(str(item.get("url") or ""))
        ]
    with_video = [
        item
        for item in candidates
        if isinstance(item, dict)
        and (item.get("video_url") or is_youtube_url(str(item.get("url") or "")))
    ]
    return _sort_topics(with_video)[: max(1, limit)]


def _localized_title(item: dict[str, Any], lang: str = "zh") -> str:
    if lang == "en":
        return str(item.get("title_en") or item.get("title_zh") or "Untitled")
    return str(item.get("title_zh") or item.get("title_en") or "Untitled")


def _localized_summary(item: dict[str, Any], lang: str = "zh") -> str:
    if lang == "en":
        return str(item.get("summary_en") or item.get("summary_zh") or "")
    return str(item.get("summary_zh") or item.get("summary_en") or "")


def build_storyboard(
    payload: dict[str, Any],
    topics: list[dict[str, Any]],
) -> dict[str, Any]:
    return {
        "schema_version": 1,
        "generated_at": shanghai_now().isoformat(timespec="seconds"),
        "feed_generated_at": payload.get("generated_at"),
        "date": shanghai_now().strftime("%Y-%m-%d"),
        "source": "Po Radar · daily_signals.json",
        "topics": topics,
    }


def write_morning_brief(
    path: Path,
    payload: dict[str, Any],
    topics: list[dict[str, Any]],
    *,
    lang: str = "zh",
) -> None:
    today = shanghai_now().strftime("%Y-%m-%d")
    lines = [
        f"# {today} 全网共振 AI 爆款选题雷达",
        "",
        f"- Cloud snapshot: `{payload.get('generated_at', 'unknown')}`",
        f"- Window: {payload.get('window_days', 7)} days",
        f"- Topics: {len(topics)}",
        "",
    ]
    for index, topic in enumerate(topics, 1):
        score = float(topic.get("final_viral_score") or 0)
        raw_score = float(topic.get("score") or 0)
        tier = topic.get("tier") or "B"
        tier_label = (
            topic.get("tier_label_zh") if lang == "zh" else topic.get("tier_label_en")
        ) or tier
        resonance = topic.get("resonance_tags") or []
        sources = topic.get("source_names") or ([topic.get("source")] if topic.get("source") else [])
        lines.extend(
            [
                f"## {index}. [{tier_label} | {score:.1f}分] {_localized_title(topic, lang)}",
                f"- 编辑分: {raw_score:.1f} · 优先级: {float(topic.get('priority') or 0):.0f}",
                f"- 来源: {', '.join(str(source) for source in sources if source)}",
                f"- 共振标签: {', '.join(resonance) if resonance else '单源信号'}",
                f"- 原链接: {topic.get('url') or ''}",
            ]
        )
        summary = _localized_summary(topic, lang).strip()
        if summary:
            lines.append(f"- 摘要: {summary}")
        clip = topic.get("clip") or {}
        if clip:
            status = clip.get("status") or "unknown"
            start = clip.get("start_seconds")
            end = clip.get("end_seconds")
            lines.append(
                f"- 切片: {clip.get('path') or '未生成'} "
                f"({start}s–{end}s, {status})"
            )
            if clip.get("comment"):
                lines.append(
                    f"- 高赞评论线索: {str(clip['comment']).replace(chr(10), ' ')[:180]}"
                )
        lines.append("")
    path.write_text("\n".join(lines), encoding="utf-8")


def process_topic(
    topic: dict[str, Any],
    index: int,
    output_dir: Path,
    *,
    yt_dlp: str,
    dry_run: bool,
    no_clip: bool,
    clip_seconds: int,
    timeout: int,
) -> dict[str, Any]:
    enriched = dict(topic)
    video_url = topic.get("video_url") or (
        topic.get("url") if is_youtube_url(str(topic.get("url") or "")) else None
    )
    if not video_url:
        enriched["clip"] = {"status": "skipped_no_youtube"}
        return enriched

    if dry_run:
        enriched["clip"] = {
            "status": "dry_run",
            "video_url": video_url,
            "start_seconds": 30,
            "end_seconds": 30 + clip_seconds,
        }
        return enriched

    try:
        details = fetch_youtube_details(video_url, yt_dlp=yt_dlp, timeout=timeout)
        duration = details.get("duration")
        comments = details.get("comments") or []
        highlight = pick_highlight(comments, duration, clip_seconds=clip_seconds)
        clip = {
            **highlight,
            "status": "selected",
            "video_url": video_url,
            "video_title": details.get("title") or "",
            "duration_seconds": duration,
        }
        if not no_clip:
            clip_path = output_dir / f"topic_{index:02d}_assets" / "yt_highlight_clip.mp4"
            download_clip(
                video_url,
                highlight["start_seconds"],
                highlight["end_seconds"],
                clip_path,
                yt_dlp=yt_dlp,
                timeout=timeout,
            )
            clip["path"] = str(clip_path)
            clip["status"] = "downloaded"
        elif highlight.get("matched_comment_timestamp"):
            clip["status"] = "comment_timestamp_found"
        enriched["clip"] = clip
    except Exception as error:  # noqa: BLE001 - one failed video must not stop the brief
        enriched["clip"] = {
            "status": "error",
            "video_url": video_url,
            "error": str(error),
        }
    return enriched


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Pull Po Radar daily_signals.json and prepare YouTube clips."
    )
    parser.add_argument("--feed-url", default=DEFAULT_FEED_URL)
    parser.add_argument("--feed-file", help="Read daily_signals.json from a local file")
    parser.add_argument("--repo-dir", help="Read data/daily_signals.json from a git checkout")
    parser.add_argument(
        "--git-pull",
        action="store_true",
        help="Run git pull --rebase before reading repo-dir",
    )
    parser.add_argument(
        "--output-dir",
        default="data/media_pool",
        help="Base directory; a YYYYMMDD folder is created below it",
    )
    parser.add_argument("--brief-limit", type=int, default=8)
    parser.add_argument("--clip-limit", type=int, default=5)
    parser.add_argument("--clip-seconds", type=int, default=12)
    parser.add_argument("--yt-dlp", default=os.environ.get("YT_DLP", "yt-dlp"))
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--lang", choices=["zh", "en"], default="zh")
    parser.add_argument("--dry-run", action="store_true", help="Do not call yt-dlp")
    parser.add_argument("--no-clip", action="store_true", help="Inspect comments but do not download")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    try:
        payload = load_radar(
            feed_url=args.feed_url,
            feed_file=args.feed_file,
            repo_dir=args.repo_dir,
            git_pull=args.git_pull,
        )
    except (OSError, ValueError, json.JSONDecodeError, urllib.error.URLError) as error:
        print(f"error: could not load radar feed: {error}", file=sys.stderr)
        return 1

    candidates = payload.get("top_candidates")
    if not isinstance(candidates, list):
        print("error: daily_signals.json has no top_candidates array", file=sys.stderr)
        return 1

    topics = select_topics(candidates, args.brief_limit)
    clip_topics = select_clip_topics(payload, args.clip_limit)
    date_dir = Path(args.output_dir).expanduser() / shanghai_now().strftime("%Y%m%d")
    date_dir.mkdir(parents=True, exist_ok=True)
    (date_dir / "radar_snapshot.json").write_text(
        json.dumps(payload, ensure_ascii=False, indent=2),
        encoding="utf-8",
    )

    clip_results: dict[str, dict[str, Any]] = {}
    for index, topic in enumerate(clip_topics, 1):
        enriched = process_topic(
            topic,
            index,
            date_dir,
            yt_dlp=args.yt_dlp,
            dry_run=args.dry_run,
            no_clip=args.no_clip,
            clip_seconds=args.clip_seconds,
            timeout=args.timeout,
        )
        clip_results[topic_key(topic)] = enriched.get("clip") or {
            "status": "unknown"
        }

    enriched_topics = []
    brief_keys: set[str] = set()
    for topic in topics:
        key = topic_key(topic)
        brief_keys.add(key)
        enriched = dict(topic)
        if key in clip_results:
            enriched["clip"] = clip_results[key]
        elif topic.get("video_url") or is_youtube_url(str(topic.get("url") or "")):
            enriched["clip"] = {"status": "brief_only"}
        else:
            enriched["clip"] = {"status": "skipped_no_youtube"}
        enriched_topics.append(enriched)
    for topic in clip_topics:
        key = topic_key(topic)
        if key in brief_keys:
            continue
        enriched = dict(topic)
        enriched["clip"] = clip_results.get(key, {"status": "unknown"})
        enriched["clip_only"] = True
        enriched_topics.append(enriched)

    storyboard = build_storyboard(payload, enriched_topics)
    (date_dir / "storyboard.json").write_text(
        json.dumps(storyboard, ensure_ascii=False, indent=2),
        encoding="utf-8",
    )
    brief_path = date_dir / "morning_brief.md"
    write_morning_brief(brief_path, payload, enriched_topics, lang=args.lang)
    print(
        json.dumps(
            {
                "status": "ok",
                "output_dir": str(date_dir),
                "brief": str(brief_path),
                "storyboard": str(date_dir / "storyboard.json"),
                "topics": len(enriched_topics),
                "clips": sum(
                    1
                    for topic in enriched_topics
                    if (topic.get("clip") or {}).get("status") == "downloaded"
                ),
            },
            ensure_ascii=False,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
