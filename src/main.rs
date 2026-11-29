use std::env;

use syncer::file_tree::FileTreeItem;

fn main() {
    let current_dir = env::current_dir().unwrap();

    let file_tree_item = FileTreeItem::try_from_path(&current_dir).unwrap();

    println!("{}", file_tree_item);
}
