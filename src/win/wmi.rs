//! Small WMI client: queries and method calls on the local computer.

use super::{com, failure};
use crate::engine::Failure;
use std::mem::ManuallyDrop;
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::{VARIANT, VT_BOOL, VT_BSTR, VT_I2, VT_I4, VT_UI1, VT_UI4};
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemLocator, IWbemServices, WBEM_FLAG_CONNECT_USE_MAX_WAIT, WBEM_FLAG_FORWARD_ONLY,
    WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_FLAG_RETURN_WBEM_COMPLETE, WBEM_GENERIC_FLAG_TYPE, WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, HSTRING, IUnknown, Interface, PCWSTR, Result};

pub struct Wmi {
    services: IWbemServices,
    namespace: String,
}

pub struct Object(IWbemClassObject);

impl Wmi {
    pub fn connect(namespace: &str) -> std::result::Result<Self, Failure> {
        com::start()?;
        let connect = || -> Result<IWbemServices> {
            // SAFETY: plain COM calls with values that live during each call.
            unsafe {
                let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
                let none = BSTR::new();
                let services = locator.ConnectServer(
                    &BSTR::from(namespace),
                    &none,
                    &none,
                    &none,
                    WBEM_FLAG_CONNECT_USE_MAX_WAIT.0,
                    &none,
                    None,
                )?;
                impersonate(&services)?;
                Ok(services)
            }
        };
        let services = connect().map_err(|error| failure(&format!("Connecting to WMI {namespace}"), &error))?;
        Ok(Self { services, namespace: namespace.to_owned() })
    }

    /// Runs a WQL query and returns every object.
    pub fn query(&self, wql: &str) -> std::result::Result<Vec<Object>, Failure> {
        self.try_query(wql).map_err(|error| failure(&format!("WMI query \"{wql}\" in {}", self.namespace), &error))
    }

    fn try_query(&self, wql: &str) -> Result<Vec<Object>> {
        let flags = WBEM_GENERIC_FLAG_TYPE(WBEM_FLAG_FORWARD_ONLY.0 | WBEM_FLAG_RETURN_IMMEDIATELY.0);
        let mut objects = Vec::new();
        // SAFETY: plain COM calls with values that live during each call.
        unsafe {
            let results = self.services.ExecQuery(&BSTR::from("WQL"), &BSTR::from(wql), flags, None)?;
            impersonate(&results)?;
            loop {
                let mut row = [None];
                let mut returned = 0;
                results.Next(WBEM_INFINITE, &mut row, &mut returned).ok()?;
                match row {
                    [Some(object)] if returned > 0 => objects.push(Object(object)),
                    _ => return Ok(objects),
                }
            }
        }
    }

    /// Calls a static method and returns its ReturnValue.
    pub fn call(&self, class: &str, method: &str, arguments: &[(&str, VARIANT)]) -> std::result::Result<u32, Failure> {
        let what = || format!("{class}.{method}");
        // SAFETY: plain COM calls with values that live during each call.
        let output = unsafe {
            let call = || -> Result<Option<IWbemClassObject>> {
                let mut definition = None;
                let complete = WBEM_GENERIC_FLAG_TYPE(WBEM_FLAG_RETURN_WBEM_COMPLETE.0);
                self.services.GetObject(&BSTR::from(class), complete, None, Some(&mut definition), None)?;
                let definition = definition.ok_or_else(windows::core::Error::empty)?;
                let (mut input_class, mut output_class) = (None, None);
                definition.GetMethod(&HSTRING::from(method), 0, &mut input_class, &mut output_class)?;
                let input = match input_class {
                    Some(class) => {
                        let input = class.SpawnInstance(0)?;
                        for (name, value) in arguments {
                            input.Put(&HSTRING::from(*name), 0, value, 0)?;
                        }
                        Some(input)
                    }
                    None => None,
                };
                let mut output = None;
                self.services.ExecMethod(
                    &BSTR::from(class),
                    &BSTR::from(method),
                    complete,
                    None,
                    input.as_ref(),
                    Some(&mut output),
                    None,
                )?;
                Ok(output)
            };
            call().map_err(|error| failure(&what(), &error))?
        };
        output
            .and_then(|output| Object(output).number("ReturnValue"))
            .map(|value| value as u32)
            .ok_or_else(|| Failure::new(format!("{} returned nothing.", what())))
    }

    /// Changes one property of an existing object and saves it.
    pub fn update(&self, object: &Object, name: &str, value: &VARIANT) -> std::result::Result<(), Failure> {
        let complete = WBEM_GENERIC_FLAG_TYPE(WBEM_FLAG_RETURN_WBEM_COMPLETE.0);
        // SAFETY: plain COM calls with values that live during each call.
        unsafe {
            object
                .0
                .Put(&HSTRING::from(name), 0, value, 0)
                .and_then(|()| self.services.PutInstance(&object.0, complete, None, None))
        }
        .map_err(|error| failure(&format!("Changing {name}"), &error))
    }
}

/// WMI acts on behalf of the caller, so its proxies need impersonation; the rest of the process only identifies itself.
fn impersonate(proxy: &impl Interface) -> Result<()> {
    let proxy: IUnknown = proxy.cast()?;
    // SAFETY: the proxy is a live interface.
    unsafe {
        CoSetProxyBlanket(
            &proxy,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )
    }
}

impl Object {
    fn get(&self, name: &str) -> Option<VARIANT> {
        let mut value = VARIANT::default();
        // SAFETY: `value` is a valid VARIANT that owns what it receives.
        unsafe { self.0.Get(&HSTRING::from(name), 0, &mut value, None, None) }.ok()?;
        Some(value)
    }

    pub fn text(&self, name: &str) -> Option<String> {
        let value = self.get(name)?;
        // SAFETY: the union field is read according to `vt`.
        unsafe {
            let inner = &value.Anonymous.Anonymous;
            (inner.vt == VT_BSTR).then(|| text_of(&inner.Anonymous.bstrVal))
        }
    }

    /// WMI returns 64-bit numbers as text and unsigned 32-bit numbers as signed ones.
    pub fn number(&self, name: &str) -> Option<u64> {
        let value = self.get(name)?;
        // SAFETY: the union field is read according to `vt`.
        unsafe {
            let inner = &value.Anonymous.Anonymous;
            match inner.vt {
                VT_BSTR => text_of(&inner.Anonymous.bstrVal).parse().ok(),
                VT_I4 | VT_UI4 => Some(u64::from(inner.Anonymous.ulVal)),
                VT_I2 => Some(u64::from(inner.Anonymous.uiVal)),
                VT_UI1 => Some(u64::from(inner.Anonymous.bVal)),
                VT_BOOL => Some(u64::from(inner.Anonymous.boolVal != VARIANT_BOOL(0))),
                _ => None,
            }
        }
    }
}

fn text_of(value: &ManuallyDrop<BSTR>) -> String {
    String::from_utf16_lossy(value)
}
