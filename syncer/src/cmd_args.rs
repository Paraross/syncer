use std::{env, error::Error, net::SocketAddr, path::PathBuf, str::FromStr};

#[derive(clap::Parser, Debug)]
pub struct Args {
    #[arg(short, long)]
    ignore: Vec<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Subcommand, Debug)]
pub enum Command {
    List { path: Option<PathBuf> },
    Diff { path1: PathBuf, path2: PathBuf },
    Send { address: String, message: String },
}

impl Command {
    pub fn process(self) -> Result<ProcessedCommand, Box<dyn Error>> {
        match self {
            Self::List { path } => Ok(ProcessedCommand::List {
                path: Self::process_path(path)?,
            }),
            Self::Diff { path1, path2 } => {
                let Ok(path1) = path1.canonicalize() else {
                    let error_message =
                        format!("Path 1 '{}' is incorrect", path1.to_string_lossy());
                    return Err(error_message.into());
                };
                let Ok(path2) = path2.canonicalize() else {
                    let error_message =
                        format!("Path 2 '{}' is incorrect", path2.to_string_lossy());
                    return Err(error_message.into());
                };

                Ok(ProcessedCommand::Diff { path1, path2 })
            }
            Command::Send { address, message } => {
                // let address = Ipv4Addr::from_str(&address)?;
                let address = SocketAddr::from_str(&address)?;

                Ok(ProcessedCommand::Send { address, message })
            }
        }
    }

    /// Returns the absolute form of the passed `path` or the current working directory if `None`.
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

impl Args {
    pub fn process(self) -> Result<ProcessedArgs, Box<dyn Error>> {
        Ok(ProcessedArgs {
            command: self.command.process()?,
            ignore: self.ignore,
        })
    }
}

#[derive(Debug)]
pub struct ProcessedArgs {
    pub command: ProcessedCommand,
    pub ignore: Vec<String>,
}

#[derive(Debug)]
pub enum ProcessedCommand {
    List {
        path: PathBuf,
    },
    Diff {
        path1: PathBuf,
        path2: PathBuf,
    },
    Send {
        address: SocketAddr,
        message: String,
    },
}
