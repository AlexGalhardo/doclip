//! Strongly-typed zero-dependency CLI argument parser and help text for `doclip`.

use std::path::PathBuf;

use crate::archive_export::ArchiveFormat;
use crate::domain::{
    CropRect, DEFAULT_GIF_FPS, DEFAULT_GIF_WIDTH, DownloadFormat, MediaPlatform, SectionSpec,
    SubtitleFormat, parse_item_selection, parse_section_spec, parse_timestamp_secs,
    validate_proxy_url, validate_rate_limit, validate_sponsorblock_categories,
};
use crate::history_export::HistoryExportFormat;
use crate::services::backend::MediaToolsOverride;

/// Global flags accepted before or after any subcommand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalOpts {
    pub db: Option<PathBuf>,
    pub json: bool,
    pub quiet: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedCli {
    pub global: GlobalOpts,
    pub command: Command,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Help(Option<String>),
    Version,
    Sites,
    Tools {
        install_ytdlp: bool,
    },
    Stats,
    Info {
        target: String,
        cookies: MediaToolsOverride,
    },
    Formats {
        url: String,
        cookies: MediaToolsOverride,
    },
    Get(Box<GetArgs>),
    BatchList {
        url: String,
    },
    BatchGet(BatchGetArgs),
    Edit(EditArgs),
    Split60(Split60Args),
    Audio(AudioArgs),
    Gif(GifArgs),
    Compress {
        playlist: Option<String>,
    },
    Import(ImportArgs),
    List(ListArgs),
    Asset(AssetCmd),
    Playlist(PlaylistCmd),
    Category(CategoryCmd),
    History(HistoryArgs),
    Settings {
        key: Option<String>,
        value: Option<String>,
    },
    Mcp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GetArgs {
    pub urls: Vec<String>,
    pub input_file: Option<String>,
    pub format: DownloadFormat,
    pub audio_only: bool,
    pub max_height: Option<u32>,
    pub name: Option<String>,
    pub playlist: Option<String>,
    pub category: Option<String>,
    pub output_dir: Option<PathBuf>,
    pub section: Option<SectionSpec>,
    pub subtitle_lang: Option<String>,
    pub subtitle_format: Option<SubtitleFormat>,
    pub subtitle_auto: bool,
    pub subtitles_only: bool,
    pub sponsors_remove: Option<String>,
    pub sponsors_mark: Option<String>,
    pub rate_limit: Option<String>,
    pub proxy: Option<String>,
    pub cookies: MediaToolsOverride,
    pub force: bool,
    pub platform: Option<MediaPlatform>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchGetArgs {
    pub url: String,
    pub format: DownloadFormat,
    pub parent: Option<String>,
    pub category: Option<String>,
    pub items: Option<Vec<usize>>,
    pub parallel: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditArgs {
    pub target: String,
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
    pub crop: Option<CropRect>,
    pub name: Option<String>,
    pub playlist: Option<String>,
    pub category: Option<String>,
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split60Args {
    pub target: String,
    pub base_name: Option<String>,
    pub parts: Option<Vec<usize>>,
    pub playlist: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioArgs {
    pub target: String,
    pub name: Option<String>,
    pub playlist: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GifArgs {
    pub target: String,
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
    pub width: u32,
    pub fps: u32,
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportArgs {
    pub files: Vec<PathBuf>,
    pub name: Option<String>,
    pub playlist: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListArgs {
    pub query: Option<String>,
    pub playlist: Option<String>,
    pub category: Option<String>,
    pub format: Option<DownloadFormat>,
    pub compressed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetCmd {
    Show {
        id: i64,
    },
    Rename {
        id: i64,
        new_name: String,
    },
    Move {
        id: i64,
        playlist: Option<String>,
        category: Option<Option<String>>,
    },
    Delete {
        id: i64,
        yes: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaylistCmd {
    List,
    Create {
        name: String,
        parent: Option<String>,
        description: Option<String>,
    },
    Rename {
        target: String,
        new_name: String,
        description: Option<String>,
    },
    MoveAll {
        source: String,
        target: String,
    },
    Cover {
        target: String,
        image: Option<PathBuf>,
        clear: bool,
    },
    Export {
        target: String,
        format: ArchiveFormat,
        output: Option<PathBuf>,
    },
    Delete {
        target: String,
        transfer_to: Option<String>,
        remove_files: bool,
        yes: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CategoryCmd {
    List,
    Create {
        name: String,
    },
    Rename {
        target: String,
        new_name: String,
    },
    MoveAll {
        source: String,
        target: Option<String>,
    },
    Delete {
        target: String,
        transfer_to: Option<String>,
        yes: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryArgs {
    pub limit: usize,
    pub action: Option<String>,
    pub query: Option<String>,
    pub export_format: Option<HistoryExportFormat>,
    pub output: Option<PathBuf>,
}

/// Whether `args` passed to `doclip-desktop` should execute in headless CLI mode rather than
/// opening the GUI window.
#[must_use]
pub fn looks_like_cli_invocation(args: &[String]) -> bool {
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--no-auto-upgrade" | "--mcp" => {}
            "--db" => {
                i += 1;
            }
            s if s.starts_with("--db=") => {}
            _ => return true,
        }
        i += 1;
    }
    false
}

/// Parses raw CLI arguments (excluding argv[0]) into a typed [`ParsedCli`].
///
/// # Errors
/// Returns a concise usage error string (mapped to exit code `2`).
pub fn parse_args(raw: &[String]) -> Result<ParsedCli, String> {
    let mut global = GlobalOpts::default();
    let mut rest: Vec<String> = Vec::with_capacity(raw.len());

    let mut i = 0;
    while i < raw.len() {
        let arg = &raw[i];
        match arg.as_str() {
            "--json" => global.json = true,
            "--quiet" | "-Q" => global.quiet = true,
            "--db" => {
                let val = raw
                    .get(i + 1)
                    .ok_or_else(|| "Missing path after --db.".to_string())?;
                global.db = Some(PathBuf::from(val));
                i += 1;
            }
            s if s.starts_with("--db=") => {
                global.db = Some(PathBuf::from(&s["--db=".len()..]));
            }
            _ => rest.push(arg.clone()),
        }
        i += 1;
    }

    if rest.is_empty() {
        return Ok(ParsedCli {
            global,
            command: Command::Help(None),
        });
    }

    let first = rest[0].as_str();
    let tail = &rest[1..];

    let command = match first {
        "-h" | "--help" | "help" => Command::Help(tail.first().cloned()),
        "-V" | "--version" | "version" => Command::Version,
        "sites" => {
            if has_help(tail) {
                Command::Help(Some("sites".into()))
            } else {
                Command::Sites
            }
        }
        "tools" => {
            if has_help(tail) {
                Command::Help(Some("tools".into()))
            } else {
                let install_ytdlp = tail.first().is_some_and(|a| a == "install-ytdlp");
                if !install_ytdlp && !tail.is_empty() {
                    return Err(format!("Unknown tools subcommand '{}'.", tail[0]));
                }
                Command::Tools { install_ytdlp }
            }
        }
        "stats" => {
            if has_help(tail) {
                Command::Help(Some("stats".into()))
            } else {
                Command::Stats
            }
        }
        "mcp" | "--mcp" => Command::Mcp,
        "info" => parse_info(tail)?,
        "formats" => parse_formats(tail)?,
        "get" | "download" | "dl" => parse_get(tail)?,
        url if url.starts_with("http://") || url.starts_with("https://") => parse_get(&rest)?,
        "batch" => parse_batch(tail)?,
        "edit" | "cut" | "trim" | "crop" => parse_edit(tail)?,
        "split60" | "reels" => parse_split60(tail)?,
        "audio" | "mp3" | "extract-audio" => parse_audio(tail)?,
        "gif" => parse_gif(tail)?,
        "compress" => parse_compress(tail)?,
        "import" | "upload" => parse_import(tail)?,
        "list" | "ls" | "assets" => parse_list(tail)?,
        "asset" => parse_asset(tail)?,
        "playlist" | "playlists" | "vault" => parse_playlist(tail)?,
        "category" | "categories" => parse_category(tail)?,
        "history" => parse_history(tail)?,
        "settings" => parse_settings(tail)?,
        other => {
            return Err(format!(
                "Unknown command '{other}'. Run 'doclip --help' to see available commands."
            ));
        }
    };

    Ok(ParsedCli { global, command })
}

fn has_help(args: &[String]) -> bool {
    args.iter().any(|a| a == "-h" || a == "--help")
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("Missing value for {flag}."))
}

fn parse_cookies_flag(
    args: &[String],
    i: &mut usize,
    cookies: &mut MediaToolsOverride,
) -> Result<bool, String> {
    match args[*i].as_str() {
        "--cookies" => {
            cookies.cookies_file = Some(PathBuf::from(next_val(args, i, "--cookies")?));
            Ok(true)
        }
        "--cookies-browser" => {
            cookies.cookies_browser = Some(next_val(args, i, "--cookies-browser")?.to_string());
            Ok(true)
        }
        "--no-cookies" => {
            cookies.no_cookies = true;
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn parse_info(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("info".into())));
    }
    let mut cookies = MediaToolsOverride::default();
    let mut target: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if parse_cookies_flag(args, &mut i, &mut cookies)? {
            i += 1;
            continue;
        }
        if args[i].starts_with('-') {
            return Err(format!("Unknown flag '{}' for info.", args[i]));
        }
        if target.is_some() {
            return Err("info accepts a single URL or local file path.".into());
        }
        target = Some(args[i].clone());
        i += 1;
    }
    let target = target.ok_or_else(|| "Usage: doclip info <url|file>".to_string())?;
    Ok(Command::Info { target, cookies })
}

fn parse_formats(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("formats".into())));
    }
    let mut cookies = MediaToolsOverride::default();
    let mut url: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if parse_cookies_flag(args, &mut i, &mut cookies)? {
            i += 1;
            continue;
        }
        if args[i].starts_with('-') {
            return Err(format!("Unknown flag '{}' for formats.", args[i]));
        }
        if url.is_some() {
            return Err("formats accepts a single URL.".into());
        }
        url = Some(args[i].clone());
        i += 1;
    }
    let url = url.ok_or_else(|| "Usage: doclip formats <url>".to_string())?;
    Ok(Command::Formats { url, cookies })
}

fn parse_quality_opt(raw: &str) -> Result<Option<u32>, String> {
    let lower = raw.trim().to_ascii_lowercase();
    if lower == "best" || lower == "auto" {
        return Ok(None);
    }
    let digits = lower.trim_end_matches('p');
    let h: u32 = digits.parse().map_err(|_| {
        format!("Invalid quality '{raw}'. Use best, 2160, 1440, 1080, 720, 480, or 360.")
    })?;
    if h == 0 || h > 4320 {
        return Err("Quality height must be between 1 and 4320.".into());
    }
    Ok(Some(h))
}

#[allow(clippy::too_many_lines)]
fn parse_get(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("get".into())));
    }
    let mut urls = Vec::new();
    let mut input_file = None;
    let mut format = DownloadFormat::Mp4;
    let mut format_explicit = false;
    let mut audio_only = false;
    let mut max_height = None;
    let mut name = None;
    let mut playlist = None;
    let mut category = None;
    let mut output_dir = None;
    let mut section = None;
    let mut subtitle_lang = None;
    let mut subtitle_format = None;
    let mut subtitle_auto = false;
    let mut subtitles_only = false;
    let mut sponsors_remove = None;
    let mut sponsors_mark = None;
    let mut rate_limit = None;
    let mut proxy = None;
    let mut cookies = MediaToolsOverride::default();
    let mut force = false;
    let mut platform = None;

    let mut i = 0;
    while i < args.len() {
        if parse_cookies_flag(args, &mut i, &mut cookies)? {
            i += 1;
            continue;
        }
        match args[i].as_str() {
            "-f" | "--format" | "--to" => {
                format = next_val(args, &mut i, "--format")?.parse()?;
                format_explicit = true;
            }
            "-a" | "--audio" => {
                audio_only = true;
                if !format_explicit {
                    format = DownloadFormat::Mp3;
                }
            }
            "-q" | "--quality" => {
                max_height = parse_quality_opt(next_val(args, &mut i, "--quality")?)?;
            }
            "-n" | "--name" => {
                name = Some(next_val(args, &mut i, "--name")?.to_string());
            }
            "-p" | "--playlist" | "--vault" => {
                playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            "-c" | "--category" => {
                category = Some(next_val(args, &mut i, "--category")?.to_string());
            }
            "-o" | "--output" => {
                output_dir = Some(PathBuf::from(next_val(args, &mut i, "--output")?));
            }
            "-i" | "--input" => {
                input_file = Some(next_val(args, &mut i, "--input")?.to_string());
            }
            "--section" => {
                section = Some(parse_section_spec(next_val(args, &mut i, "--section")?)?);
            }
            "--subs" => {
                if subtitle_lang.is_none() {
                    subtitle_lang = Some("en".to_string());
                }
            }
            "--sub-lang" | "--sub-langs" => {
                subtitle_lang = Some(next_val(args, &mut i, "--sub-lang")?.to_string());
            }
            "--sub-format" => {
                let raw = next_val(args, &mut i, "--sub-format")?;
                subtitle_format = Some(SubtitleFormat::parse(raw).ok_or_else(|| {
                    format!("Invalid subtitle format '{raw}'. Use srt, vtt, ass, or ssa.")
                })?);
            }
            "--sub-auto" => subtitle_auto = true,
            "--subs-only" => subtitles_only = true,
            "--sponsors-remove" => {
                sponsors_remove = Some(validate_sponsorblock_categories(next_val(
                    args,
                    &mut i,
                    "--sponsors-remove",
                )?)?);
            }
            "--sponsors-mark" => {
                sponsors_mark = Some(validate_sponsorblock_categories(next_val(
                    args,
                    &mut i,
                    "--sponsors-mark",
                )?)?);
            }
            "--rate" => {
                rate_limit = Some(validate_rate_limit(next_val(args, &mut i, "--rate")?)?);
            }
            "--proxy" => {
                proxy = Some(validate_proxy_url(next_val(args, &mut i, "--proxy")?)?);
            }
            "--platform" => {
                platform = Some(next_val(args, &mut i, "--platform")?.parse()?);
            }
            "--force" => force = true,
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for get."));
            }
            url => urls.push(url.to_string()),
        }
        i += 1;
    }

    if urls.is_empty() && input_file.is_none() {
        return Err("Usage: doclip get <url>... [flags] (or pass --input <file|->)".into());
    }

    Ok(Command::Get(Box::new(GetArgs {
        urls,
        input_file,
        format,
        audio_only,
        max_height,
        name,
        playlist,
        category,
        output_dir,
        section,
        subtitle_lang,
        subtitle_format,
        subtitle_auto,
        subtitles_only,
        sponsors_remove,
        sponsors_mark,
        rate_limit,
        proxy,
        cookies,
        force,
        platform,
    })))
}

fn parse_batch(args: &[String]) -> Result<Command, String> {
    if args.is_empty() || has_help(args) {
        return Ok(Command::Help(Some("batch".into())));
    }
    match args[0].as_str() {
        "list" => {
            let url = args
                .get(1)
                .cloned()
                .ok_or_else(|| "Usage: doclip batch list <url>".to_string())?;
            Ok(Command::BatchList { url })
        }
        "get" | "download" => {
            let mut url = None;
            let mut format = DownloadFormat::Mp3;
            let mut parent = None;
            let mut category = None;
            let mut items = None;
            let mut parallel = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "-f" | "--format" => format = next_val(args, &mut i, "--format")?.parse()?,
                    "--parent" => parent = Some(next_val(args, &mut i, "--parent")?.to_string()),
                    "-c" | "--category" => {
                        category = Some(next_val(args, &mut i, "--category")?.to_string());
                    }
                    "--items" => {
                        items = Some(parse_item_selection(next_val(args, &mut i, "--items")?)?);
                    }
                    "--parallel" => {
                        let raw = next_val(args, &mut i, "--parallel")?;
                        let n: usize = raw
                            .parse()
                            .map_err(|_| format!("Invalid --parallel value '{raw}'."))?;
                        if n == 0 {
                            return Err("--parallel must be at least 1.".into());
                        }
                        parallel = Some(n);
                    }
                    other if other.starts_with('-') => {
                        return Err(format!("Unknown flag '{other}' for batch get."));
                    }
                    val => url = Some(val.to_string()),
                }
                i += 1;
            }
            let url = url.ok_or_else(|| "Usage: doclip batch get <url> [flags]".to_string())?;
            Ok(Command::BatchGet(BatchGetArgs {
                url,
                format,
                parent,
                category,
                items,
                parallel,
            }))
        }
        other => Err(format!(
            "Unknown batch subcommand '{other}'. Use 'batch list' or 'batch get'."
        )),
    }
}

fn parse_crop_csv(raw: &str) -> Result<CropRect, String> {
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    if parts.len() != 4 {
        return Err(format!(
            "Invalid --crop '{raw}'. Expected x,y,w,h (e.g. --crop 100,0,720,1280)."
        ));
    }
    let parse = |s: &str, label: &str| -> Result<u32, String> {
        s.parse::<u32>()
            .map_err(|_| format!("Invalid crop {label} '{s}'."))
    };
    Ok(CropRect {
        x: parse(parts[0], "x")?,
        y: parse(parts[1], "y")?,
        width: parse(parts[2], "width")?,
        height: parse(parts[3], "height")?,
    })
}

fn parse_edit(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("edit".into())));
    }
    let mut target = None;
    let mut start_secs = None;
    let mut end_secs = None;
    let mut crop = None;
    let mut cx = None;
    let mut cy = None;
    let mut cw = None;
    let mut ch = None;
    let mut name = None;
    let mut playlist = None;
    let mut category = None;
    let mut output = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--start" | "-s" => {
                start_secs = Some(parse_timestamp_secs(next_val(args, &mut i, "--start")?)?);
            }
            "--end" | "-e" => {
                end_secs = Some(parse_timestamp_secs(next_val(args, &mut i, "--end")?)?);
            }
            "--section" => {
                let sec = parse_section_spec(next_val(args, &mut i, "--section")?)?;
                start_secs = sec.start_secs;
                end_secs = sec.end_secs;
            }
            "--crop" => crop = Some(parse_crop_csv(next_val(args, &mut i, "--crop")?)?),
            "--crop-x" => {
                cx = Some(
                    next_val(args, &mut i, "--crop-x")?
                        .parse::<u32>()
                        .map_err(|_| "Invalid --crop-x".to_string())?,
                );
            }
            "--crop-y" => {
                cy = Some(
                    next_val(args, &mut i, "--crop-y")?
                        .parse::<u32>()
                        .map_err(|_| "Invalid --crop-y".to_string())?,
                );
            }
            "--crop-w" => {
                cw = Some(
                    next_val(args, &mut i, "--crop-w")?
                        .parse::<u32>()
                        .map_err(|_| "Invalid --crop-w".to_string())?,
                );
            }
            "--crop-h" => {
                ch = Some(
                    next_val(args, &mut i, "--crop-h")?
                        .parse::<u32>()
                        .map_err(|_| "Invalid --crop-h".to_string())?,
                );
            }
            "-n" | "--name" => name = Some(next_val(args, &mut i, "--name")?.to_string()),
            "-p" | "--playlist" | "--vault" => {
                playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            "-c" | "--category" => {
                category = Some(next_val(args, &mut i, "--category")?.to_string());
            }
            "-o" | "--output" => output = Some(PathBuf::from(next_val(args, &mut i, "--output")?)),
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for edit."));
            }
            val => target = Some(val.to_string()),
        }
        i += 1;
    }

    if crop.is_none() && (cx.is_some() || cy.is_some() || cw.is_some() || ch.is_some()) {
        match (cx, cy, cw, ch) {
            (Some(x), Some(y), Some(width), Some(height)) => {
                crop = Some(CropRect {
                    x,
                    y,
                    width,
                    height,
                });
            }
            _ => {
                return Err(
                    "Pass all four --crop-x, --crop-y, --crop-w, --crop-h together (or use --crop x,y,w,h)."
                        .into(),
                );
            }
        }
    }

    let target = target.ok_or_else(|| {
        "Usage: doclip edit <asset-id|file> [--start T] [--end T] [--crop x,y,w,h]".to_string()
    })?;
    if start_secs.is_none() && end_secs.is_none() && crop.is_none() {
        return Err("Specify at least --start, --end, --section, or --crop.".into());
    }

    Ok(Command::Edit(EditArgs {
        target,
        start_secs,
        end_secs,
        crop,
        name,
        playlist,
        category,
        output,
    }))
}

