use std::io;

fn main(){
    let mut temp = String::new();
    println!("enter temp in kelvin:");

    io::stdin().read_line(&mut temp).expect("failed to read line");
    let temp: f64 = temp.trim().parse().expect("please type a number");

    println!("for temp in celsius type 1:");
    println!("for temp in fahrenheit type 2:");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("failed to read line");
    let choice : u32 = choice.trim().parse().expect("please type a number");

    if choice == 1{
        let mut temp_c: f64 = (temp - 273.15);
        println!("temperature in celsius: {}", temp_c);
        return;
    }
    else if choice == 2{
        let temp_f: f64 = (temp - 273.15) * 9.0/5.0 + 32.0;
        println!("temperature in fahrenheit: {}", temp_f);
        return;
    }

    else{
        if choice != 2{
            println!("invalid choice");
            return;
        }
    }
    
}