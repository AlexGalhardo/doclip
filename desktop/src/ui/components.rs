//! Base components of the interface, named as in the web version. Screens compose these instead of
//! styling their own controls.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{
    Icon, Selectable as _, Sizable as _, Size, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::design::{height, radius, text};
use crate::ui::common::Ui;

/// The weight of a button on its screen. There is one `Primary` per screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Quiet,
    Danger,
}

/// What a status means. It is always shown with an icon and words, never by color alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Error,
    Warning,
    Done,
    Info,
}

impl Tone {
    fn colors(self, ui: Ui) -> (Hsla, Hsla) {
        match self {
            Self::Error => (ui.danger, ui.danger_soft),
            Self::Warning => (ui.warn, ui.warn_soft),
            Self::Done => (ui.ok, ui.ok_soft),
            Self::Info => (ui.info, ui.info_soft),
        }
    }

    const fn icon(self) -> LucideIcon {
        match self {
            Self::Error | Self::Warning => LucideIcon::TriangleAlert,
            Self::Done => LucideIcon::CircleCheck,
            Self::Info => LucideIcon::Info,
        }
    }
}

/// Colors plus the size of one design unit on this monitor and zoom.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub ui: Ui,
    unit: f32,
}

impl Look {
    #[must_use]
    pub const fn new(ui: Ui, unit: f32) -> Self {
        Self { ui, unit }
    }

    /// A length of the design, in pixels.
    #[must_use]
    pub fn px(self, units: f32) -> Pixels {
        px((units * self.unit).round())
    }

    /// A text size of the design. No text is smaller than 12 px.
    #[must_use]
    pub fn font(self, size: u16) -> Pixels {
        px((f32::from(size) * self.unit).max(f32::from(text::FLOOR)))
    }

    /// One line or paragraph of text.
    pub fn text(self, size: u16, color: Hsla, content: impl Into<SharedString>) -> Div {
        div()
            .min_w_0()
            .text_size(self.font(size))
            .line_height(relative(1.3))
            .text_color(color)
            .child(content.into())
    }

    fn radius(self) -> Pixels {
        self.px(f32::from(radius::CONTROL))
    }

    /// `Panel`: a surface that groups content.
    pub fn panel(self) -> Div {
        div()
            .rounded(self.px(f32::from(radius::PANEL)))
            .border_1()
            .border_color(self.ui.line)
            .bg(self.ui.card)
            .overflow_hidden()
    }

    fn base_button(self, id: impl Into<ElementId>, kind: ButtonKind) -> Button {
        let button = Button::new(id)
            .with_size(Size::Large)
            .rounded(self.radius());
        match kind {
            ButtonKind::Primary => button.primary(),
            ButtonKind::Secondary => button.secondary(),
            ButtonKind::Quiet => button.ghost().text_color(self.ui.muted),
            ButtonKind::Danger => button.danger(),
        }
    }

    /// `Button`: words, with an optional icon before them.
    pub fn button(
        self,
        id: impl Into<ElementId>,
        kind: ButtonKind,
        icon: Option<LucideIcon>,
        label: impl Into<SharedString>,
    ) -> Button {
        let label: SharedString = label.into();
        self.base_button(id, kind)
            .h(self.px(f32::from(height::BUTTON)))
            .px(self.px(16.0))
            .font_semibold()
            .accessibility_label(label.clone())
            .when_some(icon, |button, icon| {
                button.child(Icon::new(icon).size(self.px(20.0)))
            })
            .child(div().min_w_0().truncate().child(label))
    }

    /// `IconButton`: the name is required, it is the tooltip and what a screen reader says.
    pub fn icon_button(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        icon: LucideIcon,
    ) -> Button {
        let name: SharedString = name.into();
        let side = self.px(f32::from(height::BUTTON));
        self.base_button(id, ButtonKind::Quiet)
            .w(side)
            .h(side)
            .px_0()
            .flex_shrink_0()
            .accessibility_label(name.clone())
            .tooltip(name)
            .child(Icon::new(icon).size(self.px(22.0)))
    }

    /// `Input` of a `Field`, with an optional icon inside it.
    pub fn input(self, state: &Entity<InputState>, icon: Option<LucideIcon>) -> Input {
        Input::new(state)
            .with_size(Size::Large)
            .h(self.px(f32::from(height::FIELD)))
            .rounded(self.radius())
            .bg(self.ui.bg)
            .when_some(icon, |input, icon| {
                input.prefix(Icon::new(icon).size(self.px(20.0)).text_color(self.ui.dim))
            })
    }