fn parse_split60(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("split60".into())));
    }
    let mut target = None;
    let mut base_name = None;
    let mut parts = None;
    let mut playlist = None;
    let mut category = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--base-name" | "-n" | "--name" => {
                base_name = Some(next_val(args, &mut i, "--base-name")?.to_string());
            }
            "--parts" => parts = Some(parse_item_selection(next_val(args, &mut i, "--parts")?)?),
            "-p" | "--playlist" | "--vault" => {
                playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            "-c" | "--category" => {
                category = Some(next_val(args, &mut i, "--category")?.to_string());
            }
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for split60."));
            }
            val => target = Some(val.to_string()),
        }
        i += 1;
    }
    let target =
        target.ok_or_else(|| "Usage: doclip split60 <asset-id|file> [flags]".to_string())?;
    Ok(Command::Split60(Split60Args {
        target,
        base_name,
        parts,
        playlist,
        category,
    }))
}

fn parse_audio(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("audio".into())));
    }
    let mut target = None;
    let mut name = None;
    let mut playlist = None;
    let mut category = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-n" | "--name" => name = Some(next_val(args, &mut i, "--name")?.to_string()),
            "-p" | "--playlist" | "--vault" => {
                playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            "-c" | "--category" => {
                category = Some(next_val(args, &mut i, "--category")?.to_string());
            }
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for audio."));
            }
            val => target = Some(val.to_string()),
        }
        i += 1;
    }
    let target = target.ok_or_else(|| "Usage: doclip audio <asset-id|file> [flags]".to_string())?;
    Ok(Command::Audio(AudioArgs {
        target,
        name,
        playlist,
        category,
    }))
}

