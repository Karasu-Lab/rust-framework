use laravel_console_terminal::cliclack;
use std::fmt::Write;

use crate::console::color::{Code, Colors};
use crate::console::theme::{Status, Tone};

impl Tone {
    /// This tone as a table cell color, for listings.
    pub(crate) fn table(self, colors: Colors) -> comfy_table::Color {
        match self.code(colors) {
            Code::Rgb([r, g, b]) => comfy_table::Color::Rgb { r, g, b },
            Code::Indexed(index) | Code::Ansi(index) => comfy_table::Color::AnsiValue(index),
        }
    }
}

/// The prompt and progress presentation, installed once for terminal consoles.
///
/// Questions start with `›`, which is sky while active, zinc once answered, amber while invalid,
/// and rose when cancelled. Answers and choices are indented two spaces, without rails, so prompts line up
/// with message continuations. Finished progress uses the message markers.
pub(crate) struct ConsoleTheme;

pub(crate) fn install() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| cliclack::set_theme(ConsoleTheme));
}

fn style(tone: Tone) -> console::Style {
    tone.style(Colors::stderr())
}

/// Uncolored text that keeps attributes such as dim and reverse while stderr shows colors.
/// `console::Style::new()` follows stdout instead, which loses them when only stdout is redirected.
fn plain() -> console::Style {
    console::Style::new().force_styling(Colors::stderr() != Colors::Plain)
}

/// An `indicatif` template style suffix, such as `.#7dd3fc`, or nothing for plain output.
fn template_style(tone: Tone) -> String {
    match Colors::stderr() {
        Colors::Plain => String::new(),
        colors => match tone.code(colors) {
            Code::Rgb([red, green, blue]) => format!(".#{red:02x}{green:02x}{blue:02x}"),
            Code::Indexed(index) | Code::Ansi(index) => format!(".{index}"),
        },
    }
}

/// Escape braces so indicatif prints the text as written instead of reading template fields.
pub(crate) fn template_literal(text: &str) -> String {
    text.replace('{', "{{").replace('}', "}}")
}

fn indented(text: &str, style: &console::Style) -> String {
    let mut text = text.to_owned();
    if text.ends_with('\n') {
        text.push('\n');
    }
    text.lines().fold(String::new(), |mut output, line| {
        let _ = writeln!(output, "  {}", style.apply_to(line));
        output
    })
}

impl ConsoleTheme {
    fn marker(tone: Tone, marker: &str) -> String {
        style(tone).apply_to(marker).to_string()
    }

    fn status(status: Status) -> String {
        Self::marker(status.tone(), status.marker())
    }
}

impl cliclack::Theme for ConsoleTheme {
    fn bar_color(&self, state: &cliclack::ThemeState) -> console::Style {
        use cliclack::ThemeState;

        style(match state {
            ThemeState::Active => Tone::Accent,
            ThemeState::Submit => Tone::Muted,
            ThemeState::Error(_) => Tone::Warning,
            ThemeState::Cancel => Tone::Error,
        })
    }

    fn state_symbol(&self, state: &cliclack::ThemeState) -> String {
        self.bar_color(state).apply_to("›").to_string()
    }

    fn radio_symbol(&self, state: &cliclack::ThemeState, selected: bool) -> String {
        match state {
            cliclack::ThemeState::Active if selected => Self::marker(Tone::Accent, "●"),
            cliclack::ThemeState::Active => Self::marker(Tone::Muted, "○"),
            _ => String::new(),
        }
    }

    fn checkbox_symbol(&self, state: &cliclack::ThemeState, selected: bool, active: bool) -> String {
        match state {
            cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => match (selected, active) {
                (true, _) => Self::marker(Tone::Accent, "◼"),
                (false, true) => Self::marker(Tone::Accent, "◻"),
                (false, false) => Self::marker(Tone::Muted, "◻"),
            },
            _ => String::new(),
        }
    }

    fn warning_symbol(&self) -> String {
        Self::status(Status::Warning)
    }

    fn error_symbol(&self) -> String {
        Self::status(Status::Error)
    }

    fn active_symbol(&self) -> String {
        Self::status(Status::Success)
    }

