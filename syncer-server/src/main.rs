#![allow(unused)]

use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;
use std::{
    error::Error,
    io::Read,
    net::{Ipv4Addr, SocketAddr, TcpListener},
};

const DEFAULT_PORT: u16 = 7770;

fn main() {
    let socket_address = SocketAddr::from((Ipv4Addr::UNSPECIFIED, DEFAULT_PORT));
    let listener = TcpListener::bind(socket_address).unwrap();

    let read_stream = listener.incoming().next();

    let Some(read_stream) = read_stream else {
        println!("stream is None");
        return;
    };

    let mut read_stream = read_stream.unwrap();

    let mut client_address = read_stream.peer_addr().unwrap();
    let mut client_write_address = SocketAddr::new(client_address.ip(), 7771);
    println!("client address: {:?}", client_write_address);
    let mut write_stream = TcpStream::connect(client_write_address).unwrap();
    println!("local_addr: {:?}", write_stream.local_addr());
    println!("peer_addr:  {:?}", write_stream.peer_addr());

    let mut read_buffer = Vec::new();
    read_stream.read_to_end(&mut read_buffer).unwrap();

    let message = String::from_utf8(read_buffer.clone()).unwrap();

    println!("local_addr: {:?}", read_stream.local_addr());
    println!("peer_addr:  {:?}", read_stream.peer_addr());
    println!("message:    {:?}", message);

    write!(write_stream, "{}", message).unwrap();
    println!("message sent back");

    // read_stream.read_to_end(&mut read_buffer).unwrap();
    // println!("{:.unwrap()}", read_buffer);
}
