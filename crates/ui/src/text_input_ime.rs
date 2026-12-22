use std::ops::Range;

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};

use crate::text_input::{TextInput, TextInputEvent};

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<String> {
        let range = utf16_range_to_utf8(&self.value, &range_utf16);
        adjusted_range.replace(utf8_range_to_utf16(&self.value, &range));
        Some(self.value[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: utf8_range_to_utf16(&self.value, &self.selected_range),
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<'_, Self>) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| utf8_range_to_utf16(&self.value, r))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<'_, Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| utf16_range_to_utf8(&self.value, r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        self.replace_byte_range(range, new_text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| utf16_range_to_utf8(&self.value, r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let start = range.start.min(self.value.len());
        let end = range.end.min(self.value.len()).max(start);
        self.value.replace_range(start..end, new_text);
        self.marked_range = (!new_text.is_empty()).then_some(start..start + new_text.len());
        self.selected_range = new_selected_utf16.as_ref().map_or_else(
            || start + new_text.len()..start + new_text.len(),
            |sel_u16| {
                let local = utf16_range_to_utf8(new_text, sel_u16);
                start + local.start..start + local.end
            },
        );
        cx.emit(TextInputEvent::Change);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<'_, Self>,
    ) -> Option<usize> {
        Some(utf8_offset_to_utf16(&self.value, self.value.len()))
    }
}

pub(crate) fn utf8_offset_to_utf16(text: &str, byte_offset: usize) -> usize {
    let clamped = byte_offset.min(text.len());
    text.char_indices()
        .take_while(|&(idx, _)| idx < clamped)
        .map(|(_, ch)| ch.len_utf16())
        .sum()
}

pub(crate) fn utf16_offset_to_utf8(text: &str, utf16_offset: usize) -> usize {
    let mut u16_acc = 0usize;
    for (idx, ch) in text.char_indices() {
        if u16_acc >= utf16_offset {
            return idx;
        }
        u16_acc += ch.len_utf16();
    }
    text.len()
}

pub(crate) fn utf8_range_to_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    utf8_offset_to_utf16(text, range.start)..utf8_offset_to_utf16(text, range.end)
}

pub(crate) fn utf16_range_to_utf8(text: &str, range: &Range<usize>) -> Range<usize> {
    utf16_offset_to_utf8(text, range.start)..utf16_offset_to_utf8(text, range.end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utf16_utf8_roundtrip_with_vietnamese_and_emoji() {
        let s = "Tiếng Việt 🚀.txt";
        for (idx, _) in s.char_indices() {
            let u16_pos = utf8_offset_to_utf16(s, idx);
            assert_eq!(utf16_offset_to_utf8(s, u16_pos), idx);
        }
        let end_u16 = utf8_offset_to_utf16(s, s.len());
        assert_eq!(utf16_offset_to_utf8(s, end_u16), s.len());
    }
}
