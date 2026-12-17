use std::env;
use std::io::{self, Read};
use std::process;

use rs_tiny_compiler::compile;

fn main() {
    let src = if let Some(arg) = env::args().nth(1) {
        arg
    } else {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .expect("failed to read stdin");
        buf
    };

    match compile(&src) {
        Ok(c_code) => println!("{c_code}"),
        Err(err) => {
            eprintln!("{err}");
            process::exit(1);
        }
    }
}
