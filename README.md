<p align="center"><img src="assets/macos/icon.svg" width="160" alt="Pictor icon"></p>

# Pictor

Turn photos into art made of simple shapes.

Drop a photo on the window and watch it appear again out of triangles, circles or curves, one shape at a time. Pictor is a desktop app for macOS, written in Rust with [GPUI](https://www.gpui.rs) on top of the [primitive](https://github.com/z9Studio/primitive) engine.

## What it does

- **Nine styles.** Triangles, rectangles, circles, ellipses, four-sided shapes, curves, or a mix. Pick another one and the picture is painted again; undo brings the old one back.
- **From 10 to 3000 shapes.** Drag the slider down to see fewer shapes, or up to paint more.
- **A library that saves itself.** Stop halfway, quit, and continue another day.
- **Export** to SVG that stays sharp at any size, PNG, JPG, or a GIF of the picture being painted.
- **Opens** PNG, JPG, GIF, WebP and BMP, and on macOS also HEIC and whatever else the system can read.
- Light and dark, English and Vietnamese. Your photos never leave your computer.

## Shortcuts

| Key | Action |
| --- | --- |
| <kbd>⌘O</kbd> / <kbd>⌘V</kbd> | Open or paste a photo |
| <kbd>Space</kbd> | Stop or continue painting |
| <kbd>1</kbd> … <kbd>9</kbd> | Choose a style |
| <kbd>←</kbd> <kbd>→</kbd> | Fewer or more shapes |
| <kbd>↑</kbd> <kbd>↓</kbd> | Previous or next picture |
| <kbd>⌘R</kbd> / <kbd>⌘Z</kbd> | Redraw, undo |
| <kbd>⌘E</kbd> | Export |
| <kbd>⇧⌘S</kbd> <kbd>⇧⌘P</kbd> <kbd>⇧⌘J</kbd> <kbd>⇧⌘G</kbd> | Export as SVG, PNG, JPG, GIF |
| <kbd>Enter</kbd> / <kbd>⌘⌫</kbd> | Rename, delete |
| <kbd>⌘,</kbd> | Settings |

## Building

```bash
just dev      # run it
just test
just lint
just bundle   # dist/Pictor.app and a .dmg
```

`just bundle` needs [cargo-about](https://github.com/EmbarkStudios/cargo-about), which collects the licenses of the libraries for the app. The engine is [z9Studio/primitive](https://github.com/z9Studio/primitive).

Pushing a tag such as `v0.1.0` tests, packages and publishes a release; [CHANGELOG.md](CHANGELOG.md) says how to prepare one.

The app is not signed with an Apple Developer ID. The first time you open a downloaded copy, macOS asks you to allow it in System Settings → Privacy & Security.

## How it is put together

| Crate | What is in it |
| --- | --- |
| `crates/core` | Pictures, styles, settings. No I/O and no GPUI |
| `crates/infra` | The library on disk, the painter, settings file, logs |
| `crates/ui` | Everything on screen |
| `crates/app` | Entry point and window |

Each picture is a folder with `source.png`, a small copy of the photo, and `picture.json`, the list of shapes. Reopening, continuing and exporting all put those shapes back on the canvas. On macOS the library is in `~/Library/Application Support/Pictor/library`.

## Credits

The idea and the algorithm come from [fogleman/primitive](https://github.com/fogleman/primitive) by Michael Fogleman (MIT).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). The app carries the licenses of the libraries it uses in `Pictor.app/Contents/Resources/THIRD-PARTY-LICENSES.html`.
