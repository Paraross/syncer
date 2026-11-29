use std::{fs::File, io};

use nu_ansi_term::{AnsiGenericString, Color::DarkGray};

pub fn hash_file(file: &File) -> io::Result<u64> {
    rapidhash::v3::rapidhash_v3_file(file)
}

pub fn format_hash(hash: u64) -> String {
    // pad to 16 hex digits with leading zeros
    format!("{:016x}", hash)
}

pub fn format_hash_colored<'a>(hash: u64) -> AnsiGenericString<'a, str> {
    DarkGray.paint(format_hash(hash))
}
