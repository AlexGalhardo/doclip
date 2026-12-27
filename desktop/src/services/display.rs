use gpui_kit::{App, Window};

use crate::domain::DisplayProfile;

/// Detected physical/logical desktop monitor resolution and taskbar-excluded working area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorDimensions {
    pub screen_width: u32,
    pub screen_height: u32,
    pub work_width: u32,
    pub work_height: u32,
}

impl MonitorDimensions {
    #[must_use]
    pub fn to_display_profile(self) -> DisplayProfile {
        DisplayProfile::for_resolution(self.screen_width, self.screen_height)
    }
}

impl Default for MonitorDimensions {
    fn default() -> Self {
        Self {
            screen_width: 1366,
            screen_height: 768,
            work_width: 1366,
            work_height: 728,
        }
    }
}

#[cfg(windows)]
#[allow(non_snake_case)]
mod win32 {
    use std::ffi::c_void;

    pub const SM_CXSCREEN: i32 = 0;
    pub const SM_CYSCREEN: i32 = 1;
    pub const SPI_GETWORKAREA: u32 = 0x0030;

    #[repr(C)]
    #[derive(Default)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetSystemMetrics(nIndex: i32) -> i32;
        pub fn SystemParametersInfoW(
            uiAction: u32,
            uiParam: u32,
            pvParam: *mut c_void,
            fWinIni: u32,
        ) -> i32;
    }
}

/// Detects the primary monitor dimensions and usable working area via Win32 `user32.dll`.
#[cfg(windows)]
#[must_use]
pub fn detect_primary_monitor() -> MonitorDimensions {
    use win32::{
        GetSystemMetrics, Rect, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SystemParametersInfoW,
    };

    // SAFETY: `GetSystemMetrics` is a pure Win32 query taking integer metric constants.
    let raw_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    // SAFETY: `GetSystemMetrics` is a pure Win32 query taking integer metric constants.
    let raw_h = unsafe { GetSystemMetrics(SM_CYSCREEN) };

    let screen_width = u32::try_from(raw_w)
        .ok()
        .filter(|&v| v >= 640)
        .unwrap_or(1366);
    let screen_height = u32::try_from(raw_h)
        .ok()
        .filter(|&v| v >= 480)
        .unwrap_or(768);

    let mut work = Rect::default();
    // SAFETY: `work` is a valid mutable `Rect` stack buffer expected by `SPI_GETWORKAREA`.
    let ok = unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, std::ptr::addr_of_mut!(work).cast(), 0)
    };
    let (work_width, work_height) = if ok != 0 && work.right > work.left && work.bottom > work.top {
        let ww = u32::try_from(work.right - work.left)
            .ok()
            .filter(|&v| v >= 640)
            .unwrap_or(screen_width);
        let wh = u32::try_from(work.bottom - work.top)
            .ok()
            .filter(|&v| v >= 480)
            .unwrap_or(screen_height.saturating_sub(40));
        (ww, wh)
    } else {
        (screen_width, screen_height.saturating_sub(40))
    };

    MonitorDimensions {
        screen_width,
        screen_height,
        work_width,
        work_height,
    }
}

#[cfg(not(windows))]
#[must_use]
pub fn detect_primary_monitor() -> MonitorDimensions {
    MonitorDimensions::default()
}

/// Size of the monitor the window is on, in logical pixels, which is what the design sizes are
/// written for.
#[must_use]
pub fn screen_size(window: &Window, cx: &App) -> (u32, u32) {
    let whole = |value: f32| value.round().max(0.0) as u32;
    match window.display(cx) {
        Some(display) => {
            let size = display.bounds().size;
            (whole(f32::from(size.width)), whole(f32::from(size.height)))
        }
        None => {
            let monitor = detect_primary_monitor();
            let factor = window.scale_factor().max(1.0);
            (
                whole(monitor.screen_width as f32 / factor),
                whole(monitor.screen_height as f32 / factor),
            )
        }
    }
}

/// The layout of this window on its monitor.
#[must_use]
pub fn window_profile(window: &Window, cx: &App) -> DisplayProfile {
    let viewport = window.viewport_size();
    let (screen_width, screen_height) = screen_size(window, cx);
    DisplayProfile::for_window(
        f32::from(viewport.width).round().max(800.0) as u32,
        f32::from(viewport.height).round().max(500.0) as u32,
        screen_width,
        screen_height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_valid_monitor_dimensions_and_profile() {
        let dims = detect_primary_monitor();
        assert!(dims.screen_width >= 640);
        assert!(dims.screen_height >= 480);
        assert!(dims.work_width >= 640);
        assert!(dims.work_height >= 480);
        let profile = dims.to_display_profile();
        assert!(profile.sidebar_w >= 160.0);
        assert!(profile.base_font_px >= 12.5);
    }
}
