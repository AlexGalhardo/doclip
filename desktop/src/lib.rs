pub mod app;
#[path = "../../shared/archive_export.rs"]
pub mod archive_export;
#[path = "../../shared/auth.rs"]
pub mod auth;
#[path = "../../shared/changelog.rs"]
pub mod changelog;
pub mod cli;
pub mod config;
#[path = "../../shared/convert.rs"]
pub mod convert;
#[path = "../../shared/design.rs"]
pub mod design;
#[path = "../../shared/domain.rs"]
pub mod domain;
#[path = "../../shared/history_export.rs"]
pub mod history_export;
#[path = "../../shared/i18n.rs"]
pub mod i18n;
#[path = "../../shared/learn.rs"]
pub mod learn;
#[path = "../../shared/licenses.rs"]
pub mod licenses;
#[path = "../../shared/media.rs"]
pub mod media;
pub mod services;
#[path = "../../shared/store.rs"]
pub mod store;
#[path = "../../shared/telemetry.rs"]
pub mod telemetry;
#[path = "../../shared/transcribe.rs"]
pub mod transcribe;
pub mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_TAG: &str = env!("DOCLIP_BUILD_TAG");
pub const BUILD_DISPLAY: &str = env!("DOCLIP_BUILD_DISPLAY");
