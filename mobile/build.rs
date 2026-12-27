fn main() {
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=assets/logo.png");
    // Embedded in the interface by `ui/screens/learn.slint`.
    println!("cargo:rerun-if-changed=../shared/assets/learn");
    println!("cargo:rerun-if-changed=database/migrations");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=DOCLIP_BUILD_STAMP");
    println!("cargo:rerun-if-env-changed=AUTH_ENABLED");

    let (build_date, build_time, build_display) = resolve_build_stamp();
    let build_tag = format!("doclip-mobile_{build_date}_{build_time}");

    println!("cargo:rustc-env=DOCLIP_BUILD_DATE={build_date}");
    println!("cargo:rustc-env=DOCLIP_BUILD_TIME={build_time}");
    println!("cargo:rustc-env=DOCLIP_BUILD_TAG={build_tag}");
    println!("cargo:rustc-env=DOCLIP_BUILD_DISPLAY={build_display}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,--no-undefined");
    }

    let config =
        slint_kit_build::config().embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_kit_build::compile_with_config("ui/app.slint", config)
        .expect("compilar a interface Slint do DoClip");
}

fn resolve_build_stamp() -> (String, String, String) {
    if let Ok(raw) = std::env::var("DOCLIP_BUILD_STAMP") {
        let trimmed = raw.trim();
        if let Some((date_part, time_part)) = trimmed.split_once('_') {
            let d_parts: Vec<&str> = date_part.split('-').collect();
            let t_parts: Vec<&str> = time_part.split('-').collect();
            if d_parts.len() == 3 && t_parts.len() >= 2 {
                let display = format!(
                    "{}/{}/{} {}:{}",
                    d_parts[0], d_parts[1], d_parts[2], t_parts[0], t_parts[1]
                );
                return (
                    date_part.to_string(),
                    format!("{}-{}", t_parts[0], t_parts[1]),
                    display,
                );
            }
        }
    }

    let (day, month, year, hour, minute) = local_build_datetime();
    let date_str = format!("{day:02}-{month:02}-{year:04}");
    let time_str = format!("{hour:02}-{minute:02}");
    let display = format!("{day:02}/{month:02}/{year:04} {hour:02}:{minute:02}");
    (date_str, time_str, display)
}

#[cfg(windows)]
fn local_build_datetime() -> (u16, u16, u16, u16, u16) {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut st = SystemTime::default();
    // SAFETY: `st` is a valid stack-allocated Win32 `SYSTEMTIME`.
    unsafe {
        GetLocalTime(&mut st);
    }
    (st.day, st.month, st.year, st.hour, st.minute)
}

#[cfg(not(windows))]
fn local_build_datetime() -> (u16, u16, u16, u16, u16) {
    (15, 12, 2026, 8, 30)
}
