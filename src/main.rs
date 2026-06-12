use std::{
    collections::{HashMap, VecDeque},
    fs::{self, File}, io::{
        BufReader,
        prelude::*,
    },
    path::Path, time::Instant
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCATED.fetch_add(l.size(), Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        ALLOCATED.fetch_sub(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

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
struct TPTNode {
    ch: u8,
    lo: Option<Box<TPTNode>>,
    eq: Option<Box<TPTNode>>,
    hi: Option<Box<TPTNode>>,
    is_end: bool,
}

#[derive(Debug, Default)]
pub struct Trie {
    pub root: TrieNode,
}

trait Dictionary {
    fn build(words: &[String]) -> Self;
    fn search(&self, word: &str) -> bool;

    fn spell_check(&self, text: &[String]) -> Vec<String> {
        text.iter()
            .filter(|w| !self.search(w))
            .cloned()
            .collect()
    }
}

impl Dictionary for Trie {
    fn build(words: &[String]) -> Self {
        let mut trie = Trie::new();
        for w in words {
            trie.insert(w);
        }
        trie
    }

    fn search(&self, word: &str) -> bool {
        Trie::search(self, word)
    }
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

struct TPT {
    root: Option<Box<TPTNode>>,
}
impl TPT {
    fn insert(&mut self, word: &[u8]) {
        if word.is_empty() {return;}
        self.root = Some(Self::insert_node(self.root.take(), word, 0));
    }

    fn insert_node(node: Option<Box<TPTNode>>, word: &[u8], i: usize) -> Box<TPTNode> {
        let c = word[i];
        let mut n = node.unwrap_or_else(|| Box::new(TPTNode {
            ch: c, lo: None, eq: None, hi: None, is_end: false,
        }));

        if c < n.ch {
            n.lo = Some(Self::insert_node(n.lo.take(), word, i))
        } else if c > n.ch {
            n.hi = Some(Self::insert_node(n.hi.take(), word, i));
        } else if i + 1 == word.len() {
            n.is_end = true;
        } else {
            n.eq = Some(Self::insert_node(n.eq.take(), word, i + 1));
        }
        n
    }
    fn insert_median(&mut self, sorted: &[&String]){
        if sorted.is_empty() {return;}
        let mid = sorted.len() / 2;
        self.insert(sorted[mid].as_bytes());
        self.insert_median(&sorted[..mid]);
        self.insert_median(&sorted[mid + 1..]);
    }
}

struct DAT {
    base: Vec<i32>,
    check: Vec<i32>,
    terminal: Vec<bool>,
}
struct RbNode { key: String, left: usize, right: usize, parent: usize, red: bool }

struct RbTree { nodes: Vec<RbNode>, root: usize }

impl RbTree {
    const NIL: usize = 0;

    fn new() -> Self {
        RbTree {
            nodes: vec![RbNode {
                key: String::new(),
                left: 0, right: 0, parent: 0,
                red: false,
            }],
            root: Self::NIL,
        }
    }

    fn left_rotate(&mut self, x: usize) {
        let y = self.nodes[x].right;
        self.nodes[x].right = self.nodes[y].left;
        let yl = self.nodes[y].left;
        if yl != Self::NIL {
            self.nodes[yl].parent = x;
        }
        self.nodes[y].parent = self.nodes[x].parent;
        let px = self.nodes[x].parent;
        if px == Self::NIL {
            self.root = y;
        } else if x == self.nodes[px].left {
            self.nodes[px].left = y;
        } else {
            self.nodes[px].right = y;
        }
        self.nodes[y].left = x;
        self.nodes[x].parent = y;
    }

    fn right_rotate(&mut self, y: usize) {
        let x = self.nodes[y].left;
        self.nodes[y].left = self.nodes[x].right;
        let xr = self.nodes[x].right;
        if xr != Self::NIL {
            self.nodes[xr].parent = y;
        }
        self.nodes[x].parent = self.nodes[y].parent;
        let py = self.nodes[y].parent;
        if py == Self::NIL {
            self.root = x;
        } else if y == self.nodes[py].left {
            self.nodes[py].left = x;
        } else {
            self.nodes[py].right = x;
        }
        self.nodes[x].right = y;
        self.nodes[y].parent = x;
    }

    fn rb_insert(&mut self, key: String) {
        let mut p = Self::NIL;
        let mut cur = self.root;
        while cur != Self::NIL {
            p = cur;
            if key < self.nodes[cur].key {
                cur = self.nodes[cur].left;
            } else if key > self.nodes[cur].key {
                cur = self.nodes[cur].right;
            } else {
                return; // duplicate
            }
        }

        let z = self.nodes.len();
        self.nodes.push(RbNode {
            key,
            left: Self::NIL,
            right: Self::NIL,
            parent: p,
            red: true,
        });

        if p == Self::NIL {
            self.root = z;
        } else if self.nodes[z].key < self.nodes[p].key {
            self.nodes[p].left = z;
        } else {
            self.nodes[p].right = z;
        }

        self.insert_fixup(z);
    }

    fn insert_fixup(&mut self, mut z: usize) {
        while self.nodes[self.nodes[z].parent].red {
            let p = self.nodes[z].parent;
            let gp = self.nodes[p].parent;
            if p == self.nodes[gp].left {
                let uncle = self.nodes[gp].right;
                if self.nodes[uncle].red {
                    self.nodes[p].red = false;
                    self.nodes[uncle].red = false;
                    self.nodes[gp].red = true;
                    z = gp;
                } else {
                    if z == self.nodes[p].right {
                        z = p;
                        self.left_rotate(z);
                    }
                    let p = self.nodes[z].parent;
                    let gp = self.nodes[p].parent;
                    self.nodes[p].red = false;
                    self.nodes[gp].red = true;
                    self.right_rotate(gp);
                }
            } else {
                let uncle = self.nodes[gp].left;
                if self.nodes[uncle].red {
                    self.nodes[p].red = false;
                    self.nodes[uncle].red = false;
                    self.nodes[gp].red = true;
                    z = gp;
                } else {
                    if z == self.nodes[p].left {
                        z = p;
                        self.right_rotate(z);
                    }
                    let p = self.nodes[z].parent;
                    let gp = self.nodes[p].parent;
                    self.nodes[p].red = false;
                    self.nodes[gp].red = true;
                    self.left_rotate(gp);
                }
            }
        }
        self.nodes[self.root].red = false;
    }

    fn rb_search(&self, word: &str) -> bool {
        let mut cur = self.root;
        while cur != Self::NIL {
            if word == self.nodes[cur].key.as_str() {
                return true;
            } else if word < self.nodes[cur].key.as_str() {
                cur = self.nodes[cur].left;
            } else {
                cur = self.nodes[cur].right;
            }
        }
        false
    }
}

impl Dictionary for RbTree {
    fn build(words: &[String]) -> Self {
        let mut tree = RbTree::new();
        for w in words {
            tree.rb_insert(w.clone());
        }
        tree
    }
    fn search(&self, word: &str) -> bool {
        self.rb_search(word)
    }
}

impl Dictionary for TPT {
    fn build(words: &[String]) -> Self {
        let mut sorted: Vec<&String> = words.iter().collect();
        sorted.sort();
        sorted.dedup();
        let mut tpt = TPT{root: None};
        tpt.insert_median(&sorted);
        tpt
    }
    fn search(&self, word: &str) -> bool {
        let w = word.as_bytes();
        if w.is_empty() { return false; }
        let mut node = self.root.as_deref();
        let mut i = 0;
        while let Some(n) = node {
            let c = w[i];
            if c < n.ch {
                node = n.lo.as_deref();
            } else if c > n.ch {
                node = n.hi.as_deref();
            } else {
                if i == w.len() - 1 { return n.is_end; }
                i += 1;
                node = n.eq.as_deref();
            }
        }
        false
    }
}

impl DAT {
    const FREE: i32 = -1;

    fn from_trie(trie: &Trie) -> Self {
        let mut base: Vec<i32> = vec![0; 1024];
        let mut check: Vec<i32> = vec![Self::FREE; 1024];
        let mut terminal: Vec<bool> = vec![false; 1024];

        terminal[0] = trie.root.is_end;

        let mut queue: VecDeque<(&TrieNode, usize)> = VecDeque::new();
        queue.push_back((&trie.root, 0));
        let mut hint: usize = 1;

        while let Some((tnode, s)) = queue.pop_front() {
            if tnode.children.is_empty() {
                continue;
            }

            let codes: Vec<usize> = tnode.children.keys()
                .map(|&c| c as usize + 1)
                .collect();

            let b = Self::find_base(&check, &codes, &mut hint);
            base[s] = b as i32;

            let max_t = b + codes.iter().copied().max().unwrap_or(0);
            if max_t >= base.len() {
                let new_len = (max_t + 1) * 2;
                base.resize(new_len, 0);
                check.resize(new_len, Self::FREE);
                terminal.resize(new_len, false);
            }

            for (&ch, child) in &tnode.children {
                let c = ch as usize + 1;
                let t = b + c;
                check[t] = s as i32;
                terminal[t] = child.is_end;
                queue.push_back((child, t));
            }
        }

        DAT { base, check, terminal }
    }

    fn find_base(check: &[i32], codes: &[usize], hint: &mut usize) -> usize {
        let mut b = *hint;
        loop {
            let all_free = codes.iter().all(|&c| {
                let t = b + c;
                t >= check.len() || check[t] == Self::FREE
            });
            if all_free {
                *hint = b + 1;
                return b;
            }
            b += 1;
        }
    }

    fn dat_search(&self, word: &str) -> bool {
        let mut s = 0usize;
        for &byte in word.as_bytes() {
            let c = byte as usize + 1;
            let t = self.base[s] as usize + c;
            if t >= self.check.len() || self.check[t] != s as i32 {
                return false;
            }
            s = t;
        }
        self.terminal[s]
    }
}

impl Dictionary for DAT {
    fn build(words: &[String]) -> Self {
        let trie = <Trie as Dictionary>::build(words);
        DAT::from_trie(&trie)
    }
    fn search(&self, word: &str) -> bool {
        self.dat_search(word)
    }
}

impl Dictionary for HashMapDict {
    fn build(words: &[String]) -> Self {
        let mut map = HashMapDict::new(words.len() * 2);
        for w in words {
            map.insert(w.clone());
        }
        map
    }
    fn search(&self, word: &str) -> bool {
        HashMapDict::search(self, word)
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

struct Wizard {
    name: String,
    row: usize,
    col: usize,
    speed: f64,
}

fn bfs(labyrinth: &[Vec<char>], start_r: usize, start_c: usize) -> Vec<Vec<i32>> {
    let rows = labyrinth.len();
    let cols = labyrinth[0].len();
    let mut dist = vec![vec![-1i32; cols]; rows];
    let mut queue = VecDeque::new();

    dist[start_r][start_c] = 0;
    queue.push_back((start_r,start_c));

    let dirs: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    while let Some((r, c)) = queue.pop_front() {
        for(dr, dc) in &dirs {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;

            if nr < 0 || nc < 0 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);

            if nr < rows && nc < cols && labyrinth[nr][nc] != '#' && dist[nr][nc] == -1 {
                dist[nr][nc] = dist[r][c] + 1;
                queue.push_back((nr, nc));
            }
        }
    }

    dist
}

fn find_cell(labyrinth: &[Vec<char>], target: char) -> Option<(usize, usize)> {
    for (r, row) in labyrinth.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == target {
                return Some((r, c));
            }
        }
    }
    
    None
}

pub fn assign_tables<'a>(guests: &[&'a str], animosities: &[(&'a str, &'a str)]) -> Option<(Vec<&'a str>, Vec<&'a str>)> {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for &guest in guests {
        graph.insert(guest, Vec::new());
    }
    for &(u, v) in animosities {
        if let Some(list) = graph.get_mut(u) { list.push(v); }
        if let Some(list) = graph.get_mut(v) { list.push(u); }
    }

    let mut table_assignment: HashMap<&str, bool> = HashMap::new();
    
    for &start_guest in guests {
        if table_assignment.contains_key(start_guest) { 
            continue; 
        }
        
        let mut stack = Vec::new(); 
        stack.push((start_guest, false)); 
        
        while let Some((current_guest, proposed_table)) = stack.pop() {
            if let Some(&seated_table) = table_assignment.get(current_guest) {
                if seated_table != proposed_table {
                    // Conflict found: graph is not bipartite, criteria cannot be met
                    return None; 
                }
                continue;
            }
            
            table_assignment.insert(current_guest, proposed_table);
            
            if let Some(enemies) = graph.get(current_guest) {
                for &enemy in enemies {
                    stack.push((enemy, !proposed_table));
                }
            }
        }
    }
    
    let mut table1 = Vec::new();
    let mut table2 = Vec::new();
    for &guest in guests {
        if *table_assignment.get(guest).unwrap() == false {
            table1.push(guest);
        } else {
            table2.push(guest);
        }
    }
    
    Some((table1, table2))
}

const CAPACITY: usize = 100003;
const INSERT_BATCH: usize = 500;
const SEARCH_BATCH: usize = 5000;
const REPS: usize = 50;
const MILESTONES: [f64; 11] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.99];