    fn format_header(&self, state: &cliclack::ThemeState, prompt: &str) -> String {
        prompt
            .lines()
            .enumerate()
            .map(|(index, line)| match index {
                0 => format!("{} {line}\n", self.state_symbol(state)),
                _ => format!("  {line}\n"),
            })
            .collect()
    }

    fn format_footer_with_message(&self, state: &cliclack::ThemeState, message: &str) -> String {
        match state {
            cliclack::ThemeState::Active if !message.is_empty() => {
                format!("  {}\n", style(Tone::Muted).apply_to(message))
            }
            cliclack::ThemeState::Error(error) if !error.is_empty() => {
                format!("  {} {error}\n", self.warning_symbol())
            }
            _ => String::new(),
        }
    }

    fn format_scroll_indicator(&self, _state: &cliclack::ThemeState, has_above: bool, has_below: bool) -> String {
        if !has_above && !has_below {
            return String::new();
        }
        let arrow = |arrow, more| style(if more { Tone::Accent } else { Tone::Muted }).apply_to(arrow);
        format!("{}{}", arrow("↑", has_above), arrow("↓", has_below))
    }

    fn checkbox_style(&self, state: &cliclack::ThemeState, selected: bool, active: bool) -> console::Style {
        match state {
            cliclack::ThemeState::Cancel if selected => plain().dim().strikethrough(),
            cliclack::ThemeState::Submit if selected => plain().dim(),
            _ if !active => plain().dim(),
            _ => plain(),
        }
    }

    fn input_style(&self, state: &cliclack::ThemeState) -> console::Style {
        match state {
            cliclack::ThemeState::Cancel => plain().dim().strikethrough(),
            cliclack::ThemeState::Submit => plain().dim(),
            _ => plain(),
        }
    }

    fn placeholder_style(&self, state: &cliclack::ThemeState) -> console::Style {
        match state {
            cliclack::ThemeState::Cancel => plain().hidden(),
            _ => plain().dim(),
        }
    }

    fn cursor_with_style(&self, cursor: &cliclack::StringCursor, style: &console::Style) -> String {
        let (left, cursor, right) = cursor.split();
        format!(
            "{}{}{}",
            style.apply_to(left),
            plain().reverse().apply_to(cursor),
            style.apply_to(right)
        )
    }

    fn format_input(&self, state: &cliclack::ThemeState, cursor: &cliclack::StringCursor) -> String {
        let input_style = self.input_style(state);
        match state {
            cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => {
                indented(&self.cursor_with_style(cursor, &input_style), &console::Style::new())
            }
            _ => indented(&cursor.to_string(), &input_style),
        }
    }

    fn format_placeholder(&self, state: &cliclack::ThemeState, cursor: &cliclack::StringCursor) -> String {
        let placeholder_style = self.placeholder_style(state);
        match state {
            cliclack::ThemeState::Active | cliclack::ThemeState::Error(_) => indented(
                &self.cursor_with_style(cursor, &placeholder_style),
                &console::Style::new(),
            ),
            cliclack::ThemeState::Cancel => String::new(),
            cliclack::ThemeState::Submit => indented(&cursor.to_string(), &placeholder_style),
        }
    }

    fn format_select_item(&self, state: &cliclack::ThemeState, selected: bool, label: &str, hint: &str) -> String {
        match state {
            cliclack::ThemeState::Cancel | cliclack::ThemeState::Submit if !selected => String::new(),
            _ => format!("  {}\n", self.radio_item(state, selected, label, hint).trim_end()),
        }
    }

    fn format_multiselect_item(
        &self,
        state: &cliclack::ThemeState,
        selected: bool,
        active: bool,
        label: &str,
        hint: &str,
    ) -> String {
        match state {
            cliclack::ThemeState::Cancel | cliclack::ThemeState::Submit if !selected => String::new(),
            _ => format!(
                "  {}\n",
                self.checkbox_item(state, selected, active, label, hint).trim_end()
            ),
        }
    }

    fn format_autocomplete_item(&self, _state: &cliclack::ThemeState, active: bool, label: &str) -> String {
        format!("  {}\n", self.simple_item(&cliclack::ThemeState::Submit, active, label))
    }

