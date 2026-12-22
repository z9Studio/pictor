# Pictor v1

**Intent.** Let anyone turn a photo into art made of simple shapes, and enjoy watching it happen. For release to the public, macOS first.

**Look.** In the spirit of Things 3: white page, light grey sidebar, big bold title, lots of space, one blue accent, gentle motion, dark mode. Its icons and assets are not copied. A ring beside each picture fills up like a pie as it is painted.

**In v1.** Drop, paste or open photos; live painting; stop, continue, add shapes, redraw in another style, undo; a library that saves itself; export to SVG, PNG, JPG, GIF; shortcuts for every main action.

**Not in v1.** Batch processing, video, auto-update, cloud sync, Windows and Linux packages.

## Approaches

1. **Pure GPUI on `rust-boilerplate`, calling `primitive` as a library (chosen).** One process, live frames without copies through files, the same template as the other z9Studio apps.
2. Running the `primitive` command and reading its files. No change to `primitive`, but no live view and no way to continue a picture.
3. GPUI Kit. More ready-made components, but the template does without it.

## Decisions

- A picture is a folder: a copy of the photo (1024 px) and `picture.json`. Putting the shapes back on a canvas is the only way to reopen, continue or export, so those three cannot disagree.
- Painting works on a 512 px copy. It shows clearly more detail than the 256 px default of the command line, and 500 triangles still take about 1.3 s on an M2. The size is stored with the picture, because shape coordinates depend on it.
- One picture is painted at a time, since each uses all cores. The one the user acts on goes first; the others wait.
- Lowering the number of shapes hides the last ones instead of deleting them.
- Changing style or opacity redraws at once. The old version is kept for undo until the app quits.
- `primitive` is copied into `vendor/`, because CI cannot read the private repository and deploy keys are off in the organization.
