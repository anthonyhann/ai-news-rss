# Cloud Media Worker

`sync_and_fetch_media.py` is the GitHub Actions media step for the daily
resonance radar. It reads `daily_signals.json`, takes the top S/A/B topics,
uses `yt-dlp` to inspect comments for timestamp clues, downloads a short
YouTube clip, and writes:

- `morning_brief.md`
- `storyboard.json`
- `radar_snapshot.json`

The workflow uploads the result as `po-radar-media-YYYYMMDD` (30-day artifact
retention). `YOUTUBE_COOKIES_B64` is optional; without it, YouTube may return
login or rate-limit errors, which are recorded per video without failing the
whole brief.

Debug locally without downloading videos:

```bash
python3 media_worker/sync_and_fetch_media.py \
  --feed-file web/public/data/daily_signals.json \
  --output-dir data/media_pool \
  --dry-run
```
