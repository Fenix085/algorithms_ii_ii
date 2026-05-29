use std::{
    fs::File,
    io::{BufReader, prelude::*},
    path::Path,
};

struct BBSTNode{
    key: String,
    left: Option<Box<BBSTNode>>,
    right: Option<Box<BBSTNode>>,
    height: i32,
}
impl BBSTNode{
    fn new(key: String) -> Self{
        BBSTNode { 
            key,
            left: None,
            right: None,
            height: 1,
        }
    }
}

struct BBST {
    root: Option<Box<BBSTNode>>,
}
impl BBST {
    fn new() -> Self{
        BBST { root: None }
    }

    fn height(node: &Option<Box<BBSTNode>>) -> i32 {
        match node {
            Some(n) => n.height,
            None => 0,
        }
    }

    fn balance_factor(node: &BBSTNode) -> i32 {
        Self::height(&node.left) - Self::height(&node.right)
    }

    fn update_height(node: &mut BBSTNode) {
        node.height = 1 + std::cmp::max(
            Self::height(&node.right),
            Self::height(&node.left),
        );
    }

    fn rotate_right(mut y: Box<BBSTNode>) -> Box<BBSTNode>{
        let mut x = y.left.take().expect("rotate_right: left child must exist");
        y.left = x.right.take();
        Self::update_height(&mut y);
        x.right = Some(y);
        Self::update_height(&mut x);
        return x
    }

    fn rotate_left(mut x: Box<BBSTNode>) -> Box<BBSTNode>{
        let mut y = x.right.take().expect("rotate_left: right child must exist");
        x.right = y.left.take();
        Self::update_height(&mut x);
        y.left = Some(x);
        Self::update_height(&mut y);
        return y
    }

    fn rebalacnce(mut node: Box<BBSTNode>) -> Box<BBSTNode> {
        Self::update_height(&mut node);
        let bf = Self::balance_factor(&node);

        if bf > 1 {
            if Self::balance_factor(node.left.as_ref().unwrap()) < 0 {
                node.left = Some(Self::rotate_left(node.left.take().unwrap()));
            }
            return Self::rotate_right(node);
        }

        if bf < -1 {
            if Self::balance_factor(node.right.as_ref().unwrap()) > 0 {
                node.right = Some(Self::rotate_right(node.right.take().unwrap()));
            }
            return Self::rotate_left(node);
        }

        return node
    }

    fn insert_recursive(node: Option<Box<BBSTNode>>, key: String) -> Box<BBSTNode> {
        match node {
            None => Box::new(BBSTNode::new(key)),
            Some(mut n) => {
                if key < n.key {
                    n.left = Some(Self::insert_recursive(n.left.take(), key));
                } else if key > n.key {
                    n.right = Some(Self::insert_recursive(n.right.take(), key));
                } else {
                    return n;
                }
                Self::rebalacnce(n)
            }
        }
    }

    fn insert(&mut self, key: String) {
        let root = self.root.take();
        self.root = Some(Self::insert_recursive(root, key));
    }

    fn search_recursive(node: &Option<Box<BBSTNode>>, query: &str) -> bool {
        match node {
            None => false,
            Some(n) => {
                if query == n.key {
                    return true
                } else if query < n.key.as_str() {
                    Self::search_recursive(&n.left, query)
                } else {
                    Self::search_recursive(&n.right, query)
                }
            }
        }
    }

    fn search(&self, query: &str) -> bool {
        Self::search_recursive(&self.root, query)
    }

    fn build_from_words(words: &Vec<String>) -> Self {
        let mut tree = BBST::new();
        for word in words {
            tree.insert(word.clone());
        }
        return tree;
    }

    fn spell_check(&self, text: &Vec<String>) -> Vec<String> {
        let mut bad_words = Vec::new();
        for word in text {
            if !self.search(word) {
                bad_words.push(word.clone());
            }
        }
        return bad_words;
    }
}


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

    let tree = BBST::build_from_words(&words);
    let misspelled = tree.spell_check(&text);

    println!("Misspelled words: {:?}", misspelled)
}