//! Acts on the app the way a person does: finds a control by what it says, clicks it, types into it, and waits for
//! the screen to answer. Controls are found through UI Automation; input goes through the real mouse and keyboard,
//! or, in background mode, through messages posted to the window so that the computer stays usable.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, anyhow, bail};
use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard as _, Mouse as _, Settings};
use uiautomation::patterns::{UIInvokePattern, UIValuePattern};
use uiautomation::types::{ControlType, Handle, TreeScope};
use uiautomation::{UIAutomation, UIElement};

use crate::win32::{self, Point};

/// How long a control may take to appear. Generous on purpose: media work and the first load are slow.
const APPEAR: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputMode {
    /// The real mouse and keyboard: you watch a person use the app. Leave the computer alone while it runs.
    Real,
    /// Messages posted to the app window: the mouse does not move and other windows stay usable.
    Background,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub role: String,
    pub name: String,
    /// Left, top, right, bottom, relative to the client area of the window.
    pub rect: [i32; 4],
    pub enabled: bool,
}

impl Node {
    #[must_use]
    pub fn center(&self) -> (i32, i32) {
        (
            (self.rect[0] + self.rect[2]) / 2,
            (self.rect[1] + self.rect[3]) / 2,
        )
    }

    #[must_use]
    pub fn width(&self) -> i32 {
        self.rect[2] - self.rect[0]
    }

    #[must_use]
    pub fn height(&self) -> i32 {
        self.rect[3] - self.rect[1]
    }
}

/// What to look for: a role (empty: any), a name and which occurrence, counted from the top left.
#[derive(Clone, Debug)]
pub struct Query {
    pub role: &'static str,
    pub name: String,
    pub exact: bool,
    pub nth: usize,
    /// The left edge of the control has to be in this span: two controls of one name are told apart by their column.
    pub columns: (i32, i32),
    /// Nothing above this line: the window controls of the title bar share names with buttons of the screens.
    pub top: i32,
    /// Nothing below this line (used to scope clicks to a single list/table row).
    pub bottom: i32,
}

impl Query {
    fn new(role: &'static str, name: impl Into<String>) -> Self {
        Self {
            role,
            name: name.into(),
            exact: true,
            nth: 0,
            columns: (i32::MIN, i32::MAX),
            top: i32::MIN,
            bottom: i32::MAX,
        }
    }

    /// The name only has to contain the text.
    #[must_use]
    pub fn containing(mut self) -> Self {
        self.exact = false;
        self
    }

    /// Only in the left sidebar (works whether expanded or collapsed, including right-edge icons).
    #[must_use]
    pub fn in_sidebar(mut self) -> Self {
        self.columns = (0, 300);
        self
    }

    /// Only right of the column `x`.
    #[must_use]
    pub fn right_of(mut self, x: i32) -> Self {
        self.columns = (x, i32::MAX);
        self
    }

    /// Only left of the column `x`.
    #[must_use]
    pub fn left_of(mut self, x: i32) -> Self {
        self.columns = (i32::MIN, x);
        self
    }

    /// Only below the title bar.
    #[must_use]
    pub fn on_screen(mut self) -> Self {
        self.top = 40;
        self
    }

    /// Only within the vertical span `[top, bottom]`.
    #[must_use]
    pub fn in_rows(mut self, top: i32, bottom: i32) -> Self {
        self.top = top;
        self.bottom = bottom;
        self
    }

    #[must_use]
    pub fn nth(mut self, nth: usize) -> Self {
        self.nth = nth;
        self
    }

    fn matches(&self, node: &Node) -> bool {
        (self.role.is_empty() || node.role == self.role)
            && (self.columns.0..=self.columns.1).contains(&node.rect[0])
            && node.rect[1] >= self.top
            && node.rect[1] <= self.bottom
            && if self.exact {
                node.name == self.name
            } else {
                node.name.contains(&self.name)
            }
    }
}

impl fmt::Display for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let role = if self.role.is_empty() {
            "control"
        } else {
            self.role
        };
        let how = if self.exact { "" } else { " containing" };
        write!(f, "{role}{how} \"{}\"", self.name)?;

        if self.nth > 0 {
            write!(f, " #{}", self.nth + 1)?;
        }

        Ok(())
    }
}

