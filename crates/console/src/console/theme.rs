//! The console's palette. Messages, prompts, progress, help, listings, and request logs take their
//! colors from these Tailwind shades.

use std::fmt::Display;

use super::color::{Code, Colors};

/// A role in console output. Each role has one Tailwind shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Neutral status, such as `●` messages and 3xx statuses.
    Info,
    /// Completed work, such as `◆` and `◇` markers, `Ran`, and 2xx statuses.
    Success,
    /// Warnings, retries, and 4xx statuses.
    Warning,
    /// Failures and 5xx statuses.
    Error,
    /// Names the reader acts on, such as command names, options, HTTP methods, and the active
    /// prompt.
    Accent,
    /// Supporting detail, such as headers, durations, hints, and answered prompts.
    Muted,
}

impl Tone {
    pub(crate) const fn shade(self) -> &'static str {
        match self {
            Self::Info => "blue-400",
            Self::Success => "emerald-400",
            Self::Warning => "amber-400",
            Self::Error => "rose-400",
            Self::Accent => "sky-300",
            Self::Muted => "zinc-500",
        }
    }

    /// The nearest of the 16 ANSI colors, for terminals without 256 colors.
    const fn ansi(self) -> u8 {
        match self {
            Self::Info => 4,
            Self::Success => 2,
            Self::Warning => 3,
            Self::Error => 1,
            Self::Accent => 6,
            Self::Muted => 8,
        }
    }

    pub(crate) fn code(self, colors: Colors) -> Code {
        match colors {
            Colors::Plain | Colors::Ansi => Code::Ansi(self.ansi()),
            colors => Code::shade(self.shade(), colors),
        }
    }

    /// `text` in this tone, or `text` unchanged when `colors` is plain.
    pub fn paint(self, text: impl Display, colors: Colors) -> String {
        if matches!(colors, Colors::Plain) {
            return text.to_string();
        }
        format!("{}{text}\x1b[0m", self.code(colors).sgr(false))
    }

    /// This tone as a `console` style, for prompts and progress. Without it, the `console` crate
    /// would decide from stdout whether to color text, but prompts and progress write to stderr.
    pub(crate) fn style(self, colors: Colors) -> console::Style {
        let style = console::Style::new().force_styling(colors != Colors::Plain);
        match self.code(colors) {
            Code::Rgb([red, green, blue]) => style.true_color(red, green, blue),
            Code::Indexed(index) | Code::Ansi(index) => style.color256(index),
        }
    }

    /// This tone as a clap style, for help and usage.
    pub(crate) fn clap(self, colors: Colors) -> clap::builder::styling::Style {
        use clap::builder::styling::{Ansi256Color, Color, RgbColor, Style};

        let color = match self.code(colors) {
            Code::Rgb([red, green, blue]) => Color::Rgb(RgbColor(red, green, blue)),
            Code::Indexed(index) | Code::Ansi(index) => Color::Ansi256(Ansi256Color(index)),
        };
        Style::new().fg_color(Some(color))
    }

}

/// A console message's kind, which picks its marker and tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Info,
    Success,
    Step,
    Warning,
    Error,
}

impl Status {
    pub(crate) const fn marker(self) -> &'static str {
        match self {
            Self::Info => "●",
            Self::Success => "◆",
            Self::Step => "◇",
            Self::Warning => "▲",
            Self::Error => "■",
        }
    }

    pub(crate) const fn tone(self) -> Tone {
        match self {
            Self::Info => Tone::Info,
            Self::Success | Self::Step => Tone::Success,
            Self::Warning => Tone::Warning,
            Self::Error => Tone::Error,
        }
    }

    /// This status's marker, in its tone.
    pub(crate) fn paint(self, colors: Colors) -> String {
        self.tone().paint(self.marker(), colors)
    }
}

/// An application type's name for display, without its `app::` prefix, in the way that
/// `route:list` shortens handler names.
pub fn type_label(name: &str) -> &str {
    name.strip_prefix("app::").unwrap_or(name)
}

/// How long something took, as `12.3ms` or `1.25s`, and from a minute up as its two largest whole
/// units without a zero second unit, as `1m 5s`, `3m`, `2h 15m`, or `4d 6h`.
pub fn elapsed(duration: std::time::Duration) -> String {
    if duration < std::time::Duration::from_secs(1) {
        return format!("{:.1}ms", duration.as_secs_f64() * 1000.0);
    }
    if duration < std::time::Duration::from_secs(60) {
        return format!("{:.2}s", duration.as_secs_f64());
    }

    let seconds = duration.as_secs();
    let units = [
        (seconds / 86_400, "d"),
        (seconds / 3_600 % 24, "h"),
        (seconds / 60 % 60, "m"),
        (seconds % 60, "s"),
    ];
    let largest = units
        .iter()
        .position(|(count, _)| *count > 0)
        .expect("the duration is at least a minute");
    let (count, unit) = units[largest];
    match units[largest + 1] {
        (0, _) => format!("{count}{unit}"),
        (next, next_unit) => format!("{count}{unit} {next}{next_unit}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_shows_the_two_largest_units_from_a_minute_up() {
        use std::time::Duration;

        for (duration, expected) in [
            (Duration::from_micros(1_500), "1.5ms"),
            (Duration::from_millis(999), "999.0ms"),
            (Duration::from_millis(1_250), "1.25s"),
            (Duration::from_millis(59_990), "59.99s"),
            (Duration::from_secs(60), "1m"),
            (Duration::from_millis(65_900), "1m 5s"),
            (Duration::from_secs(180), "3m"),
            (Duration::from_secs(3_600 + 59), "1h"),
            (Duration::from_secs(2 * 3_600 + 15 * 60 + 30), "2h 15m"),
            (Duration::from_secs(4 * 86_400 + 6 * 3_600 + 59 * 60), "4d 6h"),
            (Duration::from_secs(3 * 86_400 + 5 * 60), "3d"),
        ] {
            assert_eq!(elapsed(duration), expected, "{duration:?}");
        }
    }

    #[test]
    fn prompt_styles_follow_the_detected_colors_rather_than_stdout() {
        let accent = Tone::Accent.style(Colors::Rgb).apply_to("›").to_string();
        assert_eq!(accent, "\x1b[38;2;116;212;255m›\x1b[0m");

        let plain = Tone::Accent.style(Colors::Plain).apply_to("›").to_string();
        assert_eq!(plain, "›");
    }
}
