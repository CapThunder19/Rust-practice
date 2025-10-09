use std::io;

fn main(){
    let mut word = String::new();
    println!("enter a sentence:");
    io::stdin().read_line(&mut word).expect("failed to read line");
    let count: Vec<&str> = word.trim().split_whitespace().collect();
    let word_count: usize = count.len();
    println!("number of words: {}", word_count);
}