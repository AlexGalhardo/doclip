use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

use jni::objects::{GlobalRef, JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};
use slint::{Weak, android::AndroidApp};

use crate::DoClipWindow;
use crate::mobile::{self, PlatformBridge};
use crate::telemetry::{self, Credential, GitHubTransport, ReportTarget, Reporter};

static WINDOW: Mutex<Option<Weak<DoClipWindow>>> = Mutex::new(None);

thread_local! {
    #[expect(
        clippy::missing_const_for_thread_local,
        reason = "it is const; the lint misreads what the macro expands to on Android"
    )]
    static CONTROLLER: RefCell<Option<Rc<RefCell<crate::mobile::UiController>>>> = const { RefCell::new(None) };
}

pub(crate) fn register_controller(ctrl: Rc<RefCell<crate::mobile::UiController>>) {
    CONTROLLER.with(|cell| {
        *cell.borrow_mut() = Some(ctrl);
    });
}

struct AndroidBridge {
    app: AndroidApp,
}

impl AndroidBridge {
    fn call(&self, method: &str, args: &[&str]) -> Result<(), String> {
        // SAFETY: `vm_as_ptr` and `activity_as_ptr` remain valid for the lifetime of `AndroidApp`.
        let vm = unsafe { JavaVM::from_raw(self.app.vm_as_ptr().cast()) }
            .map_err(|err| err.to_string())?;
        let activity = unsafe { JObject::from_raw(self.app.activity_as_ptr().cast()) };
        let mut env = vm.attach_current_thread().map_err(|err| err.to_string())?;
        env.with_local_frame(16, |env| {
            let java_strings = args
                .iter()
                .map(|arg| env.new_string(arg).map(JObject::from))
                .collect::<jni::errors::Result<Vec<_>>>()?;
            let java_args: Vec<_> = java_strings.iter().map(JValue::Object).collect();
            let sig = format!("({})V", "Ljava/lang/String;".repeat(args.len()));
            env.call_method(&activity, method, sig, &java_args)?;
            Ok::<(), jni::errors::Error>(())
        })
        .map_err(|err| {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            let message = format!("Erro na ponte Android ({method}): {err}");
            telemetry::capture("bridge", &message, |report| report);
            message
        })
    }
}

/// GitHub requests through `HttpURLConnection`, since Android has neither `curl` nor `gh`.
struct JavaTransport {
    vm: JavaVM,
    activity: GlobalRef,
}

impl JavaTransport {
    fn new(app: &AndroidApp) -> jni::errors::Result<Self> {
        // SAFETY: `vm_as_ptr` and `activity_as_ptr` remain valid for the lifetime of `AndroidApp`.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
        let activity = {
            let env = vm.attach_current_thread()?;
            // SAFETY: as above; the global reference keeps the object usable from any thread.
            let local = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
            env.new_global_ref(&local)?
        };
        Ok(Self { vm, activity })
    }
}

impl GitHubTransport for JavaTransport {
    fn call(
        &self,
        credential: Credential<'_>,
        method: &str,
        path: &str,
        body: Option<&str>,
    ) -> Result<String, String> {
        let Credential::Token(token) = credential else {
            return Err("Android has no GitHub CLI".into());
        };
        let failed = |err: jni::errors::Error| format!("GitHub request failed: {err}");
        let mut env = self.vm.attach_current_thread().map_err(failed)?;
        let reply = env.with_local_frame(16, |env| {
            let args = [method, path, token, body.unwrap_or_default()]
                .into_iter()
                .map(|arg| env.new_string(arg).map(JObject::from))
                .collect::<jni::errors::Result<Vec<_>>>()?;
            let args: Vec<_> = args.iter().map(JValue::Object).collect();
            let signature = format!("({})Ljava/lang/String;", "Ljava/lang/String;".repeat(4));
            let reply = env
                .call_method(&self.activity, "githubRequest", signature, &args)?
                .l()?;
            env.get_string(&JString::from(reply)).map(String::from)
        });
        reply.map_err(|err| {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            failed(err)
        })
    }
}

impl PlatformBridge for AndroidBridge {
    fn configure(&self, window: Weak<DoClipWindow>) {
        if let Ok(mut guard) = WINDOW.lock() {
            *guard = Some(window);
        }
    }

    fn play_video(&self, path_or_url: &str, title: &str, options: &str) -> Result<(), String> {
        self.call("playVideo", &[path_or_url, title, options])
    }

    fn pick_video(&self, purpose: &str) -> Result<(), String> {
        self.call("pickVideo", &[purpose])
    }

