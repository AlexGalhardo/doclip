#[cfg(target_os = "android")]
mod android;
pub mod app;
#[path = "../../shared/archive_export.rs"]
pub mod archive_export;
#[path = "../../shared/auth.rs"]
pub mod auth;
#[path = "../../shared/changelog.rs"]
pub mod changelog;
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
pub mod mobile;
#[path = "../../shared/store.rs"]
pub mod store;
#[path = "../../shared/telemetry.rs"]
pub mod telemetry;
#[path = "../../shared/transcribe.rs"]
pub mod transcribe;

slint::include_modules!();

impl DoClipWindow {
    /// What the screens show and the actions they ask for.
    #[must_use]
    pub fn app(&self) -> AppState<'_> {
        use slint::ComponentHandle as _;
        self.global::<AppState>()
    }
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_TAG: &str = env!("DOCLIP_BUILD_TAG");
pub const BUILD_DISPLAY: &str = env!("DOCLIP_BUILD_DISPLAY");

#[cfg(not(target_os = "android"))]
pub fn preview(path: std::path::PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let window = DoClipWindow::new()?;
    mobile::run(window, path, std::rc::Rc::new(mobile::PreviewBridge))?;
    Ok(())
}
