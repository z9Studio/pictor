use std::path::{Path, PathBuf};

use app_core::{Format, Picture};
use app_infra::{Library, painter};
use gpui::{ClipboardEntry, Context, PathPromptOptions, SharedString, Window};
use rust_i18n::t;

use crate::i18n::tr;
use crate::studio::Studio;

/// Where a new picture comes from.
pub(crate) enum Source {
    File(PathBuf),
    Pasted(Vec<u8>),
}

impl Source {
    fn name(&self) -> String {
        match self {
            Self::File(path) => name_of(path),
            Self::Pasted(_) => tr("library.new").into(),
        }
    }

    fn import(&self, library: &Library) -> anyhow::Result<Picture> {
        match self {
            Self::File(path) => library.import_file(path),
            Self::Pasted(bytes) => library.import(bytes, self.name()),
        }
    }
}

impl Studio {
    pub(crate) fn open(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            let _ = this.update_in(cx, |this, window, cx| match answer {
                Ok(Ok(Some(paths))) => this.import(paths, window, cx),
                Ok(Err(err)) => {
                    tracing::error!(?err, "the open dialog failed");
                    this.notify(tr("error.dialog"), None, window, cx);
                }
                Ok(Ok(None)) | Err(_) => {}
            });
        })
        .detach();
    }

    pub(crate) fn paste(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let clipboard = cx.read_from_clipboard();
        let image = clipboard
            .into_iter()
            .flat_map(gpui::ClipboardItem::into_entries)
            .find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image.bytes),
                ClipboardEntry::String(_) => None,
            });
        match image {
            Some(bytes) => self.add(vec![Source::Pasted(bytes)], window, cx),
            None => self.notify(tr("error.clipboard"), None, window, cx),
        }
    }

    pub(crate) fn import(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.add(paths.into_iter().map(Source::File).collect(), window, cx);
    }

    /// Adds pictures and paints them, starting with the first one.
    fn add(&mut self, sources: Vec<Source>, window: &mut Window, cx: &mut Context<'_, Self>) {
        let library = self.library.clone();
        let (tx, rx) = async_channel::unbounded();
        self.runtime.spawn_blocking(move || {
            for source in sources {
                let imported = source.import(&library);
                if tx.send_blocking((source.name(), imported)).is_err() {
                    return;
                }
            }
        });
        cx.spawn_in(window, async move |this, cx| {
            let mut first = true;
            while let Ok((name, imported)) = rx.recv().await {
                let _ = this.update_in(cx, |this, window, cx| match imported {
                    Ok(picture) => {
                        this.added(picture, first, window, cx);
                        first = false;
                    }
                    Err(err) => {
                        tracing::warn!(?err, %name, "import failed");
                        this.notify(t!("error.import", name = name), None, window, cx);
                    }
                });
            }
        })
        .detach();
    }

    fn added(
        &mut self,
        mut picture: Picture,
        first: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(current) = self.current() {
            picture.style = current.style;
            picture.opacity = current.opacity;
            picture.goal = current.goal;
        }
        let id = picture.id;
        self.pictures.insert(0, picture);
        if first {
            self.select(id, window, cx);
            self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
            self.paint(id, window, cx);
        } else {
            self.waiting.push_back(id);
            self.paint_next(window, cx);
        }
    }

    pub(crate) fn export(
        &mut self,
        format: Format,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.popover = None;
        cx.notify();
        let Some(picture) = self.current().cloned() else {
            return;
        };
        let extension = match format {
            Format::Svg => "svg",
            Format::Png => "png",
            Format::Jpeg => "jpg",
            Format::Gif => "gif",
        };
        let title = picture.title.replace(['/', ':', '\\'], "-");
        let folder = dirs::picture_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let answer = cx.prompt_for_new_path(&folder, Some(&format!("{title}.{extension}")));
        let runtime = self.runtime.clone();
        let source = self.library.source(picture.id);
        cx.spawn_in(window, async move |this, cx| {
            let mut path = match answer.await {
                Ok(Ok(Some(path))) => path,
                Ok(Err(err)) => {
                    tracing::error!(?err, "the save dialog failed");
                    let _ = this.update_in(cx, |this, window, cx| {
                        this.notify(tr("error.dialog"), None, window, cx);
                    });
                    return;
                }
                Ok(Ok(None)) | Err(_) => return,
            };
            // The dialog asked about replacing the file as typed, not about this one.
            let mut replaces = false;
            let format = Format::from_path(&path).unwrap_or_else(|| {
                path.as_mut_os_string().push(format!(".{extension}"));
                replaces = path.exists();
                format
            });
            let name = name_of(&path);
            let _ = this.update_in(cx, |this, window, cx| {
                let text: SharedString = if replaces {
                    t!("error.exists", name = name).into_owned().into()
                } else {
                    tr("export.running")
                };
                this.notify(text, None, window, cx);
            });
            if replaces {
                return;
            }
            let (tx, rx) = async_channel::bounded(1);
            let target = path.clone();
            runtime.spawn_blocking(move || {
                let _ = tx.send_blocking(painter::export(&source, &picture, format, &target));
            });
            let result = rx.recv().await;
            let _ = this.update_in(cx, |this, window, cx| {
                if matches!(result, Ok(Ok(()))) {
                    this.notify(t!("export.done", name = name), Some(path), window, cx);
                } else {
                    tracing::error!(?result, "export failed");
                    this.notify(tr("error.export"), None, window, cx);
                }
            });
        })
        .detach();
    }
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