    fn pick_image(&self, vault_id: i64) -> Result<(), String> {
        let vid = vault_id.to_string();
        self.call("pickImage", &[&vid])
    }

    fn trim_video(
        &self,
        input_path: &str,
        output_path: &str,
        start_secs: f64,
        end_secs: f64,
    ) -> Result<(), String> {
        let s = format!("{start_secs:.3}");
        let e = format!("{end_secs:.3}");
        self.call("trimVideoLocal", &[input_path, output_path, &s, &e])
    }

    fn split_video_60(
        &self,
        input_path: &str,
        output_dir: &str,
        base_name: &str,
        total_duration_secs: f64,
        selected_parts: &str,
    ) -> Result<(), String> {
        let dur = format!("{total_duration_secs:.3}");
        self.call(
            "splitVideo60Local",
            &[input_path, output_dir, base_name, &dur, selected_parts],
        )
    }

    fn player_command(&self, command: &str, value: &str) -> Result<(), String> {
        self.call("playerCommand", &[command, value])
    }

    fn request_thumbnail(&self, kind: &str, video_path: &str) {
        // A missing frame only leaves the placeholder tile, so there is nothing to report.
        let _ = self.call("requestThumbnail", &[kind, video_path]);
    }

    fn local_download(&self, request_json: &str, output_dir: &str) -> Result<(), String> {
        self.call("localDownload", &[request_json, output_dir])
    }

    fn cancel_active_download(&self) -> Result<(), String> {
        self.call("cancelActiveDownload", &[])
    }

    fn probe_remote_url(&self, url: &str, cookies_file: &str) -> Result<(), String> {
        self.call("probeUrl", &[url, cookies_file])
    }

    fn update_ytdlp(&self) -> Result<(), String> {
        self.call("updateLocalYtDlp", &[])
    }

    fn check_pending_share(&self) {
        let _ = self.call("checkPendingSharedLink", &[]);
    }

    fn query_safe_insets(&self) {
        let _ = self.call("querySafeInsets", &[]);
    }

    fn copy_to_clipboard(&self, text: &str) -> Result<(), String> {
        self.call("copyToClipboard", &[text])
    }

    fn check_github_release(&self) {
        let _ = self.call("startAutoUpgradeMonitor", &[]);
    }

    fn set_system_bars(&self, status: &str, navigation: &str, light: bool) {
        // Bars in the wrong color are still usable, so there is nothing to report.
        let _ = self.call(
            "setSystemBars",
            &[status, navigation, if light { "true" } else { "false" }],
        );
    }

    fn open_url(&self, url: &str) -> Result<(), String> {
        self.call("openExternalUrl", &[url])
    }
}

fn on_window(op: impl FnOnce(DoClipWindow) + Send + 'static) {
    let win = WINDOW.lock().ok().and_then(|g| g.clone());
    if let Some(w) = win {
        let _ = w.upgrade_in_event_loop(op);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onVideoPicked(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    purpose: JString<'_>,
    path: JString<'_>,
    name: JString<'_>,
    duration_secs: f64,
    width: i32,
    height: i32,
    size_bytes: i64,
) {
    let Ok(purpose) = env.get_string(&purpose).map(String::from) else {
        return;
    };
    let Ok(path) = env.get_string(&path).map(String::from) else {
        return;
    };
    let Ok(name) = env.get_string(&name).map(String::from) else {
        return;
    };
    let file = mobile::PickedFile {
        path,
        name,
        duration_secs,
        width: u32::try_from(width).unwrap_or(0),
        height: u32::try_from(height).unwrap_or(0),
        size_bytes: u64::try_from(size_bytes).unwrap_or(0),
    };

    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::handle_video_picked(ctrl, &ui, &purpose, file);
            }
        });
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onGithubReleaseChecked(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    json_body: JString<'_>,
) {
    let Ok(body) = env.get_string(&json_body).map(String::from) else {
        return;
    };
    on_window(move |ui| {
        mobile::handle_github_release_json(&ui, &body);
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onImagePicked(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    vault_id: i64,
    path: JString<'_>,
) {
    let Ok(path) = env.get_string(&path).map(String::from) else {
        return;
    };
    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::handle_image_picked(ctrl, &ui, vault_id, &path);
            }
        });
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onMediaJobFinished(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    kind: JString<'_>,
    json_payload: JString<'_>,
) {
    let Ok(kind) = env.get_string(&kind).map(String::from) else {
        return;
    };
    let Ok(payload) = env.get_string(&json_payload).map(String::from) else {
        return;
    };
    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::handle_media_job_finished(ctrl, &ui, &kind, &payload);
            }
        });
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onDownloadProgress(
    _env: JNIEnv<'_>,
    _activity: JObject<'_>,
    stage: i32,
    percent: i32,
) {
    on_window(move |ui| {
        ui.app().set_download_stage(stage);
        ui.app().set_download_progress(percent);
    });
}

