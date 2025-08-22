use serde::{Deserialize, Serialize};
use chrono::{DateTime, Local};
use uuid::Uuid;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskPriority {
    Low,
    Medium,
    High,
    Urgent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub created_at: DateTime<Local>,
    pub due_date: Option<DateTime<Local>>,
    pub completed_at: Option<DateTime<Local>>,
    pub tags: Vec<String>,
    pub estimated_duration: Option<u32>, // in minutes
    pub actual_duration: Option<u32>,    // in minutes
}

impl Task {
    pub fn new(title: String, description: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            title,
            description,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            created_at: Local::now(),
            due_date: None,
            completed_at: None,
            tags: Vec::new(),
            estimated_duration: None,
            actual_duration: None,
        }
    }
    
    pub fn with_priority(mut self, priority: TaskPriority) -> Self {
        self.priority = priority;
        self
    }
    
    pub fn with_due_date(mut self, due_date: DateTime<Local>) -> Self {
        self.due_date = Some(due_date);
        self
    }
    
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }
    
    pub fn with_estimated_duration(mut self, minutes: u32) -> Self {
        self.estimated_duration = Some(minutes);
        self
    }
    
    pub fn mark_completed(&mut self) {
        self.status = TaskStatus::Completed;
        self.completed_at = Some(Local::now());
    }
    
    pub fn mark_in_progress(&mut self) {
        self.status = TaskStatus::InProgress;
    }
    
    pub fn mark_cancelled(&mut self) {
        self.status = TaskStatus::Cancelled;
    }
    
    pub fn is_overdue(&self) -> bool {
        if let Some(due_date) = self.due_date {
            due_date < Local::now() && self.status != TaskStatus::Completed && self.status != TaskStatus::Cancelled
        } else {
            false
        }
    }
    
    pub fn days_until_due(&self) -> Option<i64> {
        if let Some(due_date) = self.due_date {
            Some((due_date.date_naive() - Local::now().date_naive()).num_days())
        } else {
            None
        }
    }
    
    pub fn priority_score(&self) -> u32 {
        let base_score = match self.priority {
            TaskPriority::Low => 1,
            TaskPriority::Medium => 2,
            TaskPriority::High => 3,
            TaskPriority::Urgent => 4,
        };
        
        // Increase score if overdue
        let overdue_bonus = if self.is_overdue() { 2 } else { 0 };
        
        // Increase score if due soon
        let due_soon_bonus = match self.days_until_due() {
            Some(days) if days <= 1 => 1,
            Some(days) if days <= 3 => 1,
            _ => 0,
        };
        
        base_score + overdue_bonus + due_soon_bonus
    }
}

impl TaskPriority {
    pub fn color(&self) -> egui::Color32 {
        match self {
            TaskPriority::Low => egui::Color32::from_rgb(100, 150, 100),
            TaskPriority::Medium => egui::Color32::from_rgb(150, 150, 100),
            TaskPriority::High => egui::Color32::from_rgb(200, 150, 100),
            TaskPriority::Urgent => egui::Color32::from_rgb(200, 100, 100),
        }
    }
    
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskPriority::Low => "Low",
            TaskPriority::Medium => "Medium",
            TaskPriority::High => "High",
            TaskPriority::Urgent => "Urgent",
        }
    }
}

impl TaskStatus {
    pub fn color(&self) -> egui::Color32 {
        match self {
            TaskStatus::Todo => egui::Color32::from_rgb(150, 150, 150),
            TaskStatus::InProgress => egui::Color32::from_rgb(100, 150, 200),
            TaskStatus::Completed => egui::Color32::from_rgb(100, 200, 100),
            TaskStatus::Cancelled => egui::Color32::from_rgb(150, 100, 100),
        }
    }
    
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Todo => "To Do",
            TaskStatus::InProgress => "In Progress",
            TaskStatus::Completed => "Completed",
            TaskStatus::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskManager {
    pub tasks: HashMap<Uuid, Task>,
    pub current_filter: TaskFilter,
    pub sort_by: TaskSortBy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskFilter {
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub tag: Option<String>,
    pub due_date_range: Option<(DateTime<Local>, DateTime<Local>)>,
    pub search_term: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskSortBy {
    CreatedDate,
    DueDate,
    Priority,
    Status,
    Title,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            current_filter: TaskFilter::default(),
            sort_by: TaskSortBy::Priority,
        }
    }
    
    pub fn add_task(&mut self, task: Task) -> Uuid {
        let id = task.id;
        self.tasks.insert(id, task);
        id
    }
    
    pub fn remove_task(&mut self, id: &Uuid) -> Option<Task> {
        self.tasks.remove(id)
    }
    
    pub fn get_task(&self, id: &Uuid) -> Option<&Task> {
        self.tasks.get(id)
    }
    
    pub fn get_task_mut(&mut self, id: &Uuid) -> Option<&mut Task> {
        self.tasks.get_mut(id)
    }
    
    pub fn update_task<F>(&mut self, id: &Uuid, updater: F) -> bool 
    where
        F: FnOnce(&mut Task),
    {
        if let Some(task) = self.tasks.get_mut(id) {
            updater(task);
            true
        } else {
            false
        }
    }
    
    pub fn get_filtered_tasks(&self) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self.tasks.values()
            .filter(|task| self.current_filter.matches(task))
            .collect();
        
        self.sort_tasks(&mut tasks);
        tasks
    }
    
