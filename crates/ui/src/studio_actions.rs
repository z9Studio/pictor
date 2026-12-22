use app_core::{Goal, Picture, Style, ThemePreference};
use gpui::{Context, Window};

use crate::i18n::init_i18n;
use crate::menu::install_menu;
use crate::popover::Popover;
use crate::studio::Studio;
use crate::theme::apply_theme;

/// How far an arrow key moves the slider.
const KEY_STEP: f32 = 0.05;

impl Studio {
    pub(crate) fn paint_or_stop(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(picture) = self.current() else {
            return;
        };
        let (id, done) = (picture.id, picture.is_done());
        if self.is_painting(id) || self.is_waiting(id) {
            self.stop(id, window, cx);
        } else if !done {
            self.paint(id, window, cx);
        }
    }

    /// Starts the selected picture over after `change`. Undo brings the old one back.
    pub(crate) fn redraw(
        &mut self,
        change: impl FnOnce(&mut Picture),
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(picture) = self.current() else {
            return;
        };
        let old = picture.clone();
        let id = old.id;
        if !old.shapes.is_empty() {
            self.history.push(old);
        }
        if let Some(picture) = self.picture_mut(id) {
            change(picture);
            picture.shapes.clear();
        }
        self.paint(id, window, cx);
    }

    pub(crate) fn set_style(
        &mut self,
        style: Style,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.current().is_some_and(|picture| picture.style != style) {
            self.redraw(|picture| picture.style = style, window, cx);
        }
    }

    pub(crate) fn set_opacity(
        &mut self,
        opacity: Option<u8>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self
            .current()
            .is_some_and(|picture| picture.opacity != opacity)
        {
            self.redraw(|picture| picture.opacity = opacity, window, cx);
        }
    }

    pub(crate) fn undo(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        while let Some(old) = self.history.pop() {
            let id = old.id;
            // The picture may be gone, and a new title is not part of what is undone.
            let Some(title) = self.picture(id).map(|picture| picture.title.clone()) else {
                continue;
            };
            self.stop(id, window, cx);
            if let Some(picture) = self.picture_mut(id) {
                *picture = Picture { title, ..old };
            }
            self.save(id, window, cx);
            self.select(id, window, cx);
            return;
        }
    }

    /// Shows fewer shapes, or paints the missing ones.
    pub(crate) fn set_goal(
        &mut self,
        goal: usize,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(id) = self.selected else { return };
        let Some(picture) = self.picture_mut(id) else {
            return;
        };
        if picture.goal == goal {
            return;
        }
        picture.goal = goal;
        if picture.is_done() {
            self.stop(id, window, cx);
            self.save(id, window, cx);
            self.show(window, cx);
        } else {
            self.paint(id, window, cx);
        }
    }

    /// Moves the slider by a number of steps.
    pub(crate) fn nudge_goal(
        &mut self,
        steps: f32,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(picture) = self.current() {
            let position = Goal::position(picture.goal) + steps * KEY_STEP;
            self.set_goal(Goal::at(position), window, cx);
        }
    }

    /// Closes whatever is open, without keeping a half-typed title.
    pub(crate) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.renaming.take().is_some() {
            self.focus.focus(window);
        }
        self.popover = None;
        self.notice = None;
        cx.notify();
    }

    pub(crate) fn toggle_popover(&mut self, popover: Popover, cx: &mut Context<'_, Self>) {
        self.popover = (self.popover != Some(popover)).then_some(popover);
        cx.notify();
    }

    pub(crate) fn set_theme(&mut self, theme: ThemePreference, cx: &mut Context<'_, Self>) {
        self.config.theme = theme;
        self.save_config();
        apply_theme(theme, cx);
        cx.refresh_windows();
    }

    pub(crate) fn set_language(&mut self, locale: &str, cx: &mut Context<'_, Self>) {
        locale.clone_into(&mut self.config.locale);
        self.save_config();
        init_i18n(locale);
        install_menu(cx);
        cx.refresh_windows();
    }
}