fn parse_gif(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("gif".into())));
    }
    let mut target = None;
    let mut start_secs = None;
    let mut end_secs = None;
    let mut width = DEFAULT_GIF_WIDTH;
    let mut fps = DEFAULT_GIF_FPS;
    let mut output = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--start" | "-s" => {
                start_secs = Some(parse_timestamp_secs(next_val(args, &mut i, "--start")?)?);
            }
            "--end" | "-e" => {
                end_secs = Some(parse_timestamp_secs(next_val(args, &mut i, "--end")?)?);
            }
            "--section" => {
                let sec = parse_section_spec(next_val(args, &mut i, "--section")?)?;
                start_secs = sec.start_secs;
                end_secs = sec.end_secs;
            }
            "--width" | "--size" => {
                let raw = next_val(args, &mut i, "--width")?;
                width = raw
                    .parse::<u32>()
                    .map_err(|_| format!("Invalid --width '{raw}'."))?;
            }
            "--fps" => {
                let raw = next_val(args, &mut i, "--fps")?;
                fps = raw
                    .parse::<u32>()
                    .map_err(|_| format!("Invalid --fps '{raw}'."))?;
            }
            "-o" | "--output" => output = Some(PathBuf::from(next_val(args, &mut i, "--output")?)),
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for gif."));
            }
            val => target = Some(val.to_string()),
        }
        i += 1;
    }
    let target = target.ok_or_else(|| "Usage: doclip gif <asset-id|file> [--width 480] [--fps 12] [--section 0:00-0:05] [-o out.gif]".to_string())?;
    Ok(Command::Gif(GifArgs {
        target,
        start_secs,
        end_secs,
        width,
        fps,
        output,
    }))
}

