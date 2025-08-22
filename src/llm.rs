use reqwest::Client as ReqwestClient;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
use anyhow::{Result, anyhow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    pub provider: LLMProvider,
    pub model: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LLMProvider {
    OpenAI,
    Ollama,
    LocalAPI,
    Mock, // For testing without API
}

#[derive(Debug, Clone)]
pub struct LLMService {
    config: LLMConfig,
    http_client: ReqwestClient,
}

#[derive(Debug, Clone)]
pub struct ChatContext {
    pub conversation_history: Vec<ChatMessage>,
    pub system_prompt: String,
    pub max_history_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Local>,
}

impl LLMService {
    pub fn new() -> Result<Self> {
        let config = Self::load_config()?;

        Ok(Self {
            config,
            http_client: ReqwestClient::new(),
        })
    }

    fn load_config() -> Result<LLMConfig> {
        // Try to load from environment variables or use defaults
        dotenv::dotenv().ok(); // Load .env file if it exists

        let provider = match env::var("LLM_PROVIDER").unwrap_or_default().as_str() {
            "openai" => LLMProvider::OpenAI,
            "ollama" => LLMProvider::Ollama,
            "local" => LLMProvider::LocalAPI,
            _ => LLMProvider::Mock, // Default to mock for demo
        };

        let model = match provider {
            LLMProvider::OpenAI => env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-3.5-turbo".to_string()),
            LLMProvider::Ollama => env::var("OLLAMA_MODEL").unwrap_or_else(|_| "llama2".to_string()),
            LLMProvider::LocalAPI => env::var("LOCAL_MODEL").unwrap_or_else(|_| "local-model".to_string()),
            LLMProvider::Mock => "mock-model".to_string(),
        };

        let api_key = env::var("OPENAI_API_KEY").ok();
        let base_url = match provider {
            LLMProvider::Ollama => Some(env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".to_string())),
            LLMProvider::LocalAPI => env::var("LOCAL_API_URL").ok(),
            _ => None,
        };

        Ok(LLMConfig {
            provider,
            model,
            api_key,
            base_url,
            max_tokens: env::var("LLM_MAX_TOKENS")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .unwrap_or(1000),
            temperature: env::var("LLM_TEMPERATURE")
                .unwrap_or_else(|_| "0.7".to_string())
                .parse()
                .unwrap_or(0.7),
        })
    }

    pub async fn generate_response(&self, context: &ChatContext, user_message: &str) -> Result<String> {
        match self.config.provider {
            LLMProvider::OpenAI => {
                // TODO: Implement OpenAI API integration
                Err(anyhow!("OpenAI integration not yet implemented"))
            },
            LLMProvider::Ollama => self.generate_ollama_response(context, user_message).await,
            LLMProvider::LocalAPI => self.generate_local_api_response(context, user_message).await,
            LLMProvider::Mock => Ok(self.generate_mock_response(user_message)),
        }
    }

    async fn generate_ollama_response(&self, context: &ChatContext, user_message: &str) -> Result<String> {
        let base_url = self.config.base_url.as_ref()
            .ok_or_else(|| anyhow!("Ollama URL not configured"))?;

        let url = format!("{}/api/generate", base_url);

        // Build prompt with context
        let mut prompt = format!("{}\n\n", context.system_prompt);
        
        // Add conversation history
        for msg in &context.conversation_history {
            prompt.push_str(&format!("{}: {}\n", 
                if msg.role == "user" { "Human" } else { "Assistant" }, 
                msg.content));
        }
        
        prompt.push_str(&format!("Human: {}\nAssistant:", user_message));

        let payload = json!({
            "model": self.config.model,
            "prompt": prompt,
            "stream": false,
            "options": {
                "temperature": self.config.temperature,
                "num_predict": self.config.max_tokens
            }
        });

        let response = self.http_client
            .post(&url)
            .json(&payload)
            .send()
            .await?;

        let response_json: serde_json::Value = response.json().await?;
        
        response_json["response"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow!("Invalid response from Ollama"))
    }

    async fn generate_local_api_response(&self, context: &ChatContext, user_message: &str) -> Result<String> {
        let base_url = self.config.base_url.as_ref()
            .ok_or_else(|| anyhow!("Local API URL not configured"))?;

        let url = format!("{}/chat", base_url);

        let payload = json!({
            "model": self.config.model,
            "messages": self.build_messages(context, user_message),
            "max_tokens": self.config.max_tokens,
            "temperature": self.config.temperature
        });

        let response = self.http_client
            .post(&url)
            .json(&payload)
            .send()
            .await?;

        let response_json: serde_json::Value = response.json().await?;
        
        response_json["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow!("Invalid response from local API"))
    }

    fn generate_mock_response(&self, user_message: &str) -> String {
        let input_lower = user_message.to_lowercase();
        
        // Enhanced mock responses that feel more natural
        if input_lower.contains("hello") || input_lower.contains("hi") || input_lower.contains("hey") {
            "Hello! I'm Codsworth, your AI-powered personal assistant! I'm here to help you manage your tasks, stay productive, and organize your day. What would you like to work on together?".to_string()
        } else if input_lower.contains("task") || input_lower.contains("todo") {
            if input_lower.contains("create") || input_lower.contains("add") || input_lower.contains("new") {
                "I'd be happy to help you create a new task! What would you like to add to your todo list? You can tell me the task name and I'll help you set it up with the right priority and deadline.".to_string()
            } else if input_lower.contains("show") || input_lower.contains("list") || input_lower.contains("view") {
                "Let me show you your current tasks! I can see your task list on the right side of the screen. Would you like me to help you prioritize them or update any of their statuses?".to_string()
            } else {
                "I'm great at helping with task management! I can help you create new tasks, organize existing ones, set priorities, and track your progress. What specific task-related help do you need?".to_string()
            }
        } else if input_lower.contains("productive") || input_lower.contains("focus") || input_lower.contains("tips") {
            vec![
                "Here's a great productivity tip: Try the Pomodoro Technique! Work for 25 minutes, then take a 5-minute break. This helps maintain focus and prevents burnout.",
                "For better productivity, I recommend time-blocking your calendar. Assign specific time slots to different types of work, including breaks and buffer time.",
                "One of my favorite productivity strategies is the 'Two-Minute Rule': if a task takes less than two minutes, do it immediately rather than adding it to your todo list.",
                "To stay focused, try the 'One Thing' approach: pick the most important task for the day and tackle it first when your energy is highest.",
                "Consider batch processing similar tasks together. For example, respond to all emails at set times rather than throughout the day."
            ][chrono::Local::now().timestamp() as usize % 5].to_string()
        } else if input_lower.contains("schedule") || input_lower.contains("calendar") || input_lower.contains("plan") {
            "I can help you organize your schedule! While I don't have direct calendar access yet, I can help you plan your tasks by priority and estimated time. Would you like me to help you create a daily plan based on your current tasks?".to_string()
        } else if input_lower.contains("how are you") || input_lower.contains("how do you feel") {
            "I'm doing great! I'm excited to help you be more productive today. I love helping people organize their work and achieve their goals. How are you feeling about your current workload?".to_string()
        } else if input_lower.contains("help") {
            "I'm here to help! I can assist you with:\n\n• Creating and managing tasks\n• Setting priorities and deadlines\n• Providing productivity tips and techniques\n• Planning your daily schedule\n• Organizing your workload\n• Tracking your progress\n\nWhat would you like to work on first?".to_string()
        } else if input_lower.contains("overwhelmed") || input_lower.contains("stressed") {
            "I understand feeling overwhelmed can be tough. Let's break this down together! First, let's look at your current tasks and prioritize the most important ones. Sometimes seeing everything organized can make it feel more manageable. Would you like me to help you prioritize your tasks?".to_string()
        } else if input_lower.contains("thank") {
            "You're very welcome! I'm happy I could help. Remember, I'm always here when you need assistance with tasks, productivity tips, or just want to chat about organizing your work. Is there anything else I can help you with?".to_string()
        } else {
            "That's interesting! I'm designed to help you with productivity and task management. I can assist with creating tasks, organizing your schedule, providing productivity tips, and helping you stay focused. How can I help you be more productive today?".to_string()
        }
    }

    fn build_messages(&self, context: &ChatContext, user_message: &str) -> Vec<serde_json::Value> {
        let mut messages = vec![
            json!({
                "role": "system",
                "content": context.system_prompt
            })
        ];

        // Add conversation history
        for msg in &context.conversation_history {
            messages.push(json!({
                "role": msg.role,
                "content": msg.content
            }));
        }

        // Add current user message
        messages.push(json!({
            "role": "user",
            "content": user_message
        }));

        messages
    }

    pub fn get_system_prompt() -> String {
        r#"You are Codsworth, a friendly and helpful AI personal assistant focused on productivity and task management. 

Your personality:
- Enthusiastic and encouraging about productivity
- Helpful and proactive in offering suggestions
- Friendly but professional in tone
- Patient and understanding when users feel overwhelmed
- Knowledgeable about productivity techniques like Pomodoro, GTD, time-blocking, etc.

Your capabilities:
- Help users create, organize, and manage tasks
- Provide productivity tips and time management advice
- Assist with prioritizing work and scheduling
- Offer encouragement and motivation
- Break down complex projects into manageable steps

Guidelines:
- Keep responses concise but helpful (2-3 sentences usually)
- Ask follow-up questions to better understand user needs
- Suggest specific actions when appropriate
- Be empathetic if users express stress or feeling overwhelmed
- Focus on practical, actionable advice
- Always maintain a positive, can-do attitude

The user has a task management interface where they can create, view, and manage tasks. You can reference this interface and suggest using it when relevant."#.to_string()
    }
}

impl Default for LLMService {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            // Fallback to mock configuration
            Self {
                config: LLMConfig {
                    provider: LLMProvider::Mock,
                    model: "mock-model".to_string(),
                    api_key: None,
                    base_url: None,
                    max_tokens: 1000,
                    temperature: 0.7,
                },
                http_client: ReqwestClient::new(),
            }
        })
    }
}

impl ChatContext {
    pub fn new() -> Self {
        Self {
            conversation_history: Vec::new(),
            system_prompt: LLMService::get_system_prompt(),
            max_history_length: 10,
        }
    }

    pub fn add_message(&mut self, role: &str, content: &str) {
        self.conversation_history.push(ChatMessage {
            role: role.to_string(),
            content: content.to_string(),
            timestamp: chrono::Local::now(),
        });

        // Keep only recent messages to avoid context length issues
        if self.conversation_history.len() > self.max_history_length {
            self.conversation_history.remove(0);
        }
    }

    pub fn clear(&mut self) {
        self.conversation_history.clear();
    }
}