/// A Java operation failed unexpectedly; the message also reaches the user via `onStatusMessage`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onFailure(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    area: JString<'_>,
    message: JString<'_>,
) {
    let Ok(area) = env.get_string(&area).map(String::from) else {
        return;
    };
    let Ok(message) = env.get_string(&message).map(String::from) else {
        return;
    };
    telemetry::capture(&area, &message, |report| report);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onStatusMessage(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    message: JString<'_>,
    is_error: u8,
) {
    if let Ok(msg) = env.get_string(&message).map(String::from) {
        let err_flag = is_error != 0;
        on_window(move |ui| {
            mobile::handle_status_message(&ui, &msg, err_flag);
        });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onSharedLink(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    url: JString<'_>,
) {
    if let Ok(url) = env.get_string(&url).map(String::from) {
        on_window(move |ui| {
            mobile::handle_shared_link(&ui, &url);
        });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onBackKey(
    _env: JNIEnv<'_>,
    _activity: JObject<'_>,
) {
    on_window(|ui| ui.app().invoke_back());
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onSafeInsetsChanged(
    _env: JNIEnv<'_>,
    _activity: JObject<'_>,
    top_dp: i32,
    bottom_dp: i32,
) {
    let top = f32::from(u16::try_from(top_dp.max(0)).unwrap_or(0));
    let bottom = f32::from(u16::try_from(bottom_dp.max(0)).unwrap_or(0));
    on_window(move |ui| {
        ui.app().set_safe_inset_top(top);
        ui.app().set_safe_inset_bottom(bottom);
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onFontScaleChanged(
    _env: JNIEnv<'_>,
    _activity: JObject<'_>,
    percent: i32,
) {
    on_window(move |ui| mobile::apply_font_scale(&ui, percent));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onPlayerVolumeChanged(
    _env: JNIEnv<'_>,
    _activity: JObject<'_>,
    volume_pct: i32,
) {
    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::handle_volume_changed(ctrl, &ui, volume_pct);
            }
        });
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onPlayerRepeatChanged(
    _env: JNIEnv<'_>,
    _activity: JObject<'_>,
    repeat: u8,
) {
    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::handle_repeat_changed(ctrl, &ui, repeat != 0);
            }
        });
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onPlayerState(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    mode: i32,
    title: JString<'_>,
    playing: u8,
    position_ms: i32,
    duration_ms: i32,
) {
    let Ok(title) = env.get_string(&title).map(String::from) else {
        return;
    };
    on_window(move |ui| {
        mobile::screens::handle_player_state(
            &ui,
            mode,
            &title,
            playing != 0,
            position_ms,
            duration_ms,
        );
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_alexgalhardo_doclip_DoClipActivity_onThumbnail(
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    kind: JString<'_>,
    video_path: JString<'_>,
    index: i32,
    image_path: JString<'_>,
) {
    let Ok(kind) = env.get_string(&kind).map(String::from) else {
        return;
    };
    let Ok(video_path) = env.get_string(&video_path).map(String::from) else {
        return;
    };
    let Ok(image_path) = env.get_string(&image_path).map(String::from) else {
        return;
    };
    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::screens::handle_thumbnail(
                    ctrl,
                    &ui,
                    &kind,
                    &video_path,
                    index,
                    &image_path,
                );
            }
        });
    });
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let directory = app
        .internal_data_path()
        .expect("diretório interno do Android");
    std::fs::create_dir_all(&directory).expect("preparar pasta privada do DoClip");
    std::env::set_current_dir(&directory).expect("definir diretório de trabalho");
    // Error reports are optional: without the Java transport the app still runs.
    if let Ok(transport) = JavaTransport::new(&app) {
        telemetry::install(Reporter::new(
            directory.clone(),
            ReportTarget::Android,
            Box::new(transport),
        ));
    }
    slint::android::init(app.clone()).expect("inicializar Slint no Android");
    let window = DoClipWindow::new().expect("criar janela DoClip");
    // Safe non-fullscreen defaults from frame 0 before JNI WindowInsets callback fires
    window.app().set_safe_inset_top(42.0);
    window.app().set_safe_inset_bottom(56.0);
    mobile::run(
        window,
        directory.join("doclip.sqlite"),
        Rc::new(AndroidBridge { app }),
    )
    .expect("executar interface DoClip Android");
    if let Ok(mut guard) = WINDOW.lock() {
        *guard = None;
    }
}
