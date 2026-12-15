fn main() {
    println!("cargo:rerun-if-changed=build/windows/icon.ico");
    println!("cargo:rerun-if-changed=assets/logo.png");
    println!("cargo:rerun-if-changed=database/migrations");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-env-changed=RC_TOOLKIT_PATH");
    println!("cargo:rerun-if-env-changed=MEMEVAULT_BUILD_STAMP");
    println!("cargo:rerun-if-env-changed=AUTH_ENABLED");

    let (build_date, build_time, build_display) = resolve_build_stamp();
    let build_tag = format!("memevault-desktop_{build_date}_{build_time}");

    println!("cargo:rustc-env=MEMEVAULT_BUILD_DATE={build_date}");
    println!("cargo:rustc-env=MEMEVAULT_BUILD_TIME={build_time}");
    println!("cargo:rustc-env=MEMEVAULT_BUILD_TAG={build_tag}");
    println!("cargo:rustc-env=MEMEVAULT_BUILD_DISPLAY={build_display}");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        if let Ok(toolkit) = std::env::var("RC_TOOLKIT_PATH")
            && !toolkit.trim().is_empty()
        {
            res.set_toolkit_path(toolkit.trim());
        } else if let Some(rc_dir) = find_rc_dir_in_path() {
            res.set_toolkit_path(&rc_dir);
        }

        let original_filename = format!("{build_tag}.exe");
        res.set_icon("build/windows/icon.ico");
        res.set("ProductName", "MemeVault");
        res.set(
            "FileDescription",
            "Hub pessoal de vídeos curtos e memes (Laravel Rust + GPUI Kit + SQLite)",
        );
        res.set("CompanyName", "Alex Galhardo");
        res.set("OriginalFilename", &original_filename);
        res.set("InternalName", &build_tag);
        if let Err(err) = res.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}

fn resolve_build_stamp() -> (String, String, String) {
    if let Ok(raw) = std::env::var("MEMEVAULT_BUILD_STAMP") {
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
    // SAFETY: `st` is a valid, stack-allocated `SystemTime` struct matching Win32 `SYSTEMTIME`.
    unsafe {
        GetLocalTime(&mut st);
    }
    (st.day, st.month, st.year, st.hour, st.minute)
}

#[cfg(not(windows))]
fn local_build_datetime() -> (u16, u16, u16, u16, u16) {
    (15, 12, 2026, 8, 30)
}

#[cfg(windows)]
fn find_rc_dir_in_path() -> Option<String> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        if dir.join("rc.exe").is_file() {
            return Some(dir.to_string_lossy().into_owned());
        }
    }
    None
}