fn fnv1a(key: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn djb2(key: &str) -> u64 {
    let mut h: u64 = 5381;
    for b in key.bytes() {
        h = (h << 5).wrapping_add(h).wrapping_add(b as u64);
    }
    h
}

trait HashTable {
    fn with_capacity(cap: usize) -> Self
    where
        Self: Sized;
    fn ht_insert(&mut self, key: String) -> bool;
    fn ht_search(&self, key: &str) -> bool;
    fn ht_len(&self) -> usize;
    fn ht_cap(&self) -> usize;
}

struct ChainingHT {
    buckets: Vec<Vec<String>>,
    len: usize,
}
 
impl HashTable for ChainingHT {
    fn with_capacity(cap: usize) -> Self {
        Self {
            buckets: vec![Vec::new(); cap],
            len: 0,
        }
    }
 
    fn ht_insert(&mut self, key: String) -> bool {
        let idx = (fnv1a(&key) as usize) % self.ht_cap();
        if self.buckets[idx].iter().any(|k| *k == key) {
            return false;
        }
        self.buckets[idx].push(key);
        self.len += 1;
        true
    }
 
    fn ht_search(&self, key: &str) -> bool {
        let idx = (fnv1a(key) as usize) % self.ht_cap();
        self.buckets[idx].iter().any(|k| k == key)
    }
 
    fn ht_len(&self) -> usize {
        self.len
    }
 
    fn ht_cap(&self) -> usize {
        self.buckets.len()
    }
}

struct LinearProbingHT {
    slots: Vec<Option<String>>,
    len: usize,
}
 
impl HashTable for LinearProbingHT {
    fn with_capacity(cap: usize) -> Self {
        Self {
            slots: (0..cap).map(|_| None).collect(),
            len: 0,
        }
    }
 
    fn ht_insert(&mut self, key: String) -> bool {
        let cap = self.ht_cap();
        if self.len >= cap {
            return false;
        }
        let start = (fnv1a(&key) as usize) % cap;
        let mut idx = start;
        loop {
            match &self.slots[idx] {
                None => {
                    self.slots[idx] = Some(key);
                    self.len += 1;
                    return true;
                }
                Some(k) if *k == key => return false,
                _ => {
                    idx = (idx + 1) % cap;
                    if idx == start {
                        return false;
                    }
                }
            }
        }
    }
 
    fn ht_search(&self, key: &str) -> bool {
        let cap = self.ht_cap();
        let start = (fnv1a(key) as usize) % cap;
        let mut idx = start;
        loop {
            match &self.slots[idx] {
                None => return false,
                Some(k) if k == key => return true,
                _ => {
                    idx = (idx + 1) % cap;
                    if idx == start {
                        return false;
                    }
                }
            }
        }
    }
 
    fn ht_len(&self) -> usize {
        self.len
    }
 
    fn ht_cap(&self) -> usize {
        self.slots.len()
    }
}

struct DoubleHashingHT {
    slots: Vec<Option<String>>,
    len: usize,
}
 
impl DoubleHashingHT {
    fn step_for(key: &str, cap: usize) -> usize {
        1 + (djb2(key) as usize) % (cap - 1)
    }
}
 
impl HashTable for DoubleHashingHT {
    fn with_capacity(cap: usize) -> Self {
        Self {
            slots: (0..cap).map(|_| None).collect(),
            len: 0,
        }
    }
 
    fn ht_insert(&mut self, key: String) -> bool {
        let cap = self.ht_cap();
        if self.len >= cap {
            return false;
        }
        let start = (fnv1a(&key) as usize) % cap;
        let step = Self::step_for(&key, cap);
        let mut idx = start;
        loop {
            match &self.slots[idx] {
                None => {
                    self.slots[idx] = Some(key);
                    self.len += 1;
                    return true;
                }
                Some(k) if *k == key => return false,
                _ => {
                    idx = (idx + step) % cap;
                    if idx == start {
                        return false;
                    }
                }
            }
        }
    }
 
    fn ht_search(&self, key: &str) -> bool {
        let cap = self.ht_cap();
        let start = (fnv1a(key) as usize) % cap;
        let step = Self::step_for(key, cap);
        let mut idx = start;
        loop {
            match &self.slots[idx] {
                None => return false,
                Some(k) if k == key => return true,
                _ => {
                    idx = (idx + step) % cap;
                    if idx == start {
                        return false;
                    }
                }
            }
        }
    }
 
    fn ht_len(&self) -> usize {
        self.len
    }
 
    fn ht_cap(&self) -> usize {
        self.slots.len()
    }
}

fn generate_keys(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("key_{:08}", i)).collect()
}
 
