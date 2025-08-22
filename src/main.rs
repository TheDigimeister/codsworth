use eframe::egui;
use std::time::{Duration, Instant};
use std::sync::mpsc::Receiver;

mod assistant;
mod tasks;
mod animation;
mod ui;
mod llm;
mod tts;
mod task_parser;

use assistant::Assistant;
use tasks::TaskManager;
use animation::AnimationState;
use llm::{LLMService, ChatContext};
use tts::TTSService;
use task_parser::TaskCommandParser;

fn main() -> Result<(), eframe::Error> {
    env_logger::init();
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("Codsworth - Your Personal Assistant"),
        ..Default::default()
    };

    eframe::run_native(
        "Codsworth",
        options,
        Box::new(|cc| {
            // Configure the fonts
            configure_fonts(&cc.egui_ctx);
            
            Ok(Box::new(CodsworthApp::new(cc)))
        }),
    )
}

fn configure_fonts(ctx: &egui::Context) {
    // Use default fonts - custom fonts can be added later
    let fonts = egui::FontDefinitions::default();
    ctx.set_fonts(fonts);
}

struct CodsworthApp {
    assistant: Assistant,
    task_manager: TaskManager,
    animation_state: AnimationState,
    user_input: String,
    chat_history: Vec<ChatMessage>,
    last_frame_time: Instant,
    llm_service: LLMService,
    chat_context: ChatContext,
    response_receiver: Option<Receiver<String>>,
    is_processing: bool,
    tts_service: TTSService,
    task_parser: TaskCommandParser,
}

#[derive(Clone)]
struct ChatMessage {
    sender: String,
    message: String,
    timestamp: chrono::DateTime<chrono::Local>,
}

impl CodsworthApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            assistant: Assistant::new(),
            task_manager: TaskManager::new(),
            animation_state: AnimationState::new(),
            user_input: String::new(),
            chat_history: Vec::new(),
            last_frame_time: Instant::now(),
            llm_service: LLMService::default(),
            chat_context: ChatContext::new(),
            response_receiver: None,
            is_processing: false,
            tts_service: TTSService::default(),
            task_parser: TaskCommandParser::default(),
        }
    }
}

impl eframe::App for CodsworthApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame_time);
        self.last_frame_time = now;
        
        // Check for completed LLM responses
        if let Some(receiver) = &self.response_receiver {
            if let Ok(llm_response) = receiver.try_recv() {
                // Parse the LLM response for task actions
                let task_actions = self.task_parser.parse_llm_response(&llm_response);
                let mut final_response = llm_response.clone();
                
                // Execute any task actions found
                if !task_actions.is_empty() {
                    let task_results = self.task_parser.execute_task_actions(task_actions, &mut self.task_manager);
                    if !task_results.is_empty() {
                        final_response = format!("{}\n\n{}", llm_response, task_results);
                    }
                }
                
                // Add LLM response to chat
                self.chat_history.push(ChatMessage {
                    sender: "Codsworth".to_string(),
                    message: final_response.clone(),
                    timestamp: chrono::Local::now(),
                });
                
                // Add to LLM context
                self.chat_context.add_message("assistant", &final_response);
                
                // Start speaking animation
                let speaking_duration = (final_response.len() as f32 / 10.0).max(2.0);
                self.animation_state.start_speaking(speaking_duration);
                
                // Speak the response using TTS
                let tts_service = self.tts_service.clone();
                let response_text = final_response.clone();
                std::thread::spawn(move || {
                    let rt = tokio::runtime::Runtime::new().unwrap();
                    rt.block_on(async {
                        if let Err(e) = tts_service.speak_text(&response_text).await {
                            log::error!("TTS error: {}", e);
                        }
                    });
                });
                
                self.is_processing = false;
                self.response_receiver = None;
            }
        }
        
        // Update animation
        self.animation_state.update(delta_time);
        
        // Set animation state based on processing
        if self.is_processing {
            self.animation_state.start_processing();
        }
        
        // Request repaint for smooth animation
        ctx.request_repaint_after(Duration::from_millis(16)); // ~60 FPS
        
        // Main UI
        egui::CentralPanel::default().show(ctx, |ui| {
            ui::render_main_interface(
                ui,
                &mut self.assistant,
                &mut self.task_manager,
                &mut self.animation_state,
                &mut self.user_input,
                &mut self.chat_history,
                &mut self.llm_service,
                &mut self.chat_context,
                &mut self.response_receiver,
                &mut self.is_processing,
                &mut self.tts_service,
                &mut self.task_parser,
            );
        });
    }
}
