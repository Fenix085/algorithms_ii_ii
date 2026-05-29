use std::{
    fs::File,
    io::{BufReader, prelude::*},
    path::Path,
};

fn words_from_file(filename: impl AsRef<Path>) -> Vec<String>{
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .flat_map(|l| {
            let line = l.expect("Could not parse line");
            line.split_whitespace()
                // Strip punctuation from both ends of the word
                .map(|word| word.trim_matches(|c: char| c.is_ascii_punctuation()).to_lowercase())
                // Remove empty strings if the word was only punctuation (e.g., "-")
                .filter(|word| !word.is_empty())
                .collect::<Vec<String>>()
        })
        .collect()
}

fn linear(words: &Vec<String>, text: &Vec<String>) -> Vec<String> {
    let mut bad_words = Vec::new();

    for i in 0..text.len() {
        let mut found = false;
        for j in 0..words.len() {
            if words[j] == text[i] {
                found = true;
                break;
            }
        }
        if !found {
            bad_words.push(text[i].clone());
        }
    }

    return bad_words
}

fn main() {
    let words = words_from_file("./stuff/english_words.txt");
    let text = words_from_file("./stuff/text.txt");
    let bad_words = linear(&words, &text);
    for word in bad_words {
        println!("{word} is not in the dictionary");
    }
}