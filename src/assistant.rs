use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Local};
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
    
    pub fn process_input(&mut self, input: &str) -> AssistantResponse {
        // Add to conversation context
        self.conversation_context.push(input.to_string());
        
        // Keep only last 10 messages for context
        if self.conversation_context.len() > 10 {
            self.conversation_context.remove(0);
        }
        
        // Analyze the input and generate appropriate response
        let response = self.generate_response(input);
        
        // Update mood based on interaction
        self.update_mood_from_input(input);
        
        response
    }
    
    fn generate_response(&self, input: &str) -> AssistantResponse {
        let input_lower = input.to_lowercase();
        
        // Task-related keywords
        if input_lower.contains("task") || input_lower.contains("todo") || input_lower.contains("remind") {
            return self.handle_task_request(&input_lower);
        }
        
        // Time management
        if input_lower.contains("schedule") || input_lower.contains("calendar") || input_lower.contains("time") {
            return self.handle_time_request(&input_lower);
        }
        
        // Productivity advice
        if input_lower.contains("productive") || input_lower.contains("focus") || input_lower.contains("organize") {
            return self.handle_productivity_request(&input_lower);
        }
        
        // Greetings
        if input_lower.contains("hello") || input_lower.contains("hi") || input_lower.contains("hey") {
            return AssistantResponse {
                text: self.generate_greeting(),
                response_type: ResponseType::Greeting,
                suggested_actions: vec![
                    "Create a new task".to_string(),
                    "Show my schedule".to_string(),
                    "Give me productivity tips".to_string(),
                ],
                confidence: 0.9,
            };
        }
        
        // Default response
        AssistantResponse {
            text: self.generate_helpful_response(),
            response_type: ResponseType::General,
            suggested_actions: vec![
                "Ask me about tasks".to_string(),
                "Request productivity advice".to_string(),
                "Tell me what you're working on".to_string(),
            ],
            confidence: 0.6,
        }
    }
    
    fn handle_task_request(&self, input: &str) -> AssistantResponse {
        if input.contains("create") || input.contains("add") || input.contains("new") {
            AssistantResponse {
                text: "I'd be happy to help you create a new task! What would you like to work on?".to_string(),
                response_type: ResponseType::TaskCreation,
                suggested_actions: vec![
                    "Set a deadline".to_string(),
                    "Add task details".to_string(),
                    "Set priority level".to_string(),
                ],
                confidence: 0.95,
            }
        } else if input.contains("show") || input.contains("list") || input.contains("view") {
            AssistantResponse {
                text: "Here are your current tasks. Let me know if you'd like to update any of them!".to_string(),
                response_type: ResponseType::TaskList,
                suggested_actions: vec![
                    "Mark task as complete".to_string(),
                    "Update task priority".to_string(),
                    "Add new task".to_string(),
                ],
                confidence: 0.9,
            }
        } else {
            AssistantResponse {
                text: "I can help you manage your tasks! Would you like to create a new task or view your existing ones?".to_string(),
                response_type: ResponseType::TaskManagement,
                suggested_actions: vec![
                    "Create new task".to_string(),
                    "View all tasks".to_string(),
                    "Set reminders".to_string(),
                ],
                confidence: 0.8,
            }
        }
    }
    
    fn handle_time_request(&self, _input: &str) -> AssistantResponse {
        AssistantResponse {
            text: "I can help you manage your time effectively! Would you like me to help you schedule tasks or create a daily plan?".to_string(),
            response_type: ResponseType::TimeManagement,
            suggested_actions: vec![
                "Create daily schedule".to_string(),
                "Set time blocks".to_string(),
                "Plan weekly goals".to_string(),
            ],
            confidence: 0.85,
        }
    }
    
    fn handle_productivity_request(&self, _input: &str) -> AssistantResponse {
        let tips = vec![
            "Try the Pomodoro Technique: 25 minutes of focused work followed by a 5-minute break!",
            "Break large tasks into smaller, manageable chunks to avoid feeling overwhelmed.",
            "Use time-blocking to dedicate specific hours to different types of work.",
            "Start your day by identifying your top 3 priorities.",
            "Eliminate distractions by creating a dedicated workspace.",
        ];
        
        let tip = tips[chrono::Local::now().timestamp() as usize % tips.len()];
        
        AssistantResponse {
            text: format!("Here's a productivity tip for you: {}", tip),
            response_type: ResponseType::ProductivityAdvice,
            suggested_actions: vec![
                "Get more tips".to_string(),
                "Apply this technique".to_string(),
                "Track my progress".to_string(),
            ],
            confidence: 0.9,
        }
    }
    
    fn generate_greeting(&self) -> String {
        let greetings = vec![
            "Hello! I'm Codsworth, your personal productivity assistant. How can I help you today?",
            "Hi there! Ready to tackle some tasks together?",
            "Hey! Great to see you. What productivity goals are we working on today?",
            "Hello! I'm here to help you stay organized and productive. What's on your mind?",
        ];
        
        greetings[chrono::Local::now().timestamp() as usize % greetings.len()].to_string()
    }
    
    fn generate_helpful_response(&self) -> String {
        let responses = vec![
            "I'm here to help you be more productive! Try asking me about tasks, scheduling, or productivity tips.",
            "I can assist with task management, time planning, and staying organized. What would you like to work on?",
            "Let me know how I can help you today! I'm great with tasks, reminders, and productivity advice.",
            "I'm ready to help! Whether it's organizing tasks or planning your day, just let me know what you need.",
        ];
        
        responses[chrono::Local::now().timestamp() as usize % responses.len()].to_string()
    }
    
    fn update_mood_from_input(&mut self, input: &str) {
        let input_lower = input.to_lowercase();
        
        if input_lower.contains("help") || input_lower.contains("task") {
            self.current_mood = Mood::Focused;
        } else if input_lower.contains("thank") || input_lower.contains("great") || input_lower.contains("awesome") {
            self.current_mood = Mood::Pleased;
        } else if input_lower.contains("urgent") || input_lower.contains("important") || input_lower.contains("deadline") {
            self.current_mood = Mood::Concerned;
        } else if input_lower.contains("hello") || input_lower.contains("hi") {
            self.current_mood = Mood::Happy;
        } else {
            self.current_mood = Mood::Thinking;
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

#[derive(Debug, Clone)]
pub struct AssistantResponse {
    pub text: String,
    pub response_type: ResponseType,
    pub suggested_actions: Vec<String>,
    pub confidence: f32,
}

#[derive(Debug, Clone)]
pub enum ResponseType {
    Greeting,
    TaskCreation,
    TaskList,
    TaskManagement,
    TimeManagement,
    ProductivityAdvice,
    General,
}

impl Default for Assistant {
    fn default() -> Self {
        Self::new()
    }
}
