use std::fmt::Display;
use std::io;
use std::sync::Arc;

use comfy_table::{Cell, Table};

use crate::console::Suggest;
use crate::console::color::Colors;
use crate::console::theme::Tone;

#[derive(Clone)]
pub(crate) enum ProgressBar {}

pub(crate) enum MultiProgress {}

impl ProgressBar {
    pub(crate) fn start(&self, _message: impl Display) {
        match *self {}
    }

    pub(crate) fn stop(&self, _message: impl Display) {
        match *self {}
    }

    pub(crate) fn cancel(&self, _message: impl Display) {
        match *self {}
    }

    pub(crate) fn error(&self, _message: impl Display) {
        match *self {}
    }

    pub(crate) fn set_position(&self, _position: u64) {
        match *self {}
    }
}

impl MultiProgress {
    pub(crate) fn add(&self, _bar: ProgressBar) -> ProgressBar {
        match *self {}
    }

    pub(crate) fn stop(&self) {
        match *self {}
    }

    pub(crate) fn cancel(&self) {
        match *self {}
    }
}

pub(crate) fn spinner() -> ProgressBar {
    unreachable!("the console has no terminal display without the `interactive` feature")
}

pub(crate) fn progress_bar(_length: u64) -> ProgressBar {
    unreachable!("the console has no terminal display without the `interactive` feature")
}

pub(crate) fn multi_progress(_message: impl Display) -> MultiProgress {
    unreachable!("the console has no terminal display without the `interactive` feature")
}

/// A table cell with `text`, uncolored because the table has no terminal styling.
pub fn cell(text: impl Display, _tone: Tone, _colors: Colors) -> Cell {
    Cell::new(text)
}

pub(crate) fn enforce_styling(_table: &mut Table) {}

pub(crate) fn force_no_tty(_table: &mut Table) {}

pub(crate) fn install() {}

pub(crate) fn suggest(values: Vec<String>, input: &str) -> Vec<String> {
    values.into_iter().filter(|value| value.starts_with(input)).collect()
}

pub(crate) fn warn(_text: String) -> io::Result<()> {
    Ok(())
}

pub(crate) fn restart(bar: &ProgressBar, _length: Option<u64>, _hint: &str, _message: &str) {
    match *bar {}
}

fn unsupported<T>() -> io::Result<T> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(crate) fn text(
    _question: &str,
    _default: Option<&String>,
    _multiline: bool,
    _placeholder: Option<&str>,
    _suggestions: Option<Arc<dyn Suggest>>,
    _validator: impl Fn(&String) -> Result<(), String> + 'static,
) -> io::Result<String> {
    unsupported()
}

pub(crate) fn password(
    _question: &str,
    _validator: impl Fn(&String) -> Result<(), String> + 'static,
) -> io::Result<String> {
    unsupported()
}

pub(crate) fn confirm(_question: &str, _default: Option<bool>) -> io::Result<bool> {
    unsupported()
}

pub(crate) fn select<'a, T: Clone + Eq + Send + 'static>(
    _question: &str,
    _searchable: bool,
    _items: impl Iterator<Item = (T, &'a str, &'a str)>,
    _default: Option<&T>,
) -> io::Result<T> {
    unsupported()
}

pub(crate) fn multiselect<'a, T: Clone + Eq + Send + 'static>(
    _question: &str,
    _searchable: bool,
    _required: bool,
    _items: impl Iterator<Item = (T, &'a str, &'a str)>,
    _default: Option<&Vec<T>>,
) -> io::Result<Vec<T>> {
    unsupported()
}
