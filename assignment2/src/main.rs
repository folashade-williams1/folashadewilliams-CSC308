use std::io;

fn main() {

    let choice = get_input("Enter amount: ");
    let amount: f64 = choice.trim().parse().expect("Please enter a number!");

    if amount >= 5000.0 {
        let discount = amount-(0.1 * amount);
        println!("Final bill {}", discount);
    }
    else if amount >= 10000.0 {
        let discount = amount-(0.15 * amount);
        println!("Final bill {}", discount);
    }
    
    else {
        println!("Final bill {}", amount);
    }
}

fn get_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input
}