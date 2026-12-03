# Official Deals Catalog

Every entry must point to a public, official offer page. The collector fetches
the page, checks for the configured keywords, detects 404/410 and expired-page
language, and stores the result in SQLite.

Required fields:

- `id`: stable identifier used for cross-day deduplication.
- `provider`, `offer_type`, `priority`
- `title_zh` / `title_en`
- `offer_zh` / `offer_en`
- `eligibility_zh` / `eligibility_en`
- `expiry_zh` / `expiry_en`
- `official_url`, `source_name`
- `keywords`: at least one phrase expected on the official page.

Optional fields:

- `enabled`: default `true`
- `expires_at`: RFC3339 or `YYYY-MM-DD`

Allowed `offer_type` values include `free_tier`, `trial`, `student`, `credits`
and `open_source`. These values power the web filters.

Do not add shared accounts, region switching, paywall bypasses, account
top-ups, cracked software, bulk registration or unverified gray-market offers.
