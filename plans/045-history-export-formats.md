# 045 — Export activity history to `.txt`, `.csv`, `.json`, `.xlsx`, and `.pdf` (Tri-target + CLI)

- Priority: P1 (requested by the owner on 2026-12-29, for v0.19.0). Effort: M. Risk: LOW.
- Planned at: commit `f227ba4`, 2026-12-29.
- Depends on: 039, 041.
- Surfaces: `shared/history_export.rs`, `shared/i18n.rs`, `desktop/`, `web/`, `mobile/`.

## Why

Users want to download and archive their DoClip activity history — including the links of downloaded videos, exact date and time of each operation, file names, folders/paths, platforms, formats, and details — in portable formats (`.txt`, `.csv`, `.json`, `.xlsx`, and `.pdf`) for personal records, spreadsheets, sharing, or auditing.

## Behaviour

### 1. Single source of truth (`shared/history_export.rs`)
- Zero new third-party dependencies — pure, deterministic Rust usable identically across `desktop/`, `web/`, `mobile/`, and the `doclip` CLI.
- `HistoryExportFormat` enum: `Txt`, `Csv`, `Json`, `Xlsx`, `Pdf` with `ALL`, `extension()`, `mime_type()`, `label()`, `FromStr`, and `default_filename(now_stamp) -> String` (`doclip-history-YYYYMMDD-HHMMSS.<ext>`).
- `HistoryExportRow` enriched from `HistoryEntry` + optional matching `MediaAsset` (`id`, `date_time`, `action`, `action_label`, `entity_type`, `title`, `file_name`, `file_path`, `source_url`, `platform`, `format`, `details`).
- Generators:
  - **TXT (`.txt`)**: Clean UTF-8 text report with header, export timestamp, total rows, and structured numbered entries (date/time, action, title, file name, link, platform, path, details).
  - **CSV (`.csv`)**: UTF-8 with BOM (`\u{FEFF}`) for clean Excel import, RFC 4180 escaping, and formula-injection neutralization (prefixing leading `=`, `+`, `-`, `@` in untrusted cells with `'`).
  - **JSON (`.json`)**: Pretty-printed JSON object `{ exported_at, count, entries: [...] }`.
  - **XLSX (`.xlsx`)**: Valid Office Open XML workbook packaged as a pure-Rust stored ZIP archive (IEEE CRC-32) containing `[Content_Types].xml`, `_rels/.rels`, `xl/workbook.xml`, `xl/_rels/workbook.xml.rels`, `xl/styles.xml` (styled bold header row), and `xl/worksheets/sheet1.xml` (auto-filter, column widths, inline strings, XML-escaped & formula-safe).
  - **PDF (`.pdf`)**: Valid PDF 1.4 multi-page landscape A4 document with standard Helvetica / Helvetica-Bold WinAnsiEncoding (proper Portuguese & Spanish accented characters), header banner, page numbers (`Page X / Y`), zebra-striped table rows (Date/Time, Action, File/Title, Source Link), clickable `/Link` URI annotations for `http(s)://` URLs, and exact xref byte-offset table.

### 2. Tri-target & CLI parity
- **Desktop (`desktop/src/ui/history.rs`):** Add an **Export** dropdown button in the History toolbar (`Export .txt`, `Export .csv`, `Export .json`, `Export .xlsx`, `Export .pdf`), respecting the active filter/search, opening a native `rfd::FileDialog` save dialog and showing a confirmation status toast.
- **Web (`web/src/routes/web.rs`, `web/src/http/handlers/api.rs`, `web/resources/js/Pages/History.tsx`):**
  - Add `GET /api/v1/history/export?format=txt|csv|json|xlsx|pdf&action=...&q=...` strictly inside the `RequireSession` group, returning exact `Content-Type` and `Content-Disposition: attachment; filename="..."`.
  - Add an **Export** dropdown button in `History.tsx` toolbar offering all 5 formats for the current view.
- **Android (`mobile/src/mobile.rs`, `mobile/ui/app.slint`):**
  - Add History export actions (`.txt`, `.csv`, `.json`, `.xlsx`, `.pdf`) saving cleanly into the writable `exports/` folder and confirming the saved file name.
- **CLI (`doclip history --export <txt|csv|json|xlsx|pdf> [-o <path>]`):**
  - Export filtered history directly from the terminal to stdout (text formats) or a file path.

## Tests

- `shared/history_export.rs`: unit tests for all 5 formats — verifying UTF-8 BOM & formula escaping in CSV, valid JSON round-trip, valid ZIP + XML structure of `.xlsx` (also parseable by Python `zipfile` + `xml.etree.ElementTree`), valid `%PDF-1.4` header, xref table, `%%EOF`, WinAnsi accents, and clickable URI annotations in `.pdf`.
- `web/tests/web_test.rs`: authenticated `GET /api/v1/history/export?format=...` for all 5 formats (exact `Content-Type`, `Content-Disposition`, non-empty valid payload), unauthenticated returns `401`, invalid format returns `422`.
- `desktop/tests/cli_test.rs`: `doclip history --export <fmt> -o <file>` for all 5 formats.

## Done when

`cargo fmt --check`, `cargo clippy --locked --all-targets -j 1 -- -D warnings`, and `cargo test --locked -j 1` pass sequentially across `web/`, `desktop/`, and `mobile/`, plus `bun run typecheck`, `bun run test`, and `bun run build` in `web/`.
