use rust_101::greet;

fn main() {
    greet("basics");
    let nums = vec![1, 2, 3, 4];
    let sum: i32 = nums.iter().sum();
    println!("sum: {sum}");
}