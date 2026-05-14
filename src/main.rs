use std::io;

struct Task
{
    content: String,
    is_completed: bool,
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
    Ok(5)=> break,
    _=> println!("Invalid input!"),
}
}
}

fn main_menu()
{
    println!("\n\n----------------------- TODOS -----------------------");
    println!("Enter number from 1 to 4");
    println!("1. View all todos");
    println!("2. Create a new todo");
    println!("3. Edit existing todo");
    println!("4. delete existing todo");
    println!("5. Exit");
}

fn view_todos(todos:& Vec<Task>)
{
    if todos.len() ==0 {
        println! ("Empty TODOS");
    } 
    else{
        for (index, task) in todos.iter().enumerate(){
            if task.is_completed {
                println!("{0} - Done", task.content);
            }
            else{
                println!("{0} - Not done", task.content);
            }
        }
    }

}

fn add_todo(todos: &mut Vec<Task>)
{
    // io::stdout().flush().expect("Failed to flush");
    println!("> ");
    let mut plain_input_task = String::new();
    io::stdin().read_line(&mut plain_input_task).expect("Failed to read your input");
    let mut input_task= String::from(plain_input_task.trim());
    if input_task.len()!=0{
        let task: Task = Task{
            content: input_task,
            is_completed: false
        };
        todos.push(task);
    }
}

fn edit_todo(todos: &mut Vec<Task>)
{
     println!("> ");
    let mut plain_input_task = String::new();
    io::stdin().read_line(&mut plain_input_task).expect("Failed to read your input");
    let mut input_task= String::from(plain_input_task.trim()).parse::<usize>();
    match input_task
    {
        Ok(num)=>{
            if num<0 || num >= todos.len()
            {
                println!("Task does not exist");
            }
            else
            {
                todos[num].is_completed= !todos[num].is_completed;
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
     println!("> ");
    let mut plain_input_task = String::new();
    io::stdin().read_line(&mut plain_input_task).expect("Failed to read your input");
    let mut input_task= String::from(plain_input_task.trim()).parse::<usize>();
    match input_task
    {
        Ok(num)=>{
            if num<0 || num >= todos.len()
            {
                println!("Task does not exist");
            }
            else
            {
                todos.remove(num);
                println!("Task deleted successfully");
            }
        }
      Err(err)=>{
        println!("Error");
        return;
      }
    }
}