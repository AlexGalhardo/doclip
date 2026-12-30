//! Error report settings, the "Report" toast and the periodic refresh of both.

use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle as _, Model as _, ModelRc, SharedString, VecModel};

use crate::i18n::{Lang, tr};
use crate::mobile::{MobileBackend, PlatformBridge};
use crate::telemetry::{self, RecentError, Reporter, TokenError};
use crate::{DoClipWindow, ReportItemData, ReportText};

const SHOWN_ERRORS: usize = 5;

pub(super) fn text(lang: Lang) -> ReportText {
    let label = |key: &str| -> SharedString { tr(lang, key).into() };
    ReportText {
        title: label("report.title"),
        description: label("report.desc"),
        on: label("report.on"),
        off: label("report.off"),
        token_label: label("report.token_label"),
        token_placeholder: label("report.token_placeholder"),
        token_saved: label("report.token_saved"),
        save: label("report.token_save"),
        remove: label("report.token_remove"),
        test: label("report.token_test"),
        hint: label("report.hint"),
        recent: label("report.recent"),
        none: label("report.none"),
        action: label("report.action"),
        prompt: label("report.prompt"),
    }
}

fn item(entry: &RecentError, lang: Lang) -> ReportItemData {
    let action = if entry.status.needs_user() {
        "report.action"
    } else {
        "report.view"
    };
    ReportItemData {
        line: format!(
            "{} · {} · {}× · {} · {}",
            entry.area,
            entry.summary,
            entry.count,
            tr(lang, entry.status.label_key()),
            entry.at
        )
        .into(),
        url: entry.url.clone().into(),
        action: tr(lang, action).into(),
    }
}

fn status(ui: &DoClipWindow, key: &str, is_error: bool) {
    let lang = Lang::from_code(ui.app().get_lang().as_str());
    ui.app().set_status_is_error(is_error);
    ui.app().set_status_is_warning(false);
    ui.app().set_status_message(tr(lang, key).into());
}

fn token_status(ui: &DoClipWindow, result: Result<(), TokenError>, success: &str) {
    match result {
        Ok(()) => status(ui, success, false),
        Err(err) => status(ui, err.label_key(), true),
    }
}

/// Updates the list, and shows the toast when there is an error the user should report.
fn refresh(ui: &DoClipWindow, reporter: &Reporter) {
    let lang = Lang::from_code(ui.app().get_lang().as_str());
    if let Some(entry) = reporter.take_prompt() {
        ui.app().set_report_url(entry.url.into());
        status(ui, "report.prompt", true);
    }
    let items: Vec<ReportItemData> = reporter
        .recent()
        .iter()
        .take(SHOWN_ERRORS)
        .map(|entry| item(entry, lang))
        .collect();
    // Replacing an identical model would still rebuild the rows.
    if !ui.app().get_report_items().iter().eq(items.iter().cloned()) {
        ui.app()
            .set_report_items(ModelRc::new(VecModel::from(items)));
    }
}

/// Connects the settings card. The returned timer must live as long as the window.
pub(super) fn wire(
    window: &DoClipWindow,
    backend: &MobileBackend,
    bridge: &Rc<dyn PlatformBridge>,
) -> slint::Timer {
    let prefs = backend.load_prefs().unwrap_or_default();
    window.app().set_error_reports_enabled(prefs.error_reports);
    telemetry::send_pending_crash();

    {
        let backend = backend.clone();
        let weak = window.as_weak();
        window.app().on_toggle_error_reports(move || {
            let Some(ui) = weak.upgrade() else { return };
            let next = !ui.app().get_error_reports_enabled();
            let saved = backend.load_prefs().and_then(|mut prefs| {
                prefs.error_reports = next;
                backend.save_prefs(&prefs)
            });
            match saved {
                Ok(()) => ui.app().set_error_reports_enabled(next),
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }
    {
        let bridge = Rc::clone(bridge);
        let weak = window.as_weak();
        window.app().on_open_report(move |url| {
            let Some(ui) = weak.upgrade() else { return };
            if let Err(err) = bridge.open_url(&url) {
                ui.app().set_status_is_error(true);
                ui.app().set_status_message(err.into());
            }
        });
    }
    {
        let bridge = Rc::clone(bridge);
        let weak = window.as_weak();
        window.app().on_copy_all_error_logs(move || {
            let Some(ui) = weak.upgrade() else { return };
            let lang = Lang::from_code(ui.app().get_lang().as_str());
            let entries = telemetry::installed()
                .map(Reporter::recent)
                .unwrap_or_default();
            if entries.is_empty() {
                status(&ui, "bug.no_logs", false);
                return;
            }
            let mut lines = Vec::with_capacity(entries.len() + 2);
            lines.push(format!(
                "DoClip v{} ({})",
                env!("CARGO_PKG_VERSION"),
                crate::BUILD_DISPLAY
            ));
            lines.push(format!(
                "OS: {} ({})",
                std::env::consts::OS,
                std::env::consts::ARCH
            ));
            for entry in &entries {
                lines.push(format!(
                    "[{}] {} | {} (x{}) | {}",
                    entry.at,
                    entry.area,
                    entry.summary,
                    entry.count,
                    tr(lang, entry.status.label_key())
                ));
            }
            match bridge.copy_to_clipboard(&lines.join("\n")) {
                Ok(()) => status(&ui, "bug.logs_copied", false),
                Err(err) => {
                    ui.app().set_status_is_error(true);
                    ui.app().set_status_message(err.into());
                }
            }
        });
    }

    let timer = slint::Timer::default();
    let Some(reporter) = telemetry::installed() else {
        return timer;
    };
    window.app().set_report_has_token(reporter.has_token());
    refresh(window, reporter);
    {
        let weak = window.as_weak();
        window.app().on_save_report_token(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = reporter.save_token(&ui.app().get_report_token());
            if result.is_ok() {
                ui.app().set_report_token("".into());
                ui.app().set_report_has_token(true);
            }
            token_status(&ui, result, "report.token_saved");
        });
    }
    {
        let weak = window.as_weak();
        window.app().on_remove_report_token(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = reporter.remove_token();
            if result.is_ok() {
                ui.app().set_report_has_token(false);
            }
            token_status(&ui, result, "report.token_removed");
        });
    }
    {
        let weak = window.as_weak();
        window.app().on_test_report_token(move || {
            let Some(ui) = weak.upgrade() else { return };
            ui.app().set_report_testing(true);
            let candidate = ui.app().get_report_token().to_string();
            let weak = weak.clone();
            std::thread::spawn(move || {
                let result = reporter.test_token(&candidate);
                // Fails only when the event loop is gone, and then nobody is waiting.
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.app().set_report_testing(false);
                    token_status(&ui, result, "report.token_ok");
                });
            });
        });
    }
    {
        let weak = window.as_weak();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(2),
            move || {
                if let Some(ui) = weak.upgrade() {
                    refresh(&ui, reporter);
                }
            },
        );
    }
    timer
}
