//! Checks the ADMX and ADML files against the engine and against version 1.0.

use roxmltree::{Document, Node};
use rpm_core::policy::{NUMBERS, POLICY_KEY, TEXTS};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const MAIN: &str = "RestorePointManager";
const EXTRAS: &str = "extras/RestorePointManagerExtras";
const LANGUAGES: [&str; 2] = ["en-US", "pt-BR"];

/// Every setting of version 1.0: policy, element, registry value and limits. Profiles and GPOs already saved depend on
/// this list, so it never changes.
const VERSION_1: &str = "\
EnableRestorePoints switch Enabled=0,1
RestorePointName text NameTemplate=200
RestorePointName text DateFormat=40
RestorePointName text TimeFormat=40
RestorePointName enum RestorePointType=12,0
RestorePointSchedule enum Frequency=1,2,3,4,5
RestorePointSchedule decimal IntervalHours=1-720
RestorePointSchedule text TimeOfDay=5
RestorePointSchedule enum DayOfWeek=0,1,2,3,4,5,6
RestorePointSchedule decimal DayOfMonth=1-31
RestorePointSchedule boolean CreateAtStartup=0,1
SystemProtection switch EnsureSystemProtection=0,1
SystemProtection decimal MaxStoragePercent=0-100
Retention decimal MaxRestorePoints=0-64
Conditions boolean SkipOnBattery=0,1
Conditions decimal SkipIfRecentMinutes=0-10080
";

fn policies() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("policies")
}

fn read(name: &str) -> String {
    let path = policies().join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert!(text.starts_with("<?xml"), "{name}: the Intune import refuses anything before the declaration");
    text
}

/// The ADML of a language next to its ADMX.
fn adml_name(admx: &str, language: &str) -> String {
    match admx.rsplit_once('/') {
        Some((folder, file)) => format!("{folder}/{language}/{file}.adml"),
        None => format!("{language}/{admx}.adml"),
    }
}

fn named<'a, 'input: 'a>(node: Node<'a, 'input>, name: &'a str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.descendants().filter(move |node| node.tag_name().name() == name)
}

fn child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children().find(|node| node.tag_name().name() == name)
}

fn attribute<'a>(node: Node<'a, '_>, name: &str) -> &'a str {
    node.attribute(name).unwrap_or_else(|| panic!("<{}> has no {name}", node.tag_name().name()))
}

/// The number inside `<decimal value="…"/>`, under the given element.
fn decimal(node: Node<'_, '_>) -> u32 {
    let value = named(node, "decimal").next().expect("a decimal value");
    attribute(value, "value").parse().unwrap()
}

/// One line per setting: `policy type value=limits`.
fn settings(admx: &str) -> BTreeSet<String> {
    let document = Document::parse(admx).unwrap();
    let mut lines = BTreeSet::new();
    for policy in named(document.root(), "policy") {
        let name = attribute(policy, "name");
        if let Some(value) = policy.attribute("valueName") {
            let on = decimal(child(policy, "enabledValue").expect("enabledValue"));
            let off = decimal(child(policy, "disabledValue").expect("disabledValue"));
            lines.insert(format!("{name} switch {value}={off},{on}"));
        }
        for element in child(policy, "elements").iter().flat_map(|elements| elements.children()) {
            if !element.is_element() {
                continue;
            }
            let value = attribute(element, "valueName");
            assert_eq!(attribute(element, "id"), value, "the id and the value name are always the same");
            let kind = element.tag_name().name();
            let limits = match kind {
                "decimal" => format!("{}-{}", attribute(element, "minValue"), attribute(element, "maxValue")),
                "text" => attribute(element, "maxLength").to_owned(),
                "enum" => {
                    let items: Vec<_> = named(element, "item").map(|item| decimal(item).to_string()).collect();
                    items.join(",")
                }
                "boolean" => {
                    let (off, on) = (child(element, "falseValue").unwrap(), child(element, "trueValue").unwrap());
                    format!("{},{}", decimal(off), decimal(on))
                }
                other => panic!("{name}: the Intune import does not support <{other}>"),
            };
            if kind != "boolean" {
                assert_eq!(element.attribute("required"), Some("true"), "{name}.{value}");
            }
            lines.insert(format!("{name} {kind} {value}={limits}"));
        }
    }
    lines
}

