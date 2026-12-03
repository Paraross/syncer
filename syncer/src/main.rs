#![allow(unused)]

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::{error::Error, net::TcpStream, time::Duration};

use clap::Parser;
use syncer::cmd_args::{Args, ProcessedCommand};
use syncer_lib::file_tree::FileTreeItem;

const DEFAULT_PORT: u16 = 7771;

fn main() {
    let processed_args = Args::parse().process().unwrap();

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
        ProcessedCommand::Send { address, message } => {
            let mut write_stream =
                TcpStream::connect_timeout(&address, Duration::from_secs(1)).unwrap();

            println!("local_addr: {:?}", write_stream.local_addr());
            println!("peer_addr:  {:?}", write_stream.peer_addr());

            let server_connection_listener =
                TcpListener::bind((Ipv4Addr::UNSPECIFIED, DEFAULT_PORT)).unwrap();
            let (mut read_stream, server_address) = server_connection_listener.accept().unwrap();

            println!("server:");
            println!("local_addr: {:?}", read_stream.local_addr());
            println!("peer_addr:  {:?}", read_stream.peer_addr());
            println!("?:          {:?}", server_address);

            write!(write_stream, "{}", message).unwrap();

            let mut read_buffer = Vec::new();
            std::thread::sleep(Duration::from_secs(1));
            println!("chuj");
            read_stream.read_to_end(&mut read_buffer).unwrap();
            println!("{:?}", String::from_utf8(read_buffer).unwrap());
        }
    }
}
