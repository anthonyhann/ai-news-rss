# Resonance Radar

`config_sources.yaml` defines the cross-platform entities and scoring window.
`ainews radar` reads the recent stories from SQLite, counts the distinct source
dimensions for each entity, and writes `daily_signals.json`.

Scoring:

- base: editorial score (`score`)
- priority bonus: leader interview 8, leader post 6, technical expert 4, long interview 2
- resonance bonus: `(distinct dimensions - 1) * 12`, capped at 36
- tiers: S ≥ 85, A ≥ 70, B ≥ 55, C otherwise

The file is also written to `web/public/data/daily_signals.json` during
`ainews export`, and is included in the `state` branch snapshot.
