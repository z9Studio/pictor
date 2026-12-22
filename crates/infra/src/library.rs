use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result, ensure};
use app_core::{Picture, PictureId};
use image::{DynamicImage, ImageFormat};

use crate::files::write_atomic;

/// Longer side of the copy that is kept of each image, enough for any painting resolution.
const SOURCE_SIZE: u32 = 1024;
/// Larger files are refused before they are read into memory.
const MAX_FILE_BYTES: u64 = 300 << 20;

/// The user's pictures: a folder for each, holding a copy of the image and the list of shapes.
#[derive(Debug, Clone)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Opens the library in `root`, creating it if needed.
    pub fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
        Ok(Self { root })
    }

    /// Reads all pictures, newest first. Damaged ones are left out but stay on disk.
    // shortcut: every shape of every picture is read at startup, load them on demand once
    // libraries reach thousands of pictures.
    pub fn load(&self) -> Result<Vec<Picture>> {
        let mut pictures = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            let id = path
                .file_name()
                .and_then(|name| name.to_str()?.parse().ok());
            let Some(id) = id else { continue };
            match read_picture(&path.join("picture.json")) {
                Ok(picture) => pictures.push(Picture { id, ..picture }),
                Err(err) => tracing::warn!(?err, path = %path.display(), "skipping a picture"),
            }
        }
        pictures.sort_by_key(|picture| std::cmp::Reverse(picture.id));
        Ok(pictures)
    }

    /// Adds the image file at `path`.
    pub fn import_file(&self, path: &Path) -> Result<Picture> {
        let meta = fs::metadata(path)?;
        ensure!(meta.is_file(), "not a file");
        ensure!(meta.len() <= MAX_FILE_BYTES, "the file is too large");
        let title = path.file_stem().unwrap_or_default().to_string_lossy();
        self.import(&fs::read(path)?, title.into_owned())
    }

    /// Adds an image from the contents of its file.
    pub fn import(&self, bytes: &[u8], title: String) -> Result<Picture> {
        let image = decode(bytes)?;
        let mut picture = Picture::new(title, (image.width(), image.height()));
        let image = primitive::shrink(image, SOURCE_SIZE);

        let folder = self.new_folder()?;
        picture.id = folder;
        let saved = image
            .into_rgba8()
            .save_with_format(self.source(folder), ImageFormat::Png)
            .map_err(anyhow::Error::from)
            .and_then(|()| self.save(&picture));
        if let Err(err) = saved {
            let _ = self.delete(folder);
            return Err(err);
        }
        Ok(picture)
    }

    /// Writes everything about the picture except the image, which never changes.
    pub fn save(&self, picture: &Picture) -> Result<()> {
        let path = self.folder(picture.id).join("picture.json");
        write_atomic(&path, &serde_json::to_vec(picture)?)
            .with_context(|| format!("writing {}", path.display()))
    }

    /// Removes the picture from disk.
    pub fn delete(&self, id: PictureId) -> Result<()> {
        fs::remove_dir_all(self.folder(id)).context("deleting the picture")
    }

    /// The image to paint from.
    #[must_use]
    pub fn source(&self, id: PictureId) -> PathBuf {
        self.folder(id).join("source.png")
    }

    fn folder(&self, id: PictureId) -> PathBuf {
        self.root.join(id.to_string())
    }

    /// Creates a folder named after the current time, or the next free moment.
    fn new_folder(&self) -> Result<PictureId> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let mut id = PictureId::try_from(now)?;
        loop {
            match fs::create_dir(self.folder(id)) {
                Ok(()) => return Ok(id),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => id += 1,
                Err(err) => return Err(err).context("creating a folder for the picture"),
            }
        }
    }
}

fn read_picture(path: &Path) -> Result<Picture> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let decoded = primitive::decode(bytes);
    #[cfg(target_os = "macos")]
    if decoded.is_err() {
        // Photos from an iPhone are HEIC files, which only the system can read.
        return convert_with_system(bytes).or(decoded);
    }
    decoded
}

#[cfg(target_os = "macos")]
fn convert_with_system(bytes: &[u8]) -> Result<DynamicImage> {
    let folder = tempfile::tempdir()?;
    let (from, to) = (folder.path().join("image"), folder.path().join("image.png"));
    fs::write(&from, bytes)?;
    let output = std::process::Command::new("/usr/bin/sips")
        .args(["-s", "format", "png"])
        .arg(&from)
        .arg("--out")
        .arg(&to)
        .output()?;
    ensure!(output.status.success(), "the system cannot read it either");
    primitive::decode(&fs::read(to)?)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::new_rgb8(width, height)
            .write_to(&mut bytes, ImageFormat::Png)
            .expect("encode");
        bytes.into_inner()
    }

    #[test]
    fn pictures_come_back_newest_first() {
        let dir = tempfile::tempdir().expect("tempdir");
        let library = Library::open(dir.path().join("library")).expect("open");
        let first = library
            .import(&png(2000, 1000), "First".to_owned())
            .expect("import");
        assert_eq!((first.width, first.height), (2000, 1000));
        let mut second = library
            .import(&png(8, 8), "Second".to_owned())
            .expect("import");
        assert!(second.id > first.id);
        second.title = "Renamed".to_owned();
        library.save(&second).expect("save");
        assert_eq!(library.load().expect("load"), [second.clone(), first]);

        library.delete(second.id).expect("delete");
        assert_eq!(library.load().expect("load").len(), 1);
    }

    #[test]
    fn damaged_pictures_are_skipped_but_kept() {
        let dir = tempfile::tempdir().expect("tempdir");
        let library = Library::open(dir.path().to_owned()).expect("open");
        let picture = library
            .import(&png(8, 8), "Broken".to_owned())
            .expect("import");
        let path = dir.path().join(picture.id.to_string()).join("picture.json");
        fs::write(&path, "{").expect("damage");
        assert!(library.load().expect("load").is_empty());
        assert!(path.exists());
    }

    #[test]
    fn other_files_leave_nothing_behind() {
        let dir = tempfile::tempdir().expect("tempdir");
        let library = Library::open(dir.path().to_owned()).expect("open");
        assert!(library.import(b"not an image", String::new()).is_err());
        assert!(library.import_file(dir.path()).is_err());
        assert_eq!(fs::read_dir(dir.path()).expect("list").count(), 0);
    }
}