fn parse_compress(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("compress".into())));
    }
    let mut playlist = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-p" | "--playlist" | "--vault" => {
                playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            other => return Err(format!("Unknown argument '{other}' for compress.")),
        }
        i += 1;
    }
    Ok(Command::Compress { playlist })
}

fn parse_import(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("import".into())));
    }
    let mut files = Vec::new();
    let mut name = None;
    let mut playlist = None;
    let mut category = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-n" | "--name" => name = Some(next_val(args, &mut i, "--name")?.to_string()),
            "-p" | "--playlist" | "--vault" => {
                playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            "-c" | "--category" => {
                category = Some(next_val(args, &mut i, "--category")?.to_string());
            }
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for import."));
            }
            val => files.push(PathBuf::from(val)),
        }
        i += 1;
    }
    if files.is_empty() {
        return Err(
            "Usage: doclip import <file>... [--name <title>] [--playlist <id|name>]".into(),
        );
    }
    Ok(Command::Import(ImportArgs {
        files,
        name,
        playlist,
        category,
    }))
}

fn parse_list(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("list".into())));
    }
    let mut list = ListArgs::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-q" | "--query" | "--search" => {
                list.query = Some(next_val(args, &mut i, "--query")?.to_string());
            }
            "-p" | "--playlist" | "--vault" => {
                list.playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
            }
            "-c" | "--category" => {
                list.category = Some(next_val(args, &mut i, "--category")?.to_string());
            }
            "-f" | "--format" => {
                list.format = Some(next_val(args, &mut i, "--format")?.parse()?);
            }
            "--compressed" => {
                let raw = next_val(args, &mut i, "--compressed")?;
                list.compressed = Some(parse_bool_arg(raw, "--compressed")?);
            }
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag '{other}' for list."));
            }
            val => list.query = Some(val.to_string()),
        }
        i += 1;
    }
    Ok(Command::List(list))
}

