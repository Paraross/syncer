use std::{fmt::Display, fs::File, io, ops::Deref};

use nu_ansi_term::Color::DarkGray;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileHash(u64);

impl Deref for FileHash {
    type Target = u64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Display for FileHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let padded_hex = format!("{:016x}", self.0);
        let colored = DarkGray.paint(padded_hex);
        write!(f, "{}", colored)
    }
}

pub fn hash_file(file: &File) -> io::Result<FileHash> {
    rapidhash::v3::rapidhash_v3_file(file).map(FileHash)
}
