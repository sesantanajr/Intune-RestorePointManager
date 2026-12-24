//! The state key and the policy key.

use super::failure;
use crate::engine::Failure;
use crate::policy::{POLICY_KEY, Raw, Values};
use crate::state::{STATE_KEY, Store};
use windows_registry::{Key, LOCAL_MACHINE, Type};

const FILE_NOT_FOUND: i32 = 0x8007_0002_u32 as i32;

fn is_missing(error: &windows::core::Error) -> bool {
    error.code().0 == FILE_NOT_FOUND
}

/// A number from HKEY_LOCAL_MACHINE, if it is there and is a number.
pub fn number(key: &str, name: &str) -> Option<u32> {
    LOCAL_MACHINE.open(key).ok()?.get_u32(name).ok()
}

pub fn text(key: &str, name: &str) -> Option<String> {
    LOCAL_MACHINE.open(key).ok()?.get_string(name).ok()
}

pub fn list(key: &str, name: &str) -> Option<Vec<String>> {
    LOCAL_MACHINE.open(key).ok()?.get_multi_string(name).ok()
}

/// Reads the policy. A missing key is an empty policy.
pub fn read_policy() -> Result<Values, Failure> {
    let mut values = Values::default();
    let key = match LOCAL_MACHINE.open(POLICY_KEY) {
        Ok(key) => key,
        Err(error) if is_missing(&error) => return Ok(values),
        Err(error) => return Err(failure("Opening the policy key", &error)),
    };
    for (name, value) in key.values().map_err(|error| failure("Reading the policy key", &error))? {
        let raw = match value.ty() {
            Type::U32 => u32::try_from(value).map(|number| Raw::Number(number.into())),
            Type::U64 => u64::try_from(value).map(Raw::Number),
            Type::String | Type::ExpandString => String::try_from(value).map(Raw::Text),
            _ => Ok(Raw::Other),
        };
        values.set(&name, raw.unwrap_or(Raw::Other));
    }
    Ok(values)
}

/// `HKLM\SOFTWARE\Jornada365\RestorePointManager\State`
pub struct RegistryStore {
    key: Option<Key>,
}

impl RegistryStore {
    pub fn read_only() -> Self {
        Self { key: LOCAL_MACHINE.open(STATE_KEY).ok() }
    }

    pub fn writable() -> Result<Self, Failure> {
        let key = LOCAL_MACHINE.create(STATE_KEY).map_err(|error| failure("Opening the state key", &error))?;
        Ok(Self { key: Some(key) })
    }

    fn write(&self, name: &str, write: impl FnOnce(&Key) -> windows::core::Result<()>) -> Result<(), Failure> {
        let key = self.key.as_ref().ok_or_else(|| Failure::new("The state key is not open."))?;
        write(key).map_err(|error| failure(&format!("Saving {name}"), &error))
    }
}

impl Store for RegistryStore {
    fn text(&self, name: &str) -> Option<String> {
        self.key.as_ref()?.get_string(name).ok()
    }

    fn number(&self, name: &str) -> Option<u32> {
        self.key.as_ref()?.get_u32(name).ok()
    }

    fn list(&self, name: &str) -> Option<Vec<String>> {
        self.key.as_ref()?.get_multi_string(name).ok()
    }

    fn set_text(&mut self, name: &str, value: &str) -> Result<(), Failure> {
        if self.text(name).as_deref() == Some(value) {
            return Ok(());
        }
        self.write(name, |key| key.set_string(name, value))
    }

    fn set_number(&mut self, name: &str, value: u32) -> Result<(), Failure> {
        self.write(name, |key| key.set_u32(name, value))
    }

    fn set_list(&mut self, name: &str, value: &[String]) -> Result<(), Failure> {
        if self.list(name).as_deref() == Some(value) {
            return Ok(());
        }
        // A REG_MULTI_SZ with no items is stored as an empty value.
        let items: Vec<&str> = value.iter().map(String::as_str).collect();
        self.write(name, |key| key.set_multi_string(name, &items))
    }

    fn remove(&mut self, name: &str) -> Result<(), Failure> {
        self.write(name, |key| match key.remove_value(name) {
            Err(error) if !is_missing(&error) => Err(error),
            _ => Ok(()),
        })
    }
}

/// Deletes the state, and the empty parent keys, when the product is removed.
pub fn remove_state() -> Result<(), Failure> {
    let missing_is_fine = |result: windows::core::Result<()>| match result {
        Err(error) if !is_missing(&error) => Err(failure("Removing the state key", &error)),
        _ => Ok(()),
    };
    missing_is_fine(LOCAL_MACHINE.remove_tree(r"SOFTWARE\Jornada365\RestorePointManager"))?;
    let Ok(parent) = LOCAL_MACHINE.open(r"SOFTWARE\Jornada365") else { return Ok(()) };
    let in_use = parent.keys().is_ok_and(|mut keys| keys.next().is_some())
        || parent.values().is_ok_and(|mut values| values.next().is_some());
    if in_use { Ok(()) } else { missing_is_fine(LOCAL_MACHINE.remove_tree(r"SOFTWARE\Jornada365")) }
}
