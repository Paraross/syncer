use std::{
    env,
    fmt::{self, Display},
    fs::{self, File},
    iter, mem,
    path::Path,
};

use nu_ansi_term::Color::{Blue, DarkGray};

const DIRS_TO_SKIP: &[&str] = &["target"];

pub trait FileNameString {
    fn file_name_string(&self) -> Option<String>;
}

impl<P: AsRef<Path>> FileNameString for P {
    fn file_name_string(&self) -> Option<String> {
        self.as_ref()
            .file_name()
            .map(|file_name| file_name.to_string_lossy().into())
    }
}

#[derive(Debug, PartialEq)]
pub enum FileTreeItem {
    File { name: String, hash: u64 },
    Dir { name: String, items: Vec<Self> },
}

impl FileTreeItem {
    pub fn try_from_path(path: impl AsRef<Path>) -> Option<Self> {
        let path = path.as_ref();

        if path.is_file() {
            let file_name = path.file_name_string().unwrap();
            Self::file(path, file_name)
        } else if path.is_dir() {
            let dir_name = path.file_name_string().unwrap();

            if DIRS_TO_SKIP.contains(&dir_name.as_str()) {
                return None;
            }

            Self::dir(path, dir_name)
        } else {
            None
        }
    }

    pub fn write_top_level(
        &self,
        f: &mut fmt::Formatter<'_>,
        indent_level: usize,
        file_hash_padding: usize,
    ) -> fmt::Result {
        match self {
            Self::File { name, hash } => {
                Self::write_file(f, name, *hash, indent_level, file_hash_padding)
            }
            Self::Dir { name: _, items } => {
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
        file_hash_padding: usize,
    ) -> fmt::Result {
        match self {
            Self::File { name, hash } => {
                Self::write_file(f, name, *hash, indent_level, file_hash_padding)
            }
            Self::Dir { name, items } => Self::write_dir(f, name, items, indent_level),
        }
    }

    fn file(path: impl AsRef<Path>, name: impl Into<String>) -> Option<Self> {
        let file = File::open(path).unwrap();
        let hash = syncer::hash::hash_file(&file).unwrap();

        Some(Self::File {
            name: name.into(),
            hash,
        })
    }

    fn dir(path: impl AsRef<Path>, name: impl Into<String>) -> Option<Self> {
        let mut items = fs::read_dir(path)
            .unwrap()
            .filter_map(|entry| Self::try_from_path(entry.unwrap().path()))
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
        hash_padding: usize,
    ) -> fmt::Result {
        let name = name.as_ref();
        let padding_amount = hash_padding - name.len();
        let padding_string = iter::repeat_n(' ', padding_amount).collect::<String>();

        writeln!(
            f,
            "{}{}{} {}",
            get_indent_string(indent_level),
            name,
            padding_string,
            DarkGray.paint(format!("{:x}", hash)),
        )
    }

    fn write_dir(
        f: &mut fmt::Formatter<'_>,
        name: impl AsRef<str>,
        items: &[Self],
        indent_level: usize,
    ) -> fmt::Result {
        let name = name.as_ref();

        let file_hash_padding = items
            .iter()
            .filter_map(|item| match item {
                Self::File { name, hash: _ } => Some(name.len()),
                Self::Dir { .. } => None,
            })
            .max()
            .unwrap_or(0);

        writeln!(
            f,
            "{}{}",
            get_indent_string(indent_level),
            Blue.paint(format!("{}/", name)),
        )?;

        for item in items {
            item.write(f, indent_level + 1, file_hash_padding)?;
        }

        Ok(())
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
        self.write(f, 0, 0)
    }
}

// pub struct FileTree {
//     root: FileTreeItem,
// }
//
// impl FileTree {
//     pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
//         FileTreeItem::try_from_path(path).map(|file_tree_item| Self {
//             root: file_tree_item,
//         })
//     }
// }

fn main() {
    let current_dir = env::current_dir().unwrap();

    let file_tree_item = FileTreeItem::try_from_path(&current_dir).unwrap();

    println!("{}", file_tree_item);
}

pub fn get_indent_string(indent_level: usize) -> String {
    iter::repeat_n("  ", indent_level).collect()
}
