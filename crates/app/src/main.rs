#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod panic_hook;

use std::path::PathBuf;

use anyhow::Context as _;
use app_infra::{AsyncRuntime, ConfigStore, Library, init_logging};
use app_ui::menu::{Hide, Quit};
use app_ui::{EmbeddedAssets, Studio, apply_theme, init_i18n, install_menu};
use gpui::{
    AppContext as _, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px,
    size,
};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const APP_NAME: &str = "Pictor";

fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(APP_NAME)
}

fn run() -> anyhow::Result<()> {
    let base_data = data_dir();
    let log_dir = base_data.join("logs");

    let _log_guard = init_logging(&log_dir).context("failed to initialize logging")?;
    panic_hook::install_panic_hook(log_dir);

    let config_store = ConfigStore::new(ConfigStore::default_config_path(APP_NAME));
    let config = match config_store.load() {
        Ok(cfg) => cfg,
        Err(err) => {
            tracing::warn!(%err, "failed to load config; using defaults");
            app_core::AppConfig::default()
        }
    };

    init_i18n(&config.locale);

    let library = Library::open(base_data.join("library")).context("failed to open the library")?;
    let pictures = library.load().context("failed to read the library")?;
    let runtime = AsyncRuntime::new().context("failed to start async runtime")?;

    Application::new()
        .with_assets(EmbeddedAssets)
        .run(move |cx| {
            apply_theme(config.theme, cx);
            install_menu(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_action(|_: &Hide, cx| cx.hide());
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let bounds = Bounds::centered(
                None,
                size(px(config.window.width), px(config.window.height)),
                cx,
            );
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(860.0), px(560.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some(APP_NAME.into()),
                    appears_transparent: cfg!(target_os = "macos"),
                    traffic_light_position: Some(point(px(19.0), px(19.0))),
                }),
                app_id: Some("com.z9studio.pictor".to_owned()),
                ..WindowOptions::default()
            };
            let opened = cx.open_window(options, |window, cx| {
                cx.new(|cx| {
                    Studio::new(config, config_store, library, pictures, runtime, window, cx)
                })
            });
            if let Err(err) = opened {
                tracing::error!(?err, "failed to open main window");
                cx.quit();
            }
            cx.activate(true);
        });

    Ok(())
}

fn main() {
    if let Err(err) = run() {
        tracing::error!(?err, "fatal startup error");
        std::process::exit(1);
    }
}
