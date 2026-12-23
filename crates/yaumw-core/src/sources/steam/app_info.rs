//! `appinfo.vdf`: what Steam knows about games, including their newest builds.
//!
//! The file has no public description. Its layout is known from projects such
//! as <https://github.com/SteamDatabase/SteamAppInfo>.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// The only version that is supported. Steam updates itself, so older ones do
/// not matter, and newer ones may be entirely different.
const MAGIC: u32 = 0x0756_4429;
/// Size of the fixed part of each entry that follows its length.
const ENTRY_HEADER: usize = 4 + 4 + 8 + 20 + 4 + 20;

const BLOCK: u8 = 0;
const TEXT: u8 = 1;
const NUMBER: u8 = 2;
const DECIMAL: u8 = 3;
const POINTER: u8 = 4;
const COLOUR: u8 = 6;
const LARGE_NUMBER: u8 = 7;
const END: u8 = 8;
const SIGNED_LARGE_NUMBER: u8 = 10;

/// Build numbers by game and branch.
#[derive(Debug, Default)]
pub struct AppInfo(HashMap<u32, HashMap<String, String>>);

impl AppInfo {
    /// Returns nothing if the file is missing or looks different than expected.
    pub fn read(file: &Path) -> Option<Self> {
        parse(&fs::read(file).ok()?)
    }

    pub fn build(&self, game: u32, branch: &str) -> Option<&str> {
        self.0.get(&game)?.get(branch).map(String::as_str)
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        let (bytes, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.bytes(8)?.try_into().ok()?))
    }

    fn text(&mut self) -> Option<&'a [u8]> {
        let length = self.0.iter().position(|byte| *byte == 0)?;
        let text = self.bytes(length)?;
        self.bytes(1)?;
        Some(text)
    }
}

fn parse(data: &[u8]) -> Option<AppInfo> {
    let mut reader = Reader(data);
    if reader.u32()? != MAGIC {
        return None;
    }
    let _universe = reader.u32()?;
    let names = names(data.get(usize::try_from(reader.u64()?).ok()?..)?)?;
    let mut builds = HashMap::new();
    loop {
        let game = reader.u32()?;
        if game == 0 {
            return Some(AppInfo(builds));
        }
        let length = usize::try_from(reader.u32()?).ok()?;
        let content = reader.bytes(length)?.get(ENTRY_HEADER..)?;
        let mut branches = HashMap::new();
        let mut content = Reader(content);
        // A single strange game must not spoil the others.
        if collect(&mut content, &names, &mut branches).is_some() && !branches.is_empty() {
            builds.insert(game, branches);
        }
    }
}

/// All names are stored once at the end of the file.
fn names(data: &[u8]) -> Option<Vec<&[u8]>> {
    let mut reader = Reader(data);
    let count = reader.u32()?;
    (0..count).map(|_| reader.text()).collect()
}

/// Walks through one entry and keeps `…/depots/branches/<branch>/buildid`.
fn collect(
    reader: &mut Reader<'_>,
    names: &[&[u8]],
    branches: &mut HashMap<String, String>,
) -> Option<()> {
    let mut path: Vec<&[u8]> = Vec::new();
    loop {
        let kind = reader.bytes(1)?[0];
        if kind == END {
            if path.pop().is_none() {
                return Some(());
            }
            continue;
        }
        let name = *names.get(usize::try_from(reader.u32()?).ok()?)?;
        let value = match kind {
            BLOCK => {
                path.push(name);
                continue;
            }
            TEXT => String::from_utf8_lossy(reader.text()?).into_owned(),
            NUMBER => reader.u32()?.to_string(),
            LARGE_NUMBER | SIGNED_LARGE_NUMBER => reader.u64()?.to_string(),
            DECIMAL | POINTER | COLOUR => {
                reader.bytes(4)?;
                continue;
            }
            _ => return None,
        };
        if name == b"buildid"
            && let [_, b"depots", b"branches", branch] = path.as_slice()
        {
            branches.insert(String::from_utf8_lossy(branch).into_owned(), value);
        }
    }
}

#[cfg(test)]
pub(super) mod testing {
    use super::*;

    const NAMES: [&str; 4] = ["appinfo", "depots", "branches", "buildid"];

    /// Creates a file like Steam does, with one text per build number.
    pub fn file(games: &[(u32, &[(&str, &str)])]) -> Vec<u8> {
        let mut names: Vec<&str> = NAMES.to_vec();
        let mut content = Vec::new();
        for (game, branches) in games {
            let mut entry = vec![0; ENTRY_HEADER];
            for block in 0..3_u32 {
                entry.push(BLOCK);
                entry.extend(block.to_le_bytes());
            }
            for (branch, build) in *branches {
                entry.push(BLOCK);
                entry.extend(u32::try_from(names.len()).unwrap().to_le_bytes());
                names.push(branch);
                entry.push(TEXT);
                entry.extend(3_u32.to_le_bytes());
                entry.extend(build.as_bytes());
                entry.extend([0, END]);
            }
            entry.extend([END; 4]);
            content.extend(game.to_le_bytes());
            content.extend(u32::try_from(entry.len()).unwrap().to_le_bytes());
            content.extend(entry);
        }
        content.extend(0_u32.to_le_bytes());
        let mut file = MAGIC.to_le_bytes().to_vec();
        file.extend(1_u32.to_le_bytes());
        file.extend((16 + content.len() as u64).to_le_bytes());
        file.extend(content);
        file.extend(u32::try_from(names.len()).unwrap().to_le_bytes());
        for name in names {
            file.extend(name.as_bytes());
            file.push(0);
        }
        file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_are_read_by_branch() {
        let file = testing::file(&[
            (10, &[("public", "5"), ("beta", "6")]),
            (20, &[("public", "7")]),
        ]);
        let info = parse(&file).unwrap();
        assert_eq!(info.build(10, "public"), Some("5"));
        assert_eq!(info.build(10, "beta"), Some("6"));
        assert_eq!(info.build(20, "public"), Some("7"));
        assert_eq!(info.build(20, "beta"), None);
        assert_eq!(info.build(30, "public"), None);
    }

    #[test]
    fn damaged_files_are_rejected_without_a_crash() {
        let file = testing::file(&[(10, &[("public", "5")])]);
        for length in 0..file.len() {
            assert!(parse(&file[..length]).is_none(), "{length}");
        }
        let mut other_version = file;
        other_version[0] += 1;
        assert!(parse(&other_version).is_none());
    }
}
