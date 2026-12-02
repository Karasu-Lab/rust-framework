use std::io::Write;
use std::path::Path;

use tracing_appender::rolling::{Builder, Rotation};

pub use tracing_appender::non_blocking::{NonBlocking as Writer, WorkerGuard as Guard};
pub use tracing_appender::rolling::InitError;

pub fn non_blocking<W: Write + Send + 'static>(writer: W) -> (Writer, Guard) {
    tracing_appender::non_blocking(writer)
}

pub fn daily(path: &Path, days: usize) -> Result<impl Write + Send + 'static, InitError> {
    Builder::new()
        .rotation(Rotation::DAILY)
        .filename_prefix("laravel")
        .filename_suffix("log")
        .max_log_files(days)
        .build(path)
}
