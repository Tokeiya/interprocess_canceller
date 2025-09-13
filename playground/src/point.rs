use serde::de::{Error as DeError, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::point;
use std::borrow::Cow;
use std::fmt::Formatter;

pub struct Point {
	name: String,
	x: f64,
	y: f64,
}

impl Point {
	pub fn new(name: String, x: f64, y: f64) -> Point {
		Point { name, x, y }
	}

	pub fn name(&self) -> &String {
		&self.name
	}
	pub fn x(&self) -> f64 {
		self.x
	}
	pub fn y(&self) -> f64 {
		self.y
	}
}

impl Serialize for Point {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		let mut map = serializer.serialize_map(Some(3))?;
		map.serialize_entry("name", &self.name)?;
		map.serialize_entry("x", &self.x)?;
		map.serialize_entry("y", &self.y)?;
		map.end()
	}
}

pub struct PointVisitor;

impl<'de> Visitor<'de> for PointVisitor {
	type Value = Point;

	fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
		write!(formatter, "mapped struct Point")
	}

	fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
	where
		A: MapAccess<'de>,
	{
		let mut name: Option<String> = None;
		let mut x = None;
		let mut y = None;

		while let Some(key) = map.next_key::<Cow<'de, str>>()? {
			match key.as_ref() {
				"name" => name = map.next_value()?,
				"x" => x = map.next_value()?,
				"y" => y = map.next_value()?,
				_ => return Err(DeError::unknown_field(&key, &["name", "x", "y"])),
			}
		}

		Ok(Point::new(
			name.ok_or(DeError::missing_field("name"))?,
			x.ok_or(DeError::missing_field("x"))?,
			y.ok_or(DeError::missing_field("y"))?,
		))
	}
}

impl<'de> Deserialize<'de> for Point {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		deserializer.deserialize_map(PointVisitor)
	}
}

pub fn serde_sample() {
	let point = point::Point::new("test".to_string(), 1.0, 2.0);

	let str = toml::to_string(&point).unwrap();
	println!("{}", str);

	let foo = toml::from_str::<Point>(&str).unwrap();

	println!("name:{}", foo.name());
	println!("x:{}, y:{}", foo.x(), foo.y());
}