    pub fn get_all_tasks(&self) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self.tasks.values().collect();
        self.sort_tasks(&mut tasks);
        tasks
    }
    
    fn sort_tasks(&self, tasks: &mut Vec<&Task>) {
        match self.sort_by {
            TaskSortBy::CreatedDate => {
                tasks.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            }
            TaskSortBy::DueDate => {
                tasks.sort_by(|a, b| {
                    match (a.due_date, b.due_date) {
                        (Some(a_due), Some(b_due)) => a_due.cmp(&b_due),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => a.created_at.cmp(&b.created_at),
                    }
                });
            }
            TaskSortBy::Priority => {
                tasks.sort_by(|a, b| b.priority_score().cmp(&a.priority_score()));
            }
            TaskSortBy::Status => {
                tasks.sort_by_key(|task| task.status.clone() as u8);
            }
            TaskSortBy::Title => {
                tasks.sort_by(|a, b| a.title.cmp(&b.title));
            }
        }
    }
    
    pub fn get_statistics(&self) -> TaskStatistics {
        let total = self.tasks.len();
        let completed = self.tasks.values().filter(|t| t.status == TaskStatus::Completed).count();
        let in_progress = self.tasks.values().filter(|t| t.status == TaskStatus::InProgress).count();
        let todo = self.tasks.values().filter(|t| t.status == TaskStatus::Todo).count();
        let overdue = self.tasks.values().filter(|t| t.is_overdue()).count();
        
        TaskStatistics {
            total,
            completed,
            in_progress,
            todo,
            overdue,
            completion_rate: if total > 0 { completed as f32 / total as f32 } else { 0.0 },
        }
    }
    
    pub fn create_quick_task(&mut self, title: &str) -> Uuid {
        let task = Task::new(title.to_string(), String::new());
        self.add_task(task)
    }
    
    pub fn complete_task(&mut self, id: &Uuid) -> bool {
        self.update_task(id, |task| task.mark_completed())
    }
    
    pub fn start_task(&mut self, id: &Uuid) -> bool {
        self.update_task(id, |task| task.mark_in_progress())
    }
}

impl TaskFilter {
    pub fn matches(&self, task: &Task) -> bool {
        // Status filter
        if let Some(ref status) = self.status {
            if &task.status != status {
                return false;
            }
        }
        
        // Priority filter
        if let Some(ref priority) = self.priority {
            if &task.priority != priority {
                return false;
            }
        }
        
        // Tag filter
        if let Some(ref tag) = self.tag {
            if !task.tags.contains(tag) {
                return false;
            }
        }
        
        // Search term filter
        if !self.search_term.is_empty() {
            let search_lower = self.search_term.to_lowercase();
            if !task.title.to_lowercase().contains(&search_lower) &&
               !task.description.to_lowercase().contains(&search_lower) &&
               !task.tags.iter().any(|tag| tag.to_lowercase().contains(&search_lower)) {
                return false;
            }
        }
        
        // Due date range filter
        if let Some((start, end)) = self.due_date_range {
            if let Some(due_date) = task.due_date {
                if due_date < start || due_date > end {
                    return false;
                }
            } else {
                return false;
            }
        }
        
        true
    }
}

impl Default for TaskFilter {
    fn default() -> Self {
        Self {
            status: None,
            priority: None,
            tag: None,
            due_date_range: None,
            search_term: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TaskStatistics {
    pub total: usize,
    pub completed: usize,
    pub in_progress: usize,
    pub todo: usize,
    pub overdue: usize,
    pub completion_rate: f32,
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}
