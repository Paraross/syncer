use std::{
    fmt::{self, Display},
    iter,
    path::PathBuf,
};

use nu_ansi_term::Color::{Blue, Green, Red, Yellow};

use crate::format_hash_colored;

#[derive(Debug, Clone, PartialEq)]
pub struct FileWithHash {
    pub path: PathBuf,
    pub hash: u64,
}

impl Display for FileWithHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}",
            self.path.to_string_lossy(),
            crate::format_hash_colored(self.hash)
        )
    }
}

#[derive(Debug, PartialEq)]
pub struct FileList {
    pub files: Vec<FileWithHash>,
}

impl FileList {
    pub fn diff(&self, other: &Self) -> FileDiffList {
        let mut diffs = FileDiffList::new();

        let mut other_file_states =
            iter::repeat_n(OtherFileDiffState::NotHandled, other.files.len()).collect::<Vec<_>>();
        let mut self_file_states =
            iter::repeat_n(SelfFileDiffState::NotHandled, self.files.len()).collect::<Vec<_>>();

        'outer: for (self_i, file) in self.files.iter().enumerate() {
            for (other_i, other_file) in other.files.iter().enumerate() {
                let paths_equal = file.path == other_file.path;
                let hashes_equal = file.hash == other_file.hash;

                if paths_equal || hashes_equal {
                    other_file_states[other_i] = OtherFileDiffState::Handled;
                    self_file_states[self_i] = SelfFileDiffState::Handled;
                }

                match (paths_equal, hashes_equal) {
                    // same file
                    (true, true) => {
                        continue 'outer;
                    }
                    // content changed
                    (true, false) => {
                        let diff = FileDiff::Update {
                            file: file.clone(),
                            new_hash: other_file.hash,
                        };
                        diffs.push(diff);
                    }
                    // file moved
                    (false, true) => {
                        let diff = FileDiff::Move {
                            from: file.clone(),
                            to: other_file.clone(),
                        };
                        diffs.push(diff);
                    }
                    // nothing
                    (false, false) => {
                        if self_file_states[self_i] != SelfFileDiffState::Handled {
                            self_file_states[self_i] = SelfFileDiffState::Unmatched;
                        }
                    }
                }
            }
        }

        for not_visited_index in other_file_states
            .iter()
            .enumerate()
            .filter_map(|(i, state)| match state {
                OtherFileDiffState::NotHandled => Some(i),
                OtherFileDiffState::Handled => None,
            })
        {
            let created_file = other.files[not_visited_index].clone();
            let created_diff = FileDiff::Create { file: created_file };
            diffs.push(created_diff);
        }

        for unmatched_self_index in self_file_states
            .iter()
            .enumerate()
            .filter_map(|(i, state)| match state {
                SelfFileDiffState::NotHandled => panic!("self file was not handled while diffing"),
                SelfFileDiffState::Handled => None,
                SelfFileDiffState::Unmatched => Some(i),
            })
        {
            let deleted_file = self.files[unmatched_self_index].clone();
            let deleted_diff = FileDiff::Delete { file: deleted_file };
            diffs.push(deleted_diff);
        }

        diffs
    }
}

impl Display for FileList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, file) in self.files.iter().enumerate() {
            write!(f, "{}", file)?;
            if i != self.files.len() - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct FileDiffList {
    file_diffs: Vec<FileDiff>,
}

impl FileDiffList {
    fn new() -> Self {
        Self {
            file_diffs: Vec::new(),
        }
    }

    fn push(&mut self, file_diff: FileDiff) {
        self.file_diffs.push(file_diff);
    }
}

impl Display for FileDiffList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, diff) in self.file_diffs.iter().enumerate() {
            write!(f, "{}", diff)?;
            if i != self.file_diffs.len() - 1 {
                writeln!(f)?;
            }
        }

        Ok(())
    }
}

#[derive(Debug)]
pub enum FileDiff {
    Create {
        file: FileWithHash,
    },
    Delete {
        file: FileWithHash,
    },
    Move {
        from: FileWithHash,
        to: FileWithHash,
    },
    Update {
        file: FileWithHash,
        new_hash: u64,
    },
}

impl Display for FileDiff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            FileDiff::Create { file } => {
                format!(
                    "{} {} {}",
                    Green.paint("CREATED"),
                    file.path.to_string_lossy(),
                    format_hash_colored(file.hash)
                )
            }
            FileDiff::Delete { file } => {
                format!(
                    "{} {} {}",
                    Red.paint("DELETED"),
                    file.path.to_string_lossy(),
                    format_hash_colored(file.hash)
                )
            }
            FileDiff::Move { from, to } => {
                format!(
                    "{} {} {} -> {}",
                    Blue.paint("MOVED  "),
                    from.path.to_string_lossy(),
                    format_hash_colored(from.hash),
                    to.path.to_string_lossy()
                )
            }
            FileDiff::Update { file, new_hash } => {
                format!(
                    "{} {} {} -> {}",
                    Yellow.paint("UPDATED"),
                    file.path.to_string_lossy(),
                    format_hash_colored(file.hash),
                    format_hash_colored(*new_hash)
                )
            }
        };

        write!(f, "{}", message)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SelfFileDiffState {
    NotHandled,
    Handled,
    Unmatched,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum OtherFileDiffState {
    NotHandled,
    Handled,
}