pub fn button(name: impl Into<String>) -> Query {
    Query::new("Button", name)
}

pub fn field(name: impl Into<String>) -> Query {
    Query::new("Edit", name)
}

pub fn any(name: impl Into<String>) -> Query {
    Query::new("", name)
}

pub fn role(role: &'static str, name: impl Into<String>) -> Query {
    Query::new(role, name)
}

pub fn checkbox(name: impl Into<String>) -> Query {
    Query::new("CheckBox", name)
}

pub fn menu_item(name: impl Into<String>) -> Query {
    Query::new("MenuItem", name)
}

pub struct Driver {
    window: isize,
    mode: InputMode,
    /// Pause after each action, so that a person can follow.
    pace: Duration,
    stop: Arc<AtomicBool>,
    automation: UIAutomation,
    enigo: Option<Enigo>,
    /// The last click or typing: notifications cover the top right corner for some seconds after it.
    acted: Instant,
    /// Coverage tracking: every interactive control seen and used during the run.
    seen: Mutex<BTreeSet<String>>,
    used: Mutex<BTreeSet<String>>,
    /// Temporarily paused while verifying translated UI labels (PT/ES) so localized duplicates
    /// of already-covered English controls do not inflate `seen`.
    record_coverage: AtomicBool,
}

impl Driver {
    pub fn new(
        window: isize,
        mode: InputMode,
        pace: Duration,
        stop: Arc<AtomicBool>,
    ) -> Result<Self> {
        let automation = UIAutomation::new().context("UI Automation is not available")?;
        let enigo = match mode {
            InputMode::Real => Some(
                Enigo::new(&Settings::default()).context("no access to the mouse and keyboard")?,
            ),
            InputMode::Background => None,
        };

        let prev_foreground = win32::foreground_window();
        if mode == InputMode::Real {
            win32::maximize(window);
            win32::foreground(window);
        } else {
            // Keep DoClip cleanly behind the user's active window without stealing focus.
            win32::send_to_back(window, 1920, 1000);
            if prev_foreground != 0 && prev_foreground != window {
                win32::foreground(prev_foreground);
            }
        }

        let driver = Self {
            window,
            mode,
            pace,
            stop,
            automation,
            enigo,
            acted: Instant::now(),
            seen: Mutex::new(BTreeSet::new()),
            used: Mutex::new(BTreeSet::new()),
            record_coverage: AtomicBool::new(true),
        };
        // The first read turns accessibility on; the redraw that follows publishes the controls.
        let settle = if mode == InputMode::Background {
            Duration::from_millis(300)
        } else {
            Duration::from_millis(800)
        };
        sleep(settle);
        driver.snapshot()?;
        if mode == InputMode::Real {
            win32::redraw(window);
        } else {
            win32::redraw_background(window);
            if prev_foreground != 0 && prev_foreground != window {
                win32::foreground(prev_foreground);
            }
        }
        sleep(settle);

        Ok(driver)
    }

    #[must_use]
    pub fn window(&self) -> isize {
        self.window
    }

    #[must_use]
    pub fn mode(&self) -> InputMode {
        self.mode
    }

    /// Enables or pauses coverage recording (paused during PT/ES i18n verification steps).
    pub fn set_record_coverage(&self, enabled: bool) {
        self.record_coverage.store(enabled, Ordering::Relaxed);
    }

    /// Resizes the window to `(width, height)` for responsive layout verification.
    pub fn resize(&self, width: i32, height: i32) -> Result<()> {
        self.check_stop()?;
        if self.mode == InputMode::Background {
            win32::send_to_back(self.window, width, height);
            sleep(Duration::from_millis(220));
        } else {
            win32::resize(self.window, width, height);
            sleep(Duration::from_millis(500));
        }
        Ok(())
    }

    /// Restores the window to maximized state (or spacious 1920x1000 behind user windows in background mode).
    pub fn maximize(&self) -> Result<()> {
        self.check_stop()?;
        if self.mode == InputMode::Background {
            win32::send_to_back(self.window, 1920, 1000);
            sleep(Duration::from_millis(200));
        } else {
            win32::maximize(self.window);
            sleep(Duration::from_millis(400));
        }
        Ok(())
    }