/// Registry value and limits, without the policy it belongs to.
fn values(admx: &str) -> BTreeMap<String, String> {
    let settings = settings(admx);
    let values: BTreeMap<_, _> = settings
        .iter()
        .map(|line| {
            let (value, limits) = line.rsplit(' ').next().unwrap().split_once('=').unwrap();
            (value.to_owned(), limits.to_owned())
        })
        .collect();
    assert_eq!(values.len(), settings.len(), "a value is written by two policies");
    values
}

#[test]
fn the_admx_can_be_imported_in_intune() {
    for name in [MAIN, EXTRAS] {
        let text = read(&format!("{name}.admx"));
        assert!(text.len() < 1 << 20);
        let document = Document::parse(&text).unwrap();
        let root = document.root();
        assert_eq!(named(root, "using").count(), 0, "{name} must not depend on another ADMX");
        for policy in named(root, "policy") {
            assert_eq!(attribute(policy, "class"), "Machine");
            assert_eq!(attribute(policy, "key"), POLICY_KEY);
            assert!(policy.descendants().skip(1).all(|node| node.attribute("key").is_none()));
        }
    }
}

#[test]
fn the_admx_and_the_engine_agree() {
    let mut admx = values(&read("RestorePointManager.admx"));
    for number in NUMBERS {
        let limits = admx.remove(number.name).unwrap_or_else(|| panic!("{} is not in the ADMX", number.name));
        let expected = match number.name {
            "RestorePointType" => "12,0".to_owned(),
            "Frequency" | "DayOfWeek" => (number.min..=number.max).map(|n| n.to_string()).collect::<Vec<_>>().join(","),
            _ if (number.min, number.max) == (0, 1) => "0,1".to_owned(),
            _ => format!("{}-{}", number.min, number.max),
        };
        assert_eq!(limits, expected, "{}", number.name);
    }
    for text in TEXTS {
        let limits = admx.remove(text.name).unwrap_or_else(|| panic!("{} is not in the ADMX", text.name));
        assert_eq!(limits, text.max_length.to_string(), "{}", text.name);
    }
    assert!(admx.is_empty(), "the engine ignores {admx:?}");
}

#[test]
fn everything_from_version_1_is_still_there() {
    let text = read("RestorePointManager.admx");
    let current = settings(&text);
    for line in VERSION_1.lines() {
        assert!(current.contains(line), "{line}");
    }
    let document = Document::parse(&text).unwrap();
    let target = named(document.root(), "target").next().unwrap();
    assert_eq!(attribute(target, "namespace"), "Jornada365.Policies.RestorePointManager");
    assert_eq!(attribute(target, "prefix"), "j365rp");
    let categories: Vec<_> = named(document.root(), "category").map(|node| attribute(node, "name")).collect();
    assert_eq!(categories, ["Cat_Jornada365", "Cat_RestorePointManager"]);
}

#[test]
fn the_extras_are_exactly_what_version_2_added() {
    let version_1: BTreeSet<String> = VERSION_1.lines().map(str::to_owned).collect();
    let main = settings(&read("RestorePointManager.admx"));
    let added: BTreeSet<_> = main.difference(&version_1).cloned().collect();
    assert_eq!(settings(&read(&format!("{EXTRAS}.admx"))), added);
    assert_eq!(added.len(), 5);
}

#[test]
fn every_language_is_complete() {
    for name in [MAIN, EXTRAS] {
        let admx = read(&format!("{name}.admx"));
        let admx = Document::parse(&admx).unwrap();
        let revision = attribute(admx.root_element(), "revision");
        let used = |kind: &str| -> BTreeSet<String> {
            let prefix = format!("$({kind}.");
            admx.descendants()
                .flat_map(|node| node.attributes())
                .filter_map(|attribute| attribute.value().strip_prefix(prefix.as_str())?.strip_suffix(')'))
                .map(str::to_owned)
                .collect()
        };
        for language in LANGUAGES {
            let adml = read(&adml_name(name, language));
            let adml = Document::parse(&adml).unwrap();
            assert_eq!(attribute(adml.root_element(), "revision"), revision);
            for (kind, tag) in [("string", "string"), ("presentation", "presentation")] {
                let defined: Vec<_> = named(adml.root(), tag).map(|node| attribute(node, "id").to_owned()).collect();
                let unique: BTreeSet<_> = defined.iter().cloned().collect();
                assert_eq!(defined.len(), unique.len(), "{name} {language}: repeated {kind}");
                assert_eq!(unique, used(kind), "{name} {language}");
            }
            assert!(named(adml.root(), "string").all(|node| node.text().is_some_and(|text| !text.trim().is_empty())));
        }
    }
}

