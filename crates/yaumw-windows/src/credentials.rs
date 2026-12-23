//! The Windows Credential Manager.

use std::slice;

use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{
    CRED_MAX_CREDENTIAL_BLOB_SIZE, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW,
    CredDeleteW, CredFree, CredReadW, CredWriteW,
};
use windows::core::{Error, PCWSTR, PWSTR, Result};

use crate::text::wide;

/// Enough for every token seen so far, which have up to 3000 characters.
const MAX_PARTS: usize = 8;

/// Reads a value, or `None` if there is none.
pub fn read(name: &str) -> Result<Option<Vec<u8>>> {
    let mut value = Vec::new();
    for index in 0..MAX_PARTS {
        match read_part(&part_name(name, index))? {
            Some(part) => value.extend(part),
            None if index == 0 => return Ok(None),
            None => break,
        }
    }
    Ok(Some(value))
}

/// Windows limits the size of one entry, so long values use several.
pub fn write(name: &str, value: &[u8]) -> Result<()> {
    // Parts of an older, longer value must not remain.
    delete(name)?;
    for (index, part) in value
        .chunks(CRED_MAX_CREDENTIAL_BLOB_SIZE as usize)
        .enumerate()
    {
        write_part(&part_name(name, index), part)?;
    }
    Ok(())
}

pub fn delete(name: &str) -> Result<()> {
    for index in 0..MAX_PARTS {
        let target = wide(part_name(name, index));
        // SAFETY: `target` is terminated and outlives the call.
        let result = unsafe { CredDeleteW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None) };
        match result {
            Err(error) if is_missing(&error) => return Ok(()),
            result => result?,
        }
    }
    Ok(())
}

fn part_name(name: &str, index: usize) -> String {
    match index {
        0 => name.to_owned(),
        _ => format!("{name}/{}", index + 1),
    }
}

fn is_missing(error: &Error) -> bool {
    error.code() == ERROR_NOT_FOUND.to_hresult()
}

fn read_part(name: &str) -> Result<Option<Vec<u8>>> {
    let target = wide(name);
    let mut credential: *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: `target` is terminated and `credential` is a valid place for the
    // result.
    let result = unsafe {
        CredReadW(
            PCWSTR(target.as_ptr()),
            CRED_TYPE_GENERIC,
            None,
            &mut credential,
        )
    };
    match result {
        Err(error) if is_missing(&error) => return Ok(None),
        result => result?,
    }
    // SAFETY: Windows has filled in the credential. It is copied before it is
    // released, and never used again.
    unsafe {
        let blob = &*credential;
        let value = if blob.CredentialBlob.is_null() {
            Vec::new()
        } else {
            slice::from_raw_parts(blob.CredentialBlob, blob.CredentialBlobSize as usize).to_vec()
        };
        CredFree(credential.cast());
        Ok(Some(value))
    }
}

fn write_part(name: &str, value: &[u8]) -> Result<()> {
    let mut target = wide(name);
    let mut value = value.to_vec();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_mut_ptr()),
        CredentialBlobSize: u32::try_from(value.len()).unwrap_or(u32::MAX),
        CredentialBlob: value.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: All pointers refer to local buffers that outlive the call.
    unsafe { CredWriteW(&credential, 0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_values_survive_and_leave_nothing_behind() {
        let name = format!("YaUMW-test-{}", std::process::id());
        assert_eq!(read(&name).unwrap(), None);
        let long: Vec<u8> = (0..6000).map(|index| b'a' + (index % 26) as u8).collect();
        write(&name, &long).unwrap();
        assert_eq!(read(&name).unwrap(), Some(long));
        write(&name, b"short").unwrap();
        assert_eq!(read(&name).unwrap(), Some(b"short".to_vec()));
        delete(&name).unwrap();
        assert_eq!(read(&name).unwrap(), None);
        delete(&name).unwrap();
    }
}
