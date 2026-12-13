use std::fmt;
use std::fmt::Write as _;

use nu_ansi_term::Color;
use nu_ansi_term::Style;
use tracing_core::Event;
use tracing_core::Level;
use tracing_core::Subscriber;
use tracing_core::field::Field;
use tracing_core::field::Visit;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::FmtContext;
use tracing_subscriber::fmt::FormatEvent;
use tracing_subscriber::fmt::FormatFields;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::fmt::time::FormatTime;
use tracing_subscriber::registry::LookupSpan;

/// Message column width.
const MESSAGE_WIDTH: usize = 16;

/// Installs the global subscriber. Level filter from `RUST_LOG`, INFO by default.
pub fn init() {
    let filter = EnvFilter::builder().with_default_directive(LevelFilter::INFO.into()).from_env_lossy();
    tracing_subscriber::fmt().event_format(Line).with_env_filter(filter).init();
}

/// Formats an event as one line.
struct Line;

impl<S, N> FormatEvent<S, N> for Line
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    /// Writes time, level, message and fields.
    fn format_event(&self, _ctx: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>) -> fmt::Result {
        let mut columns = Columns::default();
        event.record(&mut columns);

        let pipe = Style::new().dimmed().paint("|");
        let level = *event.metadata().level();
        let level_color = match level {
            Level::TRACE => Color::Purple,
            Level::DEBUG => Color::Blue,
            Level::INFO => Color::Green,
            Level::WARN => Color::Yellow,
            Level::ERROR => Color::Red,
        };
        ChronoLocal::new("%H:%M:%S%.3f".to_owned()).format_time(&mut writer)?;
        write!(writer, " {pipe} {} {pipe} ", level_color.paint(format!("{:<5}", level.as_str())))?;

        if columns.fields.is_empty() {
            return writeln!(writer, "{}", columns.message);
        }
        writeln!(writer, "{:<MESSAGE_WIDTH$} {pipe} {}", columns.message, columns.fields)
    }
}

/// Message and fields of an event.
#[derive(Default)]
struct Columns {
    /// Message.
    message: String,
    /// Fields as `name=value`, separated by spaces.
    fields: String,
}

impl Visit for Columns {
    /// Stores the message and appends the other fields.
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            self.message = format!("{value:?}");
            return;
        }
        if !self.fields.is_empty() {
            self.fields.push(' ');
        }
        let _ = write!(self.fields, "{}={}", Style::new().bold().paint(field.name()), Color::Magenta.paint(format!("{value:?}")));
    }
}
