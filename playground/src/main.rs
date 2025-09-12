use crate::point::Point;

mod point;

fn main() {
	let point = point::Point::new("test".to_string(), 1.0, 2.0);

	let str = toml::to_string(&point).unwrap();
	println!("{}", str);

	let foo = toml::from_str::<Point>(&str).unwrap();

	println!("name:{}", foo.name());
	println!("x:{}, y:{}", foo.x(), foo.y());
}
