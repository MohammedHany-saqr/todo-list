use std::io::{self, Write};

pub fn main_menu()
{
    println!("\n\n----------------------- TODOS -----------------------");
    println!("Enter number from 1 to 7 to choose an option:");
    println!("1. View all todos");
    println!("2. Create a new todo");
    println!("3. Edit existing todo");
    println!("4. delete existing todo");
    println!("5. view pending tasks");
    println!("6. view statistics");
    println!("7. Exit");
    print!("> ");
    io::stdout().flush().expect("Failed to flush");
}

pub fn read_input() -> String
{
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}