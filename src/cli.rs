//! Command line of `RestorePointManager.exe`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    /// What the scheduled task runs.
    Run,
    Create {
        name: Option<String>,
    },
    Status {
        json: bool,
    },
    List {
        json: bool,
    },
    Detect,
    Diagnose {
        json: bool,
    },
    /// Used by the installer.
    SetupInstall {
        start: bool,
    },
    SetupStop,
    SetupUninstall,
}

pub const HELP: &str = "\
Creates Windows restore points on the schedule defined by Intune or Group Policy.

Usage: RestorePointManager <command> [options]

Commands
  status      Show the policy, the last and next restore points and the health
  create      Create a restore point now, whatever the schedule says
  list        List the restore points of this device
  diagnose    Check everything a restore point needs and suggest fixes
  detect      One line and an exit code (0 healthy, 1 problem) for scripts
  run         Create a restore point if one is due (what the scheduled task runs)

Options
  --name <text>   create: name to use instead of the template of the policy
  --json          status, list, diagnose: JSON output
  -h, --help      Show this help
  -V, --version   Show the version

create and run need an elevated prompt. Documentation:
https://github.com/sesantanajr/Intune-RestorePointManager
";

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let mut args = args.into_iter();
    let Some(command) = args.next() else { return Ok(Command::Help) };
    let mut rest: Vec<String> = args.collect();
    if rest.iter().any(|arg| matches!(arg.as_str(), "-h" | "--help" | "/?")) {
        return Ok(Command::Help);
    }

    // `--json` is accepted anywhere; whatever is left must be consumed by the command.
    let before = rest.len();
    rest.retain(|arg| arg != "--json");
    let json = rest.len() != before;

    let parsed = match command.as_str() {
        "-h" | "--help" | "/?" | "help" => Command::Help,
        "-V" | "--version" | "version" => Command::Version,
        "run" => Command::Run,
        "create" => Command::Create { name: take_name(&mut rest)? },
        "status" => Command::Status { json },
        "list" => Command::List { json },
        "detect" => Command::Detect,
        "diagnose" => Command::Diagnose { json },
        "setup" => {
            let action = if rest.is_empty() { String::new() } else { rest.remove(0) };
            match action.as_str() {
                "install" => {
                    let before = rest.len();
                    rest.retain(|arg| arg != "--no-start");
                    Command::SetupInstall { start: rest.len() == before }
                }
                "stop" => Command::SetupStop,
                "uninstall" => Command::SetupUninstall,
                _ => return Err("setup needs install, stop or uninstall.".to_owned()),
            }
        }
        other => return Err(format!("Unknown command: {other}")),
    };
    let takes_json = matches!(parsed, Command::Status { .. } | Command::List { .. } | Command::Diagnose { .. });
    if json && !takes_json {
        return Err(format!("{command} has no --json output."));
    }
    match rest.first() {
        Some(extra) => Err(format!("Unexpected argument: {extra}")),
        None => Ok(parsed),
    }
}

/// `--name <text>` or `--name=<text>`.
fn take_name(rest: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(index) = rest.iter().position(|arg| arg == "--name" || arg.starts_with("--name=")) else {
        return Ok(None);
    };
    let arg = rest.remove(index);
    let name = match arg.strip_prefix("--name=") {
        Some(name) => name.to_owned(),
        None if index < rest.len() => rest.remove(index),
        None => String::new(),
    };
    if name.trim().is_empty() { Err("--name needs a text.".to_owned()) } else { Ok(Some(name)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(line: &[&str]) -> Result<Command, String> {
        parse(line.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn commands() {
        let name = |name: &str| Command::Create { name: Some(name.to_owned()) };
        for (line, expected) in [
            (&[][..], Command::Help),
            (&["--help"], Command::Help),
            (&["/?"], Command::Help),
            (&["create", "--help"], Command::Help),
            (&["-V"], Command::Version),
            (&["run"], Command::Run),
            (&["create"], Command::Create { name: None }),
            (&["create", "--name", "Before driver"], name("Before driver")),
            (&["create", "--name=Before driver"], name("Before driver")),
            (&["status"], Command::Status { json: false }),
            (&["status", "--json"], Command::Status { json: true }),
            (&["list", "--json"], Command::List { json: true }),
            (&["diagnose"], Command::Diagnose { json: false }),
            (&["detect"], Command::Detect),
            (&["setup", "install"], Command::SetupInstall { start: true }),
            (&["setup", "install", "--no-start"], Command::SetupInstall { start: false }),
            (&["setup", "stop"], Command::SetupStop),
            (&["setup", "uninstall"], Command::SetupUninstall),
        ] {
            assert_eq!(run(line), Ok(expected), "{line:?}");
        }
    }

    #[test]
    fn mistakes_are_reported() {
        for line in [
            &["remove"][..],
            &["run", "now"],
            &["run", "--json"],
            &["create", "--name"],
            &["create", "--name="],
            &["create", "Before driver"],
            &["setup"],
            &["setup", "uninstall", "--no-start"],
            &["status", "--verbose"],
        ] {
            assert!(run(line).is_err(), "{line:?}");
        }
    }
}
