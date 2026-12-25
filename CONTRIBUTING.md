# Contributing

Thank you for helping. Issues and pull requests can be in English or Portuguese.

## Problems and ideas

- Read [troubleshooting](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Troubleshooting) first. It also shows how to collect the information that an issue needs.
- [Open an issue](https://github.com/sesantanajr/Intune-RestorePointManager/issues/new/choose) with what you expected, what happened, and the output of `RestorePointManager.exe diagnose`.
- Security problems: see [SECURITY.md](SECURITY.md).

## Code

[Building from source](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Building-from-Source) explains the folders, the build and the tests. Before a pull request:

```powershell
cargo fmt
cargo clippy --all-targets -- --deny warnings
cargo test
python tools/build-policies.py --check
python tools/check_links.py
```

Rules of the project:

- **Profiles must keep working.** Names, identifiers, registry values and meanings of existing policies never change. New policies get new names, and `policies/extras` when needed.
- **Never touch what is not ours.** The engine only deletes restore points that it created, and leaves the settings of Windows as they were.
- **The logic has no Windows calls.** It is in `src/`, with unit tests for each rule. Calls to Windows are in `src/win/`.
- **Everything in two languages.** Policies, README and wiki exist in English and in Brazilian Portuguese, and change together.
- **Few dependencies.** The program runs as SYSTEM on many devices. A new library needs a very good reason.
