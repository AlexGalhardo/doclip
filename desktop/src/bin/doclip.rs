//! Console CLI binary for DoClip (`doclip`).
//!
//! Runs natively with stdout/stderr/pipes/exit codes on Windows, Linux, and macOS while sharing
//! the exact SQLite library, settings, playlists, and media pipeline as `doclip-desktop`.

use std::process::ExitCode;

fn main() -> ExitCode {
    app::cli::run_from_env()
}
