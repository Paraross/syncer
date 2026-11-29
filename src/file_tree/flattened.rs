use std::{
    fmt::{self, Display},
    path::PathBuf,
};

#[derive(Debug)]
pub struct FlattenedFileTreeItem {
    pub path: PathBuf,
    pub hash: u64,
}

impl Display for FlattenedFileTreeItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}",
            self.path.to_string_lossy(),
            crate::format_hash_colored(self.hash)
        )
    }
}

#[derive(Debug)]
pub struct FlattenedFileTree {
    pub items: Vec<FlattenedFileTreeItem>,
}

impl Display for FlattenedFileTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for item in &self.items {
            write!(f, "{}", item)?;
        }
        Ok(())
    }
}
