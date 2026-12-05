//! The log of a plugin: `tracing` to stderr, where the core collects it.
//! `RUST_LOG` filters; the default is info. The target of a line is the
//! module path of the plugin crate (`chora_construct::cube`), so the
//! journal filters by plugin.

use std::{io::IsTerminal, sync::Once};

use tracing_subscriber::EnvFilter;

static START: Once = Once::new();

/// Starts the log of a plugin to stderr with `RUST_LOG` or "info" as the
/// filter. The first call starts it; later calls, and a log that already
/// runs, are no-ops: a subscriber that the host set stays.
pub fn init() {
    START.call_once(|| {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_writer(std::io::stderr)
            .with_ansi(std::io::stderr().is_terminal())
            .with_target(true)
            .try_init();
    });
}

#[doc(hidden)]
pub use tracing as __tracing;

/// Writes the log module of a plugin: `log_error!`, `log_warn!` and
/// `log_info!`, with the crate name of the plugin as the target. Call it
/// once in the module `log` at the root of the plugin crate; elsewhere
/// `use crate::log::log_warn;` and `log_warn!("{err}")`. The macros call a
/// function: the macros of `tracing` count as branches in the complexity
/// lint of every function that logs.
#[expect(
    clippy::crate_in_macro_def,
    reason = "the macros it writes call the log module of the plugin crate"
)]
#[macro_export]
macro_rules! plugin_log {
    () => {
        $crate::plugin_log!(@with $);
    };
    (@with $d:tt) => {
        const TARGET: &str = env!("CARGO_CRATE_NAME");

        pub(crate) fn error(args: ::std::fmt::Arguments<'_>) {
            $crate::log::__tracing::error!(target: TARGET, "{args}");
        }

        pub(crate) fn warn(args: ::std::fmt::Arguments<'_>) {
            $crate::log::__tracing::warn!(target: TARGET, "{args}");
        }

        pub(crate) fn info(args: ::std::fmt::Arguments<'_>) {
            $crate::log::__tracing::info!(target: TARGET, "{args}");
        }

        macro_rules! log_error {
            ($d($d t:tt)*) => { crate::log::error(format_args!($d($d t)*)) };
        }
        macro_rules! log_warn {
            ($d($d t:tt)*) => { crate::log::warn(format_args!($d($d t)*)) };
        }
        macro_rules! log_info {
            ($d($d t:tt)*) => { crate::log::info(format_args!($d($d t)*)) };
        }

        pub(crate) use {log_error, log_info, log_warn};
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_second_init_does_not_panic() {
        super::init();
        super::init();
        tracing::info!("after the log started");
    }
}
