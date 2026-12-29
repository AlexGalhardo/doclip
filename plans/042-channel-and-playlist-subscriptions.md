# 042 — Channel and playlist subscriptions with scheduled checks

- Priority: P2 (inspired by Downbit Subscriptions, planned for post-v0.19.0). Effort: L. Risk: MED.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 039 (expanded sites), 041 (`doclip` CLI).
- Surfaces: `desktop/database/migrations/`, `web/database/migrations/`, `mobile/database/migrations/`, `shared/domain.rs`, `shared/store.rs`, `desktop/`, `web/`, `mobile/`, `design/v2/`.

## Why

Users who follow YouTube channels, podcasts, SoundCloud artists, or recurring playlists currently have to re-run `download_playlist` manually to check for new uploads. Downbit's **Subscriptions** model lets users subscribe to a channel or playlist once, record the already-seen item IDs so old back-catalog items aren't re-downloaded unintentionally, and automatically fetch new items on a schedule (in-app timer or headless `doclip subs check --quiet` via cron / Task Scheduler).

## Scope & Prerequisites

Because this feature introduces a new UI section/panel across Desktop, Web, and Android plus a new SQLite migration, **design mockups in `design/v2/` via FigCraft MCP must be created and approved before building the UI** (Rule 10 of `AGENTS.md`).

### 1. Synchronized SQLite migration (byte-for-byte across all 3 targets)
- Migration `YYYY_MM_DD_000009_add_subscriptions.rs`:
  - `subscriptions` table: `id`, `title`, `url` (unique), `platform`, `vault_id`, `category_id`, `format`, `max_height`, `check_interval_mins`, `last_checked_at`, `last_new_count`, `enabled`, `created_at`.
  - `subscription_seen_items` table: `subscription_id`, `item_key` (video/track ID or normalized URL), `downloaded_asset_id` (nullable), `seen_at`, primary key `(subscription_id, item_key)`.

### 2. Shared core (`shared/domain.rs`, `shared/store.rs`, `shared/media.rs`)
- CRUD for subscriptions (`list_subscriptions`, `add_subscription`, `remove_subscription`, `update_subscription`).
- `check_subscription`: runs `media::list_collection` (flat listing, fast), diffs against `subscription_seen_items`, downloads only newly published items respecting the 2-hour ceiling, and records seen keys atomically.
- On initial subscribe: seeds existing item keys into `subscription_seen_items` (optional `--backfill N` flag to fetch the latest `N` items immediately).

### 3. CLI & MCP (`doclip subs`)
- `doclip subs` / `doclip subs list [--json]`
- `doclip subs add <url> [--playlist <id|name>] [--format mp4|mp3|...] [--quality 1080]`
- `doclip subs check [id] [--quiet] [--json]` (safe for Windows Task Scheduler / cron / systemd timer)
- `doclip subs remove <id> --yes`
- Expose matching MCP tools (`list_subscriptions`, `subscribe`, `unsubscribe`, `check_subscriptions`).

### 4. Tri-target UI (after FigCraft approval)
- Subscriptions view/section in Desktop (GPUI), Web (React + Inertia), and Android (Slint) showing last checked timestamp, new count, Check Now, Format toggle, and Unsubscribe.
- Settings option for background check cadence (`off`, `1h`, `6h`, `24h`).

## Done when

- FigCraft mockups approved in `design/v2/`.
- Migration is byte-for-byte identical across `desktop/`, `web/`, and `mobile/`.
- `doclip subs` CLI, MCP tools, and tri-target UI pass full test suites with 0 clippy warnings.
