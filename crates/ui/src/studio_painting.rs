use std::sync::Arc;

use app_core::{Picture, PictureId};
use app_infra::{Progress, painter};
use gpui::{Context, RenderImage, Task, Window};
use image::Frame;
use smallvec::SmallVec;

use crate::i18n::tr;
use crate::studio::Studio;

impl Studio {
    /// Draws the selected picture, unless it is being painted and so draws itself.
    pub(crate) fn show(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.viewing = None;
        if let Some(picture) = self.current()
            && !self.is_painting(picture.id)
        {
            let mut picture = picture.clone();
            picture.goal = picture.visible().len();
            self.viewing = Some(self.run(picture, window, cx));
        }
        cx.notify();
    }

    /// Paints a picture right away. One that was being painted goes on afterwards.
    pub(crate) fn paint(&mut self, id: PictureId, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.waiting.retain(|other| *other != id);
        if let Some((other, _)) = self.painting.take()
            && other != id
        {
            self.save(other, window, cx);
            self.waiting.push_front(other);
        }
        if self.selected == Some(id) {
            self.viewing = None;
        }
        if let Some(picture) = self.picture(id).cloned() {
            self.painting = Some((id, self.run(picture, window, cx)));
        }
        cx.notify();
    }

    /// Stops painting a picture, or takes it out of the queue.
    pub(crate) fn stop(&mut self, id: PictureId, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.waiting.retain(|other| *other != id);
        if self.is_painting(id) {
            self.painting = None;
            self.save(id, window, cx);
            self.paint_next(window, cx);
        }
        cx.notify();
    }

    pub(crate) fn paint_next(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.painting.is_none()
            && let Some(id) = self.waiting.pop_front()
        {
            self.paint(id, window, cx);
        }
    }

    /// Runs the painter in the background. Dropping the task stops it.
    fn run(&self, picture: Picture, window: &Window, cx: &mut Context<'_, Self>) -> Task<()> {
        let id = picture.id;
        let source = self.library.source(id);
        let (progress, news) = async_channel::bounded(1);
        let (result, end) = async_channel::bounded(1);
        self.runtime.spawn_blocking(move || {
            let painted = painter::paint(&source, &picture, &progress);
            drop(progress);
            let _ = result.send_blocking(painted);
        });
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(progress) = news.recv().await {
                let _ = this.update_in(cx, |this, window, cx| {
                    this.receive(id, progress, window, cx);
                });
            }
            let result = end.recv().await;
            let _ = this.update_in(cx, |this, window, cx| {
                if !matches!(result, Ok(Ok(()))) {
                    tracing::error!(?result, id, "painting failed");
                    this.notify(tr("error.paint"), None, window, cx);
                }
                if this.is_painting(id) {
                    this.painting = None;
                    this.save(id, window, cx);
                    this.paint_next(window, cx);
                }
                cx.notify();
            });
        })
    }

    fn receive(
        &mut self,
        id: PictureId,
        Progress { shapes, image }: Progress,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(picture) = self.picture_mut(id) {
            picture.shapes.extend(shapes);
        }
        if self.selected == Some(id) {
            let frames: SmallVec<[Frame; 1]> = SmallVec::from_elem(Frame::new(image), 1);
            let next = (id, Arc::new(RenderImage::new(frames)));
            if let Some((_, old)) = self.canvas.replace(next) {
                // GPUI keeps images on the graphics card until told otherwise.
                let _ = window.drop_image(old);
            }
        }
        cx.notify();
    }
}
