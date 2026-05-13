use std::io;

struct Task
{
    content: String,
    is_completed: bool,
}


fn main() {
    let mut tasks:Vec<Task> = Vec::new();
   main_menu();
    let mut user_input_str = String::new();
    io::stdin().read_line(&mut user_input_str).expect("Failed to read your input");
    let mut user_input= user_input_str.trim().parse::<usize>();
    match user_input {
    Ok(1)=> println!("1"),
    Ok(2)=> println!("2"),
    Ok(3)=> println!("3"),
    Ok(4)=> println!("4"),
    _=> println!("Invalid input!"),
}

}

fn main_menu()
{
    println!("----------------------- TODOS -----------------------");
    println!("Enter number from 1 to 4");
    println!("1. View all todos");
    println!("2. Create a new todo");
    println!("3. Edit existing todo");
    println!("4. Exit");
}

fn view_todos(todos: &Vec(Task))
{
    if todos.len() ==0 {
        println! ("Empty TODOS");
    } 
    else{
        for (index, task) in todos.iter().enumerate(){
            if task.is_completed {
                println!("{task.content} - Done");
            }
            else{
                println!("{task.content} - Not done")
            }
        }
    }

}

fn add_todo(todos: &Vec(Task))
{
let mut input_task = String::new();
    io::stdin().read_line(&mut input_task).expect("Failed to read your input");
    input_task= user_input_str.trim();
    if input_task.len()!=0{
        task: Task = Task{
            content: input_task,
            is_completed: false
        }
        todos.push(task);
    }
}

