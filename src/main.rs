mod task;
mod stats;
mod ui;
mod commands;
mod storage;

use storage::{load_tasks, save_tasks};
use std::io;
use task::Task;

use ui::main_menu;
use ui::read_input;

use commands::{
    view_todos,
    add_todo,
    toggle_todo_status,
    delete_todo,
    view_pending_tasks,
    update_todo,
};

use stats::view_stats;

fn main() {
    let mut tasks: Vec<Task> = load_tasks();


   loop {
    main_menu();

    let user_input_str = read_input();

    let user_input= user_input_str.trim().parse::<usize>();

    match user_input {
    Ok(1)=> view_todos(& tasks),
    Ok(2)=> add_todo(&mut tasks),
    Ok(3)=> toggle_todo_status(&mut tasks),
    Ok(4)=> delete_todo(&mut tasks),
    Ok(5)=> view_pending_tasks(&tasks),
    Ok(6)=> view_stats(&tasks),
    Ok(7)=> update_todo(&mut tasks),
    Ok(8)=> break,
    _=> println!("Invalid input!"),
}
save_tasks(&tasks); 
}
}