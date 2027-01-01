#![cfg_attr(test, deny(warnings))]
#![deny(missing_docs)]
#![doc(html_root_url = "https://docs.rs/pretty_env_logger/0.5.0")]

//! A logger configured via an environment variable which writes to standard
//! error with nice colored output for log levels.
//!
//! ## Example
//!
//! ```
//! extern crate pretty_env_logger;
//! #[macro_use] extern crate log;
//!
//! fn main() {
//!     pretty_env_logger::init();
//!
//!     trace!("a trace example");
//!     debug!("deboogging");
//!     info!("such information");
//!     warn!("o_O");
//!     error!("boom");
//! }
//! ```
//!
//! Run the program with the environment variable `RUST_LOG=trace`.
//!
//! ## Defaults
//!
//! The defaults can be setup by calling `init()` or `try_init()` at the start
//! of the program.
//!
//! ## Enable logging
//!
//! This crate uses [env_logger][] internally, so the same ways of enabling
//! logs through an environment variable are supported.
//!
//! [env_logger]: https://docs.rs/env_logger

#[doc(hidden)]
pub extern crate env_logger;

extern crate log;

use std::sync::atomic::{AtomicUsize, Ordering};

use env_logger::{
    fmt::style::{AnsiColor, Style},
    Builder,
};
use log::Level;

/// Initializes the global logger with a pretty env logger.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Panics
///
/// This function fails to set the global logger if one has already been set.
pub fn init() {
    try_init().unwrap();
}

/// Initializes the global logger with a timed pretty env logger.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Panics
///
/// This function fails to set the global logger if one has already been set.
pub fn init_timed() {
    try_init_timed().unwrap();
}

/// Initializes the global logger with a pretty env logger.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Errors
///
/// This function fails to set the global logger if one has already been set.
pub fn try_init() -> Result<(), log::SetLoggerError> {
    try_init_custom_env("RUST_LOG")
}

/// Initializes the global logger with a timed pretty env logger.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Errors
///
/// This function fails to set the global logger if one has already been set.
pub fn try_init_timed() -> Result<(), log::SetLoggerError> {
    try_init_timed_custom_env("RUST_LOG")
}

/// Initialized the global logger with a pretty env logger, with a custom variable name.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Panics
///
/// This function fails to set the global logger if one has already been set.
pub fn init_custom_env(environment_variable_name: &str) {
    try_init_custom_env(environment_variable_name).unwrap();
}

/// Initialized the global logger with a pretty env logger, with a custom variable name.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Errors
///
/// This function fails to set the global logger if one has already been set.
pub fn try_init_custom_env(environment_variable_name: &str) -> Result<(), log::SetLoggerError> {
    let mut builder = formatted_builder();

    if let Ok(s) = ::std::env::var(environment_variable_name) {
        builder.parse_filters(&s);
    }

    builder.try_init()
}

/// Initialized the global logger with a timed pretty env logger, with a custom variable name.
///
/// This should be called early in the execution of a Rust program, and the
/// global logger may only be initialized once. Future initialization attempts
/// will return an error.
///
/// # Errors
///
/// This function fails to set the global logger if one has already been set.
pub fn try_init_timed_custom_env(
    environment_variable_name: &str,
) -> Result<(), log::SetLoggerError> {
    let mut builder = formatted_timed_builder();

    if let Ok(s) = ::std::env::var(environment_variable_name) {
        builder.parse_filters(&s);
    }

    builder.try_init()
}

/// Returns a builder with a custom format showing the level, target and message.
///
/// The target defaults to the module path, but a log call can set it explicitly.
/// The `env_logger` switches `format_module_path(false)` and `format_target(false)`
/// only affect its default format. To omit both fields, first switch back to
/// that format (which also replaces the pretty layout):
///
/// ```
/// extern crate pretty_env_logger;
///
/// let mut builder = pretty_env_logger::formatted_builder();
/// builder.default_format()
///     .format_module_path(false)
///     .format_target(false)
///     .format_timestamp(None)
///     .parse_filters("warn");
/// builder.init();
/// ```
///
/// For a custom layout without the target, replace the format closure instead:
///
/// ```
/// extern crate pretty_env_logger;
/// use std::io::Write;
///
/// let mut builder = pretty_env_logger::formatted_builder();
/// builder.format(|buf, record| {
///     let level = record.level();
///     let style = buf.default_level_style(level);
///     writeln!(buf, " {style}{level:<5}{style:#} > {}", record.args())
/// });
/// builder.parse_filters("warn").init();
/// ```
pub fn formatted_builder() -> Builder {
    let mut builder = Builder::new();

    builder.format(|f, record| {
        use std::io::Write;

        let target = record.target();
        let max_width = max_target_width(target);

        let (level_style, level) = colored_level(record.level());
        let target_style = Style::new().bold();

        writeln!(
            f,
            " {level_style}{level}{level_style:#} \
             {target_style}{target:<max_width$}{target_style:#} > {}",
            record.args(),
        )
    });

    builder
}

/// Returns a builder with a timestamp before the level, target and message.
///
/// Like [`formatted_builder`], this installs a custom format. See its example
/// for how to omit the target using the default formatter.
pub fn formatted_timed_builder() -> Builder {
    let mut builder = Builder::new();

    builder.format(|f, record| {
        use std::io::Write;
        let target = record.target();
        let max_width = max_target_width(target);

        let (level_style, level) = colored_level(record.level());
        let target_style = Style::new().bold();
        let time = f.timestamp_millis();

        writeln!(
            f,
            " {time} {level_style}{level}{level_style:#} \
             {target_style}{target:<max_width$}{target_style:#} > {}",
            record.args(),
        )
    });

    builder
}

static MAX_MODULE_WIDTH: AtomicUsize = AtomicUsize::new(0);

fn max_target_width(target: &str) -> usize {
    let max_width = MAX_MODULE_WIDTH.load(Ordering::Relaxed);
    if max_width < target.len() {
        MAX_MODULE_WIDTH.store(target.len(), Ordering::Relaxed);
        target.len()
    } else {
        max_width
    }
}

fn colored_level(level: Level) -> (Style, &'static str) {
    match level {
        Level::Trace => (AnsiColor::Magenta.on_default(), "TRACE"),
        Level::Debug => (AnsiColor::Blue.on_default(), "DEBUG"),
        Level::Info => (AnsiColor::Green.on_default(), "INFO "),
        Level::Warn => (AnsiColor::Yellow.on_default(), "WARN "),
        Level::Error => (AnsiColor::Red.on_default(), "ERROR"),
    }
}
