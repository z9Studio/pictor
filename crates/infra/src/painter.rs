use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, ensure};
use app_core::{Format, Picture, Placed};
use async_channel::Sender;
use image::RgbaImage;
use primitive::{Model, Search};

/// Longer side of the image shown on screen.
const PREVIEW_SIZE: u32 = 1600;
/// Longer side of an animation, which would be huge at full size.
const GIF_SIZE: u32 = 640;
const FRAME: Duration = Duration::from_millis(40);

/// News from [`paint`].
#[derive(Debug)]
pub struct Progress {
    /// The shapes added since the last news.
    pub shapes: Vec<Placed>,
    /// The whole picture, in the BGRA order that GPUI takes.
    pub image: RgbaImage,
}

/// Shows the picture, then adds shapes until it reaches its goal or nobody listens any more.
pub fn paint(source: &Path, picture: &Picture, progress: &Sender<Progress>) -> Result<()> {
    let mut model = rebuild(source, picture, PREVIEW_SIZE)?;
    let search = Search {
        mode: picture.style as u8,
        alpha: picture.opacity,
        repeat: 0,
    };
    let mut reported = model.shapes().len();
    loop {
        let news = Progress {
            shapes: model.shapes()[reported..].to_vec(),
            image: bgra(model.image()),
        };
        reported = model.shapes().len();
        if progress.send_blocking(news).is_err() || reported >= picture.goal {
            return Ok(());
        }
        let start = Instant::now();
        while model.shapes().len() < picture.goal && start.elapsed() < FRAME {
            model.step(search);
        }
    }
}

/// Writes the picture to `path`.
pub fn export(source: &Path, picture: &Picture, format: Format, path: &Path) -> Result<()> {
    let size = match format {
        Format::Gif => GIF_SIZE,
        _ => picture.export_size(),
    };
    primitive::save(&mut rebuild(source, picture, size)?, format, path)
}

fn rebuild(source: &Path, picture: &Picture, size: u32) -> Result<Model> {
    ensure!(picture.resolution > 0, "the picture has no resolution");
    let bytes = std::fs::read(source).context("reading the original image")?;
    let target = primitive::shrink(primitive::decode(&bytes)?, picture.resolution).into_rgba8();
    let workers = thread::available_parallelism()?.get();
    let mut model = Model::new(&target, None, size, workers, false)?;
    for placed in picture.visible() {
        model.place(placed.shape, placed.color);
    }
    Ok(model)
}

fn bgra(mut image: RgbaImage) -> RgbaImage {
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    image
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    #[allow(clippy::cast_possible_truncation)]
    fn picture(dir: &Path, goal: usize) -> Picture {
        let image = RgbaImage::from_fn(60, 40, |x, y| {
            Rgba([200, (x * 4) as u8, (y * 6) as u8, 255])
        });
        image.save(dir.join("source.png")).expect("save");
        Picture {
            goal,
            ..Picture::new("Test".to_owned(), (60, 40))
        }
    }

    #[test]
    fn a_stopped_painting_goes_on_where_it_was() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.png");
        let mut picture = picture(dir.path(), 6);
        for goal in [6, 10] {
            picture.goal = goal;
            let (tx, rx) = async_channel::unbounded();
            paint(&source, &picture, &tx).expect("paint");
            let mut image = None;
            while let Ok(news) = rx.try_recv() {
                picture.shapes.extend(news.shapes);
                image = Some(news.image);
            }
            assert_eq!(picture.shapes.len(), goal);
            let mut again = rebuild(&source, &picture, PREVIEW_SIZE).expect("rebuild");
            assert_eq!(image, Some(bgra(again.image())));
        }
        picture.goal = 3;
        let model = rebuild(&source, &picture, 64).expect("rebuild");
        assert_eq!(model.shapes().len(), 3);
    }

    #[test]
    fn painting_stops_when_nobody_listens() {
        let dir = tempfile::tempdir().expect("tempdir");
        let picture = picture(dir.path(), usize::MAX);
        let (tx, rx) = async_channel::bounded(1);
        drop(rx);
        paint(&dir.path().join("source.png"), &picture, &tx).expect("stops");
    }

    #[test]
    fn exports_every_format() {
        let dir = tempfile::tempdir().expect("tempdir");
        let picture = picture(dir.path(), 500);
        for name in ["a.svg", "a.png", "a.jpg", "a.gif"] {
            let path = dir.path().join(name);
            let format = Format::from_path(&path).expect("known extension");
            export(&dir.path().join("source.png"), &picture, format, &path).expect("export");
            assert!(path.metadata().expect("written").len() > 100, "{name}");
        }
    }
}
