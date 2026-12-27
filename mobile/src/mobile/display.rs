//! How values of the library are written for people: sizes, category names, history entries and the
//! messages the Java side sends.

use chrono::NaiveDate;

use crate::domain::{DownloadFormat, HistoryEntry};
use crate::i18n::{Lang, tr};

const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];

fn scaled(bytes: u64) -> (f64, usize) {
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    (value, unit)
}

fn written(value: f64, decimals: usize, unit: usize, lang: Lang) -> String {
    let mut number = format!("{value:.decimals$}");
    if matches!(lang, Lang::Pt | Lang::Es) {
        number = number.replace('.', ",");
    }
    format!("{number} {}", UNITS[unit])
}

/// Size of a file, with one decimal, as the web version writes it.
#[must_use]
pub fn size_label(bytes: u64, lang: Lang) -> String {
    let (value, unit) = scaled(bytes);
    written(value, usize::from(unit > 0), unit, lang)
}

/// Size of a playlist or of the whole library: megabytes are whole.
#[must_use]
pub fn total_size_label(bytes: u64, lang: Lang) -> String {
    let (value, unit) = scaled(bytes);
    written(value, usize::from(unit == 1 || unit == 3), unit, lang)
}

/// Categories are stored in capitals and shown as "Sci fi", as in the desktop version.
#[must_use]
pub fn category_title(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
    })
}

/// A file name as the title of a clip.
#[must_use]
pub fn clip_title(name: &str) -> &str {
    if let Some((stem, ext)) = name.rsplit_once('.')
        && DownloadFormat::parse(ext).is_some()
    {
        return stem;
    }
    name
}

/// What a row of the History says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryLines {
    /// A change of the library that is not a clip.
    pub is_event: bool,
    pub title: String,
    pub note: String,
}

#[must_use]
pub fn history_lines(entry: &HistoryEntry, lang: Lang) -> HistoryLines {
    // Stored as "dd/mm/yyyy HH:MM".
    let time = entry
        .created_at
        .split_once(' ')
        .map_or(entry.created_at.as_str(), |(_, time)| time);
    if entry.entity_type == "asset" {
        let key = match entry.action.as_str() {
            "download_completed" => "mobile.h_download",
            "video_edited" => "mobile.h_edit",
            "video_split_60s" => "mobile.h_split",
            "audio_extracted_mp3" => "mobile.h_audio",
            "upload_imported" => "mobile.h_upload",
            "asset_renamed" => "mobile.h_renamed",
            "asset_moved" => "mobile.h_moved",
            "asset_deleted" => "mobile.h_deleted",
            "media_compressed" => "mobile.h_compressed",
            _ => "mobile.h_other",
        };
        return HistoryLines {
            is_event: false,
            title: clip_title(&entry.title).to_string(),
            note: tr(lang, key).replace("{}", time),
        };
    }
    let key = match entry.action.as_str() {
        "vault_created" => "mobile.h_vault_created",
        "vault_updated" => "mobile.h_vault_updated",
        "vault_deleted" => "mobile.h_vault_deleted",
        "vault_cover_updated" => "mobile.h_vault_cover_updated",
        "vault_cover_removed" => "mobile.h_vault_cover_removed",
        "vault_assets_moved" => "mobile.h_vault_assets_moved",
        "category_created" => "mobile.h_category_created",
        "category_updated" => "mobile.h_category_updated",
        "category_deleted" => "mobile.h_category_deleted",
        "category_assets_moved" => "mobile.h_category_assets_moved",
        "user_registered" => "mobile.h_user_registered",
        "password_reset_backup_code" => "mobile.h_password_reset",
        "totp_enabled" => "mobile.h_totp_enabled",
        "totp_disabled" => "mobile.h_totp_disabled",
        _ => "",
    };
    let name = if entry.entity_type == "category" {
        category_title(&entry.title)
    } else {
        entry.title.clone()
    };
    let title = if key.is_empty() {
        name
    } else {
        tr(lang, key).replace("{}", &name)
    };
    HistoryLines {
        is_event: true,
        title,
        note: time.to_string(),
    }
}

