//! The name (description) of the restore point.

use crate::clock::Civil;
use crate::dotnet;

pub const DEFAULT_TEMPLATE: &str = "Intune - {DATE} {TIME}";

/// Longest name, in UTF-16 units. Windows accepts 255; the margin keeps the name readable in System Restore.
pub const MAX_LENGTH: usize = 200;

#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub template: &'a str,
    pub date_format: &'a str,
    pub time_format: &'a str,
    pub now: Civil,
    /// Distance from UTC in minutes, for formats that show it.
    pub offset: i64,
    pub computer: &'a str,
    /// Windows build, `26100.4061`.
    pub build: &'a str,
    /// Identifier of an on-demand request, added at the end between brackets.
    pub request: Option<&'a str>,
}

/// Fills in the template: `{DATE}`/`{DATA}`, `{TIME}`/`{HORA}`, `{COMPUTER}`/`{COMPUTADOR}` and `{BUILD}`, in any case.
/// Date and time are added at the end when the template has neither, so every name is unique.
pub fn resolve(input: &Input<'_>) -> String {
    let format = |pattern: &str, default: &str| {
        dotnet::format(pattern, input.now, input.offset)
            .or_else(|_| dotnet::format(default, input.now, input.offset))
            .unwrap_or_default()
    };
    let date = format(input.date_format, "yyyy-MM-dd");
    let time = format(input.time_format, "HH:mm");

    let template = if input.template.trim().is_empty() { DEFAULT_TEMPLATE } else { input.template };
    let mut name = String::with_capacity(template.len() + 32);
    let mut stamped = false;
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        name.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find('}').map_or(rest.len(), |end| end + 1);
        let value = match rest[..end].to_ascii_uppercase().as_str() {
            "{DATE}" | "{DATA}" => {
                stamped = true;
                date.as_str()
            }
            "{TIME}" | "{HORA}" => {
                stamped = true;
                time.as_str()
            }
            "{COMPUTER}" | "{COMPUTADOR}" => input.computer,
            "{BUILD}" => input.build,
            _ => {
                // Not a placeholder: keep the brace and look again right after it.
                name.push('{');
                rest = &rest[1..];
                continue;
            }
        };
        name.push_str(value);
        rest = &rest[end..];
    }
    name.push_str(rest);
    if !stamped {
        name.push_str(&format!(" {date} {time}"));
    }

    let mut name = clean(&name);
    if name.is_empty() {
        name = clean(&format!("Intune - {date} {time}"));
    }
    match input.request.map(clean).filter(|id| !id.is_empty()) {
        Some(id) => {
            let suffix = format!(" [{}]", cut(&id, 64));
            format!("{}{suffix}", cut(&name, MAX_LENGTH - suffix.encode_utf16().count()))
        }
        None => cut(&name, MAX_LENGTH).to_owned(),
    }
}

/// The on-demand identifiers that may be at the end of a name. More than one when there are other brackets in it.
pub fn requests(name: &str) -> impl Iterator<Item = &str> {
    let inner = name.strip_suffix(']').unwrap_or_default();
    inner.match_indices(" [").map(move |(at, bracket)| &inner[at + bracket.len()..])
}

/// The Windows builds that may be in a name.
pub fn builds(name: &str) -> impl Iterator<Item = &str> {
    name.split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|word| word.trim_matches('.'))
        .filter(|word| word.split_once('.').is_some_and(|(build, update)| build.len() >= 5 && !update.contains('.')))
}

/// Removes invisible characters and repeated spaces.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space: Option<char> = None;
    for c in text.chars() {
        if c.is_whitespace() {
            // One space of any kind is kept as it is; two or more become a plain space.
            space = Some(if space.is_some() || c.is_control() { ' ' } else { c });
        } else if !c.is_control() && !is_format_character(c) {
            if let Some(space) = space.take().filter(|_| !out.is_empty()) {
                out.push(space);
            }
            out.push(c);
        }
    }
    out
}

/// Unicode category Cf: invisible characters such as zero-width joiners and bidirectional controls.
fn is_format_character(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}' | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}'
        | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{110bd}' | '\u{110cd}'
        | '\u{13430}'..='\u{1343f}' | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0001}'
        | '\u{e0020}'..='\u{e007f}')
}