    /// Returns visible interactive controls clipped horizontally or above the client area.
    /// Vertically scrolling panels (`overflow_y_scrollbar`) intentionally lay out items below
    /// the scroll viewport bottom, so vertical overflow below `height` is excluded.
    pub fn out_of_bounds(&self) -> Result<Vec<Node>> {
        let (width, height) = win32::client_size(self.window);
        if width <= 0 || height <= 0 {
            bail!("window client area is unavailable ({width}x{height})");
        }
        let nodes = self.snapshot()?;
        let tolerance = 4;
        let bad = nodes
            .into_iter()
            .filter(|n| {
                n.enabled
                    && n.width() > 0
                    && n.height() > 0
                    && is_interactive_role(&n.role)
                    && !is_window_chrome(&n.name)
                    && (n.rect[0] < -tolerance
                        || n.rect[1] < -tolerance
                        || n.rect[2] > width + tolerance)
            })
            .collect();
        Ok(bad)
    }

    fn check_stop(&self) -> Result<()> {
        if self.stop.load(Ordering::Relaxed) || win32::stop_requested(self.mode == InputMode::Real)
        {
            self.stop.store(true, Ordering::Relaxed);
            bail!("stopped by you");
        }

        Ok(())
    }

    /// Every named control on the screen, from the top left. UI Automation fails now and then while the tree is
    /// being rebuilt, so a failed read is tried again.
    pub fn snapshot(&self) -> Result<Vec<Node>> {
        let mut tries = 0;

        loop {
            match self.read_tree() {
                Err(_) if tries < 20 => {
                    tries += 1;
                    sleep(Duration::from_millis(250));
                }
                result => return result,
            }
        }
    }

    fn read_tree(&self) -> Result<Vec<Node>> {
        let root = self
            .automation
            .element_from_handle(Handle::from(self.window))
            .context("the app window is gone")?;
        let all = self.automation.create_true_condition()?;
        let origin = win32::client_origin(self.window);
        let mut nodes: Vec<Node> = root
            .find_all(TreeScope::Descendants, &all)?
            .iter()
            .filter_map(|element| read(element, origin))
            .collect();
        nodes.sort_by_key(|node| (node.rect[1], node.rect[0]));

        if self.record_coverage.load(Ordering::Relaxed)
            && let Ok(mut seen) = self.seen.lock()
        {
            for node in &nodes {
                if let Some(key) = canonical_control_key(&node.role, &node.name) {
                    seen.insert(key);
                }
            }
        }

        Ok(nodes)
    }

    /// Returns `(seen_controls, used_controls)` captured during this driver's session.
    pub fn coverage(&self) -> (BTreeSet<String>, BTreeSet<String>) {
        let seen = self
            .seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let used = self
            .used
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        (seen, used)
    }

    pub fn look(&self, query: &Query) -> Result<Option<Node>> {
        Ok(self
            .snapshot()?
            .into_iter()
            .filter(|node| query.matches(node))
            .nth(query.nth))
    }

    /// Waits until the control is there and enabled.
    pub fn wait_within(&self, query: &Query, limit: Duration) -> Result<Node> {
        let end = Instant::now() + limit;
        let mut nudged = false;

        loop {
            self.check_stop()?;

            match self.look(query)? {
                Some(node) if node.enabled => return Ok(node),
                found if Instant::now() >= end => {
                    return Err(match found {
                        Some(_) => anyhow!("{query} stayed disabled"),
                        None => anyhow!("{query} did not appear"),
                    });
                }
                _ => {}
            }

            // Half way through, redraw once: a screen that changed without a repaint publishes nothing new.
            if !nudged && Instant::now() + limit / 2 >= end {
                if self.mode == InputMode::Real {
                    win32::redraw(self.window);
                } else {
                    win32::redraw_background(self.window);
                }
                nudged = true;
            }

            sleep(POLL);
        }
    }

    pub fn wait(&self, query: &Query) -> Result<Node> {
        self.wait_within(query, APPEAR)
    }

