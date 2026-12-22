use app_core::Picture;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px, uniform_list,
};

use crate::i18n::tr;
use crate::popover::Popover;
use crate::studio::Studio;
use crate::theme::theme;
use crate::widgets::{icon, pie, tip};

/// Room for the window buttons, which macOS draws over the sidebar.
pub(crate) const TITLEBAR: f32 = if cfg!(target_os = "macos") {
    52.0
} else {
    16.0
};

/// The strip at the top, where macOS itself moves the window but leaves double clicks to us.
pub(crate) fn titlebar() -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(TITLEBAR))
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if event.click_count == 2 {
                window.titlebar_double_click();
            }
        })
}

impl Studio {
    pub(crate) fn render_sidebar(&self, cx: &mut Context<'_, Self>) -> impl IntoElement + use<> {
        let colors = theme(cx);
        let rows = cx.processor(|this: &mut Self, range: std::ops::Range<usize>, _, cx| {
            this.pictures[range]
                .iter()
                .map(|picture| this.render_row(picture, cx))
                .collect::<Vec<_>>()
        });
        div()
            .w(px(232.0))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .px(px(10.0))
            .pt(px(TITLEBAR))
            .bg(colors.sidebar)
            .child(
                div()
                    .id("new")
                    .h(px(30.0))
                    .px(px(8.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(9.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(colors.hover))
                    .child(icon("plus", 18.0, colors.accent))
                    .child(tr("library.new"))
                    .tooltip(tip(tr("library.new"), shortcut("O")))
                    .on_click(cx.listener(|_, _, window, cx| Studio::open(window, cx))),
            )
            .child(
                div()
                    .px(px(8.0))
                    .pt(px(20.0))
                    .pb(px(6.0))
                    .text_size(px(11.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(colors.muted_foreground)
                    .child(tr("library.title")),
            )
            .child(
                uniform_list("pictures", self.pictures.len(), rows)
                    .track_scroll(self.scroll.clone())
                    .flex_1(),
            )
            .child(
                div().py(px(10.0)).flex().child(
                    div()
                        .id("settings")
                        .size(px(30.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .hover(move |style| style.bg(colors.hover))
                        .child(icon("settings", 18.0, colors.muted_foreground))
                        .tooltip(tip(tr("settings.title"), shortcut(",")))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_popover(Popover::Settings, cx);
                        })),
                ),
            )
    }

    fn render_row(
        &self,
        picture: &Picture,
        cx: &mut Context<'_, Self>,
    ) -> impl IntoElement + use<> {
        let colors = theme(cx);
        let id = picture.id;
        let selected = self.selected == Some(id);
        // The margin goes inside, because every row of the list has the same height.
        div().h(px(32.0)).w_full().py(px(1.0)).child(
            div()
                .id(("picture", id))
                .size_full()
                .px(px(9.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .when(selected, |el| el.bg(colors.selected))
                .when(!selected, |el| {
                    el.hover(move |style| style.bg(colors.hover))
                })
                .child(pie(picture.progress(), px(16.0), colors.accent))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(picture.title.clone()),
                )
                .on_click(cx.listener(move |this, _, window, cx| this.select(id, window, cx))),
        )
    }
}

/// Writes a shortcut the way the platform does.
pub(crate) fn shortcut(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{key}")
    } else {
        format!("Ctrl+{key}")
    }
}
