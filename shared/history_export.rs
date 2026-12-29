//! Pure-Rust activity history exporter supporting `.txt`, `.csv`, `.json`, `.xlsx`, and `.pdf`.
//!
//! Zero external runtime dependencies: every format is generated deterministically in memory
//! and shared identically across Desktop, Web, Android, and the `doclip` CLI.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::domain::{HistoryEntry, MediaAsset, MediaPlatform};

/// Export format for DoClip activity history downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HistoryExportFormat {
    Txt,
    Csv,
    Json,
    Xlsx,
    Pdf,
}

impl HistoryExportFormat {
    /// All supported history export formats in UI display order.
    pub const ALL: [Self; 5] = [Self::Txt, Self::Csv, Self::Json, Self::Xlsx, Self::Pdf];

    /// Lowercase file extension without leading dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Csv => "csv",
            Self::Json => "json",
            Self::Xlsx => "xlsx",
            Self::Pdf => "pdf",
        }
    }

    /// Uppercase badge label (e.g. `"XLSX"`, `"PDF"`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Txt => "TXT",
            Self::Csv => "CSV",
            Self::Json => "JSON",
            Self::Xlsx => "XLSX",
            Self::Pdf => "PDF",
        }
    }

    /// Standard HTTP `Content-Type` header for browser downloads.
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Txt => "text/plain; charset=utf-8",
            Self::Csv => "text/csv; charset=utf-8",
            Self::Json => "application/json; charset=utf-8",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Pdf => "application/pdf",
        }
    }

    /// Default download filename such as `doclip-history-20261229-141500.xlsx`.
    #[must_use]
    pub fn default_filename(self, stamp: &str) -> String {
        let clean: String = stamp
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        if clean.is_empty() {
            format!("doclip-history.{}", self.extension())
        } else {
            format!("doclip-history-{clean}.{}", self.extension())
        }
    }
}

impl fmt::Display for HistoryExportFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

impl FromStr for HistoryExportFormat {
    type Err = String;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "txt" | "text" => Ok(Self::Txt),
            "csv" => Ok(Self::Csv),
            "json" => Ok(Self::Json),
            "xlsx" | "excel" => Ok(Self::Xlsx),
            "pdf" => Ok(Self::Pdf),
            other => Err(format!(
                "Unsupported history export format '{other}'. Use txt, csv, json, xlsx, or pdf."
            )),
        }
    }
}

/// Enriched history row combining the audit entry with live asset metadata when available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryExportRow {
    pub id: i64,
    pub date_time: String,
    pub action: String,
    pub action_label: String,
    pub entity_type: String,
    pub title: String,
    pub file_name: String,
    pub file_path: String,
    pub source_url: String,
    pub platform: String,
    pub format: String,
    pub details: String,
}

#[derive(Serialize)]
struct HistoryJsonEnvelope<'a> {
    app: &'static str,
    exported_at: &'a str,
    count: usize,
    entries: &'a [HistoryExportRow],
}

fn action_display_label(action: &str) -> &'static str {
    match action {
        "download_completed" => "Download",
        "upload_imported" => "Upload",
        "video_edited" => "Edit Video",
        "video_split_60s" => "60s Split",
        "audio_extracted_mp3" => "Extract MP3",
        "media_compressed" => "Compress",
        "asset_renamed" => "Rename Clip",
        "asset_moved" => "Move Clip",
        "asset_deleted" => "Delete Clip",
        "vault_created" => "Create Playlist",
        "vault_updated" => "Update Playlist",
        "vault_deleted" => "Delete Playlist",
        "vault_cover_updated" => "Update Cover",
        "vault_cover_removed" => "Remove Cover",
        "vault_assets_moved" => "Move Playlist Clips",
        "category_created" => "Create Category",
        "category_updated" => "Update Category",
        "category_deleted" => "Delete Category",
        "category_assets_moved" => "Move Category Clips",
        "user_registered" => "Create Account",
        "password_changed" => "Change Password",
        "password_reset_backup_code" => "Reset Password",
        "backup_codes_regenerated" => "Regenerate Backup Codes",
        "totp_enabled" => "Enable 2FA",
        "totp_disabled" => "Disable 2FA",
        _ => "Activity",
    }
}