    pub fn has(&self, query: &Query) -> bool {
        self.look(query).is_ok_and(|node| node.is_some())
    }

    pub fn has_enabled(&self, query: &Query) -> bool {
        self.look(query)
            .is_ok_and(|node| node.is_some_and(|n| n.enabled))
    }

    pub fn wait_gone(&self, query: &Query) -> Result<()> {
        let end = Instant::now() + APPEAR;

        while self.has(query) {
            self.check_stop()?;

            if Instant::now() >= end {
                bail!("{query} is still on screen");
            }

            sleep(POLL);
        }

        Ok(())
    }

    /// Waits for the control, scrolls it into view and clicks its middle.
    pub fn click(&mut self, query: &Query) -> Result<()> {
        let mut node = self.wait(query)?;
        let (mut width, mut height) = win32::client_size(self.window);
        if width <= 0 || height <= 0 {
            win32::maximize(self.window);
            let deadline = Instant::now() + Duration::from_secs(5);
            while (width <= 0 || height <= 0) && Instant::now() < deadline {
                sleep(POLL);
                (width, height) = win32::client_size(self.window);
            }
        }
        if width <= 0 || height <= 0 {
            bail!("window client area is unavailable ({width}x{height}) while clicking {query}");
        }

        // Top-right toast notifications briefly cover controls in that corner; only wait when a
        // toast dismiss button is actually present in that region.
        if node.rect[0] > width - 440 && node.rect[1] < 150 {
            let toast_query = button("Close").right_of(width - 440).in_rows(40, 160);
            if self.has(&toast_query) {
                self.pause(Duration::from_secs(5).saturating_sub(self.acted.elapsed()))?;
                node = self.wait(query)?;
            }
        }

        for _ in 0..30 {
            let (x, y) = node.center();
            let footer = match query.columns {
                (_, right) if right <= 80 => None,
                _ => self.footer_of_dialog(query)?,
            };
            let bottom = footer.unwrap_or(height - 28);

            if y >= 40 && y < bottom {
                break;
            }

            let at = footer
                .map_or(height / 2, |top| top - 80)
                .clamp(1, height - 1);
            self.scroll_at(x.clamp(0, width - 1), at, if y >= bottom { 2 } else { -2 })?;
            sleep(Duration::from_millis(700));
            node = self.wait(query)?;
        }

        let node = self.settled(query, node)?;
        if let Some(key) = canonical_control_key(&node.role, &node.name) {
            self.used
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(key);
        }
        let (x, y) = node.center();

        if x < 0 || y < 0 || x >= width || y >= height {
            bail!("{query} is outside the window and scrolling did not bring it in");
        }

        self.click_at(x, y)
    }

    /// The control once it stops moving.
    fn settled(&self, query: &Query, mut node: Node) -> Result<Node> {
        let wait_ms = if self.mode == InputMode::Background {
            80
        } else {
            200
        };
        for _ in 0..10 {
            win32::post(self.window, win32::WM_MOUSEMOVE, 0, win32::packed(1, 100));
            sleep(Duration::from_millis(wait_ms));
            let again = self.wait(query)?;

            if again.rect == node.rect {
                return Ok(again);
            }

            node = again;
        }

        Ok(node)
    }

    /// The top of the button row of an open dialog, unless the target is in that row.
    fn footer_of_dialog(&self, query: &Query) -> Result<Option<i32>> {
        let nodes = self.snapshot()?;

        if query.name == "Cancel" {
            return Ok(None);
        }

        let Some(cancel) = nodes
            .iter()
            .find(|n| n.role == "Button" && n.name == "Cancel")
        else {
            return Ok(None);
        };
        let in_row = nodes.iter().any(|n| {
            query.matches(n) && n.role == "Button" && (n.rect[1] - cancel.rect[1]).abs() <= 8
        });

        Ok((!in_row).then_some(cancel.rect[1] - 12))
    }