    /// `Field`: a label above a control, and a hint below it.
    pub fn field(
        self,
        label: impl Into<SharedString>,
        control: impl IntoElement,
        hint: Option<SharedString>,
    ) -> Div {
        v_flex()
            .min_w_0()
            .gap(self.px(8.0))
            .child(self.text(text::LABEL, self.ui.muted, label).font_semibold())
            .child(control)
            .when_some(hint, |field, hint| {
                field.child(self.text(text::LABEL, self.ui.dim, hint))
            })
    }

    /// `Select`: shows the current choice. Give it the choices with `dropdown_menu`.
    pub fn select(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Button {
        let value: SharedString = value.into();
        Button::new(id)
            .outline()
            .with_size(Size::Large)
            .rounded(self.radius())
            .h(self.px(f32::from(height::FIELD)))
            .px(self.px(16.0))
            .bg(self.ui.bg)
            .accessibility_label(name.into())
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .justify_between()
                    .gap(self.px(10.0))
                    .child(div().min_w_0().truncate().child(value))
                    .child(
                        Icon::new(LucideIcon::ChevronDown)
                            .size(self.px(18.0))
                            .text_color(self.ui.muted),
                    ),
            )
    }

    /// `Segmented`: a few choices side by side, one of them active.
    pub fn segmented(
        self,
        id: &'static str,
        options: &[SharedString],
        active: usize,
        on_pick: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
    ) -> Div {
        h_flex()
            .flex_shrink_0()
            .p(self.px(3.0))
            .gap(self.px(2.0))
            .rounded(self.radius())
            .border_1()
            .border_color(self.ui.line)
            .bg(self.ui.bg)
            .children(options.iter().enumerate().map(|(index, label)| {
                let selected = index == active;
                let on_pick = on_pick.clone();
                self.base_button((id, index), ButtonKind::Quiet)
                    .h(self.px(36.0))
                    .px(self.px(14.0))
                    .selected(selected)
                    .when(selected, |b| b.text_color(self.ui.text).font_semibold())
                    .accessibility_label(label.clone())
                    .child(label.clone())
                    .on_click(move |_, window, cx| on_pick(index, window, cx))
            }))
    }

    /// One of the `Chips`: a filter that is on or off. The caller adds `on_click`.
    pub fn chip(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        active: bool,
    ) -> Button {
        let label: SharedString = label.into();
        self.base_button(id, ButtonKind::Quiet)
            .h(self.px(36.0))
            .px(self.px(14.0))
            .rounded(self.px(18.0))
            .border_1()
            .border_color(if active { self.ui.accent } else { self.ui.line })
            .when(active, |b| {
                b.bg(self.ui.soft)
                    .text_color(self.ui.accent)
                    .font_semibold()
            })
            .accessibility_label(label.clone())
            .child(label)
    }

    /// `Switch`, on or off. The caller adds `on_click`.
    pub fn switch(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        on: bool,
    ) -> Switch {
        Switch::new(id).checked(on).accessibility_label(name.into())
    }

    /// `Checkbox` with its label. The caller adds `on_click`.
    pub fn checkbox(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on: bool,
    ) -> Checkbox {
        let label: SharedString = label.into();
        Checkbox::new(id)
            .checked(on)
            .when(!label.is_empty(), |checkbox| checkbox.label(label))
    }

    /// `Tag`: a short status with its icon.
    pub fn tag(self, tone: Tone, label: impl Into<SharedString>) -> Div {
        let (color, background) = tone.colors(self.ui);
        h_flex()
            .flex_shrink_0()
            .gap(self.px(8.0))
            .px(self.px(10.0))
            .py(self.px(4.0))
            .rounded(self.radius())
            .bg(background)
            .child(Icon::new(tone.icon()).size(self.px(16.0)).text_color(color))
            .child(self.text(text::LABEL, color, label).font_semibold())
    }

    /// `StatusBar`: a message with its way out.
    pub fn status_bar(
        self,
        tone: Tone,
        message: impl Into<SharedString>,
        action: Option<Button>,
    ) -> Div {
        let (color, background) = tone.colors(self.ui);
        h_flex()
            .w_full()
            .gap(self.px(12.0))
            .px(self.px(16.0))
            .py(self.px(12.0))
            .rounded(self.radius())
            .border_l(self.px(5.0))
            .border_color(color)
            .bg(background)
            .child(Icon::new(tone.icon()).size(self.px(22.0)).text_color(color))
            .child(self.text(text::BODY, self.ui.text, message).flex_1())
            .children(action)
    }

