use std::io;
use rand::Rng;

fn main(){

    let mut input = String::new();
    println!("enter the number of rolls:");
    io::stdin().read_line(&mut input).expect("failed to read line");

    let rolls: u32 = input.trim().parse().expect("please type a number");
    let mut total: u32 = 0;
    

    for _ in 0..rolls{
        let total = rand::thread_rng().gen_range(1..=6);
        println!("you rolled: {}", total);
       
    }
}