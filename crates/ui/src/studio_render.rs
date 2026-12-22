use std::time::Duration;

use app_core::{Format, Picture};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    Animation, AnimationExt as _, Context, Div, ExternalPaths, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, ease_out_quint, px,
};
use rust_i18n::t;

use crate::artboard::artboard;
use crate::i18n::tr;
use crate::menu::{
    CloseWindow, Delete, Dismiss, EDITING, ExportGif, ExportJpg, ExportPng, ExportSvg, FewerShapes,
    Minimize, MoreShapes, Open, PaintOrStop, Paste, Redraw, Rename, STUDIO, SelectNext,
    SelectPrevious, ShowExport, ToggleSettings, Undo, UseStyle,
};
use crate::popover::Popover;
use crate::sidebar::{TITLEBAR, titlebar};
use crate::studio::{Notice, Studio};
use crate::theme::theme;

impl Render for Studio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let colors = theme(cx);
        let context = if self.renaming.is_some() {
            EDITING
        } else {
            STUDIO
        };
        let main = match self.current() {
            Some(picture) => self.render_picture(picture, cx),
            None => Self::render_empty(cx),
        };
        with_actions(div(), cx)
            .key_context(context)
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .bg(colors.background)
            .text_color(colors.foreground)
            .text_size(px(13.0))
            .font_family(".SystemUIFont")
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.import(paths.paths().to_vec(), window, cx);
            }))
            .child(self.render_sidebar(cx))
            .child(
                main.relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .drag_over::<ExternalPaths>(move |style, _, _, _| {
                        style.bg(colors.accent.opacity(0.08))
                    }),
            )
            .when(cfg!(target_os = "macos"), |el| el.child(titlebar()))
            .children(self.notice.as_ref().map(|notice| render_notice(notice, cx)))
            .children(self.popover.map(|popover| self.render_popover(popover, cx)))
    }
}

impl Studio {
    fn render_picture(&self, picture: &Picture, cx: &mut Context<'_, Self>) -> Div {
        let colors = theme(cx);
        let image = self
            .canvas
            .as_ref()
            .filter(|(id, _)| *id == picture.id)
            .map(|(_, image)| image.clone());
        let title = div()
            .text_size(px(26.0))
            .line_height(px(34.0))
            .font_weight(gpui::FontWeight::BOLD);
        let title = match &self.renaming {
            Some(input) => title.child(input.clone()),
            None => title.child(
                div()
                    .id("title")
                    .truncate()
                    .cursor_text()
                    .child(picture.title.clone())
                    .on_click(cx.listener(|this, _, window, cx| this.start_rename(window, cx))),
            ),
        };
        div()
            .flex()
            .flex_col()
            .px(px(40.0))
            .pt(px(TITLEBAR))
            .pb(px(28.0))
            .child(title)
            .child(
                div()
                    .pt(px(2.0))
                    .text_color(colors.muted_foreground)
                    .child(self.status(picture)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .my(px(24.0))
                    .child(artboard(image)),
            )
            .child(self.render_toolbar(picture, cx))
    }

    fn status(&self, picture: &Picture) -> SharedString {
        let (done, goal) = (picture.visible().len(), picture.goal);
        let text = if self.is_waiting(picture.id) {
            t!("status.waiting")
        } else if picture.is_done() {
            t!("status.shapes", goal = goal)
        } else if self.is_painting(picture.id) {
            t!("status.progress", done = done, goal = goal)
        } else {
            t!("status.stopped", done = done, goal = goal)
        };
        let style = tr(&format!("style.{}", picture.style.key()));
        format!("{text} · {style}").into()
    }
}

fn render_notice(notice: &Notice, cx: &mut Context<'_, Studio>) -> impl IntoElement + use<> {
    let colors = theme(cx);
    let file = notice.file.clone();
    div()
        .absolute()
        .top(px(16.0))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .flex()
                .gap_3()
                .px(px(14.0))
                .py(px(7.0))
                .rounded_full()
                .bg(colors.surface)
                .border_1()
                .border_color(colors.border)
                .shadow_md()
                .occlude()
                .child(notice.text.clone())
                .when_some(file, |el, file| {
                    el.child(
                        div()
                            .id("show-file")
                            .text_color(colors.accent)
                            .cursor_pointer()
                            .child(tr("action.show"))
                            .on_click(move |_, _, cx| cx.reveal_path(&file)),
                    )
                })
                .with_animation(
                    SharedString::from(format!("notice-{}", notice.text)),
                    Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
                    |el, t| el.opacity(t).mt(px(-8.0 * (1.0 - t))),
                ),
        )
}

fn with_actions(el: Div, cx: &mut Context<'_, Studio>) -> Div {
    el.on_action(cx.listener(|_, _: &Open, window, cx| Studio::open(window, cx)))
        .on_action(cx.listener(|this, _: &Paste, window, cx| this.paste(window, cx)))
        .on_action(cx.listener(|this, _: &ShowExport, _, cx| {
            if this.current().is_some() {
                this.toggle_popover(Popover::Export, cx);
            }
        }))
        .on_action(cx.listener(|this, _: &ExportSvg, window, cx| {
            this.export(Format::Svg, window, cx);
        }))
        .on_action(cx.listener(|this, _: &ExportPng, window, cx| {
            this.export(Format::Png, window, cx);
        }))
        .on_action(cx.listener(|this, _: &ExportJpg, window, cx| {
            this.export(Format::Jpeg, window, cx);
        }))
        .on_action(cx.listener(|this, _: &ExportGif, window, cx| {
            this.export(Format::Gif, window, cx);
        }))
        .on_action(cx.listener(|this, _: &ToggleSettings, _, cx| {
            this.toggle_popover(Popover::Settings, cx);
        }))
        .on_action(cx.listener(|this, _: &PaintOrStop, window, cx| this.paint_or_stop(window, cx)))
        .on_action(cx.listener(|this, _: &Redraw, window, cx| this.redraw(|_| {}, window, cx)))
        .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
        .on_action(cx.listener(|this, _: &Rename, window, cx| this.start_rename(window, cx)))
        .on_action(cx.listener(|this, _: &Delete, window, cx| this.delete(window, cx)))
        .on_action(cx.listener(|this, _: &SelectPrevious, window, cx| {
            this.select_by(-1, window, cx);
        }))
        .on_action(cx.listener(|this, _: &SelectNext, window, cx| this.select_by(1, window, cx)))
        .on_action(cx.listener(|this, _: &MoreShapes, window, cx| {
            this.nudge_goal(1.0, window, cx);
        }))
        .on_action(cx.listener(|this, _: &FewerShapes, window, cx| {
            this.nudge_goal(-1.0, window, cx);
        }))
        .on_action(cx.listener(|this, UseStyle(style): &UseStyle, window, cx| {
            this.set_style(*style, window, cx);
        }))
        .on_action(cx.listener(|this, _: &Dismiss, window, cx| this.dismiss(window, cx)))
        .on_action(|_: &Minimize, window, _| window.minimize_window())
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
}
