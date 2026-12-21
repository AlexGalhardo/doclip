use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

use jni::objects::{JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};
use slint::{Weak, android::AndroidApp};

use crate::DoClipWindow;
use crate::mobile::{self, PlatformBridge};

static WINDOW: Mutex<Option<Weak<DoClipWindow>>> = Mutex::new(None);

thread_local! {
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
            format!("Erro na ponte Android ({method}): {err}")
        })
    }
}

impl PlatformBridge for AndroidBridge {
    fn configure(&self, window: Weak<DoClipWindow>) {
        if let Ok(mut guard) = WINDOW.lock() {
            *guard = Some(window);
        }
    }

    fn play_video(&self, path_or_url: &str, title: &str) -> Result<(), String> {
        self.call("playVideo", &[path_or_url, title])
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
    ) -> Result<(), String> {
        let dur = format!("{total_duration_secs:.3}");
        self.call(
            "splitVideo60Local",
            &[input_path, output_dir, base_name, &dur],
        )
    }

    fn local_download(&self, request_json: &str, output_dir: &str) -> Result<(), String> {
        self.call("localDownload", &[request_json, output_dir])
    }

    fn update_ytdlp(&self) -> Result<(), String> {
        self.call("updateLocalYtDlp", &[])
    }

    fn remote_download(
        &self,
        server_url: &str,
        request_json: &str,
        output_dir: &str,
    ) -> Result<(), String> {
        self.call("remoteDownload", &[server_url, request_json, output_dir])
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
    let w = u32::try_from(width).unwrap_or(0);
    let h = u32::try_from(height).unwrap_or(0);
    let sz = u64::try_from(size_bytes).unwrap_or(0);

    on_window(move |ui| {
        CONTROLLER.with(|cell| {
            if let Some(ctrl) = cell.borrow().as_ref() {
                mobile::handle_video_picked(
                    ctrl,
                    &ui,
                    &purpose,
                    path,
                    name,
                    duration_secs,
                    w,
                    h,
                    sz,
                );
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
    mut env: JNIEnv<'_>,
    _activity: JObject<'_>,
    stage: i32,
    percent: i32,
    label: JString<'_>,
) {
    let label_str = env.get_string(&label).map(String::from).unwrap_or_default();
    on_window(move |ui| {
        ui.set_download_stage(stage);
        ui.set_download_progress(percent);
        ui.set_download_progress_label(label_str.into());
    });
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
            ui.set_status_is_error(err_flag);
            ui.set_status_message(msg.into());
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
    on_window(|ui| ui.invoke_back());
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
        ui.set_safe_inset_top(top);
        ui.set_safe_inset_bottom(bottom);
    });
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let directory = app
        .internal_data_path()
        .expect("diretório interno do Android");
    std::fs::create_dir_all(&directory).expect("preparar pasta privada do DoClip");
    std::env::set_current_dir(&directory).expect("definir diretório de trabalho");
    slint::android::init(app.clone()).expect("inicializar Slint no Android");
    let window = DoClipWindow::new().expect("criar janela DoClip");
    // Safe non-fullscreen defaults from frame 0 before JNI WindowInsets callback fires
    window.set_safe_inset_top(42.0);
    window.set_safe_inset_bottom(56.0);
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
