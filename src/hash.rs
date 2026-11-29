use std::{fs::File, io};

pub fn hash_file(file: &File) -> io::Result<u64> {
    rapidhash::v3::rapidhash_v3_file(file)
}