fn generate_absent(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("miss_{:08}", i)).collect()
}

struct Record {
    method: &'static str,
    operation: &'static str,
    load_factor: f64,
    avg_ns: f64,
}
 
fn run_bench_hash<T: HashTable>(name: &'static str, keys: &[String], absent: &[String]) -> Vec<Record> {
    let mut ht = T::with_capacity(CAPACITY);
    let mut records = Vec::new();
    let mut key_idx: usize = 0;
 
    for &target_lf in &MILESTONES {
        let target_count = (CAPACITY as f64 * target_lf) as usize;
 
        let warmup_to = target_count.saturating_sub(INSERT_BATCH);
        while ht.ht_len() < warmup_to && key_idx < keys.len() {
            ht.ht_insert(keys[key_idx].clone());
            key_idx += 1;
        }

        let batch_start = key_idx;
        let t0 = Instant::now();
        while ht.ht_len() < target_count && key_idx < keys.len() {
            ht.ht_insert(keys[key_idx].clone());
            key_idx += 1;
        }
        let insert_elapsed = t0.elapsed();
        let insert_count = key_idx - batch_start;
        let avg_insert = if insert_count > 0 {
            insert_elapsed.as_nanos() as f64 / insert_count as f64
        } else {
            0.0
        };
 
        let hit_count = SEARCH_BATCH.min(key_idx);
        let mut found: u32 = 0;
        let t0 = Instant::now();
        for i in 0..hit_count {
            let pick = i * key_idx / hit_count;
            if ht.ht_search(&keys[pick]) {
                found += 1;
            }
        }
        let avg_hit = t0.elapsed().as_nanos() as f64 / hit_count as f64;
 
        let miss_count = SEARCH_BATCH.min(absent.len());
        let t0 = Instant::now();
        for i in 0..miss_count {
            if ht.ht_search(&absent[i]) {
                found += 1; // never happens, prevents optimisation
            }
        }
        let avg_miss = t0.elapsed().as_nanos() as f64 / miss_count as f64;

        let _ = found;
 
        records.push(Record { method: name, operation: "insert", load_factor: target_lf, avg_ns: avg_insert });
        records.push(Record { method: name, operation: "search_hit", load_factor: target_lf, avg_ns: avg_hit });
        records.push(Record { method: name, operation: "search_miss", load_factor: target_lf, avg_ns: avg_miss });
 
        eprintln!("  {} @ LF {:.2}  done", name, target_lf);
    }
    records
}

