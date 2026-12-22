use std::ops::Range;

use gpui::{
    ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent, SharedString,
    Window,
};

/// Events emitted by [`TextInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextInputEvent {
    Change,
    Submit,
}

/// Native pure-GPUI single-line text input with cursor navigation, selection, clipboard, and macOS IME.
pub struct TextInput {
    pub(crate) value: String,
    pub(crate) selected_range: Range<usize>,
    pub(crate) marked_range: Option<Range<usize>>,
    pub(crate) placeholder: SharedString,
    pub(crate) focus_handle: FocusHandle,
}

impl TextInput {
    /// Creates a new empty [`TextInput`] with the given placeholder text.
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<'_, Self>) -> Self {
        Self {
            value: String::new(),
            selected_range: 0..0,
            marked_range: None,
            placeholder: placeholder.into(),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Returns the current text value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Replaces the current text value, resets cursor to the end, and notifies listeners.
    pub fn set_value(&mut self, next: impl Into<String>, cx: &mut Context<'_, Self>) {
        self.value = next.into();
        let end = self.value.len();
        self.selected_range = end..end;
        self.marked_range = None;
        cx.emit(TextInputEvent::Change);
        cx.notify();
    }

    /// Selects the entire contents (e.g. when opening the Rename prompt).
    pub fn select_all(&mut self, cx: &mut Context<'_, Self>) {
        self.selected_range = 0..self.value.len();
        cx.notify();
    }

    pub(crate) fn prev_boundary(&self, offset: usize) -> usize {
        self.value[..offset.min(self.value.len())]
            .char_indices()
            .next_back()
            .map_or(0, |(idx, _)| idx)
    }

    pub(crate) fn next_boundary(&self, offset: usize) -> usize {
        let clamped = offset.min(self.value.len());
        self.value[clamped..]
            .chars()
            .next()
            .map_or(self.value.len(), |ch| clamped + ch.len_utf8())
    }

    pub(crate) fn replace_byte_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        cx: &mut Context<'_, Self>,
    ) {
        let start = range.start.min(self.value.len());
        let end = range.end.min(self.value.len()).max(start);
        self.value.replace_range(start..end, new_text);
        let next = start + new_text.len();
        self.selected_range = next..next;
        self.marked_range = None;
        cx.emit(TextInputEvent::Change);
        cx.notify();
    }

    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let cmd = event.keystroke.modifiers.platform || event.keystroke.modifiers.control;

        match (cmd, key) {
            (false, "enter") => {
                cx.emit(TextInputEvent::Submit);
                cx.stop_propagation();
            }
            (true, "a") => {
                self.select_all(cx);
                cx.stop_propagation();
            }
            (true, "c") => {
                let slice = if self.selected_range.is_empty() {
                    &self.value
                } else {
                    &self.value[self.selected_range.clone()]
                };
                cx.write_to_clipboard(ClipboardItem::new_string(slice.to_owned()));
                cx.stop_propagation();
            }
            (true, "x") => {
                let range = if self.selected_range.is_empty() {
                    0..self.value.len()
                } else {
                    self.selected_range.clone()
                };
                cx.write_to_clipboard(ClipboardItem::new_string(
                    self.value[range.clone()].to_owned(),
                ));
                self.replace_byte_range(range, "", cx);
                cx.stop_propagation();
            }
            (true, "v") => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    let single = text.replace(['\r', '\n'], " ");
                    self.replace_byte_range(self.selected_range.clone(), &single, cx);
                }
                cx.stop_propagation();
            }
            (true, "backspace") => {
                self.replace_byte_range(0..self.selected_range.end, "", cx);
                cx.stop_propagation();
            }
            (false, "backspace") => {
                let range = if self.selected_range.is_empty() {
                    self.prev_boundary(self.selected_range.start)..self.selected_range.start
                } else {
                    self.selected_range.clone()
                };
                self.replace_byte_range(range, "", cx);
                cx.stop_propagation();
            }
            (false, "delete") => {
                let range = if self.selected_range.is_empty() {
                    self.selected_range.start..self.next_boundary(self.selected_range.start)
                } else {
                    self.selected_range.clone()
                };
                self.replace_byte_range(range, "", cx);
                cx.stop_propagation();
            }
            (false, "left") => {
                let next = if self.selected_range.is_empty() {
                    self.prev_boundary(self.selected_range.start)
                } else {
                    self.selected_range.start
                };
                self.selected_range = next..next;
                cx.notify();
                cx.stop_propagation();
            }
            (false, "right") => {
                let next = if self.selected_range.is_empty() {
                    self.next_boundary(self.selected_range.end)
                } else {
                    self.selected_range.end
                };
                self.selected_range = next..next;
                cx.notify();
                cx.stop_propagation();
            }
            (true, "left") | (false, "home") => {
                self.selected_range = 0..0;
                cx.notify();
                cx.stop_propagation();
            }
            (true, "right") | (false, "end") => {
                let end = self.value.len();
                self.selected_range = end..end;
                cx.notify();
                cx.stop_propagation();
            }
            _ => {}
        }
    }
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
