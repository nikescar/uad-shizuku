use std::cell::Cell;
use std::sync::{Arc, OnceLock, RwLock};

/// Target prefixes for noisy transitive dependencies (pulled in by eframe/egui's Linux
/// accessibility bridge and dark-mode detection) that spam INFO/DEBUG logs of their own
/// (DBus handshakes, connection polling, etc.) unrelated to app behavior. Capped at WARN
/// regardless of the app's configured level, unless the user explicitly asks for TRACE.
///
/// "tracing::span" / "tracing::event" are `tracing`'s own log-facade fallback targets: since
/// this app never installs a `tracing_subscriber`, any dependency using `tracing` (zbus, its
/// DBus stack, etc.) falls back to emitting through the `log` crate under these fixed target
/// names instead of the crate's own name, which is why they aren't caught by a crate-name match.
const NOISY_TARGET_PREFIXES: &[&str] = &[
    "zbus",
    "atspi",
    "accesskit_unix",
    "ashpd",
    "async_io",
    "async_executor",
    "polling",
    "tracing::span",
    "tracing::event",
];

// RFC 5424 §6.2.1 — facility 16 (local0) for local application use.
// PRI = facility * 8 + severity.
const FACILITY_LOCAL0: u8 = 16;

/// RFC 5424 severity codes (§6.2.1).
fn rfc5424_severity(level: log::Level) -> u8 {
    match level {
        log::Level::Error => 3, // Error
        log::Level::Warn => 4,  // Warning
        log::Level::Info => 6,  // Informational
        log::Level::Debug => 7, // Debug
        log::Level::Trace => 7, // Debug (no Trace in RFC 5424)
    }
}

fn rfc5424_severity_name(level: log::Level) -> &'static str {
    match level {
        log::Level::Error => "ERROR",
        log::Level::Warn => "WARN",
        log::Level::Info => "INFO",
        log::Level::Debug => "DEBUG",
        log::Level::Trace => "TRACE",
    }
}

// Thread-local call depth for log indentation.
thread_local! {
    static CALL_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// RAII guard that increments call depth on creation and decrements on drop.
/// Use at the top of a function to indent its log output relative to callers:
/// ```rust
/// fn my_fn() {
///     let _s = LogScope::enter();
///     log::info!("indented");
/// }
/// ```
pub struct LogScope;

impl LogScope {
    pub fn enter() -> Self {
        CALL_DEPTH.with(|d| d.set(d.get().saturating_add(1)));
        Self
    }
}

impl Drop for LogScope {
    fn drop(&mut self) {
        CALL_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

fn current_indent() -> String {
    let depth = CALL_DEPTH.with(|d| d.get());
    "  ".repeat(depth)
}

/// Combined logger that sends logs to both logcat (on Android) and in-app UI capture.
/// Output format follows RFC 5424: `<PRI>1 TIMESTAMP HOSTNAME APP-NAME - - - MSG`
struct CombinedLogger {
    level_filter: Arc<RwLock<log::LevelFilter>>,
    hostname: String,
}

impl log::Log for CombinedLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        let Ok(filter) = self.level_filter.read() else {
            return false;
        };

        if *filter != log::LevelFilter::Trace
            && NOISY_TARGET_PREFIXES
                .iter()
                .any(|prefix| metadata.target().starts_with(prefix))
        {
            return metadata.level() <= log::LevelFilter::Warn;
        }

        metadata.level() <= *filter
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let level = record.level();
        let target = record.target();
        let message = format!("{}", record.args());

        if message.trim().is_empty() {
            return;
        }

        let severity = rfc5424_severity(level);
        let pri = FACILITY_LOCAL0 * 8 + severity;
        let indent = current_indent();

        // RFC 5424 §6: <PRI>VERSION TIMESTAMP HOSTNAME APP-NAME PROCID MSGID STRUCTURED-DATA MSG
        // NILVALUE ("-") used for PROCID, MSGID, STRUCTURED-DATA when not applicable.
        let timestamp = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ");
        let rfc_line = format!(
            "<{pri}>1 {timestamp} {host} uad-shizuku - - - [{target}] {indent}{message}",
            host = self.hostname,
        );

        let level_str = rfc5424_severity_name(level);
        crate::uad_shizuku_app::append_log(level_str, rfc_line.clone());

        #[cfg(target_os = "android")]
        match level {
            log::Level::Error => eprintln!("{rfc_line}"),
            _ => println!("{rfc_line}"),
        }

        #[cfg(not(target_os = "android"))]
        match level {
            log::Level::Error => eprintln!("{rfc_line}"),
            _ => println!("{rfc_line}"),
        }
    }

    fn flush(&self) {}
}

static LOGGER: OnceLock<CombinedLogger> = OnceLock::new();

/// Initialize the combined logger that writes to both logcat and in-app log capture.
pub fn init_combined_logger(level_filter: log::LevelFilter) {
    // RFC 5424 NILVALUE ("-") when hostname is unavailable.
    let hostname = std::env::var("HOSTNAME").unwrap_or_else(|_| "-".to_string());

    let logger = LOGGER.get_or_init(|| CombinedLogger {
        level_filter: Arc::new(RwLock::new(level_filter)),
        hostname,
    });

    if log::set_logger(logger).is_ok() {
        log::set_max_level(level_filter);
    }

    #[cfg(target_os = "android")]
    {
        let _ = android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(level_filter)
                .with_tag("UAD-Shizuku"),
        );
    }
}

/// Update the log level filter at runtime.
pub fn update_log_level(level: &str) {
    let level_filter = match level.to_uppercase().as_str() {
        "TRACE" => log::LevelFilter::Trace,
        "DEBUG" => log::LevelFilter::Debug,
        "INFO" => log::LevelFilter::Info,
        "WARN" => log::LevelFilter::Warn,
        "ERROR" => log::LevelFilter::Error,
        _ => log::LevelFilter::Error,
    };

    if let Some(logger) = LOGGER.get() {
        if let Ok(mut filter) = logger.level_filter.write() {
            *filter = level_filter;
            log::set_max_level(level_filter);
        }
    }
}
