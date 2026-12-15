use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

const LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");
const LOGO_SVG: &[u8] = include_bytes!("../../assets/logo.svg");
pub const LOGO_ASSET_PATH: &str = "assets/logo.png";
pub const LOGO_SVG_PATH: &str = "assets/logo.svg";

/// Combined asset source serving the embedded MemeVault logo (SVG + PNG) alongside GPUI Kit's Lucide icons.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO_ASSET_PATH {
            return Ok(Some(Cow::Borrowed(LOGO_PNG)));
        }
        if path == LOGO_SVG_PATH {
            return Ok(Some(Cow::Borrowed(LOGO_SVG)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        if LOGO_ASSET_PATH.starts_with(path) {
            items.push(LOGO_ASSET_PATH.into());
        }
        if LOGO_SVG_PATH.starts_with(path) {
            items.push(LOGO_SVG_PATH.into());
        }
        Ok(items)
    }
}
