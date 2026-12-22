use app_core::Picture;
use gpui::{
    AppContext as _, Context, Focusable as _, PromptButton, PromptLevel, ScrollStrategy, Window,
};
use rust_i18n::t;

use crate::i18n::tr;
use crate::studio::Studio;
use crate::text_input::{TextInput, TextInputEvent};

impl Studio {
    pub(crate) fn select_by(
        &mut self,
        offset: isize,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let position = |picture: &Picture| Some(picture.id) == self.selected;
        let Some(index) = self.pictures.iter().position(position) else {
            return;
        };
        let Some(index) = index.checked_add_signed(offset) else {
            return;
        };
        if let Some(id) = self.pictures.get(index).map(|picture| picture.id) {
            self.select(id, window, cx);
            self.scroll.scroll_to_item(index, ScrollStrategy::Center);
        }
    }

    pub(crate) fn start_rename(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(picture) = self.current() else {
            return;
        };
        let title = picture.title.clone();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(title.clone(), cx);
            input.set_value(title, cx);
            input.select_all(cx);
            input
        });
        cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if *event == TextInputEvent::Submit {
                this.finish_rename(window, cx);
            }
        })
        .detach();
        let focus = input.focus_handle(cx);
        cx.on_blur(&focus, window, Self::finish_rename).detach();
        focus.focus(window);
        self.renaming = Some(input);
        cx.notify();
    }

    pub(crate) fn finish_rename(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(input) = self.renaming.take() else {
            return;
        };
        self.focus.focus(window);
        let title = input.read(cx).value().trim().to_owned();
        if let Some(id) = self.selected
            && let Some(picture) = self.picture_mut(id)
            && !title.is_empty()
            && picture.title != title
        {
            picture.title = title;
            self.save(id, window, cx);
        }
        cx.notify();
    }

    pub(crate) fn delete(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(picture) = self.current() else {
            return;
        };
        let id = picture.id;
        let answer = window.prompt(
            PromptLevel::Warning,
            &t!("delete.question", title = picture.title),
            Some(&tr("delete.detail")),
            &[
                PromptButton::ok(tr("delete.confirm")),
                PromptButton::cancel(tr("action.cancel")),
            ],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            let _ = this.update_in(cx, |this, window, cx| {
                this.stop(id, window, cx);
                if let Err(err) = this.library.delete(id) {
                    tracing::error!(?err, id, "deleting failed");
                    this.notify(tr("error.save"), None, window, cx);
                    return;
                }
                let Some(index) = this.pictures.iter().position(|other| other.id == id) else {
                    return;
                };
                this.pictures.remove(index);
                if this.selected == Some(id) {
                    let next = this.pictures.get(index).or(this.pictures.last());
                    this.selected = next.map(|picture| picture.id);
                    this.show(window, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
