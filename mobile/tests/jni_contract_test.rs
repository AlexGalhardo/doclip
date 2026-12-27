//! Static contract between `DoClipActivity.java` and `src/android.rs`, checkable without a device.

const ACTIVITY: &str = include_str!("../android/java/com/alexgalhardo/doclip/DoClipActivity.java");
const BRIDGE: &str = include_str!("../src/android.rs");
const MANIFEST: &str = include_str!("../android/AndroidManifest.xml");
const MINI_WINDOW: &str =
    include_str!("../android/java/com/alexgalhardo/doclip/MiniVideoWindow.java");
const SIGN_SCRIPT: &str = include_str!("../scripts/sign-apk.ps1");
const BUILD_SCRIPT: &str = include_str!("../build-apk.bat");
const THUMBNAILS: &str = include_str!("../android/java/com/alexgalhardo/doclip/Thumbnails.java");
const ENGINE: &str = include_str!("../android/java/com/alexgalhardo/doclip/LocalYtDlpEngine.java");
const UI: &str = include_str!("../ui/app.slint");
const SCREENS: &str = include_str!("../src/mobile/screens.rs");
const CRASH_REPORT: &str = include_str!("../android/java/com/alexgalhardo/doclip/CrashReport.java");
const TELEMETRY: &str = include_str!("../../shared/telemetry.rs");

fn rust_type_for(java_type: &str) -> &'static str {
    match java_type {
        "String" => "JString<'_>",
        "int" => "i32",
        "long" => "i64",
        "double" => "f64",
        "boolean" => "u8",
        other => panic!("unmapped JNI parameter type: {other}"),
    }
}

#[test]
fn activity_loads_the_rust_library_before_any_native_call() {
    let compact: String = ACTIVITY.split_whitespace().collect();
    let static_block = compact
        .split("static{")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("static initializer in DoClipActivity");
    assert!(static_block.contains("System.loadLibrary(\"app\");"));
    assert!(MANIFEST.contains("android:name=\"android.app.lib_name\" android:value=\"app\""));
}

#[test]
fn every_java_native_method_has_a_matching_rust_export() {
    let declarations: Vec<&str> = ACTIVITY.split("private native void ").skip(1).collect();
    assert!(!declarations.is_empty());

    for declaration in declarations {
        let (name, rest) = declaration.split_once('(').expect("opening parenthesis");
        let (java_params, _) = rest.split_once(')').expect("closing parenthesis");
        let expected: Vec<&str> = java_params
            .split(',')
            .filter_map(|param| param.split_whitespace().next())
            .map(rust_type_for)
            .collect();

        let export = format!("fn Java_com_alexgalhardo_doclip_DoClipActivity_{name}(");
        let (_, signature) = BRIDGE
            .split_once(export.as_str())
            .unwrap_or_else(|| panic!("missing JNI export for {name}"));
        let (rust_params, _) = signature.split_once(')').expect("closing parenthesis");
        let actual: Vec<&str> = rust_params
            .split(',')
            .filter_map(|param| param.split_once(':').map(|(_, ty)| ty.trim()))
            // The first two parameters are always the JNIEnv and the activity instance.
            .skip(2)
            .collect();

        assert_eq!(actual, expected, "signature mismatch for {name}");
    }
}

#[test]
fn every_bridge_call_has_a_matching_java_method() {
    let calls: Vec<&str> = BRIDGE.split("self.call(").skip(1).collect();
    assert!(!calls.is_empty());

    for call in calls {
        let rest = call.trim_start().strip_prefix('"').expect("method literal");
        let (name, rest) = rest.split_once('"').expect("closing quote");
        let (_, rest) = rest.split_once("&[").expect("argument list");
        let (args, _) = rest.split_once(']').expect("closing bracket");
        let arg_count = args.split(',').filter(|a| !a.trim().is_empty()).count();

        let method = format!("public void {name}(");
        let (_, signature) = ACTIVITY
            .split_once(method.as_str())
            .unwrap_or_else(|| panic!("missing Java method {name}"));
        let (params, _) = signature.split_once(')').expect("closing parenthesis");
        let types: Vec<&str> = params
            .split(',')
            .filter_map(|p| p.split_whitespace().next())
            .collect();
        assert_eq!(types, vec!["String"; arg_count], "parameters of {name}");
    }
}

#[test]
fn java_and_rust_agree_on_shared_layout_constants() {
    let nav = UI
        .split_once("// APP BOTTOM NAVIGATION BAR")
        .and_then(|(_, rest)| rest.split_once("height: "))
        .and_then(|(_, rest)| rest.split_once("px;"))
        .map(|(height, _)| height)
        .expect("bottom navigation height");
    assert!(MINI_WINDOW.contains(&format!("BOTTOM_NAV_DP = {nav};")));

    let frames = THUMBNAILS
        .split_once("STRIP_FRAMES = ")
        .and_then(|(_, rest)| rest.split_once(';'))
        .map(|(count, _)| count)
        .expect("Java filmstrip size");
    assert!(SCREENS.contains(&format!("const STRIP_FRAMES: usize = {frames};")));
}

