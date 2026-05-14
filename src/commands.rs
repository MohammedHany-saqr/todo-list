use crate::task::{Task, TaskStatus};
use crate::ui::read_input;
use std::io::{self, Write};

pub fn view_todos(todos:& Vec<Task>)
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

pub fn add_todo(todos: &mut Vec<Task>)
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

pub fn toggle_todo_status(todos: &mut Vec<Task>)
{
    println!("Enter the number of the task you want to toggle");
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

pub fn delete_todo(todos: &mut Vec<Task>)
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

pub fn view_pending_tasks(todos: &Vec<Task>)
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

pub fn update_todo(todos: &mut Vec<Task>)
{
    println!("Enter the number of the task you want to update");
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
                println!("Enter the new content: ");
                print!("> ");
                io::stdout()
                .flush()
                .expect("Failed to flush");
                let mut new_content= read_input();
                if new_content.is_empty()
                {
                    println!("Task content can not be empty");
                }
                else
                {
                todos[num-1].content=new_content;
                println!("Task updated successfully");
                }
            }
        }
      Err(err)=>{
        println!("Error");
        return;
      }
    }
}