fn extract_platform_from_details(details: &str) -> Option<String> {
    let (_, rest) = details.split_once("platform=")?;
    let slug = rest
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .next()?;
    if let Ok(plat) = slug.parse::<MediaPlatform>() {
        Some(plat.display_name().to_string())
    } else if !slug.is_empty() {
        Some(slug.to_string())
    } else {
        None
    }
}

fn basename_of_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    trimmed
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(trimmed)
        .to_string()
}

fn extension_of_name(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .filter(|ext| ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_default()
}

/// Builds enriched export rows from history entries and current library assets.
#[must_use]
pub fn build_export_rows(entries: &[HistoryEntry], assets: &[MediaAsset]) -> Vec<HistoryExportRow> {
    entries
        .iter()
        .map(|entry| {
            let asset = entry
                .asset_id
                .and_then(|id| assets.iter().find(|a| a.id == id));

            let file_path = if !entry.file_path.trim().is_empty() {
                entry.file_path.clone()
            } else {
                asset.map_or_else(String::new, |a| a.file_path.clone())
            };

            let file_name = asset
                .map(|a| a.file_name.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| basename_of_path(&file_path));

            let source_url = if !entry.source_url.trim().is_empty() {
                entry.source_url.clone()
            } else {
                asset.map_or_else(String::new, |a| a.source_url.clone())
            };

            let platform = asset
                .map(|a| {
                    a.platform
                        .parse::<MediaPlatform>()
                        .map_or_else(|_| a.platform.clone(), |p| p.display_name().to_string())
                })
                .filter(|p| !p.is_empty())
                .or_else(|| extract_platform_from_details(&entry.details))
                .or_else(|| {
                    MediaPlatform::detect_from_url(&source_url)
                        .map(|p| p.display_name().to_string())
                })
                .unwrap_or_default();

            let format = asset
                .map(|a| a.format.clone())
                .filter(|f| !f.is_empty())
                .unwrap_or_else(|| extension_of_name(&file_name));

            HistoryExportRow {
                id: entry.id,
                date_time: entry.created_at.clone(),
                action: entry.action.clone(),
                action_label: action_display_label(&entry.action).to_string(),
                entity_type: entry.entity_type.clone(),
                title: entry.title.clone(),
                file_name,
                file_path,
                source_url,
                platform,
                format,
                details: entry.details.clone(),
            }
        })
        .collect()
}

/// Renders history rows into bytes for the requested format (`.txt`, `.csv`, `.json`, `.xlsx`, `.pdf`).
#[must_use]
pub fn export_history_bytes(
    rows: &[HistoryExportRow],
    format: HistoryExportFormat,
    exported_at: &str,
) -> Vec<u8> {
    match format {
        HistoryExportFormat::Txt => render_txt(rows, exported_at).into_bytes(),
        HistoryExportFormat::Csv => render_csv(rows).into_bytes(),
        HistoryExportFormat::Json => render_json(rows, exported_at).into_bytes(),
        HistoryExportFormat::Xlsx => render_xlsx(rows, exported_at),
        HistoryExportFormat::Pdf => render_pdf(rows, exported_at),
    }
}

fn render_txt(rows: &[HistoryExportRow], exported_at: &str) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(256 + rows.len() * 160);
    let _ = writeln!(out, "DoClip — Activity History Export");
    let _ = writeln!(out, "Exported at: {exported_at}");
    let _ = writeln!(out, "Total entries: {}", rows.len());
    let _ = writeln!(
        out,
        "================================================================================"
    );
    if rows.is_empty() {
        let _ = writeln!(out, "(No history entries matched the selected filter.)");
        return out;
    }
    for (idx, row) in rows.iter().enumerate() {
        let num = idx + 1;
        let _ = writeln!(
            out,
            "[{num:03}] {} | {} ({})",
            row.date_time, row.action_label, row.action
        );
        let _ = writeln!(out, "      Title    : {}", row.title);
        if !row.file_name.is_empty() {
            let _ = writeln!(out, "      File     : {}", row.file_name);
        }
        if !row.platform.is_empty() || !row.format.is_empty() {
            let _ = writeln!(
                out,
                "      Source   : {}{}",
                if row.platform.is_empty() {
                    "-"
                } else {
                    row.platform.as_str()
                },
                if row.format.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", row.format.to_ascii_uppercase())
                }
            );
        }
        if !row.source_url.is_empty() {
            let _ = writeln!(out, "      URL      : {}", row.source_url);
        }
        if !row.file_path.is_empty() {
            let _ = writeln!(out, "      Path     : {}", row.file_path);
        }
        if !row.details.is_empty() {
            let _ = writeln!(out, "      Details  : {}", row.details);
        }
        let _ = writeln!(
            out,
            "--------------------------------------------------------------------------------"
        );
    }
    out
}