fn parse_asset(args: &[String]) -> Result<Command, String> {
    if args.is_empty() || has_help(args) {
        return Ok(Command::Help(Some("asset".into())));
    }
    let parse_id = |raw: Option<&String>, usage: &str| -> Result<i64, String> {
        let val = raw.ok_or_else(|| usage.to_string())?;
        val.parse::<i64>()
            .map_err(|_| format!("Invalid asset ID '{val}'."))
    };
    match args[0].as_str() {
        "show" => Ok(Command::Asset(AssetCmd::Show {
            id: parse_id(args.get(1), "Usage: doclip asset show <id>")?,
        })),
        "rename" => {
            let id = parse_id(args.get(1), "Usage: doclip asset rename <id> <new-name>")?;
            let new_name = args
                .get(2)
                .cloned()
                .ok_or_else(|| "Usage: doclip asset rename <id> <new-name>".to_string())?;
            Ok(Command::Asset(AssetCmd::Rename { id, new_name }))
        }
        "move" => {
            let id = parse_id(
                args.get(1),
                "Usage: doclip asset move <id> [--playlist <id|name>] [--category <id|name|none>]",
            )?;
            let mut playlist = None;
            let mut category = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "-p" | "--playlist" | "--vault" => {
                        playlist = Some(next_val(args, &mut i, "--playlist")?.to_string());
                    }
                    "-c" | "--category" => {
                        let raw = next_val(args, &mut i, "--category")?;
                        if raw.eq_ignore_ascii_case("none") || raw.eq_ignore_ascii_case("null") {
                            category = Some(None);
                        } else {
                            category = Some(Some(raw.to_string()));
                        }
                    }
                    other => return Err(format!("Unknown flag '{other}' for asset move.")),
                }
                i += 1;
            }
            if playlist.is_none() && category.is_none() {
                return Err("Specify --playlist and/or --category.".into());
            }
            Ok(Command::Asset(AssetCmd::Move {
                id,
                playlist,
                category,
            }))
        }
        "delete" | "rm" => {
            let id = parse_id(args.get(1), "Usage: doclip asset delete <id> --yes")?;
            let yes = args.iter().skip(2).any(|a| a == "--yes" || a == "-y");
            if !yes {
                return Err("Refusing to permanently delete asset without --yes.".into());
            }
            Ok(Command::Asset(AssetCmd::Delete { id, yes }))
        }
        other => Err(format!(
            "Unknown asset subcommand '{other}'. Use show, rename, move, or delete."
        )),
    }
}

