//! .NET custom and standard date and time format strings with the invariant culture.
//!
//! Version 1 of the engine formatted names with `DateTime.ToString(format, InvariantCulture)` in Windows PowerShell.
//! Profiles keep those format strings, so this module reproduces the .NET Framework rules exactly. The unit tests
//! compare it with thousands of results produced by .NET itself (`tests/data/dotnet-formats.tsv`).

use crate::clock::{Civil, TICKS_PER_MINUTE, format_offset};
use std::fmt::Write;

pub const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The format string is not valid (.NET throws `FormatException`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatError;

/// Formats a local date-time. `offset` is its distance from UTC in minutes.
pub fn format(pattern: &str, when: Civil, offset: i64) -> Result<String, FormatError> {
    let chars: Vec<char> = pattern.chars().collect();
    match chars.as_slice() {
        [] => format("G", when, offset),
        [standard] => match standard_pattern(*standard) {
            Some(custom) if *standard == 'U' => {
                let utc = Civil::from_ticks(when.as_ticks() - offset * TICKS_PER_MINUTE);
                format(custom, utc, 0)
            }
            Some(custom) => format(custom, when, offset),
            None => Err(FormatError),
        },
        _ => {
            let mut out = String::with_capacity(pattern.len() + 8);
            format_custom(&chars, when, offset, &mut out)?;
            Ok(out)
        }
    }
}

/// Single-character formats expand to these patterns in the invariant culture.
fn standard_pattern(c: char) -> Option<&'static str> {
    Some(match c {
        'd' => "MM/dd/yyyy",
        'D' => "dddd, dd MMMM yyyy",
        'f' => "dddd, dd MMMM yyyy HH:mm",
        'F' | 'U' => "dddd, dd MMMM yyyy HH:mm:ss",
        'g' => "MM/dd/yyyy HH:mm",
        'G' => "MM/dd/yyyy HH:mm:ss",
        'm' | 'M' => "MMMM dd",
        'o' | 'O' => "yyyy-MM-ddTHH:mm:ss.fffffffK",
        'r' | 'R' => "ddd, dd MMM yyyy HH:mm:ss 'GMT'",
        's' => "yyyy-MM-ddTHH:mm:ss",
        't' => "HH:mm",
        'T' => "HH:mm:ss",
        'u' => "yyyy-MM-dd HH:mm:ss'Z'",
        'y' | 'Y' => "yyyy MMMM",
        _ => return None,
    })
}

fn format_custom(chars: &[char], when: Civil, offset: i64, out: &mut String) -> Result<(), FormatError> {
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let run = chars[i..].iter().take_while(|x| **x == c).count();
        let mut used = run;
        match c {
            'd' if run <= 2 => two_digits(out, when.day, run),
            'd' => out.push_str(name(DAYS[when.weekday() as usize], run)),
            'M' if run <= 2 => two_digits(out, when.month, run),
            'M' => out.push_str(name(MONTHS[when.month as usize - 1], run)),
            'y' if run <= 2 => two_digits(out, when.year as u32 % 100, run),
            'y' => push(out, format_args!("{:0run$}", when.year)),
            'H' => two_digits(out, when.hour, run),
            'h' => two_digits(out, (when.hour + 11) % 12 + 1, run),
            'm' => two_digits(out, when.minute, run),
            's' => two_digits(out, when.second, run),
            'f' | 'F' => fraction(out, when.fraction, run, c == 'F')?,
            't' => out.push_str(match (when.hour < 12, run) {
                (true, 1) => "A",
                (true, _) => "AM",
                (false, 1) => "P",
                (false, _) => "PM",
            }),
            'z' => {
                let hours = offset.abs() / 60;
                out.push(if offset < 0 { '-' } else { '+' });
                match run {
                    1 => push(out, format_args!("{hours}")),
                    2 => push(out, format_args!("{hours:02}")),
                    _ => push(out, format_args!("{hours:02}:{:02}", offset.abs() % 60)),
                }
            }
            'g' => out.push_str("A.D."),
            'K' => {
                used = 1;
                out.push_str(&format_offset(offset));
            }
            '\'' | '"' => used = quoted(&chars[i..], out)?,
            '%' => match chars.get(i + 1) {
                Some(next) if *next != '%' => {
                    used = 2;
                    format_custom(std::slice::from_ref(next), when, offset, out)?;
                }
                _ => return Err(FormatError),
            },
            '\\' => {
                used = 2;
                out.push(*chars.get(i + 1).ok_or(FormatError)?);
            }
            _ => {
                used = 1;
                out.push(c);
            }
        }
        i += used;
    }
    Ok(())
}

