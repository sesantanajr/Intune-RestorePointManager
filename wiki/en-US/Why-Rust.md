**English** · [Português (Brasil)](Por-que-Rust)

# Why Rust

Version 1.0 was a PowerShell script. For version 2.0 the question was whether to improve it or to write a native program, and in which language. This page records the decision and what it is based on.

## What was wrong with the script

Some problems could be fixed in PowerShell. These could not, or only halfway:

| Problem | Why |
| --- | --- |
| It does not run where PowerShell is restricted | With an `AllSigned` policy or Constrained Language Mode, which many organizations use, the engine and its calls to Windows were blocked |
| It looks like malware | A hidden script that runs as SYSTEM every 15 minutes, compiles code and calls `vssadmin` is also what many attacks do |
| It costs too much for what it does | Each check started PowerShell and .NET, only to find out that nothing is due, 96 times a day |
| It has no real installation | Without an MSI there is no version, no repair and no clean removal. This is also how the [security problem of 1.0](Security-Model#version-10) appeared. |

## The numbers

One check in which nothing is due, which is what happens almost always. Median, on the same device:

| | Version 1.0 (PowerShell) | Version 2.0 (Rust) |
| --- | --- | --- |
| Time | 762 ms | **15 ms** |
| Processor time | 875 ms | **16 ms**, the least that Windows measures |
| Memory, at most | 118 MB | **9 MB** |

Measured by the [automated tests](https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml), on Windows 11 Enterprise 25H2 with an ARM processor. Your devices will have other numbers, with a difference of the same order. The program is a single file of about half a megabyte, and the MSI has about 700 KB.

## The options

| | PowerShell | C# (.NET) | Rust | C++ |
| --- | --- | --- | --- | --- |
| Needs something on the device | PowerShell, allowed by policy | The old .NET Framework, or 60 MB or more of runtime for each program | Nothing | Nothing |
| Access to the Windows API | Through .NET or code compiled at run time | Good | Good, with the [libraries of Microsoft](https://github.com/microsoft/windows-rs) | Best |
| Memory errors, in a program that runs as SYSTEM | No | No | No, except in the marked calls to Windows | Possible |
| x64 and ARM64 from the same source | Yes | Yes | Yes | Yes |
| Tests of the logic without Windows | Difficult | Easy | Easy | Possible |

Rust was chosen because the result is one small file that needs nothing, starts at once, and is safe by default. C# with native compilation was the closest alternative.

## What it costs

- **The program is not signed.** Scripts have the same problem, but an unsigned program is more visible to App Control and to Defender. The [security model](Security-Model#the-program-is-not-signed) says what to do.
- **An administrator cannot read it on the device**, as a script. In exchange, the source is public and each file has a [proof of where it was built](Security-Model#check-that-a-file-is-genuine).
- **Fewer people who manage Windows know Rust than PowerShell.** For this reason the logic is separate from the calls to Windows, and the code explains why it does what it does.

## What did not change

The policies, their names and their registry values. A profile of version 1.0 works in version 2.0 without changes. The scripts for Intune are still in PowerShell, because this is what Intune runs, but they only install, detect and remove.
