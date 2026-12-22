use std::sync::Arc;

use gpui::{
    BoxShadow, Context, Corners, Div, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderImage, StatefulInteractiveElement as _, Styled as _, canvas, div, hsla, point, px, size,
};

use crate::i18n::tr;
use crate::studio::Studio;
use crate::theme::theme;
use crate::widgets::{ButtonVariant, button, icon};

/// The picture, as large as fits, like a print lying on the page.
pub(crate) fn artboard(image: Option<Arc<RenderImage>>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let Some(image) = image else { return };
            let (width, height) = (image.size(0).width.0 as f32, image.size(0).height.0 as f32);
            let scale = (bounds.size.width / px(width)).min(bounds.size.height / px(height));
            let fit = size(px(width * scale), px(height * scale));
            let bounds = gpui::Bounds::centered_at(bounds.center(), fit);
            let corners = Corners::all(px(6.0));
            let shadow = |opacity, y, blur| BoxShadow {
                color: hsla(0.0, 0.0, 0.0, opacity),
                offset: point(px(0.0), px(y)),
                blur_radius: px(blur),
                spread_radius: px(0.0),
            };
            window.paint_shadows(
                bounds,
                corners,
                &[shadow(0.10, 1.0, 3.0), shadow(0.14, 8.0, 24.0)],
            );
            if let Err(err) = window.paint_image(bounds, corners, image, 0, false) {
                tracing::error!(?err, "drawing the picture failed");
            }
        },
    )
    .absolute()
    .inset_0()
}

impl Studio {
    /// Shown while the library is empty.
    pub(crate) fn render_empty(cx: &mut Context<'_, Self>) -> Div {
        let colors = theme(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .child(icon("photo", 64.0, colors.selected))
            .child(
                div()
                    .pt_2()
                    .text_size(px(22.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(tr("library.empty")),
            )
            .child(
                div()
                    .text_color(colors.muted_foreground)
                    .child(tr("library.empty_hint")),
            )
            .child(
                div().pt_4().child(
                    button(
                        "choose",
                        tr("library.choose"),
                        ButtonVariant::Primary,
                        colors,
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.open(window, cx))),
                ),
            )
    }
}
