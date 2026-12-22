use gpui::{
    Context, Div, ElementInputHandler, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, Render, SharedString, Styled as _, Window, canvas, div, px,
};

use crate::text_input::TextInput;
use crate::theme::{ThemeColors, theme};

/// As tall as the title, the only text that is edited.
const CARET: Pixels = px(28.0);

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let colors = theme(cx);
        let focused = self.focus_handle.is_focused(window);
        let entity = cx.entity();
        let focus_handle = self.focus_handle.clone();

        let text_box = render_text_body(self, focused, colors);

        div()
            .track_focus(&self.focus_handle)
            .relative()
            .w_full()
            .flex()
            .items_center()
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.focus_handle.focus(window);
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(Self::handle_key_down))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, cx| {
                        window.handle_input(
                            &focus_handle,
                            ElementInputHandler::new(bounds, entity),
                            cx,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(text_box)
    }
}

fn render_text_body(input: &TextInput, focused: bool, colors: ThemeColors) -> Div {
    let mut box_el = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .flex()
        .items_center()
        .text_color(if input.value.is_empty() {
            colors.muted_foreground
        } else {
            colors.foreground
        });

    if input.value.is_empty() {
        if focused {
            box_el = box_el.child(
                div()
                    .w(px(1.5))
                    .h(CARET)
                    .mr(px(1.0))
                    .bg(colors.accent),
            );
        }
        return box_el.child(input.placeholder.clone());
    }

    let sel = &input.selected_range;
    if !sel.is_empty() && focused {
        let before = &input.value[..sel.start];
        let mid = &input.value[sel.start..sel.end];
        let after = &input.value[sel.end..];
        if !before.is_empty() {
            box_el = box_el.child(SharedString::from(before.to_owned()));
        }
        box_el = box_el.child(
            div()
                .rounded_sm()
                .bg(colors.accent)
                .text_color(colors.accent_foreground)
                .child(SharedString::from(mid.to_owned())),
        );
        if !after.is_empty() {
            box_el = box_el.child(SharedString::from(after.to_owned()));
        }
        return box_el;
    }

    let caret = sel.end.min(input.value.len());
    let before = &input.value[..caret];
    let after = &input.value[caret..];
    if !before.is_empty() {
        box_el = box_el.child(SharedString::from(before.to_owned()));
    }
    if focused {
        box_el = box_el.child(div().w(px(1.5)).h(CARET).bg(colors.accent));
    }
    if !after.is_empty() {
        box_el = box_el.child(SharedString::from(after.to_owned()));
    }
    box_el
}
