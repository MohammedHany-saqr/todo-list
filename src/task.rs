use serde::{Serialize, Deserialize};

#[derive(PartialEq, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    Completed,
}

#[derive(Serialize, Deserialize)]
pub struct Task
{
    pub content: String,
    pub is_completed: TaskStatus,
}