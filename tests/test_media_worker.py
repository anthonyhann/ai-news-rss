import json
import tempfile
import unittest
from pathlib import Path

from media_worker import sync_and_fetch_media as worker


class LocalWorkerTests(unittest.TestCase):
    def test_parse_timestamp_seconds_supports_short_and_long_forms(self):
        self.assertEqual(worker.parse_timestamp_seconds("jump to 14:25"), 865)
        self.assertEqual(worker.parse_timestamp_seconds("chapter 1:02:03"), 3723)
        self.assertIsNone(worker.parse_timestamp_seconds("no timestamp here"))

    def test_pick_highlight_uses_most_liked_timestamp_comment(self):
        comments = [
            {"text": "great video", "like_count": 500},
            {"text": "the real point is at 12:30", "like_count": 120, "author": "po"},
            {"text": "another point at 20:00", "like_count": 80},
        ]
        highlight = worker.pick_highlight(comments, duration=1200)
        self.assertEqual(highlight["start_seconds"], 750)
        self.assertEqual(highlight["end_seconds"], 762)
        self.assertTrue(highlight["matched_comment_timestamp"])
        self.assertEqual(highlight["comment_author"], "po")

    def test_pick_highlight_clamps_to_video_duration(self):
        highlight = worker.pick_highlight([], duration=20)
        self.assertEqual(highlight["start_seconds"], 8)
        self.assertEqual(highlight["end_seconds"], 20)

    def test_clip_topics_use_video_candidates_even_when_top_topics_are_articles(self):
        payload = {
            "top_candidates": [
                {"story_id": "article", "tier": "S", "final_viral_score": 95, "url": "https://example.com"},
            ],
            "video_candidates": [
                {
                    "story_id": "video",
                    "tier": "A",
                    "final_viral_score": 78,
                    "url": "https://www.youtube.com/watch?v=abc123xyz",
                    "video_url": "https://www.youtube.com/watch?v=abc123xyz",
                }
            ],
        }
        clips = worker.select_clip_topics(payload, 5)
        self.assertEqual(clips[0]["story_id"], "video")

    def test_dry_run_writes_brief_storyboard_and_skips_yt_dlp(self):
        payload = {
            "schema_version": 1,
            "generated_at": "2026-12-16T00:00:00Z",
            "window_days": 7,
            "total_collected": 2,
            "top_candidates": [
                {
                    "story_id": "yt-1",
                    "tier": "S",
                    "tier_label_zh": "S级 · 全网共振",
                    "final_viral_score": 93.0,
                    "score": 80.0,
                    "priority": 100.0,
                    "title_zh": "领袖长访谈：Agent 的下一步",
                    "title_en": "Leader interview: the next agent step",
                    "summary_zh": "访谈讨论 Agent 的可靠性与成本。",
                    "summary_en": "The interview discusses agent reliability and cost.",
                    "url": "https://www.youtube.com/watch?v=abc123xyz",
                    "video_url": "https://www.youtube.com/watch?v=abc123xyz",
                    "source": "Lex Fridman",
                    "source_names": ["Lex Fridman"],
                    "resonance_tags": ["OpenAI × 3"],
                },
                {
                    "story_id": "article-2",
                    "tier": "A",
                    "tier_label_zh": "A级 · 高潜选题",
                    "final_viral_score": 78.0,
                    "score": 78.0,
                    "priority": 0.0,
                    "title_zh": "官方发布新工具",
                    "title_en": "A new official tool",
                    "summary_zh": "",
                    "summary_en": "",
                    "url": "https://example.com/tool",
                    "video_url": None,
                    "source": "OpenAI Blog",
                    "source_names": ["OpenAI Blog"],
                    "resonance_tags": [],
                },
            ],
        }
        with tempfile.TemporaryDirectory() as tmp:
            feed_path = Path(tmp) / "daily_signals.json"
            feed_path.write_text(json.dumps(payload), encoding="utf-8")
            output_dir = Path(tmp) / "pool"
            exit_code = worker.main(
                [
                    "--feed-file",
                    str(feed_path),
                    "--output-dir",
                    str(output_dir),
                    "--dry-run",
                ]
            )
            self.assertEqual(exit_code, 0)
            date_dir = next(output_dir.iterdir())
            self.assertTrue((date_dir / "morning_brief.md").exists())
            self.assertTrue((date_dir / "radar_snapshot.json").exists())
            storyboard = json.loads((date_dir / "storyboard.json").read_text())
            self.assertEqual(len(storyboard["topics"]), 2)
            self.assertEqual(storyboard["topics"][0]["clip"]["status"], "dry_run")
            self.assertEqual(
                storyboard["topics"][1]["clip"]["status"], "skipped_no_youtube"
            )
            brief = (date_dir / "morning_brief.md").read_text(encoding="utf-8")
            self.assertIn("领袖长访谈", brief)
            self.assertIn("OpenAI × 3", brief)


if __name__ == "__main__":
    unittest.main()