fn parse_playlist(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Ok(Command::Playlist(PlaylistCmd::List));
    }
    if has_help(args) {
        return Ok(Command::Help(Some("playlist".into())));
    }
    match args[0].as_str() {
        "list" | "ls" => Ok(Command::Playlist(PlaylistCmd::List)),
        "create" | "new" => {
            let mut name = None;
            let mut parent = None;
            let mut description = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--parent" => parent = Some(next_val(args, &mut i, "--parent")?.to_string()),
                    "--description" | "-d" => {
                        description = Some(next_val(args, &mut i, "--description")?.to_string());
                    }
                    other if other.starts_with('-') => {
                        return Err(format!("Unknown flag '{other}' for playlist create."));
                    }
                    val => name = Some(val.to_string()),
                }
                i += 1;
            }
            let name = name.ok_or_else(|| {
                "Usage: doclip playlist create <name> [--parent <id|name>] [--description <text>]"
                    .to_string()
            })?;
            Ok(Command::Playlist(PlaylistCmd::Create {
                name,
                parent,
                description,
            }))
        }
        "rename" => {
            let target = args
                .get(1)
                .cloned()
                .ok_or_else(|| "Usage: doclip playlist rename <id|name> <new-name>".to_string())?;
            let new_name = args
                .get(2)
                .cloned()
                .ok_or_else(|| "Usage: doclip playlist rename <id|name> <new-name>".to_string())?;
            let mut description = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--description" | "-d" => {
                        description = Some(next_val(args, &mut i, "--description")?.to_string());
                    }
                    other => return Err(format!("Unknown flag '{other}' for playlist rename.")),
                }
                i += 1;
            }
            Ok(Command::Playlist(PlaylistCmd::Rename {
                target,
                new_name,
                description,
            }))
        }
        "move-all" => {
            let source = args
                .get(1)
                .cloned()
                .ok_or_else(|| "Usage: doclip playlist move-all <source> <target>".to_string())?;
            let target = args
                .get(2)
                .cloned()
                .ok_or_else(|| "Usage: doclip playlist move-all <source> <target>".to_string())?;
            Ok(Command::Playlist(PlaylistCmd::MoveAll { source, target }))
        }
        "cover" => {
            let target = args.get(1).cloned().ok_or_else(|| {
                "Usage: doclip playlist cover <id|name> <image-path|--clear>".to_string()
            })?;
            let mut image = None;
            let mut clear = false;
            for arg in args.iter().skip(2) {
                if arg == "--clear" {
                    clear = true;
                } else {
                    image = Some(PathBuf::from(arg));
                }
            }
            if !clear && image.is_none() {
                return Err("Specify an image path or --clear.".into());
            }
            Ok(Command::Playlist(PlaylistCmd::Cover {
                target,
                image,
                clear,
            }))
        }
        "export" => {
            let mut target = None;
            let mut format = ArchiveFormat::Zip;
            let mut output = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "-f" | "--format" => format = next_val(args, &mut i, "--format")?.parse()?,
                    "-o" | "--output" => {
                        output = Some(PathBuf::from(next_val(args, &mut i, "--output")?));
                    }
                    other if other.starts_with('-') => {
                        return Err(format!("Unknown flag '{other}' for playlist export."));
                    }
                    val => target = Some(val.to_string()),
                }
                i += 1;
            }
            let target = target.ok_or_else(|| {
                "Usage: doclip playlist export <id|name> [--format zip|rar] [-o <path>]".to_string()
            })?;
            Ok(Command::Playlist(PlaylistCmd::Export {
                target,
                format,
                output,
            }))
        }
        "delete" | "rm" => {
            let mut target = None;
            let mut transfer_to = None;
            let mut remove_files = false;
            let mut yes = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--transfer-to" => {
                        transfer_to = Some(next_val(args, &mut i, "--transfer-to")?.to_string());
                    }
                    "--remove-files" => remove_files = true,
                    "--yes" | "-y" => yes = true,
                    other if other.starts_with('-') => {
                        return Err(format!("Unknown flag '{other}' for playlist delete."));
                    }
                    val => target = Some(val.to_string()),
                }
                i += 1;
            }
            let target = target
                .ok_or_else(|| "Usage: doclip playlist delete <id|name> --yes".to_string())?;
            if !yes {
                return Err("Refusing to delete playlist without --yes.".into());
            }
            Ok(Command::Playlist(PlaylistCmd::Delete {
                target,
                transfer_to,
                remove_files,
                yes,
            }))
        }
        other => Err(format!(
            "Unknown playlist subcommand '{other}'. Use list, create, rename, move-all, cover, export, or delete."
        )),
    }
}

