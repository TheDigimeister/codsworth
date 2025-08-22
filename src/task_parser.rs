use regex::Regex;
use crate::tasks::{Task, TaskManager, TaskPriority};
use chrono::{Local, DateTime};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum TaskAction {
    Create {
        title: String,
        description: Option<String>,
        priority: TaskPriority,
        due_date: Option<DateTime<Local>>,
    },
    Complete {
        task_id: Option<Uuid>,
        title_pattern: Option<String>,
    },
    List,
    Update {
        task_id: Option<Uuid>,
        title_pattern: Option<String>,
        new_title: Option<String>,
        new_description: Option<String>,
        new_priority: Option<TaskPriority>,
    },
}

pub struct TaskCommandParser {
    create_patterns: Vec<Regex>,
    complete_patterns: Vec<Regex>,
    list_patterns: Vec<Regex>,
    update_patterns: Vec<Regex>,
}

impl TaskCommandParser {
    pub fn new() -> Self {
        let create_patterns = vec![
            Regex::new(r#"(?i)create\s+(?:a\s+)?(?:new\s+)?task\s+(?:called\s+)?["']([^"']+)["']"#).unwrap(),
            Regex::new(r#"(?i)add\s+(?:a\s+)?(?:new\s+)?task\s+["']([^"']+)["']"#).unwrap(),
            Regex::new(r"(?i)i\s+need\s+to\s+(.+)").unwrap(),
            Regex::new(r"(?i)remind\s+me\s+to\s+(.+)").unwrap(),
            Regex::new(r"(?i)task:\s*(.+)").unwrap(),
            Regex::new(r"(?i)(?:please\s+)?(?:can\s+you\s+)?create\s+(?:a\s+)?task\s+(?:for\s+)?(.+)").unwrap(),
        ];
        
        let complete_patterns = vec![
            Regex::new(r#"(?i)(?:mark\s+)?(?:task\s+)?["']([^"']+)["']\s+(?:as\s+)?(?:complete|done|finished)"#).unwrap(),
            Regex::new(r#"(?i)complete\s+(?:task\s+)?["']([^"']+)["']"#).unwrap(),
            Regex::new(r"(?i)(?:i\s+)?(?:have\s+)?(?:finished|completed|done)\s+(.+)").unwrap(),
        ];
        
        let list_patterns = vec![
            Regex::new(r"(?i)(?:show|list|display)\s+(?:my\s+)?tasks").unwrap(),
            Regex::new(r"(?i)what\s+(?:are\s+)?(?:my\s+)?tasks").unwrap(),
            Regex::new(r"(?i)task\s+list").unwrap(),
        ];
        
        let update_patterns = vec![
            Regex::new(r#"(?i)(?:update|change|modify)\s+(?:task\s+)?["']([^"']+)["']\s+to\s+["']([^"']+)["']"#).unwrap(),
            Regex::new(r#"(?i)rename\s+(?:task\s+)?["']([^"']+)["']\s+to\s+["']([^"']+)["']"#).unwrap(),
        ];

        Self {
            create_patterns,
            complete_patterns,
            list_patterns,
            update_patterns,
        }
    }

    pub fn parse_llm_response(&self, response: &str) -> Vec<TaskAction> {
        let mut actions = Vec::new();
        
        // Check for create task patterns
        for pattern in &self.create_patterns {
            if let Some(captures) = pattern.captures(response) {
                if let Some(title) = captures.get(1) {
                    let title = title.as_str().trim().to_string();
                    if !title.is_empty() {
                        actions.push(TaskAction::Create {
                            title,
                            description: None,
                            priority: TaskPriority::Medium,
                            due_date: None,
                        });
                        break; // Only take the first match to avoid duplicates
                    }
                }
            }
        }
        
        // Check for complete task patterns
        for pattern in &self.complete_patterns {
            if let Some(captures) = pattern.captures(response) {
                if let Some(title_match) = captures.get(1) {
                    let title_pattern = title_match.as_str().trim().to_string();
                    if !title_pattern.is_empty() {
                        actions.push(TaskAction::Complete {
                            task_id: None,
                            title_pattern: Some(title_pattern),
                        });
                        break;
                    }
                }
            }
        }
        
        // Check for list tasks patterns
        for pattern in &self.list_patterns {
            if pattern.is_match(response) {
                actions.push(TaskAction::List);
                break;
            }
        }
        
        // Check for update patterns
        for pattern in &self.update_patterns {
            if let Some(captures) = pattern.captures(response) {
                if let (Some(old_title), Some(new_title)) = (captures.get(1), captures.get(2)) {
                    let old_title = old_title.as_str().trim().to_string();
                    let new_title = new_title.as_str().trim().to_string();
                    if !old_title.is_empty() && !new_title.is_empty() {
                        actions.push(TaskAction::Update {
                            task_id: None,
                            title_pattern: Some(old_title),
                            new_title: Some(new_title),
                            new_description: None,
                            new_priority: None,
                        });
                        break;
                    }
                }
            }
        }
        
        actions
    }

    pub fn execute_task_actions(&self, actions: Vec<TaskAction>, task_manager: &mut TaskManager) -> String {
        let mut responses = Vec::new();
        
        for action in actions {
            match action {
                TaskAction::Create { title, description, priority, due_date } => {
                    let mut task = Task::new(title.clone(), description.unwrap_or_default());
                    task.priority = priority;
                    if let Some(due_date) = due_date {
                        task.due_date = Some(due_date);
                    }
                    
                    task_manager.add_task(task);
                    responses.push(format!("✅ Created task: \"{}\"", title));
                }
                
                TaskAction::Complete { task_id: _, title_pattern } => {
                    if let Some(pattern) = title_pattern {
                        // First, find the matching task ID and title
                        let task_info = {
                            let tasks = task_manager.get_all_tasks();
                            tasks.iter()
                                .find(|task| task.title.to_lowercase().contains(&pattern.to_lowercase()))
                                .map(|task| (task.id, task.title.clone()))
                        };
                        
                        if let Some((task_id, task_title)) = task_info {
                            task_manager.update_task(&task_id, |task| {
                                task.status = crate::tasks::TaskStatus::Completed;
                            });
                            responses.push(format!("✅ Completed task: \"{}\"", task_title));
                        } else {
                            responses.push(format!("❌ Could not find task matching: \"{}\"", pattern));
                        }
                    }
                }
                
                TaskAction::List => {
                    let tasks = task_manager.get_all_tasks();
                    if tasks.is_empty() {
                        responses.push("📝 You have no tasks at the moment.".to_string());
                    } else {
                        let mut task_list = vec!["📝 Your current tasks:".to_string()];
                        for task in tasks.iter().take(10) { // Limit to 10 tasks
                            let status_emoji = match task.status {
                                crate::tasks::TaskStatus::Todo => "⏳",
                                crate::tasks::TaskStatus::InProgress => "🔄",
                                crate::tasks::TaskStatus::Completed => "✅",
                                crate::tasks::TaskStatus::Cancelled => "❌",
                            };
                            task_list.push(format!("{} {}", status_emoji, task.title));
                        }
                        responses.push(task_list.join("\n"));
                    }
                }
                
                TaskAction::Update { task_id: _, title_pattern, new_title, new_description: _, new_priority: _ } => {
                    if let (Some(pattern), Some(new_title)) = (title_pattern, new_title) {
                        // First, find the matching task ID and title
                        let task_info = {
                            let tasks = task_manager.get_all_tasks();
                            tasks.iter()
                                .find(|task| task.title.to_lowercase().contains(&pattern.to_lowercase()))
                                .map(|task| (task.id, task.title.clone()))
                        };
                        
                        if let Some((task_id, old_title)) = task_info {
                            task_manager.update_task(&task_id, |task| {
                                task.title = new_title.clone();
                            });
                            responses.push(format!("📝 Updated task \"{}\" to \"{}\"", old_title, new_title));
                        } else {
                            responses.push(format!("❌ Could not find task matching: \"{}\"", pattern));
                        }
                    }
                }
            }
        }
        
        if responses.is_empty() {
            "".to_string()
        } else {
            responses.join("\n")
        }
    }
}

impl Default for TaskCommandParser {
    fn default() -> Self {
        Self::new()
    }
}
