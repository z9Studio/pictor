use std::f32::consts::TAU;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyView, App, AppContext as _, Context, Div, ElementId, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, PathBuilder, Pixels, Render, SharedString, Stateful,
    Styled as _, Svg, Window, canvas, div, point, px, svg,
};

use crate::theme::{ThemeColors, theme};

/// Builds a monochrome icon from `assets/icons`.
pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

/// Visual style variants for [`button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Ghost,
}

/// Builds a styled clickable button element.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    colors: ThemeColors,
) -> Stateful<Div> {
    let primary = variant == ButtonVariant::Primary;
    div()
        .id(id)
        .h(px(30.0))
        .px(px(14.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(7.0))
        .text_size(px(13.0))
        .cursor_pointer()
        .when(primary, |el| {
            el.bg(colors.accent)
                .text_color(colors.accent_foreground)
                .hover(move |style| style.bg(colors.accent.opacity(0.88)))
        })
        .when(!primary, |el| {
            el.text_color(colors.foreground)
                .hover(move |style| style.bg(colors.hover))
        })
        .child(label.into())
}

/// Builds one choice of a row of choices.
pub fn segment(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    colors: ThemeColors,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(24.0))
        .px(px(9.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .text_size(px(12.0))
        .cursor_pointer()
        .text_color(if selected {
            colors.foreground
        } else {
            colors.muted_foreground
        })
        .when(selected, |el| el.bg(colors.selected))
        .when(!selected, |el| {
            el.hover(move |style| style.bg(colors.hover))
        })
        .child(label.into())
}

/// Draws a ring that fills up like a pie.
pub fn pie(progress: f32, size: Pixels, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let center = bounds.center();
            let line = px(1.5);
            let radius = bounds.size.width / 2.0 - line / 2.0;
            let at = |radius: Pixels, turn: f32| {
                let (sin, cos) = (turn * TAU).sin_cos();
                point(center.x + radius * sin, center.y - radius * cos)
            };
            let circle = |path: &mut PathBuilder, radius: Pixels| {
                path.move_to(at(radius, 0.0));
                for turn in [0.5, 1.0] {
                    path.arc_to(
                        point(radius, radius),
                        px(0.0),
                        false,
                        true,
                        at(radius, turn),
                    );
                }
                path.close();
            };

            let mut ring = PathBuilder::stroke(line);
            circle(&mut ring, radius);
            let inner = radius - px(2.5);
            let mut fill = PathBuilder::fill();
            if progress >= 1.0 {
                circle(&mut fill, inner);
            } else {
                fill.move_to(center);
                fill.line_to(at(inner, 0.0));
                let end = at(inner, progress);
                fill.arc_to(point(inner, inner), px(0.0), progress > 0.5, true, end);
                fill.close();
            }
            for path in [ring.build(), fill.build()].into_iter().flatten() {
                window.paint_path(path, color);
            }
        },
    )
    .size(size)
    .flex_none()
}

struct Tip {
    text: SharedString,
    keys: SharedString,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let colors = theme(cx);
        div()
            .flex()
            .gap_2()
            .px_2()
            .py_1()
            .rounded(px(6.0))
            .bg(colors.surface)
            .border_1()
            .border_color(colors.border)
            .shadow_md()
            .text_size(px(12.0))
            .text_color(colors.foreground)
            .child(self.text.clone())
            .child(
                div()
                    .text_color(colors.muted_foreground)
                    .child(self.keys.clone()),
            )
    }
}

/// Explains a control and names its shortcut when the pointer rests on it.
pub fn tip(
    text: impl Into<SharedString>,
    keys: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let (text, keys) = (text.into(), keys.into());
    move |_, cx| {
        let (text, keys) = (text.clone(), keys.clone());
        cx.new(|_| Tip { text, keys }).into()
    }
}
