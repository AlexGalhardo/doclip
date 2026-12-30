//! Open-source license inventory, copyleft notice, and ecosystem links for DoClip.
//!
//! Shared across Desktop (GPUI), Web (Axum + React/Inertia), and Mobile (Slint)
//! to keep license disclosures and ecosystem links identical across every target.

use serde::{Deserialize, Serialize};

/// Direct URL to DoClip's GitHub Issues tracker.
pub const GITHUB_ISSUES_URL: &str = "https://github.com/AlexGalhardo/doclip/issues";
/// Ecosystem link to Toolsusy.
pub const TOOLSUSY_URL: &str = "https://alexgalhardo.github.io/toolsusy/";
/// Ecosystem link to Stuarty.
pub const STUARTY_URL: &str = "https://stuarty.com/";

/// Plain-language copyleft disclosure shown at the top of the Licenses page.
pub const COPYLEFT_NOTICE: &str = "DoClip's own source code is licensed under the MIT License. External media engines such as FFmpeg (when compiled with libx264/libx265) are licensed under the GPL-2.0-or-later copyleft license, and Slint is dual-licensed under GPL-3.0 / Royalty-Free.";

/// Grouping for entries on the Licenses screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseCategory {
    Application,
    MediaEngine,
    BackendAndRuntime,
    UiAndDesign,
}

/// One open-source component credited on the Licenses page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LicenseEntry {
    pub name: &'static str,
    pub spdx: &'static str,
    pub category: LicenseCategory,
    pub purpose: &'static str,
    pub url: &'static str,
}

/// External sister product shown in the sidebar ecosystem section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EcosystemLink {
    pub label: &'static str,
    pub url: &'static str,
}

/// Ecosystem links rendered below `<hr/>` in DoClip's sidebar.
pub const ECOSYSTEM_LINKS: &[EcosystemLink] = &[
    EcosystemLink {
        label: "Toolsusy",
        url: TOOLSUSY_URL,
    },
    EcosystemLink {
        label: "Stuarty",
        url: STUARTY_URL,
    },
];

/// Complete list of open-source licenses and credits for DoClip.
pub const LICENSES: &[LicenseEntry] = &[
    LicenseEntry {
        name: "DoClip",
        spdx: "MIT",
        category: LicenseCategory::Application,
        purpose: "Local video & audio studio for Desktop (GPUI), Web (Axum + React), and Android (Slint).",
        url: "https://github.com/AlexGalhardo/doclip",
    },
    LicenseEntry {
        name: "FFmpeg",
        spdx: "GPL-2.0-or-later",
        category: LicenseCategory::MediaEngine,
        purpose: "Video & audio transcoding, trimming, cropping, 60-second splitting, GIFs, and EBU R128 loudness normalization.",
        url: "https://ffmpeg.org/",
    },
    LicenseEntry {
        name: "yt-dlp",
        spdx: "Unlicense",
        category: LicenseCategory::MediaEngine,
        purpose: "Media metadata probing and downloading from 31+ platforms and public video pages.",
        url: "https://github.com/yt-dlp/yt-dlp",
    },
    LicenseEntry {
        name: "whisper.cpp",
        spdx: "MIT",
        category: LicenseCategory::MediaEngine,
        purpose: "Local offline speech-to-text transcription producing TXT, SRT, and WebVTT subtitles.",
        url: "https://github.com/ggml-org/whisper.cpp",
    },
    LicenseEntry {
        name: "OpenAI Whisper Models (GGML)",
        spdx: "MIT",
        category: LicenseCategory::MediaEngine,
        purpose: "Pre-trained multilingual speech recognition weights verified by SHA-256.",
        url: "https://huggingface.co/ggerganov/whisper.cpp",
    },
    LicenseEntry {
        name: "GPUI & gpui-kit",
        spdx: "Apache-2.0 / MIT",
        category: LicenseCategory::UiAndDesign,
        purpose: "GPU-accelerated native desktop UI framework and component kit.",
        url: "https://github.com/zed-industries/zed",
    },
    LicenseEntry {
        name: "Slint & slint-kit",
        spdx: "GPL-3.0 / Royalty-Free",
        category: LicenseCategory::UiAndDesign,
        purpose: "Native declarative UI toolkit for the Android mobile application.",
        url: "https://slint.dev/",
    },
    LicenseEntry {
        name: "laravel-rust & Axum",
        spdx: "MIT",
        category: LicenseCategory::BackendAndRuntime,
        purpose: "Local HTTP server, Inertia bridge, SQLite migrations, and async routing.",
        url: "https://github.com/tokio-rs/axum",
    },
    LicenseEntry {
        name: "Tokio, Serde & ring",
        spdx: "MIT / ISC",
        category: LicenseCategory::BackendAndRuntime,
        purpose: "Async runtime, JSON serialization, PBKDF2/TOTP cryptography, and SHA-256 verification.",
        url: "https://tokio.rs/",
    },
    LicenseEntry {
        name: "SQLite",
        spdx: "blessing",
        category: LicenseCategory::BackendAndRuntime,
        purpose: "Embedded local database for vault clips, playlists, history, and accounts.",
        url: "https://www.sqlite.org/",
    },
    LicenseEntry {
        name: "React, Inertia.js & Tailwind CSS",
        spdx: "MIT",
        category: LicenseCategory::UiAndDesign,
        purpose: "Self-hosted web interface and responsive styling.",
        url: "https://react.dev/",
    },
    LicenseEntry {
        name: "Lucide Icons",
        spdx: "ISC",
        category: LicenseCategory::UiAndDesign,
        purpose: "Unified open-source vector icon set shared across DoClip and Toolsusy.",
        url: "https://lucide.dev/",
    },
];

/// Returns all open-source license entries in display order.
#[must_use]
pub const fn all_licenses() -> &'static [LicenseEntry] {
    LICENSES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn licenses_cover_core_engines_and_ecosystem_links() {
        let all = all_licenses();
        assert!(all.len() >= 10);
        for entry in all {
            assert!(!entry.name.is_empty());
            assert!(!entry.spdx.is_empty());
            assert!(entry.url.starts_with("https://"));
        }
        assert!(all.iter().any(|e| e.name == "DoClip" && e.spdx == "MIT"));
        assert!(
            all.iter()
                .any(|e| e.name == "FFmpeg" && e.spdx.contains("GPL"))
        );
        assert!(all.iter().any(|e| e.name == "whisper.cpp"));
        assert!(all.iter().any(|e| e.name == "yt-dlp"));

        assert_eq!(ECOSYSTEM_LINKS.len(), 2);
        assert_eq!(ECOSYSTEM_LINKS[0].label, "Toolsusy");
        assert_eq!(
            ECOSYSTEM_LINKS[0].url,
            "https://alexgalhardo.github.io/toolsusy/"
        );
        assert_eq!(ECOSYSTEM_LINKS[1].label, "Stuarty");
        assert_eq!(ECOSYSTEM_LINKS[1].url, "https://stuarty.com/");
    }
}