/// Guards spreadsheet cells against CSV/Excel formula injection (DDE / `=HYPERLINK` etc.).
fn neutralize_spreadsheet_cell(value: &str) -> String {
    let trimmed_start = value.trim_start();
    if trimmed_start.starts_with(['=', '+', '-', '@']) || value.starts_with(['\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_string()
    }
}

fn csv_escape_field(raw: &str) -> String {
    let safe = neutralize_spreadsheet_cell(raw);
    if safe.contains([',', '"', '\n', '\r']) {
        let doubled = safe.replace('"', "\"\"");
        format!("\"{doubled}\"")
    } else {
        safe
    }
}

fn render_csv(rows: &[HistoryExportRow]) -> String {
    let mut out = String::with_capacity(128 + rows.len() * 140);
    // UTF-8 BOM so Microsoft Excel auto-detects UTF-8 accented Portuguese/Spanish characters.
    out.push('\u{feff}');
    out.push_str(
        "Date/Time,Action,Action Code,Type,Title,File Name,Platform,Format,Source URL,File Path,Details\r\n",
    );
    for row in rows {
        let cols = [
            row.date_time.as_str(),
            row.action_label.as_str(),
            row.action.as_str(),
            row.entity_type.as_str(),
            row.title.as_str(),
            row.file_name.as_str(),
            row.platform.as_str(),
            row.format.as_str(),
            row.source_url.as_str(),
            row.file_path.as_str(),
            row.details.as_str(),
        ];
        for (i, col) in cols.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&csv_escape_field(col));
        }
        out.push_str("\r\n");
    }
    out
}

fn render_json(rows: &[HistoryExportRow], exported_at: &str) -> String {
    let envelope = HistoryJsonEnvelope {
        app: "DoClip",
        exported_at,
        count: rows.len(),
        entries: rows,
    };
    serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| "{}".to_string())
}

// ---------------------------------------------------------------------------
// Pure-Rust XLSX (Office Open XML) generator with zero third-party crates
// ---------------------------------------------------------------------------

fn xml_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

fn excel_col_name(index_zero: usize) -> String {
    let mut n = index_zero + 1;
    let mut chars = Vec::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        chars.push((b'A' + u8::try_from(rem).unwrap_or(0)) as char);
        n = (n - 1) / 26;
    }
    chars.into_iter().rev().collect()
}

