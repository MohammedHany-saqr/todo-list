use std::fs;
use std::path::Path;

use crate::task::Task;

const FILE_PATH: &str = "todos.json";

pub fn load_tasks() -> Vec<Task>
{
    if !Path::new(FILE_PATH).exists() {
        return Vec::new();
    }

    let data = fs::read_to_string(FILE_PATH)
        .unwrap_or_else(|_| "[]".to_string());

    serde_json::from_str(&data)
        .unwrap_or_else(|_| Vec::new())
}

pub fn save_tasks(tasks: &Vec<Task>)
{
    let data = serde_json::to_string_pretty(tasks)
        .expect("Failed to serialize tasks");

    fs::write(FILE_PATH, data)
        .expect("Failed to write file");
}