//! Adds the version information, the icon and the manifest to the executable.
//!
//! The `.res` format is simple enough to write here, so that building needs neither a resource compiler nor other crates.

use std::path::Path;
use std::{env, fs};

const ICON: &str = "assets/branding/app-icon.ico";

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings><longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware></windowsSettings>
  </application>
</assembly>
"#;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
const RT_MANIFEST: u16 = 24;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={ICON}");
    let mut file = Vec::new();
    // An empty resource first: it identifies the file as 32-bit resources.
    add(&mut file, 0, 0, &[]);
    add_icon(&mut file, &fs::read(ICON).expect(ICON));
    add(&mut file, RT_VERSION, 1, &version());
    add(&mut file, RT_MANIFEST, 1, MANIFEST.as_bytes());

    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("resources.res");
    fs::write(&path, file).unwrap();
    // Only the Microsoft linker reads this format.
    if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        println!("cargo:rustc-link-arg-bins={}", path.display());
    }
}

fn add(file: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    let is_empty = kind == 0;
    let mut header = Vec::new();
    for word in [0xFFFF, kind, 0xFFFF, name] {
        push16(&mut header, word);
    }
    push32(&mut header, 0); // data version
    push16(&mut header, if is_empty { 0 } else { 0x1030 }); // moveable, pure, discardable
    push16(&mut header, if is_empty { 0 } else { 0x0409 }); // language
    push32(&mut header, 0); // version
    push32(&mut header, 0); // characteristics
    push32(file, data.len() as u32);
    push32(file, header.len() as u32 + 8);
    file.extend(header);
    file.extend(data);
    align(file);
}

/// In an executable, each size of the icon is one resource and a group lists them.
fn add_icon(file: &mut Vec<u8>, ico: &[u8]) {
    let number = |at: usize, size: usize| {
        ico[at..at + size].iter().rev().fold(0usize, |number, byte| number << 8 | usize::from(*byte))
    };
    let count = number(4, 2);
    let mut group = ico[..6].to_vec();
    for index in 0..count {
        let entry = 6 + index * 16;
        let (size, offset) = (number(entry + 8, 4), number(entry + 12, 4));
        let id = index as u16 + 1;
        add(file, RT_ICON, id, &ico[offset..offset + size]);
        group.extend(&ico[entry..entry + 12]);
        push16(&mut group, id);
    }
    add(file, RT_GROUP_ICON, 1, &group);
}

fn version() -> Vec<u8> {
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts = version.split(['.', '-']).map(|part| part.parse::<u32>().unwrap_or(0));
    let mut next = || parts.next().unwrap_or(0);
    let high = next() << 16 | next();
    let low = next() << 16;

    let mut fixed = Vec::new();
    for value in [0xFEEF_04BD, 0x0001_0000, high, low, high, low, 0x3F, 0, 0x0004_0004, 1, 0, 0, 0] {
        push32(&mut fixed, value);
    }
    let strings: Vec<u8> = [
        ("CompanyName", "Jornada 365"),
        ("FileDescription", "Restore Point Manager"),
        ("FileVersion", version.as_str()),
        ("InternalName", "RestorePointManager"),
        ("LegalCopyright", "Copyright \u{a9} 2026 Jornada 365 contributors. MIT License."),
        ("OriginalFilename", "RestorePointManager.exe"),
        ("ProductName", "Restore Point Manager"),
        ("ProductVersion", version.as_str()),
    ]
    .iter()
    .fold(Vec::new(), |mut all, (name, value)| {
        align(&mut all);
        all.extend(block(name, 1, value.encode_utf16().count() + 1, &utf16(value)));
        all
    });
    // English, Unicode.
    let table = block("040904B0", 1, 0, &strings);
    let translation = block("Translation", 0, 4, &[0x09, 0x04, 0xB0, 0x04]);
    let mut children = fixed;
    children.extend(block("StringFileInfo", 1, 0, &table));
    align(&mut children);
    children.extend(block("VarFileInfo", 1, 0, &translation));
    block("VS_VERSION_INFO", 0, 52, &children)
}

/// The nested structure of version information: sizes, name and content, aligned to 4 bytes.
fn block(name: &str, kind: u16, value_length: usize, content: &[u8]) -> Vec<u8> {
    let mut all = vec![0, 0];
    push16(&mut all, value_length as u16);
    push16(&mut all, kind);
    all.extend(utf16(name));
    align(&mut all);
    all.extend(content);
    let length = all.len() as u16;
    all[..2].copy_from_slice(&length.to_le_bytes());
    all
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn push16(out: &mut Vec<u8>, value: u16) {
    out.extend(value.to_le_bytes());
}

fn push32(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}

fn align(out: &mut Vec<u8>) {
    out.resize(out.len().next_multiple_of(4), 0);
}
