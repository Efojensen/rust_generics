struct Val <T>{
    val: T,
}

impl<T> Val<T> {
    fn value(&self) -> &T {
        &self.val
    }
}

fn main() {
    let x = Val{ val: 3.0 };
    let y = Val{ val: "hello".to_string()};

    println!("{}, {}", x.value(), y.value());
}

// struct Point<T, U> {
//     x: T,
//     y: U
// }

// fn main() {
//     let p = Point{ x: 5, y: "hello"};

//     println!("Success!")
// }

// struct Point<T> {
//     x: T,
//     y: T,
// }

// fn main() {
//     let integer = Point { x: 5, y: 10};
//     let float = Point {x: 1.0, y: 4.0};

//     println!("Success!")
// }

// fn main() {
//     assert_eq!(5, sum(2i8, 3i8));
//     assert_eq!(50, sum(30, 20));
//     assert_eq!(2.46, sum(1.23, 1.23));

//     println!("Success");
// }

// fn sum<T: std::ops::Add<Output = T>>(prime: T, secondth: T) -> T{
//     prime + secondth
// }