#[test]
fn the_dialogs_match_the_elements() {
    let admx = read("RestorePointManager.admx");
    let admx = Document::parse(&admx).unwrap();
    for language in LANGUAGES {
        let adml = read(&adml_name(MAIN, language));
        let adml = Document::parse(&adml).unwrap();
        for policy in named(admx.root(), "policy").filter(|policy| child(*policy, "elements").is_some()) {
            let name = attribute(policy, "name");
            assert_eq!(attribute(policy, "presentation"), format!("$(presentation.{name})"));
            let dialog =
                named(adml.root(), "presentation").find(|node| node.attribute("id") == Some(name)).expect(name);
            let controls: Vec<_> = dialog.children().filter(Node::is_element).collect();
            let elements: Vec<_> = child(policy, "elements").unwrap().children().filter(Node::is_element).collect();
            assert_eq!(controls.len(), elements.len(), "{language} {name}");
            for (control, element) in controls.into_iter().zip(elements) {
                let id = attribute(element, "id");
                assert_eq!(attribute(control, "refId"), id, "{language} {name}");
                let limit = |name| attribute(element, name).parse::<u32>().unwrap();
                match (control.tag_name().name(), element.tag_name().name()) {
                    ("decimalTextBox", "decimal") => {
                        let default: u32 = attribute(control, "defaultValue").parse().unwrap();
                        assert!((limit("minValue")..=limit("maxValue")).contains(&default), "{language} {id}");
                    }
                    ("dropdownList", "enum") => {
                        let default: usize = attribute(control, "defaultItem").parse().unwrap();
                        assert!(default < named(element, "item").count(), "{language} {id}");
                        assert_eq!(control.attribute("noSort"), Some("true"), "sorting would change the default");
                    }
                    ("textBox", "text") => {
                        assert!(child(control, "label").is_some());
                        let default = child(control, "defaultValue").and_then(|node| node.text()).unwrap_or("");
                        assert!(default.encode_utf16().count() <= limit("maxLength") as usize, "{language} {id}");
                        // An identifier suggested by the file would create a restore point nobody asked for.
                        assert_eq!(default.is_empty(), id == "OnDemandId", "{language} {id}");
                    }
                    ("checkBox", "boolean") => {}
                    other => panic!("{language} {id}: {other:?}"),
                }
            }
        }
    }
}

/// The help of each policy names its registry values and their limits, for whoever configures devices without ADMX.
#[test]
fn the_help_documents_the_registry() {
    let admx = read("RestorePointManager.admx");
    let settings = settings(&admx);
    for language in LANGUAGES {
        let adml = read(&adml_name(MAIN, language));
        let adml = Document::parse(&adml).unwrap();
        for line in &settings {
            let mut words = line.splitn(3, ' ');
            let (policy, kind, setting) = (words.next().unwrap(), words.next().unwrap(), words.next().unwrap());
            let (value, limits) = setting.split_once('=').unwrap();
            let id = format!("{policy}_Help");
            let help = named(adml.root(), "string").find(|node| node.attribute("id") == Some(id.as_str())).unwrap();
            let help = help.text().unwrap();
            assert!(help.contains(&format!("HKLM\\{POLICY_KEY}\n")), "{language} {policy}");
            let documented = help.lines().find(|line| line.contains("(REG_") && line.contains(value));
            let documented = documented.unwrap_or_else(|| panic!("{language} {policy}: {value} is not documented"));
            match kind {
                "decimal" => assert!(documented.contains(&format!("(REG_DWORD): {limits}")), "{documented}"),
                "text" => assert!(documented.contains("(REG_SZ)"), "{documented}"),
                _ => assert!(documented.contains("(REG_DWORD)"), "{documented}"),
            }
        }
    }
}

/// Messages of the engine tell administrators which policy to change, by the name they see in the console.
#[test]
fn messages_use_the_real_policy_names() {
    let adml = read("en-US/RestorePointManager.adml");
    for (file, source) in
        [("engine.rs", include_str!("../src/engine.rs")), ("diagnose.rs", include_str!("../src/win/diagnose.rs"))]
    {
        for name in source.split("policy \\\"").skip(1).map(|rest| rest.split("\\\"").next().unwrap()) {
            assert!(adml.contains(&format!(">{name}</string>")), "{file}: no policy is called \"{name}\"");
        }
    }
}