    /// A row of a menu. The rows of GPUI Kit are too tight beside the rest of the interface.
    fn menu_row(self, label: SharedString, icon: Option<LucideIcon>, color: Hsla) -> Div {
        h_flex()
            .h(self.px(40.0))
            .min_w(self.px(180.0))
            .gap(self.px(10.0))
            .pr(self.px(12.0))
            .when_some(icon, |row, icon| {
                row.child(Icon::new(icon).size(self.px(18.0)).text_color(color))
            })
            .child(self.text(text::SUPPORT, color, label).whitespace_nowrap())
    }

    fn menu_element(
        self,
        label: SharedString,
        icon: Option<LucideIcon>,
        color: Hsla,
    ) -> PopupMenuItem {
        let name = label.clone();
        PopupMenuItem::element(move |_, _| self.menu_row(label.clone(), icon, color))
            .accessibility_label(name)
    }

    fn run<T: 'static>(
        item: PopupMenuItem,
        view: &Entity<T>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> PopupMenuItem {
        let view = view.clone();
        item.on_click(move |_, window, cx| view.update(cx, |this, cx| action(this, window, cx)))
    }

    /// `Menu`: an entry that runs a method of the view. Open the menu with `dropdown_menu`.
    pub fn menu_item<T: 'static>(
        self,
        label: impl Into<SharedString>,
        icon: LucideIcon,
        view: &Entity<T>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> PopupMenuItem {
        let item = self.menu_element(label.into(), Some(icon), self.ui.text);
        Self::run(item, view, action)
    }

    /// An entry of a menu that deletes something.
    pub fn danger_item<T: 'static>(
        self,
        label: impl Into<SharedString>,
        icon: LucideIcon,
        view: &Entity<T>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> PopupMenuItem {
        let item = self.menu_element(label.into(), Some(icon), self.ui.danger);
        Self::run(item, view, action)
    }

    /// One of the choices of a `Select`, ticked when it is the current one.
    pub fn choice_item<T: 'static>(
        self,
        label: impl Into<SharedString>,
        current: bool,
        view: &Entity<T>,
        action: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
    ) -> PopupMenuItem {
        let item = self
            .menu_element(label.into(), None, self.ui.text)
            .checked(current);
        Self::run(item, view, action)
    }

    /// A line of a menu that only informs.
    pub fn note_item(self, label: impl Into<SharedString>) -> PopupMenuItem {
        self.menu_element(label.into(), None, self.ui.muted)
            .disabled(true)
    }

    /// The signature mark of a selection: the grip of the trim timeline, at the left edge.
    pub fn handle(self) -> Div {
        div()
            .absolute()
            .left_0()
            .top(relative(0.18))
            .bottom(relative(0.18))
            .w(self.px(5.0))
            .rounded(self.px(3.0))
            .bg(self.ui.accent)
    }

    /// `Row`: a line that can be chosen, by pointer or keyboard. The caller adds `on_click`.
    pub fn row(self, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        let ui = self.ui;
        h_flex()
            .id(id)
            .role(accesskit::Role::Button)
            .relative()
            .w_full()
            .rounded(self.radius())
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .tab_index(0)
            .cursor_pointer()
            .when(selected, |row| row.bg(ui.soft).child(self.handle()))
            .hover(move |s| s.bg(if selected { ui.soft } else { ui.raised }))
            .focus_visible(move |s| s.border_color(ui.accent))
    }

    /// `Dialog`: a card over a veil that keeps clicks away from the screen behind it.
    pub fn dialog(
        self,
        width: f32,
        title: impl Into<SharedString>,
        close: Button,
        body: impl IntoElement,
    ) -> impl IntoElement {
        v_flex()
            .w(self.px(width))
            .max_w_full()
            .max_h_full()
            // Not `overflow_y_scrollbar`, whose wrapper is as tall as the window.
            .id("dialog-card")
            .overflow_y_scroll()
            .p(self.px(28.0))
            .gap(self.px(20.0))
            .rounded(self.px(10.0))
            .border_1()
            .border_color(self.ui.line)
            .bg(self.ui.card)
            .child(
                h_flex()
                    .justify_between()
                    .gap(self.px(12.0))
                    .child(self.text(text::SECTION, self.ui.text, title).font_bold())
                    .child(close),
            )
            .child(body)
    }

    /// The veil behind a dialog, centering it.
    pub fn veil(self, dialog: impl IntoElement) -> Stateful<Div> {
        div()
            .id("dialog-veil")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(self.px(24.0))
            .bg(self.ui.scrim)
            .child(dialog)
    }
}
