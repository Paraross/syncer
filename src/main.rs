use std::error::Error;

use clap::Parser;
use syncer::{cmd_args::Args, file_tree::FileTreeItem};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse().process()?;

    let file_tree_item = FileTreeItem::try_from_path(args.path, &args.ignore).unwrap();

    println!("{}", file_tree_item);

    Ok(())
}
