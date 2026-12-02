mod flattened;

use std::{
    fmt::{self, Display},
    fs::{self, File},
    iter, mem,
    path::Path,
};

use nu_ansi_term::Color::Blue;

use crate::{
    FileNameString,
    file_tree::flattened::{FileList, FileWithHash},
};

#[derive(Debug, PartialEq)]
pub enum FileTreeItem {
    File { name: String, hash: u64 },
    Dir { name: String, items: Vec<Self> },
}

impl FileTreeItem {
    pub fn try_from_path(path: impl AsRef<Path>, dirs_to_skip: &[String]) -> Option<Self> {
        let path = path.as_ref();

        if path.is_file() {
            let file_name = path.file_name_string().unwrap();
            Self::file(path, file_name)
        } else if path.is_dir() {
            let dir_name = path.file_name_string().unwrap();

            if dirs_to_skip.contains(&dir_name) {
                return None;
            }

            Self::dir(path, dir_name, dirs_to_skip)
        } else {
            None
        }
    }

    pub fn flatten(&self) -> FileList {
        let mut files = Vec::new();
        self.flatten_inner_top_level("", &mut files);
        FileList { files }
    }

    /// Skips the topmost directory.
    fn flatten_inner_top_level(
        &self,
        current_path: impl AsRef<Path>,
        file_paths: &mut Vec<FileWithHash>,
    ) {
        let current_path = current_path.as_ref();

        match self {
            Self::File { name, hash } => {
                file_paths.push(FileWithHash {
                    path: current_path.join(name),
                    hash: *hash,
                });
            }
            Self::Dir { items, .. } => {
                for item in items {
                    let mut new_paths = Vec::new();
                    item.flatten_inner(current_path, &mut new_paths);
                    file_paths.extend(new_paths);
                }
            }
        }
    }

    fn flatten_inner(&self, current_path: impl AsRef<Path>, file_paths: &mut Vec<FileWithHash>) {
        let current_path = current_path.as_ref();

        match self {
            Self::File { name, hash } => {
                file_paths.push(FileWithHash {
                    path: current_path.join(name),
                    hash: *hash,
                });
            }
            Self::Dir { name, items } => {
                for item in items {
                    let mut new_paths = Vec::new();
                    item.flatten_inner(current_path.join(name), &mut new_paths);
                    file_paths.extend(new_paths);
                }
            }
        }
    }

    pub fn write_top_level(
        &self,
        f: &mut fmt::Formatter<'_>,
        indent_level: usize,
        file_hash_padding: Option<usize>,
    ) -> fmt::Result {
        match self {
            Self::File { name, hash } => {
                Self::write_file(f, name, *hash, indent_level, file_hash_padding)
            }
            Self::Dir { items, .. } => {
                for item in items {
                    item.write(f, indent_level, file_hash_padding)?;
                }

                Ok(())
            }
        }
    }

    pub fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        indent_level: usize,
        file_hash_padding: Option<usize>,
    ) -> fmt::Result {
        match self {
            Self::File { name, hash } => {
                Self::write_file(f, name, *hash, indent_level, file_hash_padding)
            }
            Self::Dir { name, items } => {
                Self::write_dir(f, name, items, indent_level, file_hash_padding.is_some())
            }
        }
    }

    fn file(path: impl AsRef<Path>, name: impl Into<String>) -> Option<Self> {
        let file = File::open(path).unwrap();
        let hash = crate::hash_file(&file).unwrap();

        Some(Self::File {
            name: name.into(),
            hash,
        })
    }

    fn dir(
        path: impl AsRef<Path>,
        name: impl Into<String>,
        dirs_to_skip: &[String],
    ) -> Option<Self> {
        let mut items = fs::read_dir(path)
            .unwrap()
            .filter_map(|entry| Self::try_from_path(entry.unwrap().path(), dirs_to_skip))
            .collect::<Vec<_>>();

        items.sort_by(|a, b| {
            if mem::discriminant(a) != mem::discriminant(b) {
                a.sort_order().cmp(&b.sort_order())
            } else {
                a.name().cmp(b.name())
            }
        });

        Some(Self::Dir {
            name: name.into(),
            items,
        })
    }

    fn write_file(
        f: &mut fmt::Formatter<'_>,
        name: impl AsRef<str>,
        hash: u64,
        indent_level: usize,
        hash_padding: Option<usize>,
    ) -> fmt::Result {
        let name = name.as_ref();

        let padding_string = hash_padding.map_or_default(|hash_padding| {
            if hash_padding <= name.len() {
                String::new()
            } else {
                let padding_amount = hash_padding - name.len();
                iter::repeat_n(' ', padding_amount).collect()
            }
        });

        let colored_hash_string = crate::format_hash_colored(hash);

        Self::write_indent_string(f, indent_level)?;
        writeln!(f, "{}{} {}", name, padding_string, colored_hash_string)
    }

    fn write_dir(
        f: &mut fmt::Formatter<'_>,
        name: impl AsRef<str>,
        items: &[Self],
        indent_level: usize,
        pad_file_hashes: bool,
    ) -> fmt::Result {
        let name = name.as_ref();

        let colored_name = Blue.paint(format!("{}/", name));

        Self::write_indent_string(f, indent_level)?;
        writeln!(f, "{}", colored_name)?;

        let file_hash_padding = if pad_file_hashes {
            items
                .iter()
                .filter_map(|item| match item {
                    Self::File { name, .. } => Some(name.len()),
                    Self::Dir { .. } => None,
                })
                .max()
                .or(Some(0))
        } else {
            None
        };

        for item in items {
            item.write(f, indent_level + 1, file_hash_padding)?;
        }

        Ok(())
    }

    fn write_indent_string(f: &mut fmt::Formatter<'_>, indent_level: usize) -> fmt::Result {
        write!(f, "{}", crate::get_indent_string(indent_level))
    }

    fn name(&self) -> &str {
        match self {
            Self::File { name, .. } => name,
            Self::Dir { name, .. } => name,
        }
    }

    fn sort_order(&self) -> u32 {
        match self {
            Self::File { .. } => 0,
            Self::Dir { .. } => 1,
        }
    }
}

impl Display for FileTreeItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, 0, Some(0))
    }
}