    /// A click at a point of the client area, for what has no accessible control (a canvas, a timeline).
    pub fn click_at(&mut self, x: i32, y: i32) -> Result<()> {
        self.check_stop()?;
        self.ensure_front()?;
        self.acted = Instant::now();

        match self.enigo.as_mut() {
            Some(enigo) => {
                let origin = win32::client_origin(self.window);
                glide(enigo, origin, x, y)?;
                sleep(Duration::from_millis(60));

                if win32::process_at(Point {
                    x: origin.x + x,
                    y: origin.y + y,
                }) != win32::process_of(self.window)
                {
                    bail!("another window covers the app where the robot was about to click");
                }

                enigo.button(Button::Left, Direction::Click)?;
            }
            None => {
                let at = win32::packed(x, y);
                win32::post(self.window, win32::WM_MOUSEMOVE, 0, at);
                sleep(Duration::from_millis(20));
                win32::post(self.window, win32::WM_LBUTTONDOWN, win32::MK_LBUTTON, at);
                sleep(Duration::from_millis(20));
                win32::post(self.window, win32::WM_LBUTTONUP, 0, at);
            }
        }

        sleep(self.pace);

        Ok(())
    }

    /// Drags with the left mouse button from `(x1, y1)` to `(x2, y2)` in client coordinates
    /// (used for the visual crop canvas and interactive trim handles in Edit Video).
    pub fn drag_at(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) -> Result<()> {
        self.check_stop()?;
        self.ensure_front()?;
        self.acted = Instant::now();

        match self.enigo.as_mut() {
            Some(enigo) => {
                let origin = win32::client_origin(self.window);
                glide(enigo, origin, x1, y1)?;
                sleep(Duration::from_millis(60));

                if win32::process_at(Point {
                    x: origin.x + x1,
                    y: origin.y + y1,
                }) != win32::process_of(self.window)
                {
                    bail!("another window covers the app where the robot was about to drag");
                }

                enigo.button(Button::Left, Direction::Press)?;
                sleep(Duration::from_millis(40));
                glide(enigo, origin, x2, y2)?;
                sleep(Duration::from_millis(40));
                enigo.button(Button::Left, Direction::Release)?;
            }
            None => {
                let start = win32::packed(x1, y1);
                win32::post(self.window, win32::WM_MOUSEMOVE, 0, start);
                sleep(Duration::from_millis(50));
                win32::post(self.window, win32::WM_LBUTTONDOWN, win32::MK_LBUTTON, start);
                sleep(Duration::from_millis(40));
                for step in 1..=12 {
                    let x = x1 + (x2 - x1) * step / 12;
                    let y = y1 + (y2 - y1) * step / 12;
                    win32::post(
                        self.window,
                        win32::WM_MOUSEMOVE,
                        win32::MK_LBUTTON,
                        win32::packed(x, y),
                    );
                    sleep(Duration::from_millis(16));
                }
                win32::post(self.window, win32::WM_LBUTTONUP, 0, win32::packed(x2, y2));
            }
        }

        sleep(self.pace);

        Ok(())
    }

    /// Positive `notches` scroll down, with the pointer at the given point.
    pub fn scroll_at(&mut self, x: i32, y: i32, notches: i32) -> Result<()> {
        self.check_stop()?;
        self.ensure_front()?;
        let origin = win32::client_origin(self.window);

        match self.enigo.as_mut() {
            Some(enigo) => {
                glide(enigo, origin, x, y)?;
                enigo.scroll(notches, Axis::Vertical)?;
            }
            None => {
                win32::post(self.window, win32::WM_MOUSEMOVE, 0, win32::packed(x, y));
                let delta = ((-notches * 120) as i16) as u16;
                let wparam = usize::from(delta) << 16;
                win32::post(
                    self.window,
                    win32::WM_MOUSEWHEEL,
                    wparam,
                    win32::packed(origin.x + x, origin.y + y),
                );
            }
        }

        sleep(Duration::from_millis(300));

        Ok(())
    }

