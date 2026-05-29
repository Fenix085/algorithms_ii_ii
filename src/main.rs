use std::{
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
};

fn lines_from_file(filename: impl AsRef<Path>) -> Vec<String>{
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|l| l.expect("Could not parse line"))
        .collect()
}

// fn linear(vec: Vec<String>, text: String) -> bool{

// }

fn main() {
    let words = lines_from_file("./stuff/english_words.txt");
    // let sentence = ""
    for line in words {
        println!("{:?}", line);
    }
}