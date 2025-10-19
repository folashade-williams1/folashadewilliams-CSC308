use std::io;

fn main() {

    let choice = get_input("Enter Energy consumption: ");
    let energy: f64 = choice.trim().parse().expect("Please enter a number!");

    if energy >= 200.0  {
        let bill = 30.0 * energy;
        println!("Electricity bill #{:.2}", bill);
    }
    else if energy >= 100.0 {
        let bill = 25.0 * energy;
        println!("Electricity bill #{:.2}", bill);
    }
    
    else {
        let bill = 20.0 * energy;
        println!("Electricity bill #{:.2}", bill);
    }
}

fn get_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input
}