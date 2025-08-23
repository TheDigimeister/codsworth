use std::time::{Duration, Instant};
use std::sync::mpsc::Receiver;

mod assistant;
mod tasks;
mod animation;
mod ui;
mod llm;
mod tts;
mod task_parser;
mod transparency;

use assistant::Assistant;
use tasks::{TaskManager, ChatMessage};
use animation::AnimationState;
use llm::{LLMService, ChatContext};
use tts::TTSService;
use task_parser::TaskCommandParser;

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
    show_full_interface: bool,
    debug_transparency: bool,
    transparency_applied: bool,
}

impl CodsworthApp {
    fn new() -> Self {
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
            show_full_interface: false,
            debug_transparency: false,
            transparency_applied: false,
        }
    }

    fn toggle_interface_mode(&mut self) {
        self.show_full_interface = !self.show_full_interface;
        println!("Interface mode switched to: {}", if self.show_full_interface { "Full" } else { "Compact" });
        log::info!("Interface mode switched to: {}", if self.show_full_interface { "Full" } else { "Compact" });
    }

    fn toggle_debug_transparency(&mut self) {
        self.debug_transparency = !self.debug_transparency;
        println!("Debug mode toggled: {} (red overlay in compact mode)", self.debug_transparency);
    }

    fn update(&mut self, ctx: &egui::Context) {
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
        
        // Set background based on interface mode
        if self.show_full_interface {
            // Opaque background for full interface
            ctx.set_visuals(egui::Visuals::dark());
            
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
                    &mut self.show_full_interface,
                );
            });
        } else {
            // Compact mode with true transparency
            let mut visuals = egui::Visuals::dark();
            
            // Use completely transparent background for true transparency
            let compact_bg = if self.debug_transparency {
                egui::Color32::from_rgba_premultiplied(180, 20, 20, 80) // Semi-transparent red for debug
            } else {
                egui::Color32::TRANSPARENT // Fully transparent background
            };
            
            // Make all background elements transparent
            visuals.window_fill = compact_bg;
            visuals.panel_fill = compact_bg;
            visuals.extreme_bg_color = compact_bg;
            visuals.faint_bg_color = compact_bg;
            visuals.code_bg_color = compact_bg;
            visuals.window_stroke = egui::Stroke::NONE; // Remove window border
            visuals.window_shadow = egui::Shadow::NONE; // Remove window shadow
            
            // Make widgets fully transparent
            visuals.widgets.noninteractive.bg_fill = egui::Color32::TRANSPARENT;
            visuals.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgba_premultiplied(60, 60, 80, 80); // Slight visibility on hover
            visuals.widgets.active.bg_fill = egui::Color32::from_rgba_premultiplied(80, 80, 120, 100); // Slight visibility when active
            
            // Keep text readable without background
            visuals.override_text_color = Some(egui::Color32::WHITE);
            
            ctx.set_visuals(visuals);
            
            egui::CentralPanel::default()
                .frame(egui::Frame {
                    fill: compact_bg,
                    stroke: egui::Stroke::NONE, // Remove frame border
                    inner_margin: egui::Margin::same(8.0), // Smaller margin for more transparency
                    outer_margin: egui::Margin::ZERO,
                    shadow: egui::Shadow::NONE, // Remove shadow for transparency
                    rounding: egui::Rounding::same(4.0), // Smaller rounding
                })
                .show(ctx, |ui| {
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
                        &mut self.show_full_interface,
                    );
                });
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 500.0])
            .with_min_inner_size([420.0, 500.0])
            .with_decorations(false)
            .with_transparent(true),
        ..Default::default()
    };

    eframe::run_native(
        "Codsworth - Your Personal Assistant",
        options,
        Box::new(|cc| {
            Ok(Box::new(CodsworthAppWrapper::new(cc)))
        }),
    )
}

struct CodsworthAppWrapper {
    app: CodsworthApp,
    last_interface_mode: bool,
}

impl CodsworthAppWrapper {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            app: CodsworthApp::new(),
            last_interface_mode: false,
        }
    }
}

impl eframe::App for CodsworthAppWrapper {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Enable transparency using Windows API directly by finding the window
        if !self.app.transparency_applied {
            #[cfg(windows)]
            {
                // Enable transparency by finding the window by title
                let _ = transparency::enable_window_transparency_by_title("Codsworth - Your Personal Assistant");
            }
            self.app.transparency_applied = true;
        }
        
        // Dynamic window sizing based on interface mode (only resize when mode changes)
        if self.app.show_full_interface != self.last_interface_mode {
            if self.app.show_full_interface {
                // Full interface mode - larger window
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(800.0, 600.0)));
            } else {
                // Compact mode - smaller window
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(420.0, 500.0)));
            }
            self.last_interface_mode = self.app.show_full_interface;
        }
        
        // Debug transparency toggle (press 'T' to test)
        if ctx.input(|i| i.key_pressed(egui::Key::T)) {
            self.app.toggle_debug_transparency();
        }
        
        // Interface mode toggle (press 'Ctrl+M' to switch between compact and full)
        if ctx.input(|i| i.key_pressed(egui::Key::M) && i.modifiers.ctrl) {
            self.app.toggle_interface_mode();
        }
        
        self.app.update(ctx);
    }
}
