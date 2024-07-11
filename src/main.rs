use std::io::{self, BufRead};
use titlecase::titlecase;

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        match line {
            Ok(line) => {
                // title case trims which is a bummer for our usecase :(
                // so we grab the leading and trailing whitespace and insert
                // it back in the final string
                let leading = &line[..line.len() - line.trim_start().len()];
                let trailing = &line[line.trim_end().len()..];
                let titled = titlecase(&line);

                println!("{}{}{}", leading, titled, trailing)
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }
}
