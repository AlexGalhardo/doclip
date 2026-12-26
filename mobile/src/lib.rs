#[cfg(target_os = "android")]
mod android;
pub mod app;
#[path = "../../shared/auth.rs"]
pub mod auth;
pub mod config;
#[path = "../../shared/design.rs"]
pub mod design;
#[path = "../../shared/domain.rs"]
pub mod domain;
#[path = "../../shared/i18n.rs"]
pub mod i18n;
#[path = "../../shared/media.rs"]
pub mod media;
pub mod mobile;
#[path = "../../shared/store.rs"]
pub mod store;
#[path = "../../shared/telemetry.rs"]
pub mod telemetry;

slint::include_modules!();

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_TAG: &str = env!("DOCLIP_BUILD_TAG");
pub const BUILD_DISPLAY: &str = env!("DOCLIP_BUILD_DISPLAY");

#[cfg(not(target_os = "android"))]
pub fn preview(path: std::path::PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let window = DoClipWindow::new()?;
    mobile::run(window, path, std::rc::Rc::new(mobile::PreviewBridge))?;
    Ok(())
}
