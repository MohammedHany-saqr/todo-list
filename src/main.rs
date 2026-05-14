use std::io::{self, Write};

#[derive(PartialEq)]
enum TaskStatus {
    Pending,
    Completed,
}

struct Task
{
    content: String,
    is_completed: TaskStatus,
}

struct Stats
{
    completed: usize,
    pending: usize,
}


fn main() {
    let mut tasks:Vec<Task> = Vec::new();
   loop {
    main_menu();
    let mut user_input_str = String::new();
    io::stdin().read_line(&mut user_input_str).expect("Failed to read your input");
    let mut user_input= user_input_str.trim().parse::<usize>();
    match user_input {
    Ok(1)=> view_todos(& tasks),
    Ok(2)=> add_todo(&mut tasks),
    Ok(3)=> edit_todo(&mut tasks),
    Ok(4)=> delete_todo(&mut tasks),
    Ok(5)=> view_pending_tasks(&tasks),
    Ok(6)=> view_stats(&tasks),
    Ok(7)=> break,
    _=> println!("Invalid input!"),
}
}
}

fn main_menu()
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

fn read_input() -> String
{
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn view_todos(todos:& Vec<Task>)
{
    if todos.is_empty(){
        println! ("No tasks found");
    } 
    else{
        todos
    .iter()
    .enumerate()
    .for_each(|(index, task)| {
        let status = if task.is_completed==TaskStatus::Completed {
            "Done"
        } else {
            "Not done"
        };

        println!("Task {}: {} - {}", index + 1, task.content, status);
    });
    }

}

fn add_todo(todos: &mut Vec<Task>)
{
    println!("Write your task:");
    print!("> ");
    io::stdout().flush().expect("Failed to flush");
    let mut input_task= read_input();
    if !input_task.is_empty(){
        let task: Task = Task{
            content: input_task,
            is_completed: TaskStatus::Pending
        };
        todos.push(task);
    }
}

fn edit_todo(todos: &mut Vec<Task>)
{
    println!("Enter the number of the task you want to edit");
     print!("> ");
     io::stdout()
     .flush()
     .expect("Failed to flush");
    let mut input_task= read_input().parse::<usize>();
    match input_task
    {
        Ok(num)=>{
            if num == 0 || num > todos.len()
            {
                println!("Task does not exist");
            }
            else
            {
                if todos[num-1].is_completed==TaskStatus::Completed
                {
                todos[num-1].is_completed= TaskStatus::Pending;
                }
                else
                {
                todos[num-1].is_completed= TaskStatus::Completed;
                }
                println!("Task updated successfully");
            }
        }
      Err(err)=>{
        println!("Error");
        return;
      }
    }
}

fn delete_todo(todos: &mut Vec<Task>)
{
    println!("Enter the number of the task you want to delete");
     print!("> ");
     io::stdout()
     .flush()
     .expect("Failed to flush");
    let mut input_task= read_input().parse::<usize>();
    match input_task
    {
        Ok(num)=>{
            if num == 0 || num > todos.len()
            {
                println!("Task does not exist");
            }
            else
            {
                todos.remove(num-1);
                println!("Task deleted successfully");
            }
        }
      Err(err)=>{
        println!("Error");
        return;
      }
    }
}

fn view_pending_tasks(todos: &Vec<Task>)
{
    println!("\n----------- Pending tasks -----------");
    let pending_tasks= todos.iter().filter(|task| task.is_completed==TaskStatus::Pending).count();
    if pending_tasks == 0
    {
        println!("No pending tasks");
        return;
    }
    todos
        .iter()
        .enumerate()
        .filter(|(_, task)| task.is_completed==TaskStatus::Pending)
        .for_each(|(index, task)| {
            println!("Task {}: {}", index + 1, task.content);
        });
}

fn calculate_stats(tasks: &Vec<Task>) -> Stats
{
    tasks.iter().fold(
        Stats {
            completed: 0,
            pending: 0,
        },

        |mut stats, task| {

            if task.is_completed== TaskStatus::Completed {
                stats.completed += 1;
            }
            else {
                stats.pending += 1;
            }

            stats
        },
    )
}

fn view_stats(tasks: &Vec<Task>)
{
    let stats = calculate_stats(tasks);

    println!("\n----------- Statistics -----------");

    println!("Completed tasks: {}", stats.completed);

    println!("Pending tasks: {}", stats.pending);

    println!("Total tasks: {}", stats.completed + stats.pending);
}