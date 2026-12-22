//! Infrastructure services: configuration, the picture library, painting, logging, async runtime.

pub mod config;
mod files;
pub mod library;
pub mod logging;
pub mod painter;
pub mod runtime;

pub use config::ConfigStore;
pub use library::Library;
pub use logging::init_logging;
pub use painter::Progress;
pub use runtime::AsyncRuntime;

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ConfigStore>();
    assert_send_sync::<Library>();
    assert_send_sync::<AsyncRuntime>();
};
