use std::env;

use syncer::file_tree::FileTreeItem;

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
