use std::{env, error::Error, path::PathBuf};

use clap::Parser;
use syncer::file_tree::FileTreeItem;

#[derive(clap::Parser, Debug)]
struct Args {
    #[arg(short, long)]
    path: Option<PathBuf>,
    #[arg(short, long)]
    ignore: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let path = match args.path {
        Some(path) => path,
        None => match env::current_dir() {
            Ok(current_dir) => current_dir,
            Err(_) => {
                return Err("Can't access current directory".into());
            }
        },
    };

    let Ok(path) = path.canonicalize() else {
        let error_message = format!("Path '{}' is incorrect", path.to_string_lossy());
        return Err(error_message.into());
    };

    let file_tree_item = FileTreeItem::try_from_path(path, &args.ignore).unwrap();

    println!("{}", file_tree_item);

    Ok(())
}
