use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use app_core::{AppConfig, Picture, PictureId, ThemePreference, WindowGeometry};
use app_infra::{AsyncRuntime, ConfigStore, Library};
use gpui::{
    Context, Entity, FocusHandle, Focusable, RenderImage, SharedString, Task,
    UniformListScrollHandle, Window,
};

use crate::i18n::tr;
use crate::popover::Popover;
use crate::text_input::TextInput;
use crate::theme::apply_theme;

const NOTICE_TIME: Duration = Duration::from_secs(6);

/// A message that goes away by itself.
pub(crate) struct Notice {
    pub text: SharedString,
    /// A file to offer to show.
    pub file: Option<PathBuf>,
    _timer: Task<()>,
}

/// The window: the library, the picture being looked at, and the queue of paintings.
pub struct Studio {
    pub(crate) library: Library,
    pub(crate) runtime: AsyncRuntime,
    pub(crate) config: AppConfig,
    config_store: ConfigStore,
    /// Newest first.
    pub(crate) pictures: Vec<Picture>,
    pub(crate) selected: Option<PictureId>,
    /// What the picture looks like. Kept until the next image is ready, so check the id.
    pub(crate) canvas: Option<(PictureId, Arc<RenderImage>)>,
    /// One picture is painted at a time, as each takes all processor cores.
    pub(crate) painting: Option<(PictureId, Task<()>)>,
    pub(crate) waiting: VecDeque<PictureId>,
    /// Draws the selected picture when it is not being painted.
    pub(crate) viewing: Option<Task<()>>,
    /// Earlier versions of pictures that were painted again, for undo.
    pub(crate) history: Vec<Picture>,
    pub(crate) popover: Option<Popover>,
    pub(crate) renaming: Option<Entity<TextInput>>,
    /// The number of shapes under the pointer while the slider is dragged.
    pub(crate) dragged_goal: Option<usize>,
    pub(crate) notice: Option<Notice>,
    pub(crate) scroll: UniformListScrollHandle,
    pub(crate) focus: FocusHandle,
}

impl Studio {
    pub fn new(
        config: AppConfig,
        config_store: ConfigStore,
        library: Library,
        pictures: Vec<Picture>,
        runtime: AsyncRuntime,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window);
        cx.observe_window_appearance(window, |this, _, cx| {
            if this.config.theme == ThemePreference::System {
                apply_theme(ThemePreference::System, cx);
                cx.notify();
            }
        })
        .detach();
        cx.observe_window_bounds(window, |this, window, _| {
            let size = window.window_bounds().get_bounds().size;
            this.config.window = WindowGeometry {
                width: size.width.into(),
                height: size.height.into(),
            };
        })
        .detach();
        // Quitting does not release the view, and closing the window does not wait for quitting.
        cx.on_app_quit(|this, _| {
            this.save_all();
            async {}
        })
        .detach();
        cx.on_release(|this, _| this.save_all()).detach();

        let mut this = Self {
            library,
            runtime,
            config,
            config_store,
            selected: pictures.first().map(|picture| picture.id),
            pictures,
            canvas: None,
            painting: None,
            waiting: VecDeque::new(),
            viewing: None,
            history: Vec::new(),
            popover: None,
            renaming: None,
            dragged_goal: None,
            notice: None,
            scroll: UniformListScrollHandle::new(),
            focus,
        };
        this.show(window, cx);
        this
    }

    pub(crate) fn picture(&self, id: PictureId) -> Option<&Picture> {
        self.pictures.iter().find(|picture| picture.id == id)
    }

    pub(crate) fn picture_mut(&mut self, id: PictureId) -> Option<&mut Picture> {
        self.pictures.iter_mut().find(|picture| picture.id == id)
    }

    /// The selected picture.
    pub(crate) fn current(&self) -> Option<&Picture> {
        self.picture(self.selected?)
    }

    pub(crate) fn is_painting(&self, id: PictureId) -> bool {
        self.painting
            .as_ref()
            .is_some_and(|(other, _)| *other == id)
    }

    pub(crate) fn is_waiting(&self, id: PictureId) -> bool {
        self.waiting.contains(&id)
    }

    pub(crate) fn select(
        &mut self,
        id: PictureId,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.finish_rename(window, cx);
        self.selected = Some(id);
        self.show(window, cx);
    }

    pub(crate) fn save(&mut self, id: PictureId, window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Some(Err(err)) = self.picture(id).map(|picture| self.library.save(picture)) {
            tracing::error!(?err, id, "saving failed");
            self.notify(tr("error.save"), None, window, cx);
        }
    }

    fn save_all(&mut self) {
        self.save_config();
        if let Some((id, _)) = self.painting.take()
            && let Some(Err(err)) = self.picture(id).map(|picture| self.library.save(picture))
        {
            tracing::error!(?err, id, "saving failed");
        }
    }

    pub(crate) fn save_config(&self) {
        if let Err(err) = self.config_store.save(&self.config) {
            tracing::error!(?err, "saving the settings failed");
        }
    }

    pub(crate) fn notify(
        &mut self,
        text: impl Into<SharedString>,
        file: Option<PathBuf>,
        window: &Window,
        cx: &mut Context<'_, Self>,
    ) {
        let timer = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(NOTICE_TIME).await;
            let _ = this.update(cx, |this, cx| {
                this.notice = None;
                cx.notify();
            });
        });
        self.notice = Some(Notice {
            text: text.into(),
            file,
            _timer: timer,
        });
        cx.notify();
    }
}

impl Focusable for Studio {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}
