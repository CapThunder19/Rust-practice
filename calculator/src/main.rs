use std::io;

fn main() {

    println!("enter number 1:");
    let mut num1 = String::new();
    io::stdin().read_line(&mut num1).expect("failed to read line");
    let num1: f64 = num1.trim().parse().expect("please type a number!");

    println!("enter number 2:");
    let mut num2 = String::new();
    io::stdin().read_line(&mut num2).expect("failed to read line");
    let num2: f64 = num2.trim().parse().expect("please type a number!");

    println!("enter operator (+, -, *, /):");
    let mut operator = String::new();
    io::stdin().read_line(&mut operator).expect("failed to read line");
    let operator = operator.trim();


    let result  = match operator{
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,   
        "/" => {
            if num2 == 0.0 {
                println!("Error: Division by zero is not allowed.");
                return;
            }
            
             else {
                num1 / num2
            }

        },


        _ => {
            println!("Error: Invalid operator.");
            return;
        }


    };

    println!("Result: {}", result);
}