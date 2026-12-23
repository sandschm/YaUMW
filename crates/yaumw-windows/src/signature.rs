//! Checks who signed a program.

use std::path::Path;

use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CHOICE_FILE, WTD_REVOKE_WHOLECHAIN, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
    WTD_UI_NONE, WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain,
    WTHelperProvDataFromStateData, WinVerifyTrust,
};
use windows::core::PCWSTR;

use crate::text::wide;

/// The windowless mode of `WinVerifyTrust`.
const NO_WINDOW: HWND = HWND(-1_isize as *mut _);

/// Returns the name in the certificate, but only if Windows trusts it and the
/// file is unchanged.
pub fn trusted_signer(file: &Path) -> Option<String> {
    let path = wide(file);
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        dwStateAction: WTD_STATEACTION_VERIFY,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: All structures are complete and outlive both calls. The second
    // call releases what the first one has allocated.
    unsafe {
        let result = WinVerifyTrust(NO_WINDOW, &mut action, (&raw mut data).cast());
        let name = (result == 0).then(|| signer(data.hWVTStateData)).flatten();
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(NO_WINDOW, &mut action, (&raw mut data).cast());
        name
    }
}

/// # Safety
/// `state` must come from a successful check that has not been closed yet.
unsafe fn signer(state: HANDLE) -> Option<String> {
    // SAFETY: Every step returns null instead of an invalid pointer.
    unsafe {
        let data = WTHelperProvDataFromStateData(state);
        if data.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(data, 0, false, 0);
        if signer.is_null() {
            return None;
        }
        let certificate = WTHelperGetProvCertFromChain(signer, 0);
        if certificate.is_null() {
            return None;
        }
        let mut name = [0; 256];
        let length = CertGetNameStringW(
            (*certificate).pCert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            None,
            Some(&mut name),
        );
        let length = (length as usize).saturating_sub(1);
        (length > 0).then(|| String::from_utf16_lossy(&name[..length]))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    /// Part of every Windows installation, with a signature inside the file.
    const SIGNED: &str = r"C:\Windows\explorer.exe";

    #[test]
    fn signed_programs_name_their_publisher() {
        let signer = trusted_signer(Path::new(SIGNED)).unwrap();
        assert!(signer.starts_with("Microsoft"), "{signer}");
    }

    #[test]
    fn changed_and_unsigned_files_are_not_trusted() {
        let folder = TempDir::new().unwrap();
        let file = folder.path().join("changed.exe");
        let mut content = fs::read(SIGNED).unwrap();
        let middle = content.len() / 2;
        content[middle] ^= 1;
        fs::write(&file, content).unwrap();
        assert_eq!(trusted_signer(&file), None);
        fs::write(&file, "text").unwrap();
        assert_eq!(trusted_signer(&file), None);
        assert_eq!(trusted_signer(&folder.path().join("missing")), None);
    }
}
