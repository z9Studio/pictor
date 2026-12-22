use app_core::Style;
use gpui::{Action, App, KeyBinding, Menu, MenuItem, actions};

use crate::i18n::tr;

actions!(
    pictor,
    [
        Open,
        Paste,
        ShowExport,
        ExportSvg,
        ExportPng,
        ExportJpg,
        ExportGif,
        ToggleSettings,
        PaintOrStop,
        Redraw,
        Undo,
        Rename,
        Delete,
        SelectPrevious,
        SelectNext,
        MoreShapes,
        FewerShapes,
        Dismiss,
        Minimize,
        CloseWindow,
        Hide,
        Quit
    ]
);

/// Paints the picture again in another style.
#[derive(Debug, Clone, PartialEq, Action)]
#[action(namespace = pictor, no_json)]
pub struct UseStyle(pub Style);

/// The key context of the window, except while a title is edited.
pub(crate) const STUDIO: &str = "Studio";
/// The key context while a title is edited, when plain keys are text.
pub(crate) const EDITING: &str = "Editing";

/// Registers the shortcuts and the menu bar. Call it again after changing the language.
pub fn install_menu(cx: &mut App) {
    cx.clear_key_bindings();
    cx.bind_keys([
        KeyBinding::new("secondary-o", Open, None),
        KeyBinding::new("secondary-v", Paste, Some(STUDIO)),
        KeyBinding::new("secondary-e", ShowExport, None),
        KeyBinding::new("secondary-shift-s", ExportSvg, None),
        KeyBinding::new("secondary-shift-p", ExportPng, None),
        KeyBinding::new("secondary-shift-j", ExportJpg, None),
        KeyBinding::new("secondary-shift-g", ExportGif, None),
        KeyBinding::new("secondary-,", ToggleSettings, None),
        KeyBinding::new("space", PaintOrStop, Some(STUDIO)),
        KeyBinding::new("secondary-r", Redraw, None),
        KeyBinding::new("secondary-z", Undo, Some(STUDIO)),
        KeyBinding::new("enter", Rename, Some(STUDIO)),
        KeyBinding::new("secondary-backspace", Delete, Some(STUDIO)),
        KeyBinding::new("up", SelectPrevious, Some(STUDIO)),
        KeyBinding::new("down", SelectNext, Some(STUDIO)),
        KeyBinding::new("right", MoreShapes, Some(STUDIO)),
        KeyBinding::new("left", FewerShapes, Some(STUDIO)),
        KeyBinding::new("escape", Dismiss, Some(STUDIO)),
        KeyBinding::new("escape", Dismiss, Some(EDITING)),
        KeyBinding::new("secondary-m", Minimize, None),
        KeyBinding::new("secondary-w", CloseWindow, None),
        KeyBinding::new("secondary-q", Quit, None),
    ]);
    #[cfg(target_os = "macos")]
    cx.bind_keys([KeyBinding::new("cmd-h", Hide, None)]);
    cx.bind_keys(
        (1_u8..)
            .zip(Style::ALL)
            .map(|(key, style)| KeyBinding::new(&key.to_string(), UseStyle(style), Some(STUDIO))),
    );

    let styles = Style::ALL
        .map(|style| MenuItem::action(tr(&format!("style.{}", style.key())), UseStyle(style)));
    let menu = |name, items| Menu { name, items };
    cx.set_menus(vec![
        menu(
            "Pictor".into(),
            vec![
                MenuItem::action(tr("settings.title"), ToggleSettings),
                MenuItem::separator(),
                MenuItem::action(tr("menu.hide"), Hide),
                MenuItem::action(tr("menu.quit"), Quit),
            ],
        ),
        menu(
            tr("menu.file"),
            vec![
                MenuItem::action(tr("library.choose"), Open),
                MenuItem::separator(),
                MenuItem::action(tr("export.svg"), ExportSvg),
                MenuItem::action(tr("export.png"), ExportPng),
                MenuItem::action(tr("export.jpg"), ExportJpg),
                MenuItem::action(tr("export.gif"), ExportGif),
            ],
        ),
        menu(
            tr("menu.edit"),
            vec![
                MenuItem::action(tr("action.undo"), Undo),
                MenuItem::action(tr("library.paste"), Paste),
                MenuItem::separator(),
                MenuItem::action(tr("action.rename"), Rename),
                MenuItem::action(tr("action.delete"), Delete),
            ],
        ),
        menu(
            tr("menu.picture"),
            [
                MenuItem::action(tr("action.continue"), PaintOrStop),
                MenuItem::action(tr("action.redraw"), Redraw),
                MenuItem::action(tr("action.more"), MoreShapes),
                MenuItem::action(tr("action.fewer"), FewerShapes),
                MenuItem::separator(),
            ]
            .into_iter()
            .chain(styles)
            .collect(),
        ),
        menu(
            tr("menu.window"),
            vec![
                MenuItem::action(tr("menu.minimize"), Minimize),
                MenuItem::action(tr("menu.close"), CloseWindow),
            ],
        ),
    ]);
}