/// The longest start of `text` with at most `limit` UTF-16 units, without trailing spaces.
fn cut(text: &str, limit: usize) -> &str {
    let mut units = 0;
    for (index, c) in text.char_indices() {
        units += c.len_utf16();
        if units > limit {
            return text[..index].trim_end();
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(template: &str) -> String {
        resolve(&input(template))
    }

    fn input(template: &str) -> Input<'_> {
        Input {
            template,
            date_format: "yyyy-MM-dd",
            time_format: "HH:mm",
            now: Civil::new(2026, 12, 12, 14, 30, 0),
            offset: -180,
            computer: "PC-01",
            build: "26100.4061",
            request: None,
        }
    }

    #[test]
    fn placeholders() {
        for (template, expected) in [
            ("Intune - {DATE} {TIME}", "Intune - 2026-12-12 14:30"),
            ("Backup {data} {Hora}", "Backup 2026-12-12 14:30"),
            ("{COMPUTER} {DATE}", "PC-01 2026-12-12"),
            ("{computador}: {TIME}", "PC-01: 14:30"),
            ("Windows {BUILD} {DATE}", "Windows 26100.4061 2026-12-12"),
            ("No stamp", "No stamp 2026-12-12 14:30"),
            ("Only {COMPUTER}", "Only PC-01 2026-12-12 14:30"),
            ("", "Intune - 2026-12-12 14:30"),
            ("   ", "Intune - 2026-12-12 14:30"),
            ("{UNKNOWN} {DATE}", "{UNKNOWN} 2026-12-12"),
            ("{{DATE}} {", "{2026-12-12} {"),
            ("{DATE", "{DATE 2026-12-12 14:30"),
            ("$1 $& {DATE}", "$1 $& 2026-12-12"),
        ] {
            assert_eq!(name(template), expected, "{template:?}");
        }
    }

    #[test]
    fn custom_formats() {
        let input = Input { date_format: "dd/MM/yyyy", time_format: "HH'h'mm", ..input("{DATE} {TIME}") };
        assert_eq!(resolve(&input), "12/12/2026 14h30");
    }

    #[test]
    fn invisible_characters_and_spaces() {
        assert_eq!(name("  A\u{200b}\u{202e}B \t  C\r\n{DATE}  "), "AB C 2026-12-12");
        assert_eq!(name("A\u{a0}B {DATE}"), "A\u{a0}B 2026-12-12");
        assert_eq!(name("Reuni\u{e3}o \u{1f600} {DATE}"), "Reuni\u{e3}o \u{1f600} 2026-12-12");
    }

    #[test]
    fn long_names_are_cut_at_a_character() {
        let long = name(&format!("{{DATE}} {}", "\u{1f600}".repeat(200)));
        let units = long.encode_utf16().count();
        assert!((199..=200).contains(&units), "{units}");
        assert!(long.ends_with('\u{1f600}'));
    }

    #[test]
    fn on_demand_identifiers_are_found_in_a_name() {
        let found = |name: &'static str| requests(name).collect::<Vec<_>>();
        assert_eq!(found("Intune - 12:00 [CHG-1042]"), ["CHG-1042"]);
        assert_eq!(found("PC [Lab] 12:00 [CHG [1042]]"), ["Lab] 12:00 [CHG [1042]", "CHG [1042]", "1042]"]);
        for name in ["Intune - 12:00", "Intune [Lab] 12:00", "Intune[1]", "]", ""] {
            assert!(found(name).is_empty(), "{name}");
        }
    }

    #[test]
    fn windows_builds_are_found_in_a_name() {
        let found = |name: &'static str| builds(name).collect::<Vec<_>>();
        assert_eq!(found("PC-01 26100.4061 2026-12-12 14:30"), ["26100.4061"]);
        assert_eq!(found("Build 22631.1. From v26100.4061 to 26200.10251"), ["22631.1", "26100.4061", "26200.10251"]);
        for name in ["24.12.2026 14.30", "26100", "26100.", "10.0.26100.4061", "20261212.14.30", "...", ""] {
            assert!(found(name).is_empty(), "{name}");
        }
    }

    #[test]
    fn on_demand_identifier_is_always_kept() {
        let request = Input { request: Some("CHG-1042"), ..input("Intune - {DATE} {TIME}") };
        assert_eq!(resolve(&request), "Intune - 2026-12-12 14:30 [CHG-1042]");
        let template = "x".repeat(300);
        let request = Input { request: Some("CHG-1042"), ..input(&template) };
        let long = resolve(&request);
        assert_eq!(long.encode_utf16().count(), MAX_LENGTH);
        assert!(long.ends_with(" [CHG-1042]"));
    }
}
