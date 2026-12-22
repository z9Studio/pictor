use app_core::{OPACITIES, Picture, Style};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    Context, Div, InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, div, px,
};

use crate::i18n::tr;
use crate::popover::Popover;
use crate::sidebar::shortcut;
use crate::studio::Studio;
use crate::theme::theme;
use crate::widgets::{ButtonVariant, button, icon, segment, tip};

impl Studio {
    /// Everything that changes the picture: shapes, opacity, number, and the main buttons.
    pub(crate) fn render_toolbar(&self, picture: &Picture, cx: &mut Context<'_, Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(14.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(render_styles(picture.style, cx))
                    .child(render_opacities(picture.opacity, cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_6()
                    .child(self.render_goal(picture.goal, cx))
                    .child(self.render_buttons(picture, cx)),
            )
    }

    fn render_buttons(&self, picture: &Picture, cx: &mut Context<'_, Self>) -> Div {
        let colors = theme(cx);
        let busy = self.is_painting(picture.id) || self.is_waiting(picture.id);
        let toggle = if busy {
            "action.stop"
        } else {
            "action.continue"
        };
        div()
            .flex()
            .flex_none()
            .gap_1p5()
            .child(
                button("redraw", tr("action.redraw"), ButtonVariant::Ghost, colors)
                    .tooltip(tip(tr("action.redraw"), shortcut("R")))
                    .on_click(cx.listener(|this, _, window, cx| this.redraw(|_| {}, window, cx))),
            )
            .when(busy || !picture.is_done(), |el| {
                el.child(
                    button("toggle", tr(toggle), ButtonVariant::Ghost, colors)
                        .tooltip(tip(tr(toggle), "Space"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.paint_or_stop(window, cx);
                        })),
                )
            })
            .child(
                button(
                    "export",
                    tr("action.export"),
                    ButtonVariant::Primary,
                    colors,
                )
                .tooltip(tip(tr("action.export"), shortcut("E")))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_popover(Popover::Export, cx);
                })),
            )
    }
}

fn render_styles(current: Style, cx: &mut Context<'_, Studio>) -> Div {
    let colors = theme(cx);
    div()
        .flex()
        .gap(px(2.0))
        .children((1..).zip(Style::ALL).map(|(key, style): (i32, _)| {
            let selected = style == current;
            let color = if selected {
                colors.accent
            } else {
                colors.muted_foreground
            };
            div()
                .id(style.key())
                .size(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.0))
                .cursor_pointer()
                .when(selected, |el| el.bg(colors.accent.opacity(0.12)))
                .when(!selected, |el| {
                    el.hover(move |style| style.bg(colors.hover))
                })
                .child(icon(style.key(), 20.0, color))
                .tooltip(tip(tr(&format!("style.{}", style.key())), key.to_string()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_style(style, window, cx);
                }))
        }))
}

fn render_opacities(current: Option<u8>, cx: &mut Context<'_, Studio>) -> Div {
    let colors = theme(cx);
    div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(
            div()
                .pr_1()
                .text_size(px(12.0))
                .text_color(colors.muted_foreground)
                .child(tr("opacity.title")),
        )
        .children(OPACITIES.map(|opacity| {
            let label = opacity.map_or_else(
                || tr("opacity.auto"),
                |alpha| format!("{}%", (u32::from(alpha) * 100).div_ceil(256)).into(),
            );
            let id = ("opacity", u32::from(opacity.unwrap_or(0)));
            segment(id, label, opacity == current, colors).on_click(
                cx.listener(move |this, _, window, cx| this.set_opacity(opacity, window, cx)),
            )
        }))
}