    /// Types into whatever has the focus.
    pub fn type_text(&mut self, text: &str) -> Result<()> {
        self.acted = Instant::now();
        let char_delay = if self.mode == InputMode::Background {
            Duration::from_millis(2)
        } else {
            Duration::from_millis(12)
        };

        for character in text.chars() {
            self.check_stop()?;
            self.ensure_front()?;

            match self.enigo.as_mut() {
                Some(enigo) if character == '\n' => enigo.key(Key::Return, Direction::Click)?,
                Some(enigo) => enigo.text(character.encode_utf8(&mut [0; 4]))?,
                None if character == '\n' => self.press(Press::Enter)?,
                None => {
                    let mut units = [0; 2];

                    for unit in character.encode_utf16(&mut units) {
                        win32::post(self.window, win32::WM_CHAR, usize::from(*unit), 1);
                    }
                }
            }

            sleep(char_delay);
        }

        sleep(self.pace);

        Ok(())
    }

    /// Clicks the field and types. The field is expected to be empty; `replace` clears it first.
    pub fn fill(&mut self, query: &Query, text: &str) -> Result<()> {
        self.click(query)?;
        self.type_text(text)
    }

    /// Clicks the field, erases `old` characters and types the new text.
    pub fn replace(&mut self, query: &Query, old: usize, text: &str) -> Result<()> {
        self.click(query)?;
        self.press(Press::End)?;

        if self.mode == InputMode::Background {
            let code = Press::Backspace.virtual_key();
            for _ in 0..old {
                self.check_stop()?;
                win32::post(self.window, win32::WM_KEYDOWN, code, 1);
                win32::post(self.window, win32::WM_KEYUP, code, 0xC000_0001_u32 as isize);
                sleep(Duration::from_millis(2));
            }
            sleep(Duration::from_millis(20));
        } else {
            for _ in 0..old {
                self.press(Press::Backspace)?;
            }
        }

        self.type_text(text)
    }

    pub fn press(&mut self, key: Press) -> Result<()> {
        self.check_stop()?;
        self.ensure_front()?;

        match self.enigo.as_mut() {
            Some(enigo) => {
                enigo.key(key.enigo(), Direction::Click)?;
                sleep(Duration::from_millis(30));
            }
            None => {
                let code = key.virtual_key();
                win32::post(self.window, win32::WM_KEYDOWN, code, 1);
                sleep(Duration::from_millis(8));
                win32::post(self.window, win32::WM_KEYUP, code, 0xC000_0001_u32 as isize);
                sleep(Duration::from_millis(12));
            }
        }

        Ok(())
    }

    /// Ctrl plus a letter. The app reads the real modifier state, so background mode cannot send it: `false`.
    pub fn chord(&mut self, letter: char) -> Result<bool> {
        self.check_stop()?;
        self.ensure_front()?;
        let Some(enigo) = self.enigo.as_mut() else {
            return Ok(false);
        };
        enigo.key(Key::Control, Direction::Press)?;
        let sent = enigo.key(Key::Unicode(letter), Direction::Click);
        enigo.key(Key::Control, Direction::Release)?;
        sent?;
        sleep(self.pace);

        Ok(true)
    }

    /// The real mouse and keyboard act on whatever is in front: never anything but the app.
    fn ensure_front(&self) -> Result<()> {
        if self.mode == InputMode::Background
            || win32::foreground_is(win32::process_of(self.window))
        {
            return Ok(());
        }

        win32::foreground(self.window);
        sleep(Duration::from_millis(300));

        if !win32::foreground_is(win32::process_of(self.window)) {
            bail!(
                "another window is in front of the app: the robot will not click or type into it"
            );
        }

        Ok(())
    }

    /// Fills the file name of the Windows open or save dialog and confirms it. Found by the ids of the dialog's
    /// controls, which do not change with the language of Windows.
    pub fn file_dialog(&mut self, path: &str) -> Result<()> {
        let end = Instant::now() + APPEAR;

        loop {
            self.check_stop()?;

            let failure = match self.answer_dialog(path) {
                Ok(true) => break,
                Ok(false) => "no Windows file dialog appeared".to_owned(),
                Err(error) => format!("{error:#}"),
            };

            if Instant::now() >= end {
                bail!("{failure}");
            }

            sleep(POLL);
        }

        sleep(Duration::from_millis(300));
        self.acted = Instant::now();

        Ok(())
    }

