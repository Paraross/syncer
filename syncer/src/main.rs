use std::error::Error;

use clap::Parser;
use syncer::cmd_args::{Args, ProcessedCommand};
use syncer_lib::file_tree::FileTreeItem;

fn main() -> Result<(), Box<dyn Error>> {
    let processed_args = Args::parse().process()?;

    let dirs_to_skip = &processed_args.ignore;

    match processed_args.command {
        ProcessedCommand::List { path } => {
            let file_tree_item = FileTreeItem::try_from_path(path, dirs_to_skip).unwrap();
            println!("{}", file_tree_item);
        }
        ProcessedCommand::Diff { path1, path2 } => {
            let file_tree1 = FileTreeItem::try_from_path(path1, dirs_to_skip).unwrap();
            let file_tree2 = FileTreeItem::try_from_path(path2, dirs_to_skip).unwrap();

            let file_list1 = file_tree1.flatten();
            let file_list2 = file_tree2.flatten();

            let diffs = file_list1.diff(&file_list2);

            println!("{}", diffs);
        }
    }

    Ok(())
}