#[test]
fn the_github_transport_calls_a_java_method_with_the_same_signature() {
    assert!(BRIDGE.contains("\"githubRequest\""));
    assert!(BRIDGE.contains("\"Ljava/lang/String;\".repeat(4)"));
    let compact: String = ACTIVITY.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(compact.contains(
        "public String githubRequest(String method, String path, String token, String body)"
    ));
}

#[test]
fn java_crashes_are_written_where_rust_reads_them() {
    let file = "\"telemetry_pending_crash.json\"";
    assert!(CRASH_REPORT.contains(file));
    assert!(TELEMETRY.contains(file));
    for field in ["target", "area", "message", "context", "app_version", "os"] {
        assert!(
            CRASH_REPORT.contains(&format!("report.put(\"{field}\"")),
            "missing {field}"
        );
    }
    assert!(ACTIVITY.contains("CrashReport.install("));
}

#[test]
fn the_download_engine_uses_the_zip_reader_covered_by_the_jvm_test() {
    assert!(ENGINE.contains("ZipModes.read("));
    assert!(!ENGINE.contains("readZipCentralUnixModes"));
}

/// Body of the method that cuts without re-encoding.
fn mux_segment() -> &'static str {
    ACTIVITY
        .split_once("double muxSegment(")
        .and_then(|(_, rest)| rest.split_once("extractor.release();"))
        .map(|(body, _)| body)
        .expect("muxSegment in DoClipActivity")
}

#[test]
fn cuts_are_rebased_to_the_keyframe_instead_of_the_requested_time() {
    let body = mux_segment();
    assert!(body.contains("seekToSegmentStart(extractor, videoTrack, startUs)"));
    assert!(body.contains("pts >= baseUs"));
    assert!(!body.contains("pts >= startUs"));

    // The last seek decides where the audio starts: at the keyframe, not at the requested time.
    let seek = ACTIVITY
        .split_once("private static long seekToSegmentStart(")
        .and_then(|(_, rest)| rest.split_once("return baseUs;"))
        .map(|(body, _)| body)
        .expect("seekToSegmentStart in DoClipActivity");
    let last_seek = seek.rfind("extractor.seekTo(").expect("a seek");
    assert!(seek[last_seek..].starts_with("extractor.seekTo(baseUs + 1, "));
}

#[test]
fn cuts_keep_the_rotation_of_the_source() {
    let body = mux_segment();
    let hint = body
        .find("muxer.setOrientationHint(")
        .expect("orientation hint");
    let start = body.find("muxer.start()").expect("muxer start");
    assert!(hint < start, "MediaMuxer rejects it once started");
}

#[test]
fn imports_are_classified_by_content_and_only_mp3_audio_is_accepted() {
    let (_, import) = ACTIVITY
        .split_once("private void copyAndProbeVideo(")
        .expect("import method");
    let refusal = import
        .find(r#"!hasVideo && !(toLibrary && "audio/mpeg".equals(mime))"#)
        .expect("refusal of other audio");
    let delivery = import.find("onVideoPicked(").expect("delivery to Rust");
    assert!(refusal < delivery);
}

/// Every `.slint` file of the interface with its content.
fn slint_sources() -> Vec<(std::path::PathBuf, String)> {
    let mut folders = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui")];
    let mut sources = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).expect("ui folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext == "slint") {
                let source = std::fs::read_to_string(&path).expect("Slint source");
                sources.push((path, source));
            }
        }
    }
    sources
}

/// The Android font shows an empty box for many symbols, so icons are drawn, never written.
#[test]
fn no_icon_is_written_as_a_text_character() {
    const PUNCTUATION: &str = "·×–—…";
    let sources = slint_sources();
    assert!(sources.len() > 5, "the screens are split into files");
    for (path, source) in sources {
        for (number, line) in source.lines().enumerate() {
            if let Some(symbol) = line
                .chars()
                .find(|c| !c.is_ascii() && !c.is_alphabetic() && !PUNCTUATION.contains(*c))
            {
                let place = format!("{}:{}", path.display(), number + 1);
                panic!("{place}: draw {symbol:?} as a glyph");
            }
        }
    }
}

#[test]
fn posters_skip_the_opening_frame_and_fall_back_to_it() {
    assert!(THUMBNAILS.contains("POSTER_MIN_US = 1_000_000L;"));
    assert!(THUMBNAILS.contains("POSTER_MAX_US = 30_000_000L;"));
    assert!(THUMBNAILS.contains(": posterTimeUs(durationUs);"));
    assert!(THUMBNAILS.contains("save(retriever, 0, width, cached)"));
}