fn push(out: &mut String, args: std::fmt::Arguments<'_>) {
    // Writing to a String cannot fail.
    let _ = out.write_fmt(args);
}

/// .NET never pads these fields to more than two digits, whatever the run length.
fn two_digits(out: &mut String, value: u32, run: usize) {
    if run == 1 {
        push(out, format_args!("{value}"));
    } else {
        push(out, format_args!("{value:02}"));
    }
}

/// Three letters give the abbreviated English name, four or more the full one.
fn name(full: &'static str, run: usize) -> &'static str {
    if run == 3 { &full[..3] } else { full }
}

fn fraction(out: &mut String, ticks: u32, run: usize, trim: bool) -> Result<(), FormatError> {
    if run > 7 {
        return Err(FormatError);
    }
    let value = ticks / 10u32.pow(7 - run as u32);
    if !trim {
        push(out, format_args!("{value:0run$}"));
        return Ok(());
    }
    let digits = format!("{value:0run$}");
    let digits = digits.trim_end_matches('0');
    if digits.is_empty() {
        // "ss.FFF" with no fraction drops the decimal point too.
        if out.ends_with('.') {
            out.pop();
        }
    } else {
        out.push_str(digits);
    }
    Ok(())
}

/// Copies a quoted literal and returns how many characters it used.
fn quoted(chars: &[char], out: &mut String) -> Result<usize, FormatError> {
    let quote = chars[0];
    let mut i = 1;
    while let Some(&c) = chars.get(i) {
        i += 1;
        if c == quote {
            return Ok(i);
        }
        if c == '\\' {
            out.push(*chars.get(i).ok_or(FormatError)?);
            i += 1;
        } else {
            out.push(c);
        }
    }
    Err(FormatError)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::{FixedZone, Zone, parse_iso};

    #[test]
    fn documented_examples() {
        let when = Civil::new(2026, 12, 12, 14, 5, 7);
        for (pattern, expected) in [
            ("yyyy-MM-dd", "2026-12-12"),
            ("dd/MM/yyyy", "12/12/2026"),
            ("dd-MM-yy", "12-12-26"),
            ("HH:mm", "14:05"),
            ("HH'h'mm", "14h05"),
            ("hh:mm tt", "02:05 PM"),
            ("ddd dd MMM", "Sat 12 Dec"),
            ("%d", "12"),
        ] {
            assert_eq!(format(pattern, when, -180).as_deref(), Ok(expected), "{pattern}");
        }
        for bad in ["%", "%%", "'open", "x", "ffffffff", "dd\\"] {
            assert_eq!(format(bad, when, -180), Err(FormatError), "{bad}");
        }
    }

    /// Lines of: local ISO time with offset, TAB, format, TAB, result ("!" = FormatException). Backslash, tab and
    /// line breaks are escaped. Produced by tools/make-dotnet-formats.ps1 on Windows PowerShell 5.1.
    #[test]
    fn identical_to_dotnet() {
        let data = include_str!("../tests/data/dotnet-formats.tsv");
        let mut checked = 0;
        let mut errors = Vec::new();
        for line in data.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            let fields: Vec<&str> = line.split('\t').collect();
            let [stamp, pattern, expected] = fields[..] else { panic!("bad line: {line}") };
            let utc = parse_iso(stamp, &FixedZone(0)).unwrap();
            let offset = i64::from(stamp.as_bytes()[27] == b'+') * 2 - 1;
            let offset = offset * (stamp[28..30].parse::<i64>().unwrap() * 60 + stamp[31..33].parse::<i64>().unwrap());
            let when = FixedZone(offset).to_local(utc);
            let actual = format(pattern, when, offset).unwrap_or_else(|_| "!".into());
            if actual != expected {
                errors.push(format!("{stamp} {pattern:?}: .NET {expected:?}, engine {actual:?}"));
            }
            checked += 1;
        }
        assert!(checked > 2000, "only {checked} cases");
        assert!(
            errors.is_empty(),
            "{} of {checked} differ:\n{}",
            errors.len(),
            errors[..errors.len().min(20)].join("\n")
        );
    }
}