fn run_part_a() {
    println!("\n=== PART A (Me spell rite) ===");
    let words = words_from_file("./stuff/words.txt");
    let text = words_from_file("./stuff/text.txt");
    
    let bad_words = linear(&words, &text);
    println!("Misspelled words (linear): {:?}", bad_words);

    let tree = BBST::build_from_words(&words);
    let misspelled = tree.spell_check(&text);
    println!("Misspelled words (BBST):   {:?}", misspelled);

    let trie = Trie::build_from_words(&words);
    let misspelled_trie = trie.spell_check(&text);
    println!("Misspelled words (Trie):   {:?}", misspelled_trie);

    let hash = HashMapDict::build_from_words(&words);
    let misspelled_hash = hash.spell_check(&text);
    println!("Misspelled words (Hash):   {:?}", misspelled_hash);

    benchmark(&words, &text);
}

fn run_part_b() {
    println!("\n=== PART B (Triwizard Tournament) ===");
    let input = fs::read_to_string("stuff/labyrinth.txt").expect("Cannot open labyrinth.txt");
    let mut lines = input.lines();

    let mut labyrinth: Vec<Vec<char>> = Vec::new();
    let mut remaining_lines: Vec<&str> = Vec::new();
    let mut grid_done = false;

    for line in &mut lines {
        let trimmed = line.trim();
        if !grid_done {
            if !trimmed.is_empty() && !trimmed.contains('#') {
                grid_done = true;
                remaining_lines.push(trimmed);
            }else if !trimmed.is_empty() {
                labyrinth.push(trimmed.chars().collect());
            }
        } else {
            remaining_lines.push(trimmed);
        }
    }

    let rows = labyrinth.len();
    let cols = labyrinth[0].len();
    println!("Labyrinth: {} x {}", rows, cols);

    let mut wizards: Vec<Wizard> = Vec::new();

    for &wline in &remaining_lines[0..3] {
        let parts: Vec<&str> = wline.split_whitespace().collect();
        wizards.push(Wizard {
            name: parts[0].to_string(),
            row: parts[1].parse().unwrap(),
            col: parts[2].parse().unwrap(),
            speed: parts[3].parse().unwrap(),
        });
    }

    let (exit_r, exit_c) = find_cell(&labyrinth, 'E').expect("No exit 'E' found in labyrinth");
    println!("Exit at ({}, {})", exit_r, exit_c);

    let dist = bfs(&labyrinth, exit_r, exit_c);

    let mut best_time = f64::INFINITY;
    let mut winner = String::from("(none)");

    for w in &wizards {
        let d = dist[w.row][w.col];
        if d == -1 {
            println!("{} at ({}, {}) — unreachable", w.name, w.row, w.col);
            continue;
        }
        let time = d as f64 / w.speed;
        println!(
            "{} at ({}, {}): distance = {}, speed = {:.1}, time = {:.2} min",
            w.name, w.row, w.col, d, w.speed, time
        );
        if time < best_time {
            best_time = time;
            winner = w.name.clone();
        }
    }

    println!("{} exits first in {:.2} minutes", winner, best_time);
}

