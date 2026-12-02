#[path = "interactive/theme.rs"]
mod theme;

use std::fmt::Display;
use std::io;
use std::sync::Arc;

use cliclack::Theme as _;
use comfy_table::{Cell, Table};
use laravel_console_terminal::cliclack;

use crate::console::Suggest;
use crate::console::color::Colors;
use crate::console::theme::Tone;

pub(crate) use self::theme::install;
use self::theme::{ConsoleTheme, template_literal};
pub(crate) use cliclack::{MultiProgress, ProgressBar, multi_progress, progress_bar, spinner};

/// A table cell with `text` in `tone`, or uncolored when `colors` is plain.
pub fn cell(text: impl Display, tone: Tone, colors: Colors) -> Cell {
    Cell::new(text).fg(tone.table(colors))
}

pub(crate) fn enforce_styling(table: &mut Table) {
    table.enforce_styling();
}

pub(crate) fn force_no_tty(table: &mut Table) {
    table.force_no_tty();
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "shares the headless implementation's interface"
)]
pub(crate) fn suggest(values: Vec<String>, input: &str) -> Vec<String> {
    cliclack::Suggest::suggest(&values, input)
}

pub(crate) fn warn(text: String) -> io::Result<()> {
    cliclack::log::warning(text)
}

pub(crate) fn restart(bar: &ProgressBar, length: Option<u64>, hint: &str, message: &str) {
    bar.clone().with_template(&template(length, hint)).start(message);
}

fn template(length: Option<u64>, hint: &str) -> String {
    let mut template = match length {
        Some(_) => ConsoleTheme.default_progress_template(),
        None => ConsoleTheme.default_spinner_template(),
    };

    if !hint.is_empty() {
        let hint = console::Style::new()
            .dim()
            .force_styling(Colors::stderr() != Colors::Plain)
            .apply_to(hint)
            .to_string();
        let hint = template_literal(&hint);
        let hint = hint
            .lines()
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        template.push('\n');
        template.push_str(&hint);
    }

    template
}

pub(crate) fn text(
    question: &str,
    default: Option<&String>,
    multiline: bool,
    placeholder: Option<&str>,
    suggestions: Option<Arc<dyn Suggest>>,
    validator: impl Fn(&String) -> Result<(), String> + 'static,
) -> io::Result<String> {
    let mut prompt = cliclack::input(question).required(false).validate(validator);

    if multiline {
        prompt = prompt.multiline();
    }

    if let Some(default) = default {
        prompt = prompt.default_input(default);
    }

    if let Some(placeholder) = placeholder {
        prompt = prompt.placeholder(placeholder);
    }

    if let Some(suggestions) = suggestions {
        prompt = prompt.autocomplete(move |input: &str| suggestions.suggest(input));
    }

    prompt.interact::<String>()
}

pub(crate) fn password(
    question: &str,
    validator: impl Fn(&String) -> Result<(), String> + 'static,
) -> io::Result<String> {
    cliclack::password(question)
        .mask('▪')
        .allow_empty()
        .validate(validator)
        .interact()
}

pub(crate) fn confirm(question: &str, default: Option<bool>) -> io::Result<bool> {
    let mut prompt = cliclack::confirm(question);

    if let Some(default) = default {
        prompt = prompt.initial_value(default);
    }

    prompt.interact()
}

pub(crate) fn select<'a, T: Clone + Eq + Send + 'static>(
    question: &str,
    searchable: bool,
    items: impl Iterator<Item = (T, &'a str, &'a str)>,
    default: Option<&T>,
) -> io::Result<T> {
    let mut prompt = cliclack::select(question).max_rows(menu_height());
    if searchable {
        prompt = prompt.filter_mode();
    }
    for (value, label, hint) in items {
        prompt = prompt.item(value, label, hint);
    }
    if let Some(default) = default {
        prompt = prompt.initial_value(default.clone());
    }
    prompt.interact()
}

pub(crate) fn multiselect<'a, T: Clone + Eq + Send + 'static>(
    question: &str,
    searchable: bool,
    required: bool,
    items: impl Iterator<Item = (T, &'a str, &'a str)>,
    default: Option<&Vec<T>>,
) -> io::Result<Vec<T>> {
    let mut prompt = cliclack::multiselect(question)
        .max_rows(menu_height())
        .required(required);
    if searchable {
        prompt = prompt.filter_mode();
    }
    for (value, label, hint) in items {
        prompt = prompt.item(value, label, hint);
    }
    if let Some(default) = default {
        prompt = prompt.initial_values(default.clone());
    }
    prompt.interact()
}

fn menu_height() -> usize {
    usize::from(console::Term::stderr().size().0.saturating_sub(4).max(1))
}
