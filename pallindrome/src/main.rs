fn main(){
    let word = String::from("maam");
    let rev: String = word.chars().rev().collect(); // chars() returns an iterator, rev() reverses it, collect() gathers it back into a String
    if word == rev{
        println!("palindrome");
    }
    else{
        println!("not palindrome");
    }
}