fn run_part_c() {
    println!("\n=== PART C (Aunt's Namesday) ===");
    let guests = vec!["Alice", "Bob", "Charlie", "Diana", "Eve", "Frank"];
    let animosities = vec![
        ("Alice", "Bob"),
        ("Alice", "Charlie"),
        ("Bob", "Diana"),
        ("Charlie", "Eve"),
        ("Diana", "Frank"),
    ];
    let tables = assign_tables(&guests, &animosities);
    println!("Tables assignment: {:?}", tables);
}

fn run_part_2() {
    let max_keys = (CAPACITY as f64 * 0.99) as usize + 1;
    let keys = generate_keys(max_keys + 1000);
    let absent = generate_absent(SEARCH_BATCH);

    let mut all: Vec<(usize, Record)> = Vec::new();

    for rep in 0..REPS {
        eprintln!("=== Rep {}/{} ===", rep + 1, REPS);

        eprintln!("  Benchmarking separate chaining...");
        for r in run_bench_hash::<ChainingHT>("chaining", &keys, &absent) {
            all.push((rep, r));
        }

        eprintln!("  Benchmarking linear probing...");
        for r in run_bench_hash::<LinearProbingHT>("linear_probing", &keys, &absent) {
            all.push((rep, r));
        }

        eprintln!("  Benchmarking double hashing...");
        for r in run_bench_hash::<DoubleHashingHT>("double_hashing", &keys, &absent) {
            all.push((rep, r));
        }
    }

    let mut f = File::create("results/bench_results.csv").expect("cannot create CSV");
    writeln!(f, "rep,method,operation,load_factor,avg_ns").unwrap();
    for (rep, r) in &all {
        writeln!(f, "{},{},{},{:.2},{:.1}", rep, r.method, r.operation, r.load_factor, r.avg_ns).unwrap();
    }

    eprintln!("Results written to results/bench_results.csv ({} reps)", REPS);
}

