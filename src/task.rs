#[derive(PartialEq)]
pub enum TaskStatus {
    Pending,
    Completed,
}

pub struct Task
{
    pub content: String,
    pub is_completed: TaskStatus,
}