fn parse_category(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Ok(Command::Category(CategoryCmd::List));
    }
    if has_help(args) {
        return Ok(Command::Help(Some("category".into())));
    }
    match args[0].as_str() {
        "list" | "ls" => Ok(Command::Category(CategoryCmd::List)),
        "create" | "new" => {
            let name = args
                .get(1)
                .cloned()
                .ok_or_else(|| "Usage: doclip category create <name>".to_string())?;
            Ok(Command::Category(CategoryCmd::Create { name }))
        }
        "rename" => {
            let target = args
                .get(1)
                .cloned()
                .ok_or_else(|| "Usage: doclip category rename <id|name> <new-name>".to_string())?;
            let new_name = args
                .get(2)
                .cloned()
                .ok_or_else(|| "Usage: doclip category rename <id|name> <new-name>".to_string())?;
            Ok(Command::Category(CategoryCmd::Rename { target, new_name }))
        }
        "move-all" => {
            let source = args
                .get(1)
                .cloned()
                .ok_or_else(|| "Usage: doclip category move-all <source> [target]".to_string())?;
            let target = args.get(2).cloned();
            Ok(Command::Category(CategoryCmd::MoveAll { source, target }))
        }
        "delete" | "rm" => {
            let mut target = None;
            let mut transfer_to = None;
            let mut yes = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--transfer-to" => {
                        transfer_to = Some(next_val(args, &mut i, "--transfer-to")?.to_string());
                    }
                    "--yes" | "-y" => yes = true,
                    other if other.starts_with('-') => {
                        return Err(format!("Unknown flag '{other}' for category delete."));
                    }
                    val => target = Some(val.to_string()),
                }
                i += 1;
            }
            let target = target
                .ok_or_else(|| "Usage: doclip category delete <id|name> --yes".to_string())?;
            if !yes {
                return Err("Refusing to delete category without --yes.".into());
            }
            Ok(Command::Category(CategoryCmd::Delete {
                target,
                transfer_to,
                yes,
            }))
        }
        other => Err(format!(
            "Unknown category subcommand '{other}'. Use list, create, rename, move-all, or delete."
        )),
    }
}

fn parse_history(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("history".into())));
    }
    let mut limit = 50usize;
    let mut action = None;
    let mut query = None;
    let mut export_format = None;
    let mut output = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--limit" | "-l" => {
                let raw = next_val(args, &mut i, "--limit")?;
                limit = raw
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --limit '{raw}'."))?
                    .clamp(1, 5_000);
            }
            "--action" => action = Some(next_val(args, &mut i, "--action")?.to_string()),
            "-q" | "--query" => query = Some(next_val(args, &mut i, "--query")?.to_string()),
            "--export" => {
                export_format = Some(next_val(args, &mut i, "--export")?.parse()?);
            }
            "-o" | "--output" => output = Some(PathBuf::from(next_val(args, &mut i, "--output")?)),
            other => return Err(format!("Unknown flag '{other}' for history.")),
        }
        i += 1;
    }
    Ok(Command::History(HistoryArgs {
        limit,
        action,
        query,
        export_format,
        output,
    }))
}

fn parse_settings(args: &[String]) -> Result<Command, String> {
    if has_help(args) {
        return Ok(Command::Help(Some("settings".into())));
    }
    if args.len() > 2 {
        return Err("Usage: doclip settings [key [value]]".into());
    }
    Ok(Command::Settings {
        key: args.first().cloned(),
        value: args.get(1).cloned(),
    })
}

fn parse_bool_arg(raw: &str, flag: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(format!(
            "Invalid boolean '{raw}' for {flag}. Use true or false."
        )),
    }
}