fn run_part_3() {
    let words = words_from_file("./stuff/words.txt");
    let text = words_from_file("./stuff/text_misspelled.txt");
    let mut records = Vec::new();

    bench_dict::<Trie>("trie", &words, &text, &mut records);
    bench_dict::<TPT>("tpt", &words, &text, &mut records);
    bench_dict::<DAT>("dat", &words, &text, &mut records);
    bench_dict::<RbTree>("rb_tree", &words, &text, &mut records);
    bench_dict::<HashMapDict>("hashmap", &words, &text, &mut records);
    
    let mut f = File::create("results/bench_results_3.csv").expect("cannot create CSV");
    writeln!(f, "structure,dict_size,rep,build_s,lookup_ns,bytes").unwrap();
    for r in &records {
        writeln!(f, "{},{},{},{:.6},{:.1},{}",
            r.structure, r.dict_size, r.rep, r.build_s, r.lookup_ns, r.bytes).unwrap();
    }

    eprintln!("Results written to results/bench_results_3.csv");
}

fn main() {
    loop {
        println!("\nSelect a task to run:");
        println!("1 - Part 1A (Me spell rite)");
        println!("2 - Part 1B (Triwizard Tournament)");
        println!("3 - Part 1C (Aunt's Namesday)");
        println!("4 - Part 2 (Full house)");
        println!("5 - Part 3 (Fast & Furious: Dictionary Races)");
        println!("0 - Exit");
        
        print!("> ");
        std::io::stdout().flush().unwrap();

        let mut choice = String::new();
        std::io::stdin().read_line(&mut choice).expect("Failed to read line");
        let choice = choice.trim();

        match choice {
            "1" => run_part_a(),
            "2" => run_part_b(),
            "3" => run_part_c(),
            "4" => run_part_2(),
            "5" => run_part_3(),
            "0" => {
                println!("Exiting.");
                break;
            },
            _ => println!("Invalid input, please try again."),
        }
    }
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

const P3_REPS: usize = 10;


struct P3Record {
    structure: &'static str,
    dict_size: usize,
    rep: usize,
    build_s: f64,
    lookup_ns: f64,
    bytes: usize,
}

fn bench_dict<T: Dictionary>(
    name: &'static str,
    words: &[String],
    text: &[String],
    out: &mut Vec<P3Record>,
) {
    for &frac in &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0] {
        let n = (words.len() as f64 * frac) as usize;

        for rep in 0..P3_REPS {
            let mem_before = ALLOCATED.load(Ordering::Relaxed);
            let t0 = Instant::now();
            let dict = T::build(&words[..n]);
            let build_s = t0.elapsed().as_secs_f64();
            let bytes = ALLOCATED.load(Ordering::Relaxed).saturating_sub(mem_before);

            let t0 = Instant::now();
            let missed = dict.spell_check(text);
            let lookup_ns = t0.elapsed().as_nanos() as f64 / text.len() as f64;
            std::hint::black_box(missed);

            out.push(P3Record { structure: name, dict_size: n, rep, build_s, lookup_ns, bytes });
        }
        eprintln!("  {} @ {:.0}% done", name, frac * 100.0);
    }
}