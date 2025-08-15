pub type Result<T> = anyhow::Result<T>;

pub fn greet(name: &str) {
    println!("👋 Hello, {name}");
}