fn render_xlsx(rows: &[HistoryExportRow], exported_at: &str) -> Vec<u8> {
    use std::fmt::Write as _;

    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

    let workbook_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="DoClip History" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#;

    let workbook_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <fonts count="3">
    <font><sz val="11"/><name val="Calibri"/></font>
    <font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Calibri"/></font>
    <font><b/><sz val="12"/><color rgb="FF111827"/><name val="Calibri"/></font>
  </fonts>
  <fills count="3">
    <fill><patternFill patternType="none"/></fill>
    <fill><patternFill patternType="gray125"/></fill>
    <fill><patternFill patternType="solid"><fgColor rgb="FF1F2937"/><bgColor indexed="64"/></patternFill></fill>
  </fills>
  <borders count="1">
    <border><left/><right/><top/><bottom/><diagonal/></border>
  </borders>
  <cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
  <cellXfs count="3">
    <xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>
    <xf numFmtId="0" fontId="1" fillId="2" borderId="0" xfId="0" applyFont="1" applyFill="1"/>
    <xf numFmtId="0" fontId="2" fillId="0" borderId="0" xfId="0" applyFont="1"/>
  </cellXfs>
</styleSheet>"#;

    let headers = [
        "Date/Time",
        "Action",
        "Type",
        "Title",
        "File Name",
        "Platform",
        "Format",
        "Source URL",
        "File Path",
        "Details",
    ];
    let last_col = excel_col_name(headers.len() - 1);
    let last_row = rows.len() + 2;

    let mut sheet = String::with_capacity(1024 + rows.len() * 320);
    sheet.push_str(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <cols>
    <col min="1" max="1" width="20" customWidth="1"/>
    <col min="2" max="2" width="18" customWidth="1"/>
    <col min="3" max="3" width="12" customWidth="1"/>
    <col min="4" max="4" width="34" customWidth="1"/>
    <col min="5" max="5" width="34" customWidth="1"/>
    <col min="6" max="6" width="16" customWidth="1"/>
    <col min="7" max="7" width="10" customWidth="1"/>
    <col min="8" max="8" width="48" customWidth="1"/>
    <col min="9" max="9" width="44" customWidth="1"/>
    <col min="10" max="10" width="36" customWidth="1"/>
  </cols>
  <sheetData>
"#,
    );

    // Row 1: export metadata banner
    let banner = xml_escape(&format!(
        "DoClip Activity History — Exported {exported_at} ({} entries)",
        rows.len()
    ));
    let _ = writeln!(
        sheet,
        r#"    <row r="1"><c r="A1" t="inlineStr" s="2"><is><t>{banner}</t></is></c></row>"#
    );

    // Row 2: styled table headers
    sheet.push_str(r#"    <row r="2">"#);
    for (col_idx, header) in headers.iter().enumerate() {
        let cell_ref = format!("{}2", excel_col_name(col_idx));
        let escaped = xml_escape(header);
        let _ = write!(
            sheet,
            r#"<c r="{cell_ref}" t="inlineStr" s="1"><is><t>{escaped}</t></is></c>"#
        );
    }
    sheet.push_str("</row>\n");

    // Rows 3..: entries
    for (row_idx, row) in rows.iter().enumerate() {
        let r = row_idx + 3;
        let _ = write!(sheet, r#"    <row r="{r}">"#);
        let cols = [
            row.date_time.as_str(),
            row.action_label.as_str(),
            row.entity_type.as_str(),
            row.title.as_str(),
            row.file_name.as_str(),
            row.platform.as_str(),
            row.format.as_str(),
            row.source_url.as_str(),
            row.file_path.as_str(),
            row.details.as_str(),
        ];
        for (col_idx, val) in cols.iter().enumerate() {
            let cell_ref = format!("{}{r}", excel_col_name(col_idx));
            let safe = xml_escape(&neutralize_spreadsheet_cell(val));
            let _ = write!(
                sheet,
                r#"<c r="{cell_ref}" t="inlineStr"><is><t>{safe}</t></is></c>"#
            );
        }
        sheet.push_str("</row>\n");
    }

    sheet.push_str("  </sheetData>\n");
    let _ = writeln!(sheet, r#"  <autoFilter ref="A2:{last_col}{last_row}"/>"#);
    sheet.push_str("</worksheet>\n");

    write_stored_zip_bytes(&[
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", root_rels.as_bytes()),
        ("xl/workbook.xml", workbook_xml.as_bytes()),
        ("xl/_rels/workbook.xml.rels", workbook_rels.as_bytes()),
        ("xl/styles.xml", styles_xml.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ])
}

/// Computes standard IEEE 802.3 CRC-32 used by ZIP archives.
#[must_use]
pub(crate) fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc
}

#[must_use]
fn crc32(bytes: &[u8]) -> u32 {
    !crc32_update(!0u32, bytes)
}

/// Packages small in-memory entries into a standard ZIP archive (Store method 0).
fn write_stored_zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for &(name, data) in entries {
        let name_bytes = name.as_bytes();
        let offset = u32::try_from(out.len()).unwrap_or(u32::MAX);
        let size = u32::try_from(data.len()).unwrap_or(u32::MAX);
        let checksum = crc32(data);
        let name_len = u16::try_from(name_bytes.len()).unwrap_or(u16::MAX);

        // Local file header
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed: 2.0
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 filename flag
        out.extend_from_slice(&0u16.to_le_bytes()); // method 0 (Store)
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0x599Du16.to_le_bytes()); // mod date
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory entry
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        central.extend_from_slice(&0u16.to_le_bytes()); // method 0
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x599Du16.to_le_bytes());
        central.extend_from_slice(&checksum.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central.extend_from_slice(&0u16.to_le_bytes()); // disk number
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = u32::try_from(out.len()).unwrap_or(u32::MAX);
    let cd_size = u32::try_from(central.len()).unwrap_or(u32::MAX);
    let entry_count = u16::try_from(entries.len()).unwrap_or(u16::MAX);
    out.extend_from_slice(&central);

    // End of central directory record
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

// ---------------------------------------------------------------------------
// Pure-Rust PDF 1.4 Landscape A4 report generator (with clickable URI links)
// ---------------------------------------------------------------------------

/// Encodes text as a PDF literal string in WinAnsiEncoding (handles EN/PT/ES accents cleanly).
fn pdf_literal(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    out.push('(');
    for ch in raw.chars() {
        let byte: Option<u8> = match ch {
            '\\' => {
                out.push_str("\\\\");
                continue;
            }
            '(' => {
                out.push_str("\\(");
                continue;
            }
            ')' => {
                out.push_str("\\)");
                continue;
            }
            '\n' | '\r' | '\t' => Some(b' '),
            '\x20'..='\x7e' => Some(ch as u8),
            // Latin-1 Supplement (0xA0..=0xFF) matches WinAnsiEncoding identically.
            '\u{00a0}'..='\u{00ff}' => Some(u8::try_from(u32::from(ch)).unwrap_or(b'?')),
            '\u{2013}' => Some(0x96), // en dash
            '\u{2014}' => Some(0x97), // em dash
            '\u{2018}' => Some(0x91),
            '\u{2019}' => Some(0x92),
            '\u{201c}' => Some(0x93),
            '\u{201d}' => Some(0x94),
            '\u{2022}' => Some(0x95), // bullet
            '\u{2026}' => Some(0x85), // ellipsis
            _ => Some(b'?'),
        };
        if let Some(b) = byte {
            if (0x20..=0x7e).contains(&b) {
                out.push(b as char);
            } else {
                use std::fmt::Write as _;
                let _ = write!(out, "\\{b:03o}");
            }
        }
    }
    out.push(')');
    out
}

fn truncate_chars(raw: &str, max_chars: usize) -> String {
    let count = raw.chars().count();
    if count <= max_chars {
        return raw.to_string();
    }
    if max_chars <= 1 {
        return "...".to_string();
    }
    let prefix: String = raw.chars().take(max_chars - 1).collect();
    format!("{prefix}…")
}

fn render_pdf(rows: &[HistoryExportRow], exported_at: &str) -> Vec<u8> {
    use std::fmt::Write as _;

    // Landscape A4 in PDF points (1/72 inch)
    const PAGE_W: f32 = 842.0;
    const PAGE_H: f32 = 595.0;
    const MARGIN_X: f32 = 32.0;
    const ROWS_PER_PAGE: usize = 24;
    const ROW_H: f32 = 19.0;
    const TABLE_TOP_Y: f32 = 496.0;

    let chunks: Vec<&[HistoryExportRow]> = if rows.is_empty() {
        vec![&[]]
    } else {
        rows.chunks(ROWS_PER_PAGE).collect()
    };
    let page_count = chunks.len();

    // Object IDs:
    // 1 = Catalog, 2 = Pages, 3 = Font Helvetica, 4 = Font Helvetica-Bold
    // Subsequent objects: per page -> content stream, optional link annotations, page dict.
    let mut objects: Vec<Vec<u8>> = Vec::new();
    // Reserve slots 1..=4 (1-indexed -> vec index id - 1)
    objects.resize_with(4, Vec::new);
    objects[2] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec();
    objects[3] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec();

    let mut page_obj_ids = Vec::with_capacity(page_count);

    for (page_idx, page_rows) in chunks.iter().enumerate() {
        let mut stream = String::with_capacity(4096);
        let mut link_annot_ids = Vec::new();

        // Dark header banner
        let _ = writeln!(stream, "0.10 0.13 0.18 rg 0 535 {PAGE_W:.0} 60 re f");
        let _ = writeln!(
            stream,
            "BT /F2 15 Tf 1 1 1 rg {MARGIN_X:.0} 563 Td {} Tj ET",
            pdf_literal("DoClip — Activity History Report")
        );
        let subtitle = format!(
            "Exported: {exported_at}   |   Total entries: {}   |   Page {} of {}",
            rows.len(),
            page_idx + 1,
            page_count
        );
        let _ = writeln!(
            stream,
            "BT /F1 9 Tf 0.80 0.85 0.92 rg {MARGIN_X:.0} 546 Td {} Tj ET",
            pdf_literal(&subtitle)
        );

        // Table header row
        let header_y = TABLE_TOP_Y;
        let _ = writeln!(
            stream,
            "0.93 0.95 0.97 rg {MARGIN_X:.0} {header_y:.0} 778 22 re f"
        );
        let cols: [(f32, &str); 5] = [
            (38.0, "Date / Time"),
            (142.0, "Action"),
            (238.0, "Title / File"),
            (468.0, "Source"),
            (552.0, "Link / Path"),
        ];
        for (x, heading) in cols {
            let _ = writeln!(
                stream,
                "BT /F2 9 Tf 0.12 0.16 0.22 rg {x:.0} {:.0} Td {} Tj ET",
                header_y + 7.0,
                pdf_literal(heading)
            );
        }

        if page_rows.is_empty() {
            let _ = writeln!(
                stream,
                "BT /F1 10 Tf 0.35 0.40 0.48 rg 38 465 Td {} Tj ET",
                pdf_literal("No history entries matched the selected filter.")
            );
        }

        for (i, row) in page_rows.iter().enumerate() {
            let y = header_y - ((i as f32) + 1.0) * ROW_H;
            if i % 2 == 1 {
                let _ = writeln!(
                    stream,
                    "0.97 0.98 0.99 rg {MARGIN_X:.0} {y:.1} 778 {ROW_H:.1} re f"
                );
            }
            let text_y = y + 5.5;
            let title_col = if row.file_name.is_empty() || row.file_name == row.title {
                row.title.as_str()
            } else {
                row.file_name.as_str()
            };
            let source_col = if !row.platform.is_empty() && !row.format.is_empty() {
                format!("{} · {}", row.platform, row.format.to_ascii_uppercase())
            } else if !row.platform.is_empty() {
                row.platform.clone()
            } else {
                row.format.to_ascii_uppercase()
            };
            let is_http_link =
                row.source_url.starts_with("http://") || row.source_url.starts_with("https://");
            let link_display = if !row.source_url.is_empty() {
                row.source_url.as_str()
            } else {
                row.file_path.as_str()
            };

            let _ = writeln!(
                stream,
                "BT /F1 8 Tf 0.15 0.18 0.24 rg 38 {text_y:.1} Td {} Tj ET",
                pdf_literal(&truncate_chars(&row.date_time, 18))
            );
            let _ = writeln!(
                stream,
                "BT /F2 8 Tf 0.15 0.18 0.24 rg 142 {text_y:.1} Td {} Tj ET",
                pdf_literal(&truncate_chars(&row.action_label, 18))
            );
            let _ = writeln!(
                stream,
                "BT /F1 8 Tf 0.12 0.15 0.20 rg 238 {text_y:.1} Td {} Tj ET",
                pdf_literal(&truncate_chars(title_col, 44))
            );
            let _ = writeln!(
                stream,
                "BT /F1 8 Tf 0.28 0.33 0.41 rg 468 {text_y:.1} Td {} Tj ET",
                pdf_literal(&truncate_chars(&source_col, 16))
            );
            if is_http_link {
                let _ = writeln!(
                    stream,
                    "BT /F1 8 Tf 0.08 0.36 0.72 rg 552 {text_y:.1} Td {} Tj ET",
                    pdf_literal(&truncate_chars(link_display, 54))
                );
                // Add clickable PDF URI annotation
                let annot_id = objects.len() + 1;
                let annot = format!(
                    "<< /Type /Annot /Subtype /Link /Rect [550 {:.1} 808 {:.1}] /Border [0 0 0] /A << /S /URI /URI {} >> >>",
                    y,
                    y + ROW_H,
                    pdf_literal(&row.source_url)
                );
                objects.push(annot.into_bytes());
                link_annot_ids.push(annot_id);
            } else {
                let _ = writeln!(
                    stream,
                    "BT /F1 8 Tf 0.35 0.40 0.48 rg 552 {text_y:.1} Td {} Tj ET",
                    pdf_literal(&truncate_chars(link_display, 54))
                );
            }
        }

        // Subtle footer divider
        let _ = writeln!(
            stream,
            "0.86 0.88 0.91 RG 0.5 w {MARGIN_X:.0} 26 m 810 26 l S"
        );
        let _ = writeln!(
            stream,
            "BT /F1 8 Tf 0.45 0.50 0.56 rg {MARGIN_X:.0} 14 Td {} Tj ET",
            pdf_literal("Generated locally by DoClip — https://github.com/AlexGalhardo/doclip")
        );

        let stream_bytes = stream.into_bytes();
        let content_id = objects.len() + 1;
        let mut content_obj = Vec::with_capacity(stream_bytes.len() + 64);
        content_obj.extend_from_slice(
            format!("<< /Length {} >>\nstream\n", stream_bytes.len()).as_bytes(),
        );
        content_obj.extend_from_slice(&stream_bytes);
        content_obj.extend_from_slice(b"endstream");
        objects.push(content_obj);

        let annots_part = if link_annot_ids.is_empty() {
            String::new()
        } else {
            let refs = link_annot_ids
                .iter()
                .map(|id| format!("{id} 0 R"))
                .collect::<Vec<_>>()
                .join(" ");
            format!(" /Annots [{refs}]")
        };

        let page_id = objects.len() + 1;
        let page_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W:.0} {PAGE_H:.0}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R{annots_part} >>"
        );
        objects.push(page_dict.into_bytes());
        page_obj_ids.push(page_id);
    }

    let kids = page_obj_ids
        .iter()
        .map(|id| format!("{id} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    objects[1] = format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>").into_bytes();

    // Serialize PDF with exact byte-offset xref table
    let mut pdf = Vec::with_capacity(8192);
    pdf.extend_from_slice(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n");
    let mut offsets = Vec::with_capacity(objects.len());
    for (idx, body) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        let obj_num = idx + 1;
        pdf.extend_from_slice(format!("{obj_num} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }

    let xref_offset = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entries() -> (Vec<HistoryEntry>, Vec<MediaAsset>) {
        let entries = vec![
            HistoryEntry {
                id: 1,
                action: "download_completed".into(),
                entity_type: "asset".into(),
                asset_id: Some(10),
                vault_id: Some(1),
                asset_exists: true,
                title: "Vídeo de Teste — Ação".into(),
                file_path: "exports/games/video/video_de_teste.mp4".into(),
                source_url: "https://vimeo.com/76979871".into(),
                details: "platform=vimeo format=mp4".into(),
                created_at: "29/12/2026 14:10".into(),
            },
            HistoryEntry {
                id: 2,
                action: "vault_created".into(),
                entity_type: "vault".into(),
                asset_id: None,
                vault_id: None,
                asset_exists: false,
                title: "=SUM(A1:A2)".into(),
                file_path: "exports/formula".into(),
                source_url: String::new(),
                details: "created".into(),
                created_at: "29/12/2026 14:12".into(),
            },
        ];
        let assets = vec![MediaAsset {
            id: 10,
            vault_id: 1,
            vault_name: "games".into(),
            category_id: None,
            category_name: String::new(),
            category_color: String::new(),
            title: "Vídeo de Teste — Ação".into(),
            file_name: "video_de_teste.mp4".into(),
            file_path: "exports/games/video/video_de_teste.mp4".into(),
            format: "mp4".into(),
            platform: "vimeo".into(),
            source_url: "https://vimeo.com/76979871".into(),
            duration_secs: 60.0,
            width: 1920,
            height: 1080,
            size_bytes: 1_048_576,
            thumbnail_path: String::new(),
            compressed: true,
            created_at: "29/12/2026 14:10".into(),
            updated_at: "29/12/2026 14:10".into(),
        }];
        (entries, assets)
    }

    #[test]
    fn parses_all_five_formats_and_builds_filenames() {
        for fmt in HistoryExportFormat::ALL {
            assert_eq!(fmt.extension().parse::<HistoryExportFormat>(), Ok(fmt));
            assert!(!fmt.mime_type().is_empty());
            assert!(
                fmt.default_filename("20261229-1410")
                    .ends_with(&format!(".{}", fmt.extension()))
            );
        }
        assert!("docx".parse::<HistoryExportFormat>().is_err());
    }

    #[test]
    fn exports_txt_csv_json_xlsx_and_pdf_with_expected_structure() {
        let (entries, assets) = sample_entries();
        let rows = build_export_rows(&entries, &assets);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].platform, "Vimeo");
        assert_eq!(rows[0].file_name, "video_de_teste.mp4");

        // TXT
        let txt = String::from_utf8(export_history_bytes(
            &rows,
            HistoryExportFormat::Txt,
            "29/12/2026 14:15",
        ))
        .expect("txt utf8");
        assert!(txt.contains("https://vimeo.com/76979871"));
        assert!(txt.contains("video_de_teste.mp4"));
        assert!(txt.contains("29/12/2026 14:10"));

        // CSV (BOM + formula neutralization)
        let csv = String::from_utf8(export_history_bytes(
            &rows,
            HistoryExportFormat::Csv,
            "29/12/2026 14:15",
        ))
        .expect("csv utf8");
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains("https://vimeo.com/76979871"));
        assert!(csv.contains("'=SUM(A1:A2)"));

        // JSON
        let json_bytes = export_history_bytes(&rows, HistoryExportFormat::Json, "29/12/2026 14:15");
        let parsed: serde_json::Value = serde_json::from_slice(&json_bytes).expect("valid json");
        assert_eq!(parsed["count"], 2);
        assert_eq!(
            parsed["entries"][0]["source_url"],
            "https://vimeo.com/76979871"
        );
        assert_eq!(parsed["entries"][0]["date_time"], "29/12/2026 14:10");

        // XLSX (valid ZIP local header + EOCD + expected OOXML parts)
        let xlsx = export_history_bytes(&rows, HistoryExportFormat::Xlsx, "29/12/2026 14:15");
        assert!(xlsx.starts_with(b"PK\x03\x04"));
        let xlsx_str = String::from_utf8_lossy(&xlsx);
        assert!(xlsx_str.contains("xl/worksheets/sheet1.xml"));
        assert!(xlsx_str.contains("https://vimeo.com/76979871"));
        assert!(xlsx_str.contains("&apos;=SUM(A1:A2)"));

        // PDF (valid PDF-1.4 header, xref, clickable URI link, %%EOF)
        let pdf = export_history_bytes(&rows, HistoryExportFormat::Pdf, "29/12/2026 14:15");
        assert!(pdf.starts_with(b"%PDF-1.4"));
        let pdf_str = String::from_utf8_lossy(&pdf);
        assert!(pdf_str.contains("/Subtype /Link"));
        assert!(pdf_str.contains("https://vimeo.com/76979871"));
        assert!(pdf_str.contains("xref"));
        assert!(pdf_str.trim_end().ends_with("%%EOF"));
    }
}
