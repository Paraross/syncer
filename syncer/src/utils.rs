use std::{iter, path::Path};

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

pub fn get_indent_string(indent_level: usize) -> String {
    iter::repeat_n("  ", indent_level).collect()
}
