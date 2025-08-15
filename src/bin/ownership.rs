use rust_101::Result;

fn main() -> Result<()>{
    let hello = String::from("hello");
    borrows_data(&hello);
    takes_ownership(hello);
    // println!("{hello}");
    Ok(())
}

fn borrows_data(s: &String) {
    println!("borrowed data: {}", s);
}

fn takes_ownership(mut s: String) {
    s.push_str(" world");
    println!("{s}");
}