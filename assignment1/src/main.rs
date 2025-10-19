use std::io;

fn main() {
    println!("Choose conversion type:");
    println!("1. Celsius to Fahrenheit");
    println!("2. Fahrenheit to Celsius");

    let choice = get_input("Enter your choice 1 or 2:");

    if choice.trim() == "1" {
        let temp_input = get_input("Enter temperature in Celsius:");
        let temp: f64 = temp_input.trim().parse().expect("Please enter a number!");
        let fahrenheit = (temp * 9.0/5.0) + 32.0;
        println!("{}°C = {:.1}°F", temp, fahrenheit);
    }
    else if choice.trim() == "2" {
        let temp_input = get_input("Enter temperature in Fahrenheit:");
        let temp: f64 = temp_input.trim().parse().expect("Please enter a number!");
        let celsius = (temp - 32.0) * 5.0/9.0;
        println!("{}°F = {:.1}°C", temp, celsius);
    }
    else {
        println!("Invalid choice. Please enter 1 or 2");
    }
}

fn get_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input
}