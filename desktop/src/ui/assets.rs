use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

const LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");
const LOGO_SVG: &[u8] = include_bytes!("../../assets/logo.svg");
pub const LOGO_ASSET_PATH: &str = "assets/logo.png";
pub const LOGO_SVG_PATH: &str = "assets/logo.svg";

/// Three frames of a film, for the drawing of a file on the Learn screen.
pub const LEARN_FRAMES: [&str; 3] = [
    "assets/learn/frame_1.jpg",
    "assets/learn/frame_2.jpg",
    "assets/learn/frame_3.jpg",
];
/// One frame compressed again and again: the original, then the 1st, 3rd and 10th time.
pub const LEARN_COPIES: [&str; 4] = [
    LEARN_FRAMES[0],
    "assets/learn/copy_1.jpg",
    "assets/learn/copy_3.jpg",
    "assets/learn/copy_10.jpg",
];
const LEARN_PICTURES: [(&str, &[u8]); 6] = [
    (
        LEARN_FRAMES[0],
        include_bytes!("../../../shared/assets/learn/frame_1.jpg"),
    ),
    (
        LEARN_FRAMES[1],
        include_bytes!("../../../shared/assets/learn/frame_2.jpg"),
    ),
    (
        LEARN_FRAMES[2],
        include_bytes!("../../../shared/assets/learn/frame_3.jpg"),
    ),
    (
        LEARN_COPIES[1],
        include_bytes!("../../../shared/assets/learn/copy_1.jpg"),
    ),
    (
        LEARN_COPIES[2],
        include_bytes!("../../../shared/assets/learn/copy_3.jpg"),
    ),
    (
        LEARN_COPIES[3],
        include_bytes!("../../../shared/assets/learn/copy_10.jpg"),
    ),
];

// Lucide icons outside the default bundle of GPUI Kit. One that is missing here is drawn as an empty
// box, so add the name of every new icon the test below complains about.
gpui_kit::assets::icon_assets!(
    ExtraIcons,
    [
        Archive,
        AudioLines,
        Bug,
        Captions,
        Circle,
        CircleDot,
        Download,
        FileArchive,
        Film,
        GraduationCap,
        Headphones,
        Image,
        LayoutGrid,
        Library,
        Lightbulb,
        Link,
        Lock,
        LogOut,
        MessageCircle,
        Minimize2,
        Monitor,
        MonitorSmartphone,
        Music,
        Package,
        Pencil,
        Repeat,
        RotateCcw,
        RotateCcwClock,
        Scale,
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

/// Combined asset source serving the embedded DoClip logo (SVG + PNG) and the pictures of the Learn
/// screen alongside the Lucide icons of GPUI Kit and [`ExtraIcons`].
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO_ASSET_PATH {
            return Ok(Some(Cow::Borrowed(LOGO_PNG)));
        }
        if path == LOGO_SVG_PATH {
            return Ok(Some(Cow::Borrowed(LOGO_SVG)));
        }
        if let Some(&(_, picture)) = LEARN_PICTURES.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(picture)));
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
        items.extend(
            LEARN_PICTURES
                .iter()
                .filter(|(name, _)| name.starts_with(path))
                .map(|&(name, _)| name.into()),
        );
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
    fn every_picture_of_the_learn_screen_is_served() {
        for path in LEARN_FRAMES.into_iter().chain(LEARN_COPIES) {
            let picture = AppAssets.load(path).expect("load picture");
            assert!(
                picture.is_some_and(|bytes| bytes.starts_with(&[0xff, 0xd8])),
                "{path} is not a JPEG"
            );
        }
        assert_eq!(AppAssets.list("assets/learn").expect("list").len(), 6);
    }

    #[test]
    fn extra_icons_and_the_logo_are_listed() {
        let icons = AppAssets.list("icons/volume").expect("list icons");
        assert_eq!(icons, ["icons/volume-2.svg", "icons/volume-x.svg"]);
        assert_eq!(AppAssets.list("assets/logo").expect("list logo").len(), 2);
    }
}
