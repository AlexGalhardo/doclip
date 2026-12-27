use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

const LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");
const LOGO_SVG: &[u8] = include_bytes!("../../assets/logo.svg");
pub const LOGO_ASSET_PATH: &str = "assets/logo.png";
pub const LOGO_SVG_PATH: &str = "assets/logo.svg";

/// The film stills of the sign-in screen (Blender Foundation, CC BY), also used by the web version.
const STILLS: [(&str, &[u8]); 5] = [
    (
        "assets/stills/agent.webp",
        include_bytes!("../../assets/stills/agent.webp"),
    ),
    (
        "assets/stills/bunny.webp",
        include_bytes!("../../assets/stills/bunny.webp"),
    ),
    (
        "assets/stills/llama.webp",
        include_bytes!("../../assets/stills/llama.webp"),
    ),
    (
        "assets/stills/sintel.webp",
        include_bytes!("../../assets/stills/sintel.webp"),
    ),
    (
        "assets/stills/spring.webp",
        include_bytes!("../../assets/stills/spring.webp"),
    ),
];

// Lucide icons outside the default bundle of GPUI Kit. One that is missing here is drawn as an empty
// box, so add the name of every new icon the test below complains about.
gpui_kit::assets::icon_assets!(
    ExtraIcons,
    [
        AudioLines,
        Bug,
        Circle,
        CircleDot,
        Download,
        FileArchive,
        Film,
        Image,
        LayoutGrid,
        Library,
        Link,
        Lock,
        LogOut,
        Music,
        Pencil,
        RotateCcw,
        RotateCcwClock,
        Scissors,
        ShieldCheck,
        SkipBack,
        SkipForward,
        Tag,
        Timer,
        Trash,
        Upload,
        Volume2,
        VolumeX,
        X,
    ]
);

/// Combined asset source serving the embedded DoClip logo (SVG + PNG) alongside the Lucide icons of
/// GPUI Kit and [`ExtraIcons`].
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO_ASSET_PATH {
            return Ok(Some(Cow::Borrowed(LOGO_PNG)));
        }
        if path == LOGO_SVG_PATH {
            return Ok(Some(Cow::Borrowed(LOGO_SVG)));
        }
        if let Some((_, bytes)) = STILLS.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        if let Some(icon) = ExtraIcons.load(path)? {
            return Ok(Some(icon));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        items.extend(ExtraIcons.list(path)?);
        if LOGO_ASSET_PATH.starts_with(path) {
            items.push(LOGO_ASSET_PATH.into());
        }
        if LOGO_SVG_PATH.starts_with(path) {
            items.push(LOGO_SVG_PATH.into());
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;

    /// `CircleX` is served as `icons/circle-x.svg`, and `Volume2` as `icons/volume-2.svg`.
    fn icon_path(name: &str) -> String {
        let mut file = String::new();
        for c in name.chars() {
            if (c.is_ascii_uppercase() || c.is_ascii_digit()) && !file.is_empty() {
                file.push('-');
            }
            file.push(c.to_ascii_lowercase());
        }
        format!("icons/{file}.svg")
    }

    /// Every variant the interface names, from the icon list of GPUI Kit or of its components.
    fn icons_used_by_the_interface() -> BTreeSet<String> {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("ui");
        let mut names = BTreeSet::new();
        for entry in std::fs::read_dir(ui).expect("ui sources").flatten() {
            let source = std::fs::read_to_string(entry.path()).expect("read source");
            for enum_name in ["IconName::", "LucideIcon::"] {
                for rest in source.split(enum_name).skip(1) {
                    let name: String = rest
                        .chars()
                        .take_while(char::is_ascii_alphanumeric)
                        .collect();
                    if name.starts_with(|c: char| c.is_ascii_uppercase()) {
                        names.insert(name);
                    }
                }
            }
        }
        names
    }

    #[test]
    fn every_icon_of_the_interface_is_served() {
        let names = icons_used_by_the_interface();
        assert!(names.contains("Volume2") && names.contains("Play"));

        let missing: Vec<&String> = names
            .iter()
            .filter(|name| !matches!(AppAssets.load(&icon_path(name)), Ok(Some(_))))
            .collect();

        assert!(missing.is_empty(), "add to ExtraIcons: {missing:?}");
    }

    #[test]
    fn extra_icons_and_the_logo_are_listed() {
        let icons = AppAssets.list("icons/volume").expect("list icons");
        assert_eq!(icons, ["icons/volume-2.svg", "icons/volume-x.svg"]);
        assert_eq!(AppAssets.list("assets/logo").expect("list logo").len(), 2);
    }
}
