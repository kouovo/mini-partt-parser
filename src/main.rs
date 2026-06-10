use std::io::BufRead;

use mini_partt_parser::parser::expr;

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let s = expr(&line);
        println!("{}", s)
    }
}
