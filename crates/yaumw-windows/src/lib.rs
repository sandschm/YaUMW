//! Everything that has to talk to Windows directly.
//!
//! The other crates forbid `unsafe` code. This one keeps it in a few small
//! modules with safe functions.

pub mod credentials;
pub mod file_version;
pub mod packaged;
pub mod process;
pub mod shell;
pub mod signature;
mod text;
pub mod winget;

/// What Windows says about one of its error codes, if it knows it.
pub fn message(code: u32) -> Option<String> {
    let error = windows::core::Error::from_hresult(windows::core::HRESULT(code.cast_signed()));
    let text = error.message();
    let text = text.trim_end_matches('.');
    // Windows has a text of this kind for codes that it does not know.
    let is_known = !text.is_empty() && !text.to_lowercase().contains("(0x");
    is_known.then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_codes_of_windows_have_a_text() {
        assert!(super::message(0x8007_3D28).is_some());
        assert_eq!(super::message(0x8A15_0006), None);
    }
}