#[test]
fn a_yt_dlp_update_must_run_before_it_replaces_the_working_copy() {
    let (_, update) = ENGINE
        .split_once("static void updateYtDlp(")
        .expect("update method");
    let check = update.find("ver.exitCode != 0").expect("exit code check");
    let install = update.find("installYtDlp(").expect("installation");
    assert!(check < install);
}

#[test]
fn the_published_app_is_not_debuggable_and_never_uses_plain_http() {
    assert!(MANIFEST.contains("android:debuggable=\"false\""));
    assert!(MANIFEST.contains("android:usesCleartextTraffic=\"false\""));
    assert!(BUILD_SCRIPT.contains("cargo apk2 build --release "));
}

#[test]
fn an_apk_is_signed_with_the_debug_key_only_when_asked() {
    let (before_opt_in, rest) = SIGN_SCRIPT
        .split_once("DOCLIP_ALLOW_DEBUG_SIGNING -ne")
        .expect("explicit opt-in");
    let (test_branch, release_branch) =
        rest.split_once("} else {").expect("release signing branch");
    assert!(test_branch.contains("debug.keystore"));
    assert!(!before_opt_in.contains("debug.keystore"));
    assert!(!release_branch.contains("debug.keystore"));
    assert!(!SIGN_SCRIPT.contains("pass:"), "passwords go by env:NAME");
    assert!(
        SIGN_SCRIPT.contains("e41990129c32f7b4ef49abb12ff9175703bfdca0e28c81d4ffedaf3d62efac5b")
    );
    assert!(BUILD_SCRIPT.contains("-CheckOnly"));
}

/// Without a height of its own the message bar covered the whole screen.
#[test]
fn the_message_bar_is_as_tall_as_its_text_and_at_most_three_lines() {
    const TOAST: &str = include_str!("../ui/shell/toast.slint");
    assert!(TOAST.contains("height: bar.preferred-height;"));
    assert!(TOAST.contains("height: min(self.preferred-height, 58px);"));
    assert!(TOAST.contains("overflow: elide;"));
}

/// Attaching a paused video to a new surface must prime a frame silently so it does not stay black.
#[test]
fn paused_video_primes_a_frame_when_reattached_to_a_new_surface() {
    const SESSION: &str =
        include_str!("../android/java/com/alexgalhardo/doclip/PlayerSession.java");
    assert!(SESSION.contains("if (!playing) primePausedFrame();"));
    assert!(SESSION.contains("player.setVolume(0f, 0f);"));
    assert!(SESSION.contains("cancelPriming(true);"));
}

/// A looping player would wrap past the last frame while a paused one primes a new surface.
#[test]
fn repeat_loops_every_native_player_but_not_the_frame_priming() {
    const SESSION: &str =
        include_str!("../android/java/com/alexgalhardo/doclip/PlayerSession.java");
    assert!(SESSION.contains("repeat = options.optBoolean(\"repeat\");"));
    assert!(SESSION.contains("player.setLooping(repeat);"));
    assert!(SESSION.contains("player.setLooping(false);"));
    assert!(ACTIVITY.contains("case \"toggle-repeat\":"));
}

#[test]
fn download_engine_supports_cancellation_probing_11_formats_and_subtitles() {
    assert!(ACTIVITY.contains("public void cancelActiveDownload()"));
    assert!(ACTIVITY.contains("public void probeUrl(String url, String cookiesFile)"));
    assert!(BRIDGE.contains("self.call(\"cancelActiveDownload\", &[])"));
    assert!(BRIDGE.contains("self.call(\"probeUrl\", &[url, cookies_file])"));

    assert!(ENGINE.contains("AtomicBoolean CANCELLED"));
    assert!(ENGINE.contains("AtomicReference<Process> ACTIVE_PROCESS"));
    assert!(ENGINE.contains("static void cancelActiveDownload()"));
    assert!(ENGINE.contains("\"download_cancelled\""));
    assert!(ENGINE.contains("static String probeUrl("));
    assert!(ENGINE.contains("\"available_qualities\""));
    assert!(ENGINE.contains("\"subtitles\""));
    assert!(!ENGINE.contains("height<=1080"));
    for fmt in [
        "mp4", "mkv", "webm", "mov", "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus",
    ] {
        assert!(
            ENGINE.contains(&format!("\"{fmt}\"")),
            "missing format {fmt}"
        );
    }
    assert!(ENGINE.contains("--write-subs"));
    assert!(ENGINE.contains("--convert-subs"));
    assert!(ENGINE.contains("--skip-download"));
}

#[test]
fn media_muxer_guards_against_unsupported_containers() {
    assert!(ACTIVITY.contains("isMuxerSupportedInput(inputPath)"));
    assert!(SCREENS.contains("is_muxer_supported_path("));
}
