use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: cargo run --bin wc <file path>");
        std::process::exit(1);
    }

    let file_path = &args[1];

    // read file
    match fs::read_to_string(file_path) {
        Ok(content) => {
            let word_count = content.split_whitespace().count();
            println!("Word count of '{}': {}", file_path, word_count)
        },
        Err(e) => {
            eprintln!("Failed to read file: {}", e);
        }
    }
}