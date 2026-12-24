//! Restore Point Manager: creates Windows restore points as defined by policy (Intune or Group Policy).

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    windows_main::main()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("This program only runs on Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
mod windows_main {
    use rpm_core::VERSION;
    use rpm_core::cli::{self, Command, HELP};
    use rpm_core::clock::{TICKS_PER_SECOND, Utc};
    use rpm_core::engine::{self, Failure, Host, Level, Outcome, Request};
    use rpm_core::win::host::WindowsHost;
    use rpm_core::win::log::Log;
    use rpm_core::win::registry::RegistryStore;
    use rpm_core::win::{device, diagnose, lock, report, setup};
    use std::io::IsTerminal;
    use std::process::ExitCode;
    use std::time::Duration;

    const FAILURE: u8 = 1;
    const USAGE: u8 = 2;
    const NOT_ELEVATED: u8 = 5;

    /// A run may wait for the minutes after startup and then for the scheduled time.
    const MOST_WAITS: usize = 4;

    /// After this long, an installation is probably stuck and restore points matter more.
    const INSTALLER_PATIENCE: Duration = Duration::from_secs(600);

    pub fn main() -> ExitCode {
        std::panic::set_hook(Box::new(|panic| {
            Log::new(true).write(Level::Error, &format!("Internal error, please report it: {panic}"));
        }));
        let command = match cli::parse(std::env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned())) {
            Ok(command) => command,
            Err(problem) => {
                eprintln!("{problem}\nRun RestorePointManager --help to see the commands.");
                return ExitCode::from(USAGE);
            }
        };
        let needs_elevation = matches!(
            command,
            Command::Run
                | Command::Create { .. }
                | Command::List { .. }
                | Command::SetupInstall { .. }
                | Command::SetupStop
                | Command::SetupUninstall
        );
        if needs_elevation && !device::is_elevated() {
            eprintln!("This command needs an elevated prompt (Run as administrator).");
            return ExitCode::from(NOT_ELEVATED);
        }
        let done = match command {
            Command::Help => {
                report::print(HELP.trim_end());
                Ok(true)
            }
            Command::Version => {
                report::print(&format!("RestorePointManager {VERSION}"));
                Ok(true)
            }
            Command::Run => run(),
            Command::Create { name } => create(name),
            Command::Status { json } => report::status(json),
            Command::List { json } => report::list(json),
            Command::Detect => report::detect(),
            Command::Diagnose { json } => diagnose::run(json),
            Command::SetupInstall { start } => setup::install(start).map(|()| true),
            Command::SetupStop => setup::stop().map(|()| true),
            Command::SetupUninstall => setup::uninstall().map(|()| true),
        };
        match done {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(FAILURE),
            Err(failure) => {
                eprintln!("{failure}");
                ExitCode::from(FAILURE)
            }
        }
    }

    /// The scheduled task. The lock is not held while waiting, so nothing else is blocked.
    fn run() -> Result<bool, Failure> {
        let echo = std::io::stdout().is_terminal();
        for _ in 0..MOST_WAITS {
            // A restore point taken now would have half of the application. This also lets our own installer finish.
            device::wait_for_installer(INSTALLER_PATIENCE);
            let host = WindowsHost::new(echo);
            let Some(lock) = lock::acquire(Duration::ZERO)? else {
                host.log(Level::Info, "Another instance is creating a restore point.");
                return Ok(true);
            };
            match engine::run(&host, &mut RegistryStore::writable()?, &Request::Check) {
                Outcome::Finished { result, message } => {
                    if echo {
                        report::print(&format!("{result}: {message}"));
                    }
                    return Ok(!result.is_failure());
                }
                Outcome::WaitUntil(until) => {
                    drop(lock);
                    if echo {
                        report::print(&format!("Next restore point at {}; waiting.", host.zone().to_local(until)));
                    }
                    wait(until);
                }
            }
        }
        Ok(true)
    }

    /// Short sleeps, so that suspending the device or changing the clock does not make the wait longer.
    fn wait(until: Utc) {
        loop {
            let left = until.0 - device::now().0;
            if left <= 0 {
                return;
            }
            std::thread::sleep(Duration::from_millis((left / (TICKS_PER_SECOND / 1000) + 1).min(30_000) as u64));
        }
    }

    fn create(name: Option<String>) -> Result<bool, Failure> {
        let Some(_lock) = lock::acquire(Duration::from_secs(120))? else {
            return Err(Failure::new("The scheduled task is creating a restore point. Try again in a minute."));
        };
        let host = WindowsHost::new(false);
        match engine::run(&host, &mut RegistryStore::writable()?, &Request::Create { name }) {
            Outcome::Finished { result, message } => {
                report::print(&message);
                Ok(result == engine::RunResult::Created)
            }
            Outcome::WaitUntil(_) => unreachable!("a request to create never waits"),
        }
    }
}