    fn answer_dialog(&self, path: &str) -> Result<bool> {
        let pid = win32::process_of(self.window);
        let mut candidates = win32::windows_of(pid);
        // Check unowned dialogs (`rfd::FileDialog` opens a separate top-level window) before the main window.
        candidates.sort_by_key(|&hwnd| usize::from(hwnd == self.window));
        if !candidates.contains(&self.window) {
            candidates.push(self.window);
        }

        let all = self.automation.create_true_condition()?;
        for hwnd in candidates {
            let Ok(root) = self.automation.element_from_handle(Handle::from(hwnd)) else {
                continue;
            };
            let Ok(elements) = root.find_all(TreeScope::Descendants, &all) else {
                continue;
            };
            let by_id = |ids: &[&str], kind: ControlType| {
                elements.iter().find(|e| {
                    e.get_control_type().is_ok_and(|t| t == kind)
                        && e.get_automation_id()
                            .is_ok_and(|id| ids.contains(&id.as_str()))
                })
            };
            // 1148 is the name box of "Open", 1001 the one of "Save"; "Open" also has a 1001 that is something else.
            let Some(name) =
                by_id(&["1148"], ControlType::Edit).or_else(|| by_id(&["1001"], ControlType::Edit))
            else {
                continue;
            };
            let Some(confirm) = by_id(&["1"], ControlType::Button) else {
                continue;
            };
            let control: isize = name.get_native_window_handle()?.into();
            win32::set_text(control, path);
            sleep(Duration::from_millis(150));

            // Confirming with another name would save over, or into, a folder of yours: never without reading it back.
            if name.get_pattern::<UIValuePattern>()?.get_value()? != path {
                bail!("the file dialog did not take the path, so it was not confirmed");
            }
            confirm.get_pattern::<UIInvokePattern>()?.invoke()?;

            return Ok(true);
        }

        Ok(false)
    }