/// Heading over the entries of one day: today, yesterday or the date.
#[must_use]
pub fn day_heading(created_at: &str, today: NaiveDate, lang: Lang) -> String {
    let date = created_at.split(' ').next().unwrap_or(created_at);
    match NaiveDate::parse_from_str(date, "%d/%m/%Y") {
        Ok(day) if day == today => tr(lang, "mobile.today").to_string(),
        Ok(day) if Some(day) == today.pred_opt() => tr(lang, "mobile.yesterday").to_string(),
        _ => date.to_string(),
    }
}

/// Text of a message from Java. "@key" or "@key|detail" names a translated text, where the detail
/// fills its `{}`; anything else is shown as it came.
#[must_use]
pub fn java_message(raw: &str, lang: Lang) -> (&str, String) {
    let Some(keyed) = raw.strip_prefix('@') else {
        return ("", raw.to_string());
    };
    let (key, detail) = keyed.split_once('|').unwrap_or((keyed, ""));
    (key, tr(lang, key).replace("{}", detail))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_use_the_decimal_mark_of_the_language() {
        assert_eq!(size_label(64, Lang::Pt), "64 B");
        assert_eq!(size_label(1536, Lang::En), "1.5 KB");
        assert_eq!(size_label(3_355_444, Lang::Es), "3,2 MB");
        assert_eq!(total_size_label(3_355_444, Lang::Pt), "3 MB");
        assert_eq!(total_size_label(1_610_612_736, Lang::Pt), "1,5 GB");
    }

    #[test]
    fn categories_and_clips_are_written_as_titles() {
        assert_eq!(category_title("SCI FI"), "Sci fi");
        assert_eq!(category_title("ANIMATION"), "Animation");
        assert_eq!(clip_title("intro.mp4"), "intro");
        assert_eq!(clip_title("song.mp3"), "song");
        assert_eq!(clip_title("v1.2 notes"), "v1.2 notes");
    }

    fn entry(action: &str, entity: &str, title: &str) -> HistoryEntry {
        HistoryEntry {
            id: 1,
            action: action.into(),
            entity_type: entity.into(),
            title: title.into(),
            details: "path=/data/x.mp4".into(),
            source_url: String::new(),
            asset_id: None,
            vault_id: None,
            file_path: String::new(),
            asset_exists: false,
            created_at: "26/12/2026 14:05".into(),
        }
    }

    #[test]
    fn history_entries_say_what_happened_in_the_language_of_the_app() {
        let clip = history_lines(&entry("download_completed", "asset", "intro.mp4"), Lang::En);
        assert_eq!(
            (clip.is_event, clip.title.as_str(), clip.note.as_str()),
            (false, "intro", "Downloaded at 14:05")
        );
        let event = history_lines(&entry("category_created", "category", "SCI FI"), Lang::Pt);
        assert_eq!(
            (event.is_event, event.title.as_str(), event.note.as_str()),
            (true, "Categoria Sci fi criada", "14:05")
        );
    }

    #[test]
    fn days_are_named_from_today() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 26).expect("date");
        assert_eq!(day_heading("26/12/2026 14:05", today, Lang::Pt), "Hoje");
        assert_eq!(
            day_heading("25/12/2026 09:00", today, Lang::En),
            "Yesterday"
        );
        assert_eq!(
            day_heading("01/12/2026 09:00", today, Lang::En),
            "01/12/2026"
        );
    }

    #[test]
    fn java_messages_are_translated_by_key() {
        assert_eq!(
            java_message("@mobile.downloader_updated|2026.01", Lang::En),
            (
                "mobile.downloader_updated",
                "Downloader updated to 2026.01.".to_string()
            )
        );
        assert_eq!(
            java_message("Plain text", Lang::En),
            ("", "Plain text".to_string())
        );
    }
}
