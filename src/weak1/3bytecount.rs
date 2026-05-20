use std::io::{stdin, Read};

fn main() {
    let mut buffer = Vec::with_capacity(1024);

    match stdin().read_to_end(&mut buffer) {
        Ok(bytes) => println!("{}", bytes),
        Err(err) => eprintln!("failed to read from stdin: err {}", err),
    }
}