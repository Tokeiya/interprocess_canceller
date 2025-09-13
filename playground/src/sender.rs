use chrono::{Local, format};
use interprocess::local_socket::{
	GenericFilePath, GenericNamespaced, Incoming, Listener, ListenerOptions, prelude::*,
};
use std::io::{Read, Write};
use std::thread;
use std::time::Duration;

pub fn send() -> std::io::Result<()> {
	println!("/tmp/example.socket");
	let name = "/tmp/example.socket".to_fs_name::<GenericFilePath>()?;

	let mut socket = LocalSocketStream::connect(name)?;

	loop {
		thread::sleep(Duration::from_secs(1));
		let now = format!("{}\n", Local::now());
		socket.write_all(now.as_bytes())?;
	}
}

pub fn receive() -> std::io::Result<()> {
	println!("/tmp/example.socketa");
	let name = "/tmp/example.socket".to_fs_name::<GenericFilePath>()?;

	let mut listener = ListenerOptions::new().name(name).create_sync()?;

	println!("Listening...");

	for conn in listener.incoming() {
		if let Ok(mut conn) = conn {
			let mut string = String::new();
			conn.read_to_string(&mut string)?;
			println!("{}", string);

			if string.contains("exit") {
				break;
			}
			drop(conn);
		} else {
			panic!("Error");
		}
	}

	Ok(())
}
