use std::cell::Cell;
use std::rc::Rc;

use app_core::Goal;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    Bounds, Canvas, Context, Div, Hsla, InteractiveElement as _, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Styled as _, Window, canvas, div,
    px, relative,
};
use rust_i18n::t;

use crate::studio::Studio;
use crate::theme::theme;

const KNOB: f32 = 16.0;

impl Studio {
    /// The slider for the number of shapes.
    pub(crate) fn render_goal(&self, goal: usize, cx: &mut Context<'_, Self>) -> Div {
        let colors = theme(cx);
        let goal = self.dragged_goal.unwrap_or(goal);
        let position = Goal::position(goal);
        let track = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let goal_at = {
            let track = track.clone();
            move |x: Pixels| {
                let track = track.get();
                Goal::at((x - track.left() - px(KNOB / 2.0)) / (track.size.width - px(KNOB)))
            }
        };
        let (pressed_at, moved_to) = (goal_at.clone(), goal_at);
        let knob = div()
            .absolute()
            .top_0()
            .left(relative(position))
            .size(px(KNOB))
            .rounded_full()
            .bg(gpui::white())
            .border_1()
            .border_color(colors.border)
            .shadow_sm();
        let line = |color: Hsla| {
            div()
                .absolute()
                .top(px(6.5))
                .h(px(3.0))
                .rounded_full()
                .bg(color)
        };
        div()
            .flex()
            .flex_1()
            .max_w(px(380.0))
            .items_center()
            .gap_3()
            .child(
                div()
                    .id("goal")
                    .relative()
                    .flex_1()
                    .h(px(KNOB))
                    .cursor_pointer()
                    .child(
                        canvas(move |bounds, _, _| track.set(bounds), |_, (), _, _| {})
                            .absolute()
                            .size_full(),
                    )
                    .child(line(colors.selected).left_0().right_0())
                    .child(line(colors.accent).left_0().w(relative(position)))
                    // The knob moves within the track less its own width, so its ends line up.
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right(px(KNOB))
                            .h_full()
                            .child(knob),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.dragged_goal = Some(pressed_at(event.position.x));
                            cx.notify();
                        }),
                    ),
            )
            .child(
                div()
                    .w(px(72.0))
                    .text_size(px(13.0))
                    .text_color(colors.muted_foreground)
                    .child(t!("status.shapes", goal = goal).into_owned()),
            )
            .when(self.dragged_goal.is_some(), |el| {
                el.child(Self::render_drag_layer(moved_to, cx))
            })
    }

    /// Follows the pointer across the whole window until the button is released.
    fn render_drag_layer(
        goal_at: impl Fn(Pixels) -> usize + 'static,
        cx: &mut Context<'_, Self>,
    ) -> Canvas<()> {
        let view = cx.entity();
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                let released = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                    view.update(cx, |this, cx| {
                        if event.pressed_button == Some(MouseButton::Left) {
                            this.dragged_goal = Some(goal_at(event.position.x));
                            cx.notify();
                        } else {
                            this.drop_goal(window, cx);
                        }
                    });
                });
                window.on_mouse_event(move |_: &MouseUpEvent, _, window, cx| {
                    released.update(cx, |this, cx| this.drop_goal(window, cx));
                });
            },
        )
        .absolute()
        .size_0()
    }

    fn drop_goal(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Some(goal) = self.dragged_goal.take() {
            self.set_goal(goal, window, cx);
            cx.notify();
        }
    }
}
