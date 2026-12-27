//! Stand-in for `yt-dlp`, `ffprobe` and `ffmpeg`, compiled by the tests that need one. It acts by the
//! name it was started with and keeps its script and its logs in its own folder.

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::time::Duration;

fn main() {
    let exe = std::env::current_exe().expect("own path");
    let dir = exe.parent().expect("own folder");
    let args: Vec<String> = std::env::args().skip(1).collect();
    match exe.file_stem().and_then(|stem| stem.to_str()) {
        Some("yt-dlp") => yt_dlp(dir, &args),
        Some("ffprobe") => ffprobe(dir, &args),
        _ => ffmpeg(dir, &args),
    }
}

fn append(path: &Path, line: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open log");
    // One write per line, so that processes running together do not interleave.
    file.write_all(format!("{line}\n").as_bytes())
        .expect("write log");
}

fn fail(message: &str) -> ! {
    eprintln!("ERROR: {message}");
    std::process::exit(1)
}

fn yt_dlp(dir: &Path, args: &[String]) {
    let url = args.last().expect("url");
    if args.iter().any(|arg| arg == "--flat-playlist") {
        let key: String = url.chars().filter(char::is_ascii_alphanumeric).collect();
        match std::fs::read_to_string(dir.join(format!("{key}.json"))) {
            Ok(listing) => println!("{listing}"),
            Err(_) => fail("This playlist does not exist"),
        }
        return;
    }

    append(&dir.join("downloads.log"), &args.join("\t"));
    append(&dir.join("stdin.log"), stdin_state());
    let id = url.split("v=").nth(1).expect("video id");
    let script = std::fs::read_to_string(dir.join(format!("{id}.script"))).unwrap_or_default();
    let mut words = script.split_whitespace();
    let number = |word: Option<&str>| word.and_then(|w| w.parse::<u64>().ok()).unwrap_or(0);
    match words.next() {
        Some("fail") => fail(&format!("[youtube] {id}: Video unavailable")),
        Some("throttle") => {
            let count_file = dir.join(format!("{id}.count"));
            let refused = std::fs::read_to_string(&count_file)
                .ok()
                .and_then(|count| count.parse::<u64>().ok())
                .unwrap_or(0);
            if refused < number(words.next()) {
                std::fs::write(&count_file, (refused + 1).to_string()).expect("count");
                fail("Unable to download webpage: HTTP Error 429: Too Many Requests");
            }
        }
        Some("slow") => std::thread::sleep(Duration::from_millis(number(words.next()))),
        _ => {}
    }

    let template = args
        .iter()
        .position(|arg| arg == "-o")
        .and_then(|i| args.get(i + 1))
        .expect("output template");
    let ext = if args.iter().any(|arg| arg == "-x") {
        "mp3"
    } else {
        "mp4"
    };
    std::fs::write(template.replace("%(ext)s", ext), format!("media of {id}")).expect("output");
}

/// `eof` when the program was started without an input of its own to read.
fn stdin_state() -> &'static str {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        let _ = sender.send(std::io::stdin().read(&mut byte).unwrap_or(0));
    });
    match receiver.recv_timeout(Duration::from_millis(300)) {
        Ok(0) => "eof",
        _ => "open",
    }
}

fn ffprobe(dir: &Path, args: &[String]) {
    let duration = std::fs::read_to_string(dir.join("duration")).unwrap_or_else(|_| "180".into());
    if args.iter().any(|arg| arg.starts_with("packet=")) {
        println!("0,{duration}");
        return;
    }
    let path = args.last().expect("media file");
    let size = std::fs::metadata(path).map_or(0, |meta| meta.len());
    println!(
        r#"{{"streams":[{{"codec_type":"audio"}}],"format":{{"duration":"{duration}","size":"{size}"}}}}"#
    );
}

fn ffmpeg(dir: &Path, args: &[String]) {
    if args.iter().any(|arg| arg == "-encoders") {
        return;
    }
    append(&dir.join("ffmpeg.log"), &args.join("\t"));
    std::fs::write(args.last().expect("output"), "x").expect("output");
}
