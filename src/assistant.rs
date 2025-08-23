use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::Local;
use crate::tasks::{Task, TaskStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assistant {
    pub name: String,
    pub personality: AssistantPersonality,
    pub current_mood: Mood,
    pub knowledge_base: HashMap<String, String>,
    pub conversation_context: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantPersonality {
    pub helpfulness: f32,      // 0.0 - 1.0
    pub enthusiasm: f32,       // 0.0 - 1.0
    pub formality: f32,        // 0.0 - 1.0 (casual to formal)
    pub proactiveness: f32,    // 0.0 - 1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Mood {
    Happy,
    Excited,
    Focused,
    Concerned,
    Pleased,
    Thinking,
    Idle,
}

impl Assistant {
    pub fn new() -> Self {
        let mut knowledge_base = HashMap::new();
        
        // Initialize with some basic productivity knowledge
        knowledge_base.insert(
            "time_management".to_string(),
            "I can help you organize your schedule, set reminders, and track your tasks.".to_string(),
        );
        knowledge_base.insert(
            "task_organization".to_string(),
            "I can help you break down complex projects into manageable tasks and prioritize them.".to_string(),
        );
        knowledge_base.insert(
            "productivity_tips".to_string(),
            "I know various productivity techniques like Pomodoro, GTD, and time-blocking.".to_string(),
        );
        
        Self {
            name: "Codsworth".to_string(),
            personality: AssistantPersonality {
                helpfulness: 0.9,
                enthusiasm: 0.8,
                formality: 0.3,
                proactiveness: 0.7,
            },
            current_mood: Mood::Happy,
            knowledge_base,
            conversation_context: Vec::new(),
        }
    }
    
    pub fn get_current_mood(&self) -> &Mood {
        &self.current_mood
    }
    
    pub fn suggest_proactive_action(&self, tasks: &[Task]) -> Option<String> {
        if self.personality.proactiveness < 0.5 {
            return None;
        }
        
        // Check for overdue tasks
        let overdue_tasks: Vec<_> = tasks.iter()
            .filter(|task| {
                if let Some(due_date) = task.due_date {
                    due_date < Local::now() && task.status != TaskStatus::Completed
                } else {
                    false
                }
            })
            .collect();
        
        if !overdue_tasks.is_empty() {
            return Some(format!("You have {} overdue task(s). Would you like me to help you prioritize them?", overdue_tasks.len()));
        }
        
        // Check for tasks due today
        let today_tasks: Vec<_> = tasks.iter()
            .filter(|task| {
                if let Some(due_date) = task.due_date {
                    due_date.date_naive() == Local::now().date_naive() && task.status != TaskStatus::Completed
                } else {
                    false
                }
            })
            .collect();
        
        if !today_tasks.is_empty() {
            return Some(format!("You have {} task(s) due today. Great job staying on track!", today_tasks.len()));
        }
        
        None
    }
}

impl Default for Assistant {
    fn default() -> Self {
        Self::new()
    }
}
