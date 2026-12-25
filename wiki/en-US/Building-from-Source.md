**English** · [Português (Brasil)](Compilando-o-Codigo)

# Building from source

## The repository

| Folder | Content |
| --- | --- |
| `src/` | The engine, in Rust. The files directly in `src/` are the logic, and `src/win/` is everything that talks to Windows. |
| `policies/` | ADMX, ADML in English and Portuguese, and the generated `extras` |
| `installer/` | Definition of the MSI, for WiX Toolset 5 |
| `scripts/` | Install, detection and uninstall scripts for Intune |
| `tests/` | Tests of the policies, and the installation test that runs on real devices |
| `tools/` | Packages, extra policies, diagrams, link checker and wiki |
| `wiki/`, `docs/` | This wiki and its images |

## Build and test

You need Windows, [Rust](https://rustup.rs) and the *Desktop development with C++* workload of the [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022), with the ARM64 tools if you also build for ARM. `rustup` gets the right version of Rust by itself.

```powershell
cargo test
cargo clippy --all-targets -- --deny warnings
cargo build --release
```

The program is `target\release\RestorePointManager.exe`. `status`, `diagnose` and `--help` run without installing anything.

## Packages

You also need [PowerShell 7](https://learn.microsoft.com/powershell/scripting/install/installing-powershell-on-windows) and the [.NET SDK](https://dotnet.microsoft.com/download), which gets WiX.

```powershell
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
New-Item out\bin\x64, out\bin\arm64 -ItemType Directory -Force
Copy-Item target\x86_64-pc-windows-msvc\release\RestorePointManager.exe out\bin\x64
Copy-Item target\aarch64-pc-windows-msvc\release\RestorePointManager.exe out\bin\arm64
.\tools\build-packages.ps1
```

The folder `out` then has the same files as a release.

### Sign with your own certificate

Sign both programs in `out\bin` before you run `build-packages.ps1`, so that the signed program goes into the packages:

```powershell
signtool sign /fd SHA256 /tr <timestamp server> /td SHA256 /sha1 <thumbprint> out\bin\x64\RestorePointManager.exe out\bin\arm64\RestorePointManager.exe
```

The project does not test this, because it has no certificate.

## Installation test

`tests\Installer.E2E.ps1` installs the packages, creates and deletes restore points, breaks things on purpose, updates and uninstalls. **It changes the device: only run it on a virtual machine that you can throw away.** GitHub Actions runs it for each change, on Windows 11 and on Windows Server.

## Policies

- The files in `policies/extras` are generated from the main ones: `python tools/build-policies.py`.
- `cargo test` checks that the ADMX and the program have the same values and limits, that both languages are complete, and that nothing of version 1.0 disappeared.

## Documentation

```powershell
python tools/check_links.py      # files, images, wiki pages and headings
python tools/diagrams.py         # diagrams, as SVG
node tools/render-images.mjs     # SVG to PNG, with Chrome or Edge
bash tools/publish-wiki.sh       # shows what would change in the wiki; --push publishes it
```

The wiki is edited in the folder `wiki`, in both languages, and then published. Changes made directly on GitHub are lost.

## Release

1. Change the version in `Cargo.toml` and describe it in `CHANGELOG.md`.
2. Push the tag `v<version>`.

GitHub Actions builds everything, runs all tests, signs the [attestations](Security-Model#check-that-a-file-is-genuine) and creates the release. If a test fails, there is no release.
