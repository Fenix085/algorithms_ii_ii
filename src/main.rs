use std::{
    collections::HashMap,
    fs::File, io::{
        BufReader,
        prelude::*,
    },
    path::Path, time::Instant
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

#[derive(Debug, Default)]
pub struct TrieNode{
    pub children: HashMap<char, TrieNode>,
    is_end: bool,
}

#[derive(Debug, Default)]
pub struct Trie {
    pub root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Trie { root: TrieNode::default() }
    }
    pub fn insert(&mut self, word: &str) {
        let mut current = &mut self.root;
        for ch in word.chars() {
            current = current.children.entry(ch).or_default();
        }
        return current.is_end = true;
    }

    pub fn search(&self, word: &str) -> bool {
        let mut current = &self.root;
        for ch in word.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return false,
            }
        }
        return current.is_end
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        let mut current = &self.root;
        for ch in prefix.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return false,
            }
        }
        return true
    }

    pub fn build_from_words(words: &Vec<String>) -> Self {
        let mut trie = Trie::new();
        for word in words {
            trie.insert(word);
        }
        trie
    }

    pub fn spell_check(&self, text: &Vec<String>) -> Vec<String> {
        let mut bad_words = Vec::new();
        for word in text {
            if !self.search(word) {
                bad_words.push(word.clone());
            }
        }
        bad_words
    }
}

struct HashMapDict {
    table: Vec<Vec<String>>,
    table_size: usize,
    count: usize,
}
 
impl HashMapDict {
    fn new(size: usize) -> Self {
        HashMapDict {
            table: vec![Vec::new(); size],
            table_size: size,
            count: 0,
        }
    }
 
    fn hash(&self, word: &str) -> usize {
        let mut h: u64 = 0;
        for c in word.chars() {
            h = h.wrapping_mul(31).wrapping_add(c as u64);
        }
        (h as usize) % self.table_size
    }
 
    fn insert(&mut self, word: String) {
        let idx = self.hash(&word);
        // check if already exists
        for existing in &self.table[idx] {
            if *existing == word {
                return;
            }
        }
        self.table[idx].push(word);
        self.count += 1;
    }
 
    fn search(&self, query: &str) -> bool {
        let idx = self.hash(query);
        for existing in &self.table[idx] {
            if existing == query {
                return true;
            }
        }
        false
    }
 
    fn build_from_words(words: &Vec<String>) -> Self {
        // start with a table roughly 2x the expected word count
        // to keep load factor low
        let mut map = HashMapDict::new(words.len() * 2);
        for word in words {
            map.insert(word.clone());
        }
        map
    }
 
    fn spell_check(&self, text: &Vec<String>) -> Vec<String> {
        let mut bad_words = Vec::new();
        for word in text {
            if !self.search(word) {
                bad_words.push(word.clone());
            }
        }
        bad_words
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
    // let bad_words = linear(&words, &text);
    // // for word in bad_words {
    // //     println!("{word} is not in the dictionary");
    // // }
    // println!("Misspelled words (linear): {:?}", bad_words);

    // let tree = BBST::build_from_words(&words);
    // let misspelled = tree.spell_check(&text);

    // println!("Misspelled words (BBST):   {:?}", misspelled);

    // let trie = Trie::build_from_words(&words);
    // let misspelled_trie = trie.spell_check(&text);

    // println!("Misspelled words (Trie):   {:?}", misspelled_trie);

    // let hash = HashMapDict::build_from_words(&words);
    // let misspelled_hash = hash.spell_check(&text);

    // println!("Misspelled words (Hash):   {:?}", misspelled_hash)

    benchmark(&words, &text);
}

fn benchmark(words: &Vec<String>, text: &Vec<String>){
    let fractions = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
    let repeats = 50;

    println!("\n== Build Times ===");

    let build_linear = 0.0_f64;
    println!("Linear:  {:.6}s (no build step)", build_linear);
 
    let start = Instant::now();
    let tree = BBST::build_from_words(&words);
    let build_bbst = start.elapsed().as_secs_f64();
    println!("BBST:    {:.6}s", build_bbst);
 
    let start = Instant::now();
    let trie = Trie::build_from_words(&words);
    let build_trie = start.elapsed().as_secs_f64();
    println!("Trie:    {:.6}s", build_trie);
 
    let start = Instant::now();
    let hash = HashMapDict::build_from_words(&words);
    let build_hash = start.elapsed().as_secs_f64();
    println!("HashMap: {:.6}s", build_hash);

    println!("\n=== Spell Check Times ===");

    let mut csv = std::fs::File::create("results/results_A.csv").unwrap();
    writeln!(csv, "text_length,linear,bbst,trie,hashmap").unwrap();

    for &frac in &fractions{
        let end = (text.len() as f64 * frac) as usize;
        let chunk: Vec<String> = text[..end].to_vec();
        let chunk_len = chunk.len();

        let mut time_linear = 0.0;
        for _ in 0..repeats {
            let start = Instant::now();
            let _ = linear(&words, &chunk);
            time_linear += start.elapsed().as_secs_f64();
        }
        time_linear /= repeats as f64;

        let mut time_bbst = 0.0;
        for _ in 0..repeats {
            let start = Instant::now();
            let _ = tree.spell_check(&chunk);
            time_bbst += start.elapsed().as_secs_f64();
        }
        time_bbst /= repeats as f64;

        let mut time_trie = 0.0;
        for _ in 0..repeats {
            let start = Instant::now();
            let _ = trie.spell_check(&chunk);
            time_trie += start.elapsed().as_secs_f64();
        }
        time_trie /= repeats as f64;

        let mut time_hash = 0.0;
        for _ in 0..repeats {
            let start = Instant::now();
            let _ = hash.spell_check(&chunk);
            time_hash += start.elapsed().as_secs_f64();
        }
        time_hash /= repeats as f64;

        println!(
            "n={:6} | Linear: {:.6}s | BBST: {:.6}s | Trie: {:.6}s | Hash: {:.6}s",
            chunk_len, time_linear, time_bbst, time_trie, time_hash
        );

        writeln!(
            csv,
            "{},{:.8},{:.8},{:.8},{:.8}",
            chunk_len, time_linear, time_bbst, time_trie, time_hash
        ).unwrap();
    }

    println!("Results saved");
}