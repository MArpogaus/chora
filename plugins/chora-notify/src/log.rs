//! The log of the plugin: warnings with the target `chora_notify`, which
//! the kit's subscriber writes to stderr. The macro calls a function: the
//! macros of `tracing` count as branches in the complexity lint of every
//! function that logs.

use std::fmt::Arguments;

const TARGET: &str = "chora_notify";

pub(crate) fn warn(args: Arguments<'_>) {
    tracing::warn!(target: TARGET, "{args}");
}

macro_rules! log_warn {
    ($($t:tt)*) => { $crate::log::warn(format_args!($($t)*)) };
}

pub(crate) use log_warn;