    fn format_confirm(&self, state: &cliclack::ThemeState, confirm: bool) -> String {
        let yes = self.radio_item(state, confirm, "Yes", "");
        let no = self.radio_item(state, !confirm, "No", "");
        let divider = match state {
            cliclack::ThemeState::Active => style(Tone::Muted).apply_to(" / ").to_string(),
            _ => String::new(),
        };
        format!(
            "  {}\n",
            format!("{}{divider}{}", yes.trim_end(), no.trim_end()).trim_end()
        )
    }

    fn default_progress_template(&self) -> String {
        format!(
            "{{msg}}  {{bar:24{}/{}}}  {{pos}}/{{len}}",
            template_style(Tone::Accent),
            template_style(Tone::Muted).trim_start_matches('.'),
        )
    }

    fn progress_chars(&self) -> String {
        "━━".to_owned()
    }

    fn format_progress_message(&self, text: &str) -> String {
        text.replace('\n', "\n  ")
    }

    fn format_progress_start(&self, template: &str, grouped: bool, _last: bool) -> String {
        let indent = if grouped { "  " } else { "" };
        format!("{indent}{{spinner:{}}} {template}", template_style(Tone::Accent))
    }

    fn format_progress_with_state(
        &self,
        message: &str,
        grouped: bool,
        last: bool,
        state: &cliclack::ThemeState,
    ) -> String {
        use cliclack::ThemeState;

        let marker = match state {
            ThemeState::Active => String::new(),
            ThemeState::Submit => format!("{} ", self.active_symbol()),
            ThemeState::Cancel if !grouped => format!("{} ", self.warning_symbol()),
            ThemeState::Error(_) if !grouped => format!("{} ", self.error_symbol()),
            ThemeState::Cancel | ThemeState::Error(_) => String::new(),
        };
        let indent = if grouped { "  " } else { "" };
        let hanging = if marker.is_empty() { "" } else { "  " };
        let message = message.replace('\n', &format!("\n{indent}{hanging}"));
        // Until its group ends, a finished child is redrawn with this line as its indicatif template...
        let message = match state {
            ThemeState::Active => template_literal(&message),
            _ => message,
        };
        let footer = if grouped && last {
            self.format_footer(state)
        } else {
            String::new()
        };
        let footer = footer.trim_end();
        match (message.is_empty(), footer.is_empty()) {
            (true, _) => footer.to_owned(),
            (false, true) => format!("{indent}{marker}{message}"),
            (false, false) => format!("{indent}{marker}{message}\n{footer}"),
        }
    }

    fn format_log_with_spacing(&self, text: &str, symbol: &str, _spacing: bool) -> String {
        text.lines()
            .enumerate()
            .map(|(index, line)| match index {
                0 => format!("{symbol} {line}\n"),
                _ => format!("  {line}\n"),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use cliclack::{Theme, ThemeState};

    use super::*;

    #[test]
    fn a_finished_group_child_keeps_the_braces_in_its_message() {
        let running = ConsoleTheme.format_progress_start("{msg}", true, false);
        assert!(running.starts_with("  {spinner"), "{running}");
        assert!(running.ends_with("} {msg}"), "{running}");

        let waiting = ConsoleTheme.format_progress_with_state("Saved {name}.", true, false, &ThemeState::Active);
        assert_eq!(waiting, "  Saved {{name}}.");

        let closed = ConsoleTheme.format_progress_with_state("Saved {name}.", true, false, &ThemeState::Cancel);
        assert_eq!(closed, "  Saved {name}.");
    }

    #[test]
    fn a_finish_message_indents_its_later_lines_under_the_first() {
        let marked = ConsoleTheme.format_progress_with_state(
            "Deployed.\nhttps://example.com",
            false,
            false,
            &ThemeState::Submit,
        );
        assert!(marked.ends_with(" Deployed.\n  https://example.com"), "{marked:?}");

        let grouped =
            ConsoleTheme.format_progress_with_state("Deployed.\nhttps://example.com", true, false, &ThemeState::Submit);
        assert!(grouped.ends_with(" Deployed.\n    https://example.com"), "{grouped:?}");

        let unmarked =
            ConsoleTheme.format_progress_with_state("Stopped.\nTry again.", true, false, &ThemeState::Cancel);
        assert_eq!(unmarked, "  Stopped.\n  Try again.");
    }
}
