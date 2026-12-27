pub mod app;
#[path = "../../shared/auth.rs"]
pub mod auth;
#[path = "../../shared/changelog.rs"]
pub mod changelog;
pub mod config;
#[path = "../../shared/design.rs"]
pub mod design;
#[path = "../../shared/domain.rs"]
pub mod domain;
pub mod http;
#[path = "../../shared/i18n.rs"]
pub mod i18n;
#[path = "../../shared/learn.rs"]
pub mod learn;
#[path = "../../shared/media.rs"]
pub mod media;
pub mod routes;
#[path = "../../shared/store.rs"]
pub mod store;
#[path = "../../shared/telemetry.rs"]
pub mod telemetry;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_TAG: &str = env!("DOCLIP_BUILD_TAG");
pub const BUILD_DISPLAY: &str = env!("DOCLIP_BUILD_DISPLAY");
