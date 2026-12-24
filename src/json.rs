//! Minimal JSON writer for the `--json` output.
//!
//! Everything outside ASCII is written as `\uXXXX`, so `RestorePointManager status --json | ConvertFrom-Json` gives the
//! right text whatever the console code page is.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(&'static str, Json)>),
}

impl Json {
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// The text, or `null` when there is none.
    pub fn optional(value: Option<impl Into<String>>) -> Self {
        value.map_or(Self::Null, Self::text)
    }

    fn write(&self, f: &mut fmt::Formatter<'_>, indent: usize) -> fmt::Result {
        let pad = indent + 2;
        match self {
            Self::Null => f.write_str("null"),
            Self::Bool(value) => write!(f, "{value}"),
            Self::Int(value) => write!(f, "{value}"),
            Self::Text(value) => write_text(f, value),
            Self::List(items) if items.is_empty() => f.write_str("[]"),
            Self::List(items) => {
                f.write_str("[")?;
                for (i, item) in items.iter().enumerate() {
                    write!(f, "{}\n{:pad$}", if i == 0 { "" } else { "," }, "")?;
                    item.write(f, pad)?;
                }
                write!(f, "\n{:indent$}]", "")
            }
            Self::Object(fields) if fields.is_empty() => f.write_str("{}"),
            Self::Object(fields) => {
                f.write_str("{")?;
                for (i, (name, value)) in fields.iter().enumerate() {
                    write!(f, "{}\n{:pad$}", if i == 0 { "" } else { "," }, "")?;
                    write_text(f, name)?;
                    f.write_str(": ")?;
                    value.write(f, pad)?;
                }
                write!(f, "\n{:indent$}}}", "")
            }
        }
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, 0)
    }
}

fn write_text(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    f.write_str("\"")?;
    for c in text.chars() {
        match c {
            '"' => f.write_str("\\\"")?,
            '\\' => f.write_str("\\\\")?,
            '\n' => f.write_str("\\n")?,
            '\r' => f.write_str("\\r")?,
            '\t' => f.write_str("\\t")?,
            ' '..='~' => write!(f, "{c}")?,
            _ => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    write!(f, "\\u{unit:04x}")?;
                }
            }
        }
    }
    f.write_str("\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_nested_values() {
        let value = Json::Object(vec![
            ("name", Json::text("Reuni\u{e3}o \"A\" \u{1f600}\\\n")),
            ("count", Json::Int(-3)),
            ("on", Json::Bool(true)),
            ("none", Json::optional(None::<String>)),
            ("empty", Json::List(vec![])),
            ("items", Json::List(vec![Json::Int(1), Json::Object(vec![])])),
        ]);
        let expected = r#"{
  "name": "Reuni\u00e3o \"A\" \ud83d\ude00\\\n",
  "count": -3,
  "on": true,
  "none": null,
  "empty": [],
  "items": [
    1,
    {}
  ]
}"#;
        assert_eq!(value.to_string(), expected);
    }
}
