use std::io::{stdin, Read};

fn main() {
    let mut words = String::new();

    if let Err(err) = stdin().read_to_string(&mut words) {
        eprintln!("failed to read from stdin: err {}", err);
        return
    }

    println!(
        "lines {}, words {}, bytes {}",
        words.lines().count(),
        words.split_whitespace().count(),
        words.as_bytes().len()
    )
}