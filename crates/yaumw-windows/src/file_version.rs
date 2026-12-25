//! What a program file says about itself, as shown in its properties.

use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::core::PCWSTR;

use crate::text::wide;

/// Used if a file does not list its languages: American English in Unicode.
const DEFAULT_LANGUAGE: (u16, u16) = (0x0409, 0x04B0);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileVersion {
    pub product: Option<String>,
    pub company: Option<String>,
    pub product_version: Option<String>,
    pub file_version: Option<String>,
}

/// Returns nothing but empty fields for files without such information.
pub fn read(file: &Path) -> FileVersion {
    let Some(data) = load(file) else {
        return FileVersion::default();
    };
    let (language, code_page) = first_language(&data).unwrap_or(DEFAULT_LANGUAGE);
    let text = |name: &str| {
        let key = format!(r"\StringFileInfo\{language:04x}{code_page:04x}\{name}");
        let units: Vec<u16> = query(&data, &key, 2)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .take_while(|unit| *unit != 0)
            .collect();
        let text = String::from_utf16_lossy(&units).trim().to_owned();
        Some(text).filter(|text| !text.is_empty())
    };
    FileVersion {
        product: text("ProductName"),
        company: text("CompanyName"),
        product_version: text("ProductVersion"),
        file_version: text("FileVersion"),
    }
}

fn load(file: &Path) -> Option<Vec<u8>> {
    let name = wide(file);
    let name = PCWSTR(name.as_ptr());
    // SAFETY: `name` is terminated and outlives the call.
    let size = unsafe { GetFileVersionInfoSizeW(name, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0; usize::try_from(size).ok()?];
    // SAFETY: The buffer is as large as Windows has asked for.
    unsafe { GetFileVersionInfoW(name, None, size, data.as_mut_ptr().cast()) }.ok()?;
    Some(data)
}

fn first_language(data: &[u8]) -> Option<(u16, u16)> {
    match query(data, r"\VarFileInfo\Translation", 1)? {
        [a, b, c, d, ..] => Some((u16::from_le_bytes([*a, *b]), u16::from_le_bytes([*c, *d]))),
        _ => None,
    }
}

/// Windows counts texts in characters of two bytes, but other values in bytes.
fn query<'a>(data: &'a [u8], key: &str, unit: usize) -> Option<&'a [u8]> {
    let key = wide(key);
    let mut value: *mut c_void = std::ptr::null_mut();
    let mut length = 0;
    // SAFETY: `data` comes from `GetFileVersionInfoW`, and `key` is terminated.
    let is_found = unsafe {
        VerQueryValueW(
            data.as_ptr().cast(),
            PCWSTR(key.as_ptr()),
            &mut value,
            &mut length,
        )
    };
    if !is_found.as_bool() || value.is_null() {
        return None;
    }
    // The value is a part of `data`, so its position is safe to check.
    let start = (value as usize).checked_sub(data.as_ptr() as usize)?;
    let length = usize::try_from(length).ok()?.checked_mul(unit)?;
    data.get(start..start.checked_add(length)?.min(data.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_of_windows_describe_themselves() {
        let version = read(Path::new(r"C:\Windows\System32\cmd.exe"));
        assert_eq!(version.company.as_deref(), Some("Microsoft Corporation"));
        assert!(version.product_version.unwrap().starts_with("10."));
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("plain.exe");
        std::fs::write(&file, "no program").unwrap();
        assert_eq!(read(&file), FileVersion::default());
    }
}
