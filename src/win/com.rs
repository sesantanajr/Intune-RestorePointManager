//! COM start-up. System Restore requires that the caller lets the Volume Shadow Copy services call back into it.

use super::failure;
use crate::engine::Failure;
use std::sync::OnceLock;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{ACL, MakeAbsoluteSD, PSECURITY_DESCRIPTOR, PSID};
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoInitializeEx, CoInitializeSecurity, EOAC_DISABLE_AAA, EOAC_NO_CUSTOM_MARSHAL,
    EOLE_AUTHENTICATION_CAPABILITIES, RPC_C_AUTHN_LEVEL_PKT_PRIVACY, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::core::{Result, w};

/// Starts COM for the process, once. Every module that uses COM calls this first.
pub fn start() -> std::result::Result<(), Failure> {
    static STARTED: OnceLock<std::result::Result<(), Failure>> = OnceLock::new();
    STARTED
        .get_or_init(|| {
            // SAFETY: no pointers; COM stays loaded until the process ends.
            unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
                .ok()
                .and_then(|()| allow_callbacks())
                .map_err(|error| failure("Starting COM", &error))
        })
        .clone()
}

/// Local Service, Network Service, the account itself, SYSTEM and Administrators may call this process. These are the
/// accounts that the documentation of SRSetRestorePoint asks for.
fn allow_callbacks() -> Result<()> {
    let sddl = w!("O:BAG:BAD:(A;;0x1;;;LS)(A;;0x1;;;NS)(A;;0x1;;;PS)(A;;0x1;;;SY)(A;;0x1;;;BA)");
    let mut relative = PSECURITY_DESCRIPTOR::default();
    // SAFETY: `relative` receives memory from LocalAlloc, released below. The absolute copy points into buffers that
    // live until the end of the block, and COM makes its own copy.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, SDDL_REVISION_1, &mut relative, None)?;
        let mut sizes = [0u32; 5];
        let [descriptor, dacl, sacl, owner, group] = &mut sizes;
        // The first call only reports the sizes, and that is an error on purpose.
        let _ = MakeAbsoluteSD(relative, None, descriptor, None, dacl, None, sacl, None, owner, None, group);
        // u64 keeps every buffer aligned.
        let mut buffers = [*descriptor, *dacl, *sacl, *owner, *group].map(|size| vec![0u64; size as usize / 8 + 1]);
        let [descriptor_buffer, dacl_buffer, sacl_buffer, owner_buffer, group_buffer] = &mut buffers;
        let absolute = PSECURITY_DESCRIPTOR(descriptor_buffer.as_mut_ptr().cast());
        let result = MakeAbsoluteSD(
            relative,
            Some(absolute),
            descriptor,
            Some(dacl_buffer.as_mut_ptr().cast::<ACL>()),
            dacl,
            Some(sacl_buffer.as_mut_ptr().cast::<ACL>()),
            sacl,
            Some(PSID(owner_buffer.as_mut_ptr().cast())),
            owner,
            Some(PSID(group_buffer.as_mut_ptr().cast())),
            group,
        );
        LocalFree(Some(HLOCAL(relative.0)));
        result?;
        CoInitializeSecurity(
            Some(absolute),
            -1,
            None,
            None,
            RPC_C_AUTHN_LEVEL_PKT_PRIVACY,
            // The WMI providers of System Restore and of shadow storage act on behalf of the caller. With a lower level
            // for the process they answer "access denied", even when each WMI proxy allows impersonation.
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOLE_AUTHENTICATION_CAPABILITIES(EOAC_DISABLE_AAA.0 | EOAC_NO_CUSTOM_MARSHAL.0),
            None,
        )
    }
}
