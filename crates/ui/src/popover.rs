use std::time::Duration;

use app_core::{Format, ThemePreference};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    Animation, AnimationExt as _, Context, Div, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, ease_out_quint, px,
};

use crate::i18n::{LANGUAGES, tr};
use crate::studio::Studio;
use crate::theme::theme;
use crate::widgets::segment;

/// What floats above the window. Only one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Popover {
    Export,
    Settings,
}

impl Studio {
    /// The open popover, over a layer that closes it when clicked.
    pub(crate) fn render_popover(
        &self,
        popover: Popover,
        cx: &mut Context<'_, Self>,
    ) -> impl IntoElement + use<> {
        let colors = theme(cx);
        let panel = div()
            .absolute()
            .p(px(6.0))
            .rounded(px(10.0))
            .bg(colors.surface)
            .border_1()
            .border_color(colors.border)
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let panel = match popover {
            Popover::Export => panel
                .right(px(40.0))
                .bottom(px(74.0))
                .children(export_items(cx)),
            Popover::Settings => panel
                .left(px(12.0))
                .bottom(px(52.0))
                .child(self.render_settings(cx)),
        };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.popover = None;
                    cx.notify();
                }),
            )
            .child(panel.with_animation(
                "popover",
                Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                |panel, t| panel.opacity(t).mb(px(-6.0 * (1.0 - t))),
            ))
    }

    fn render_settings(&self, cx: &mut Context<'_, Self>) -> Div {
        let colors = theme(cx);
        let themes = [
            ("system", ThemePreference::System),
            ("light", ThemePreference::Light),
            ("dark", ThemePreference::Dark),
        ];
        let label = |key| {
            div()
                .pt_1()
                .text_size(px(11.0))
                .text_color(colors.muted_foreground)
                .child(tr(key))
        };
        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .p(px(6.0))
            .child(label("settings.appearance"))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .children(themes.map(|(name, preference)| {
                        let selected = self.config.theme == preference;
                        segment(name, tr(&format!("settings.{name}")), selected, colors).on_click(
                            cx.listener(move |this, _, _, cx| this.set_theme(preference, cx)),
                        )
                    })),
            )
            .child(label("settings.language"))
            .child(div().flex().gap_1().children(LANGUAGES.map(|(code, name)| {
                segment(code, name, self.config.locale == code, colors)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_language(code, cx)))
            })))
    }
}

fn export_items(cx: &mut Context<'_, Studio>) -> [impl IntoElement + use<>; 4] {
    let colors = theme(cx);
    [
        ("svg", "S", Format::Svg),
        ("png", "P", Format::Png),
        ("jpg", "J", Format::Jpeg),
        ("gif", "G", Format::Gif),
    ]
    .map(|(name, key, format)| {
        div()
            .id(name)
            .h(px(30.0))
            .min_w(px(210.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_between()
            .gap_6()
            .rounded(px(6.0))
            .text_size(px(13.0))
            .cursor_pointer()
            .hover(move |style| style.bg(colors.accent).text_color(colors.accent_foreground))
            .child(tr(&format!("export.{name}")))
            .when(cfg!(target_os = "macos"), |el| {
                el.child(div().opacity(0.6).child(format!("⇧⌘{key}")))
            })
            .on_click(cx.listener(move |this, _, window, cx| this.export(format, window, cx)))
    })
}
