use crate::point::Point;
use crate::sender::{receive, send};
use interprocess::local_socket::{GenericFilePath, GenericNamespaced, prelude::*};
use std::env::Args;

mod point;
mod sender;

#[derive(Debug)]
pub struct Value(i64);

impl From<i64> for Value {
	fn from(value: i64) -> Self {
		Self(value)
	}
}

impl From<Value> for i64 {
	fn from(value: Value) -> Self {
		value.0
	}
}

impl Value {
	pub fn get(&self) -> i64 {
		self.0
	}

	pub fn set(&mut self, value: i64) {
		self.0 = value;
	}
}

fn main() {
	receive().unwrap();
}

fn foo(f: impl Fn()) {
	f()
}
