use crate::task::{Task, TaskStatus};

pub struct Stats
{
    pub completed: usize,
    pub pending: usize,
}

pub fn calculate_stats(tasks: &Vec<Task>) -> Stats
{
    tasks.iter().fold(
        Stats {
            completed: 0,
            pending: 0,
        },

        |mut stats, task| {

            if task.is_completed == TaskStatus::Completed {
                stats.completed += 1;
            }
            else {
                stats.pending += 1;
            }

            stats
        },
    )
}

pub fn view_stats(tasks: &Vec<Task>)
{
    let stats = calculate_stats(tasks);

    println!("\n----------- Statistics -----------");

    println!("Completed tasks: {}", stats.completed);

    println!("Pending tasks: {}", stats.pending);

    println!("Total tasks: {}", stats.completed + stats.pending);
}