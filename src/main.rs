fn main() {
    assert_eq!(5, sum(2i8, 3i8));
    assert_eq!(50, sum(30, 20));
    assert_eq!(2.46, sum(1.23, 1.23));

    println!("Success");
}

fn sum<T: std::ops::Add<Output = T>>(prime: T, secondth: T) -> T{
    prime + secondth
}