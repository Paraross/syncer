use std::{env, error::Error, path::PathBuf};

#[derive(clap::Parser, Debug)]
pub struct Args {
    #[arg(short, long)]
    path: Option<PathBuf>,
    #[arg(short, long)]
    ignore: Vec<String>,
}

impl Args {
    pub fn process(self) -> Result<ProcessedArgs, Box<dyn Error>> {
        Ok(ProcessedArgs {
            path: Self::process_path(self.path)?,
            ignore: self.ignore,
        })
    }

    fn process_path(path: Option<PathBuf>) -> Result<PathBuf, Box<dyn Error>> {
        let path = match path {
            Some(path) => path,
            None => match env::current_dir() {
                Ok(current_dir) => current_dir,
                Err(_) => {
                    let error_message = "Can't access current directory";
                    return Err(error_message.into());
                }
            },
        };

        let Ok(path) = path.canonicalize() else {
            let error_message = format!("Path '{}' is incorrect", path.to_string_lossy());
            return Err(error_message.into());
        };

        Ok(path)
    }
}

#[derive(Debug)]
pub struct ProcessedArgs {
    pub path: PathBuf,
    pub ignore: Vec<String>,
}