/// Renders root or per-command help text.
#[must_use]
pub fn help_text(topic: Option<&str>) -> String {
    match topic.map(str::to_ascii_lowercase).as_deref() {
        Some("get" | "download" | "dl") => "\
Usage: doclip get <url>... [flags]
       doclip <url> [flags]

Download video, audio, or subtitles from 31+ supported sites, HLS/DASH streams, or any public video page.

Flags:
  -f, --format <fmt>        mp4|mkv|webm|mov|mp3|m4a|aac|flac|wav|ogg|opus (default: mp4)
  -a, --audio               Audio-only shorthand (defaults to mp3 unless -f is set)
  -q, --quality <Q>         best, 2160, 1440, 1080, 720, 480, 360
  -n, --name <title>        Unified clip name (4-128 chars; auto-derived if omitted)
  -p, --playlist <id|name>  Destination playlist (default: outros)
  -c, --category <id|name>  Optional category
  -o, --output <dir>        Also copy the finished file into this directory
  -i, --input <file|->      Read URLs one per line from file (or '-' for stdin)
  --section <start-end>     Download only a slice (e.g. 1:00-2:30 or 0:45-)
  --subs                    Download subtitles (defaults to language 'en')
  --sub-lang <lang>         Subtitle language code (e.g. en, pt, es)
  --sub-format <fmt>        srt|vtt|ass|ssa (default: srt)
  --sub-auto                Allow auto-generated subtitles
  --subs-only               Save subtitles only without video/audio
  --sponsors-remove <cats>  SponsorBlock remove categories (e.g. default or sponsor,intro)
  --sponsors-mark <cats>    SponsorBlock mark chapters
  --rate <speed>            Limit download rate (e.g. 2M, 500K)
  --proxy <url>             Proxy URL (http/https/socks5)
  --cookies <file>          Netscape cookies.txt file override
  --cookies-browser <name>  Browser cookies override (chrome, edge, firefox, brave)
  --no-cookies              Disable cookies for this download
  --platform <slug>         Override auto-detected site
  --force                   Download even if this URL is already in the library
  --json                    Emit NDJSON progress and result events
  --quiet, -Q               Print only saved file paths
"
        .to_string(),
        Some("edit" | "cut" | "trim" | "crop") => "\
Usage: doclip edit <asset-id|file> [flags]

Trim and/or crop a library video asset or local video file via FFmpeg.

Flags:
  --start <time>            Start time in seconds or MM:SS / HH:MM:SS
  --end <time>              End time in seconds or MM:SS / HH:MM:SS
  --section <start-end>     Combined start-end range (e.g. 0:10-0:45)
  --crop <x,y,w,h>          Crop rectangle in pixels (or use --crop-x/y/w/h)
  -n, --name <title>        Output clip name (4-128 chars)
  -p, --playlist <id|name>  Destination playlist (default: source playlist or outros)
  -c, --category <id|name>  Optional category
  -o, --output <file>       Also copy the edited clip to this path
"
        .to_string(),
        Some("playlist" | "playlists" | "vault") => "\
Usage: doclip playlist <subcommand>

Subcommands:
  list                                            List all playlists and artist folders
  create <name> [--parent <id|name>] [-d <desc>]  Create a playlist or child playlist
  rename <id|name> <new-name> [-d <desc>]         Rename a playlist / update description
  move-all <source> <target>                      Move all clips between playlists
  cover <id|name> <image-path|--clear>            Set or remove playlist cover artwork
  export <id|name> [-f zip|rar] [-o <file>]       Export playlist or artist folder to .zip/.rar
  delete <id|name> [--transfer-to <dst>] [--remove-files] --yes
"
        .to_string(),
        Some("history") => "\
Usage: doclip history [--limit N] [--action <kind>] [-q <search>] [--export txt|csv|json|xlsx|pdf] [-o <file>]

View or export activity history (with video links, date/time, file names, platforms, and details).
"
        .to_string(),
        _ => format!(
            "\
DoClip CLI v{} — Local Video/Audio Vault, Downloader & Studio

Usage:
  doclip <url> [flags]                  Shorthand for 'doclip get <url>'
  doclip <command> [args] [global-flags]

Download & Inspection:
  get <url>... [flags]                  Download video/audio/subtitles (aliases: download, dl)
  info <url|file>                       Probe remote URL or local file metadata
  formats <url>                         List available video qualities, formats, and subtitles
  sites                                 List all 31+ supported sites, HLS/DASH & any video page
  batch list|get <url>                  List or parallel-download playlists/channels (--items)

Studio & Media Tools:
  edit <id|file> [flags]                Trim and/or crop video (aliases: cut, trim, crop)
  split60 <id|file> [flags]             Split >60s video into 60s Reels clips (alias: reels)
  audio <id|file>                       Extract .mp3 audio (aliases: mp3, extract-audio)
  gif <id|file> [flags]                 Convert video clip to palette-optimized .gif
  compress [--playlist <id|name>]       Batch-compress uncompressed lossy clips
  import <file>... [flags]              Import local video/audio files into the library

Library Management:
  list [flags]                          Search and filter saved clips (aliases: ls, assets)
  asset show|rename|move|delete         Manage an individual clip
  playlist list|create|rename|move-all|cover|export|delete
  category list|create|rename|move-all|delete
  history [--export txt|csv|json|xlsx|pdf] [-o <file>]
  settings [key [value]]                Inspect or change shared app preferences
  stats                                 Show library summary and disk usage
  tools [install-ytdlp]                 Inspect yt-dlp, ffmpeg, and ffprobe paths
  mcp                                   Run the Model Context Protocol (MCP) stdio server

Global Flags:
  --db <path>                           Use a specific SQLite library file
  --json                                Machine-readable JSON / NDJSON output
  --quiet, -Q                           Minimal output (file paths only where applicable)
  -h, --help                            Show help (run 'doclip help <command>' for details)
  -V, --version                         Print version
",
            crate::VERSION
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vec_s(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn parses_shorthand_url_and_advanced_get_flags() {
        let parsed = parse_args(&vec_s(&[
            "https://vimeo.com/76979871",
            "-a",
            "-q",
            "1080p",
            "--section",
            "0:10-0:30",
            "--sponsors-remove",
            "default",
            "--rate",
            "2M",
            "--proxy",
            "socks5://127.0.0.1:1080",
            "--json",
            "--db",
            "test.sqlite",
        ]))
        .expect("parse shorthand get");
        assert!(parsed.global.json);
        assert_eq!(parsed.global.db, Some(PathBuf::from("test.sqlite")));
        match parsed.command {
            Command::Get(g) => {
                assert_eq!(g.urls, vec!["https://vimeo.com/76979871"]);
                assert_eq!(g.format, DownloadFormat::Mp3);
                assert_eq!(g.max_height, Some(1080));
                assert_eq!(g.rate_limit.as_deref(), Some("2M"));
                assert_eq!(g.sponsors_remove.as_deref(), Some("default"));
                assert!(g.section.is_some());
            }
            other => panic!("unexpected command: {other:?}"),
        }
    }

    #[test]
    fn parses_edit_crop_split_gif_playlist_export_and_history_export() {
        let edit = parse_args(&vec_s(&[
            "edit",
            "42",
            "--start",
            "0:05",
            "--end",
            "0:25",
            "--crop",
            "10,20,640,360",
            "-n",
            "nice_clip",
        ]))
        .expect("parse edit");
        assert!(
            matches!(edit.command, Command::Edit(e) if e.crop == Some(CropRect { x: 10, y: 20, width: 640, height: 360 }))
        );

        let split =
            parse_args(&vec_s(&["reels", "42", "--parts", "1,3-4"])).expect("parse split60");
        assert!(matches!(split.command, Command::Split60(s) if s.parts == Some(vec![1, 3, 4])));

        let pl = parse_args(&vec_s(&[
            "playlist", "export", "games", "-f", "rar", "-o", "g.rar",
        ]))
        .expect("parse playlist export");
        assert!(matches!(
            pl.command,
            Command::Playlist(PlaylistCmd::Export {
                format: ArchiveFormat::Rar,
                ..
            })
        ));

        let hist = parse_args(&vec_s(&["history", "--export", "xlsx", "-o", "hist.xlsx"]))
            .expect("parse history export");
        assert!(
            matches!(hist.command, Command::History(h) if h.export_format == Some(HistoryExportFormat::Xlsx))
        );

        // Destructive deletes without --yes must fail
        assert!(parse_args(&vec_s(&["asset", "delete", "1"])).is_err());
        assert!(parse_args(&vec_s(&["playlist", "delete", "games"])).is_err());
        assert!(parse_args(&vec_s(&["category", "delete", "GAMES"])).is_err());
    }
}
