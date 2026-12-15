pub mod app;
#[path = "../../shared/auth.rs"]
pub mod auth;
pub mod config;
#[path = "../../shared/domain.rs"]
pub mod domain;
pub mod http;
#[path = "../../shared/i18n.rs"]
pub mod i18n;
#[path = "../../shared/media.rs"]
pub mod media;
pub mod routes;
#[path = "../../shared/store.rs"]
pub mod store;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_TAG: &str = env!("MEMEVAULT_BUILD_TAG");
pub const BUILD_DISPLAY: &str = env!("MEMEVAULT_BUILD_DISPLAY");
