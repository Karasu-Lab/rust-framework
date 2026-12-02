use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use tracing_subscriber::fmt::MakeWriter;

pub type InitError = io::Error;

#[derive(Debug)]
pub struct Guard;

#[derive(Clone)]
pub struct Writer(Arc<Mutex<Box<dyn Write + Send>>>);

impl Write for Writer {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).flush()
    }
}

impl<'a> MakeWriter<'a> for Writer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

pub fn non_blocking<W: Write + Send + 'static>(writer: W) -> (Writer, Guard) {
    (Writer(Arc::new(Mutex::new(Box::new(writer)))), Guard)
}

pub fn daily(_path: &Path, _days: usize) -> Result<impl Write + Send + 'static, InitError> {
    Err::<io::Sink, _>(io::ErrorKind::Unsupported.into())
}
