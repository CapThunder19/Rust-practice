use rand::Rng;
use std::io;

fn main() {

    println!("Rock, Paper, Scissor Game!");

    let choices = ["rock", "paper", "scissor"];

   

    loop{
        println!("enter your choice (rock, paper, scissor):");
        let comp_choice = rand::thread_rng().gen_range(0..3);

        let mut user_choice = String::new();
        io::stdin().read_line(&mut user_choice).expect("failed to read line");
        let user_choice = user_choice.trim().to_lowercase();

        if user_choice == "exit"{
            println!("thanks for playing!");
            break;
        }

        if !choices.contains(&user_choice.as_str()){
            println!("invalid choice, please try again.");
            continue;
        };

        println!("computer chose: {}", choices[comp_choice]);

        if user_choice == choices[comp_choice]{
            println!("It's a tie!");
        
        } 


        else if (user_choice == "rock" && choices[comp_choice] == "scissor") || (user_choice == "paper" && choices[comp_choice] == "rock") || (user_choice == "scissor" && choices[comp_choice] == "paper"){
            println!("You win!");
            
        } 
        
        else {
            println!("You lose!");
        
        }



    };
}