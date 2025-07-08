struct Point<T> {
    x: T,
    y: T,
}

// impl Point<f64> {
//     fn distance_from_origin(&self) -> f64 {
//         (self.x.powi(2) + self.y.powi(2)).sqrt()
//     }
// }

impl Point<i32> {
    fn distance_from_origin(&self) -> i32 {
        (self.x.pow(2) + self.y.pow(2)).isqrt()
    }
}

fn main() {
    let p = Point{x: 5, y: 10};
    println!("{}", p.distance_from_origin());
}

// struct Point<T, V> {
//     x: T,
//     y: V,
// }

// impl<T, V> Point<T, V> {
//     fn mixup<X, Y>(self, point: Point<X, Y>) -> Point<T, Y> {
//         Point {x: self.x, y: point.y}
//     }
// }

// fn main() {
//     let p1 = Point { x: 5, y: 10 };
//     let p2 = Point { x: "Hello", y: 'F' };

//     let p3 = p1.mixup(p2);

//     assert_eq!(p3.x, 5);
//     assert_eq!(p3.y, 'F');

//     println!("Success!")
// }
// struct Val <T>{
//     val: T,
// }

// impl<T> Val<T> {
//     fn value(&self) -> &T {
//         &self.val
//     }
// }

// fn main() {
//     let x = Val{ val: 3.0 };
//     let y = Val{ val: "hello".to_string()};

//     println!("{}, {}", x.value(), y.value());
// }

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