    pub fn pause(&self, time: Duration) -> Result<()> {
        let end = Instant::now() + time;

        while Instant::now() < end {
            self.check_stop()?;
            sleep(Duration::from_millis(100));
        }

        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Press {
    Enter,
    Escape,
    Tab,
    End,
    Backspace,
    Delete,
    F11,
}

impl Press {
    fn enigo(self) -> Key {
        match self {
            Self::Enter => Key::Return,
            Self::Escape => Key::Escape,
            Self::Tab => Key::Tab,
            Self::End => Key::End,
            Self::Backspace => Key::Backspace,
            Self::Delete => Key::Delete,
            Self::F11 => Key::F11,
        }
    }

    fn virtual_key(self) -> usize {
        match self {
            Self::Enter => 0x0D,
            Self::Escape => 0x1B,
            Self::Tab => 0x09,
            Self::End => 0x23,
            Self::Backspace => 0x08,
            Self::Delete => 0x2E,
            Self::F11 => 0x7A,
        }
    }
}

fn is_interactive_role(role: &str) -> bool {
    matches!(
        role,
        "Button"
            | "Edit"
            | "CheckBox"
            | "TabItem"
            | "Hyperlink"
            | "MenuItem"
            | "Slider"
            | "ListItem"
            | "RadioButton"
            | "ComboBox"
    )
}

fn is_window_chrome(name: &str) -> bool {
    matches!(
        name,
        "Minimize"
            | "Maximize"
            | "Restore"
            | "Close"
            | "System"
            | "Sistema"
            | "Minimizar"
            | "Maximizar"
            | "Restaurar"
            | "Fechar"
            | "Cerrar"
    )
}

/// Excluded by design from automated coverage (see `rpa/README.md` & `rpa/CHECKLIST.md`):
/// - OS-external launchers (`Open folder`, `Open in another player`, `Open on GitHub`) steal focus.
/// - Live GitHub error-report token inputs (`Paste the token`, `Test`, `Report`) are never armed during QA.
/// - Passive post-click confirmation / busy progress labels (`Copied all 5 codes`, `Downloading %`, `…`).
/// - Optional third-party WinRAR CLI export (`Download as .rar`) when `rar` is not installed.
fn is_excluded_from_coverage(name: &str) -> bool {
    name.starts_with("Downloading ")
        || name.ends_with('…')
        || name.ends_with("...")
        || matches!(
            name,
            "Open folder"
                | "Open in another player"
                | "Open on GitHub"
                | "Paste the token"
                | "Test"
                | "Report"
                | "Copied all 5 codes"
                | "Download as .rar"
        )
}

/// Maps an interactive UIA `(role, name)` pair to a stable coverage key, collapsing dynamic
/// counts (`All  17` -> `All`), durations (`Save clip of 00:07` -> `Save clip of <duration>`),
/// per-item data rows (`qa_*`, `mini_*`, `mcp_*`, `outros`), and per-track subtitle/quality labels
/// so coverage measures distinct UI controls rather than N copies of test data rows.
fn canonical_control_key(role: &str, name: &str) -> Option<String> {
    if name.is_empty()
        || !is_interactive_role(role)
        || is_window_chrome(name)
        || is_excluded_from_coverage(name)
    {
        return None;
    }

    // History filter chips append a double-space counter: "All  17", "Organisation  4", etc.
    if let Some((prefix, suffix)) = name.rsplit_once("  ")
        && !suffix.is_empty()
        && suffix.chars().all(|c| c.is_ascii_digit())
    {
        return Some(format!("{role}:{prefix}"));
    }

    if name.starts_with("More actions for ") {
        return Some(format!("{role}:More actions for <clip>"));
    }
    if name.starts_with("Save clip of ") {
        return Some(format!("{role}:Save clip of <duration>"));
    }
    if name.starts_with("Category: ") {
        return Some(format!("{role}:Category: <item>"));
    }
    if name.starts_with("Create ") && name.ends_with(" clips") {
        return Some(format!("{role}:Create <N> clips"));
    }

    // Dynamic quality chips (e.g. "2160p", "1440p", "1080p", "720p", "480p", "360p", "240p")
    if role == "Button"
        && name.ends_with('p')
        && name.len() >= 3
        && name[..name.len() - 1].chars().all(|c| c.is_ascii_digit())
    {
        return Some("Button:<video quality>".to_owned());
    }

    // Dynamic test fixture / sandbox data items (clips, playlists, categories in lists & menus)
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("qa_")
        || lower.starts_with("qa-")
        || lower.starts_with("qa ")
        || lower.starts_with("mini_")
        || lower.starts_with("mcp_")
        || lower.starts_with("site_")
        || lower == "outros"
    {
        return Some(format!("{role}:<data item>"));
    }

    // Dynamic probed subtitle track names or ISO language codes on Download screen
    if role == "Button"
        && ((name.len() == 2 && name.bytes().all(|b| b.is_ascii_lowercase()))
            || matches!(
                name,
                "English"
                    | "German"
                    | "French"
                    | "Spanish"
                    | "Portuguese"
                    | "Italian"
                    | "Japanese"
                    | "Korean"
                    | "Chinese"
                    | "Russian"
                    | "Arabic"
                    | "Hindi"
                    | "Dutch"
                    | "Polish"
                    | "Turkish"
                    | "Swedish"
            ))
    {
        return Some("Button:<subtitle track>".to_owned());
    }

    Some(format!("{role}:{name}"))
}

/// Moves the pointer there in a few steps, as a hand does.
fn glide(enigo: &mut Enigo, origin: Point, x: i32, y: i32) -> Result<()> {
    let from = win32::cursor();
    let (to_x, to_y) = (origin.x + x, origin.y + y);

    for step in 1..=12 {
        let at = |a: i32, b: i32| a + (b - a) * step / 12;
        enigo.move_mouse(at(from.x, to_x), at(from.y, to_y), Coordinate::Abs)?;
        sleep(Duration::from_millis(8));
    }

    Ok(())
}

fn read(element: &UIElement, origin: Point) -> Option<Node> {
    let name = element.get_name().ok()?;

    if name.is_empty() {
        return None;
    }

    let rect = element.get_bounding_rectangle().ok()?;

    Some(Node {
        role: format!("{:?}", element.get_control_type().ok()?),
        name,
        rect: [
            rect.get_left() - origin.x,
            rect.get_top() - origin.y,
            rect.get_right() - origin.x,
            rect.get_bottom() - origin.y,
        ],
        enabled: element.is_enabled().unwrap_or(true),
    })
}
