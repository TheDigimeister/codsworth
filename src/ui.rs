use eframe::egui;
use uuid::Uuid;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use crate::assistant::Assistant;
use crate::tasks::{Task, TaskManager, TaskStatus};
use crate::animation::{AnimationState, EyeState, MouthState, MouthExpression};
use crate::ChatMessage;
use crate::llm::{LLMService, ChatContext};
use crate::tts::TTSService;
use crate::task_parser::TaskCommandParser;

#[derive(Debug, Clone)]
enum TaskAction {
    Complete(Uuid),
    Start(Uuid),
    MarkTodo(Uuid),
}

pub fn render_main_interface(
    ui: &mut egui::Ui,
    assistant: &mut Assistant,
    task_manager: &mut TaskManager,
    animation_state: &mut AnimationState,
    user_input: &mut String,
    chat_history: &mut Vec<ChatMessage>,
    llm_service: &mut LLMService,
    chat_context: &mut ChatContext,
    response_receiver: &mut Option<Receiver<String>>,
    is_processing: &mut bool,
    tts_service: &mut TTSService,
    task_parser: &mut TaskCommandParser,
    show_full_interface: &mut bool,
) {
    if *show_full_interface {
        render_full_interface(
            ui,
            assistant,
            task_manager,
            animation_state,
            user_input,
            chat_history,
            llm_service,
            chat_context,
            response_receiver,
            is_processing,
            tts_service,
            task_parser,
            show_full_interface,
        );
    } else {
        render_compact_interface(
            ui,
            assistant,
            animation_state,
            user_input,
            chat_history,
            llm_service,
            chat_context,
            response_receiver,
            is_processing,
            tts_service,
            task_manager,
            task_parser,
            show_full_interface,
        );
    }
}

fn render_full_interface(
    ui: &mut egui::Ui,
    assistant: &mut Assistant,
    task_manager: &mut TaskManager,
    animation_state: &mut AnimationState,
    user_input: &mut String,
    chat_history: &mut Vec<ChatMessage>,
    llm_service: &mut LLMService,
    chat_context: &mut ChatContext,
    response_receiver: &mut Option<Receiver<String>>,
    is_processing: &mut bool,
    tts_service: &mut TTSService,
    task_parser: &mut TaskCommandParser,
    show_full_interface: &mut bool,
) {
    ui.horizontal(|ui| {
        // Left panel - Codsworth Avatar and Chat
        ui.vertical(|ui| {
            ui.set_width(350.0);
            
            // Clickable Codsworth Avatar
            let avatar_response = render_clickable_codsworth_avatar(ui, animation_state, assistant);
            if avatar_response.clicked() {
                *show_full_interface = false;
            }
            
            ui.separator();
            
            // Chat History
            render_chat_history(ui, chat_history);
            
            ui.separator();
            
            // Input area
            render_chat_input(
                ui,
                user_input,
                assistant,
                animation_state,
                chat_history,
                llm_service,
                chat_context,
                response_receiver,
                is_processing,
                tts_service,
                task_manager,
                task_parser,
            );
        });
        
        ui.separator();
        
        // Right panel - Task Management
        ui.vertical(|ui| {
            render_task_management_panel(ui, task_manager, assistant);
        });
    });
}

fn render_compact_interface(
    ui: &mut egui::Ui,
    assistant: &mut Assistant,
    animation_state: &mut AnimationState,
    user_input: &mut String,
    chat_history: &mut Vec<ChatMessage>,
    llm_service: &mut LLMService,
    chat_context: &mut ChatContext,
    response_receiver: &mut Option<Receiver<String>>,
    is_processing: &mut bool,
    tts_service: &mut TTSService,
    task_manager: &mut TaskManager,
    task_parser: &mut TaskCommandParser,
    show_full_interface: &mut bool,
) {
    ui.vertical(|ui| {
        ui.set_max_width(400.0);
        
        // Clickable Codsworth Avatar (slightly smaller in compact mode)
        let avatar_response = render_clickable_codsworth_avatar(ui, animation_state, assistant);
        if avatar_response.clicked() {
            *show_full_interface = true;
        }
        
        ui.add_space(5.0);
        
        // Chat History (scrollable) with transparent background
        egui::ScrollArea::vertical()
            .id_source("compact_chat_scroll")
            .max_height(300.0)
            .show(ui, |ui| {
                render_chat_history(ui, chat_history);
            });
        
        ui.add_space(5.0);
        
        // Input area
        render_chat_input(
            ui,
            user_input,
            assistant,
            animation_state,
            chat_history,
            llm_service,
            chat_context,
            response_receiver,
            is_processing,
            tts_service,
            task_manager,
            task_parser,
        );
    });
}

fn render_clickable_codsworth_avatar(
    ui: &mut egui::Ui, 
    animation_state: &mut AnimationState,
    assistant: &Assistant,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::new(200.0, 200.0), egui::Sense::click());
    
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        
        // Background circle (clickable area)
        painter.circle_filled(
            rect.center(),
            90.0,
            if response.hovered() {
                egui::Color32::from_rgb(45, 55, 75) // Slightly lighter when hovered
            } else {
                egui::Color32::from_rgb(35, 45, 65)
            }
        );
        
        // Draw the actual avatar content
        render_avatar_content(&painter, rect, animation_state, assistant);
        
        // Border highlight when hovered
        if response.hovered() {
            painter.circle_stroke(
                rect.center(),
                90.0,
                egui::Stroke::new(2.0, egui::Color32::from_rgb(100, 150, 255))
            );
        }
    }
    
    response
}

fn render_avatar_content(
    painter: &egui::Painter,
    rect: egui::Rect,
    animation_state: &mut AnimationState,
    assistant: &Assistant,
) {
    let center = rect.center();
    
    // Get animation states
    let body_transform = animation_state.get_body_transform();
    let eye_state = animation_state.get_eye_state();
    let mouth_state = animation_state.get_mouth_state();
    
    // Apply body transform
    let animated_center = center + body_transform.position_offset;
    let scale = body_transform.scale;
    
    // Draw body (robot-like base)
    let body_rect = egui::Rect::from_center_size(
        animated_center + egui::Vec2::new(0.0, 30.0),
        egui::Vec2::new(80.0 * scale, 60.0 * scale),
    );
    painter.rect_filled(
        body_rect,
        8.0,
        egui::Color32::from_rgb(70, 130, 180),
    );
    painter.rect_stroke(
        body_rect,
        8.0,
        egui::Stroke::new(2.0, egui::Color32::from_rgb(50, 100, 150)),
    );
    
    // Draw head
    let head_radius = 40.0 * scale;
    painter.circle_filled(
        animated_center,
        head_radius,
        egui::Color32::from_rgb(90, 150, 200),
    );
    painter.circle_stroke(
        animated_center,
        head_radius,
        egui::Stroke::new(3.0, egui::Color32::from_rgb(60, 120, 170)),
    );
    
    // Draw eyes
    draw_eyes(&painter, animated_center, &eye_state, scale);
    
    // Draw mouth
    draw_mouth(&painter, animated_center, &mouth_state, scale);
    
    // Draw mood indicator
    draw_mood_indicator(&painter, animated_center, assistant.get_current_mood(), scale);
    
    // Draw status light
    draw_status_light(&painter, animated_center, animation_state, scale);
}

fn draw_eyes(painter: &egui::Painter, center: egui::Pos2, eye_state: &EyeState, scale: f32) {
    let eye_offset = 15.0 * scale;
    let eye_size = 8.0 * scale * eye_state.openness;
    
    // Left eye
    painter.circle_filled(
        center + egui::Vec2::new(-eye_offset, -10.0 * scale),
        eye_size,
        egui::Color32::WHITE,
    );
    
    // Right eye
    painter.circle_filled(
        center + egui::Vec2::new(eye_offset, -10.0 * scale),
        eye_size,
        egui::Color32::WHITE,
    );
    
    if eye_state.openness > 0.3 {
        // Pupils
        let pupil_size = 4.0 * scale * eye_state.pupil_size;
        painter.circle_filled(
            center + egui::Vec2::new(-eye_offset, -10.0 * scale),
            pupil_size,
            egui::Color32::BLACK,
        );
        painter.circle_filled(
            center + egui::Vec2::new(eye_offset, -10.0 * scale),
            pupil_size,
            egui::Color32::BLACK,
        );
        
        // Eye shine
        let shine_size = 2.0 * scale;
        painter.circle_filled(
            center + egui::Vec2::new(-eye_offset + 2.0, -12.0 * scale),
            shine_size,
            egui::Color32::WHITE,
        );
        painter.circle_filled(
            center + egui::Vec2::new(eye_offset + 2.0, -12.0 * scale),
            shine_size,
            egui::Color32::WHITE,
        );
    }
}

fn draw_mouth(painter: &egui::Painter, center: egui::Pos2, mouth_state: &MouthState, scale: f32) {
    let mouth_center = center + egui::Vec2::new(0.0, 15.0 * scale);
    
    match mouth_state.expression {
        MouthExpression::Neutral => {
            if mouth_state.openness > 0.1 {
                // Open mouth (speaking)
                let mouth_rect = egui::Rect::from_center_size(
                    mouth_center,
                    egui::Vec2::new(12.0 * scale, 6.0 * scale * mouth_state.openness),
                );
                painter.rect_filled(mouth_rect, 3.0, egui::Color32::BLACK);
            } else {
                // Closed mouth line
                painter.line_segment(
                    [
                        mouth_center + egui::Vec2::new(-8.0 * scale, 0.0),
                        mouth_center + egui::Vec2::new(8.0 * scale, 0.0),
                    ],
                    egui::Stroke::new(2.0 * scale, egui::Color32::BLACK),
                );
            }
        }
        MouthExpression::Smile => {
            // Curved smile
            let points = [
                mouth_center + egui::Vec2::new(-12.0 * scale, 0.0),
                mouth_center + egui::Vec2::new(-6.0 * scale, 4.0 * scale),
                mouth_center + egui::Vec2::new(6.0 * scale, 4.0 * scale),
                mouth_center + egui::Vec2::new(12.0 * scale, 0.0),
            ];
            for i in 0..points.len() - 1 {
                painter.line_segment(
                    [points[i], points[i + 1]],
                    egui::Stroke::new(2.0 * scale, egui::Color32::BLACK),
                );
            }
        }
        MouthExpression::Worried => {
            // Downward curve
            let points = [
                mouth_center + egui::Vec2::new(-12.0 * scale, 0.0),
                mouth_center + egui::Vec2::new(-6.0 * scale, -4.0 * scale),
                mouth_center + egui::Vec2::new(6.0 * scale, -4.0 * scale),
                mouth_center + egui::Vec2::new(12.0 * scale, 0.0),
            ];
            for i in 0..points.len() - 1 {
                painter.line_segment(
                    [points[i], points[i + 1]],
                    egui::Stroke::new(2.0 * scale, egui::Color32::BLACK),
                );
            }
        }
        MouthExpression::Speaking => {
            // Animated speaking mouth
            let mouth_rect = egui::Rect::from_center_size(
                mouth_center,
                egui::Vec2::new(10.0 * scale, 8.0 * scale * mouth_state.openness),
            );
            painter.rect_filled(mouth_rect, 4.0, egui::Color32::BLACK);
        }
    }
}

fn draw_mood_indicator(painter: &egui::Painter, center: egui::Pos2, mood: &crate::assistant::Mood, scale: f32) {
    use crate::assistant::Mood;
    
    let indicator_pos = center + egui::Vec2::new(35.0 * scale, -35.0 * scale);
    let indicator_size = 6.0 * scale;
    
    let color = match mood {
        Mood::Happy => egui::Color32::from_rgb(100, 255, 100),
        Mood::Excited => egui::Color32::from_rgb(255, 200, 100),
        Mood::Focused => egui::Color32::from_rgb(100, 150, 255),
        Mood::Concerned => egui::Color32::from_rgb(255, 150, 100),
        Mood::Pleased => egui::Color32::from_rgb(150, 255, 150),
        Mood::Thinking => egui::Color32::from_rgb(200, 200, 100),
        Mood::Idle => egui::Color32::from_rgb(150, 150, 150),
    };
    
    painter.circle_filled(indicator_pos, indicator_size, color);
    painter.circle_stroke(
        indicator_pos,
        indicator_size,
        egui::Stroke::new(1.0, egui::Color32::WHITE),
    );
}

fn draw_status_light(painter: &egui::Painter, center: egui::Pos2, animation_state: &AnimationState, scale: f32) {
    let light_pos = center + egui::Vec2::new(-35.0 * scale, -35.0 * scale);
    let light_size = 4.0 * scale;
    
    let color = match animation_state.current_animation {
        crate::animation::Animation::Speaking => egui::Color32::from_rgb(100, 255, 100),
        crate::animation::Animation::Listening => egui::Color32::from_rgb(100, 150, 255),
        crate::animation::Animation::Processing => egui::Color32::from_rgb(255, 200, 100),
        crate::animation::Animation::Thinking => egui::Color32::from_rgb(200, 200, 100),
        _ => egui::Color32::from_rgb(100, 100, 100),
    };
    
    // Pulsing effect
    let pulse = (animation_state.animation_time * 3.0).sin() * 0.5 + 0.5;
    let pulsed_color = egui::Color32::from_rgba_premultiplied(
        color.r(),
        color.g(),
        color.b(),
        (255.0 * pulse) as u8,
    );
    
    painter.circle_filled(light_pos, light_size, pulsed_color);
}

fn render_chat_history(ui: &mut egui::Ui, chat_history: &[ChatMessage]) {
    // Add a subtle background for readability on transparent window
    let frame = egui::Frame::none()
        .fill(egui::Color32::from_rgba_premultiplied(20, 20, 20, 180))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(8.0));
    
    frame.show(ui, |ui| {
        ui.label(egui::RichText::new("Conversation").size(14.0).strong().color(egui::Color32::WHITE));
        
        egui::ScrollArea::vertical()
            .id_source("chat_history_scroll")
            .max_height(200.0)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for message in chat_history.iter().rev().take(10).rev() {
                    ui.horizontal(|ui| {
                        let color = if message.sender == "You" {
                            egui::Color32::from_rgb(100, 150, 255)
                        } else {
                            egui::Color32::from_rgb(100, 255, 150)
                        };
                        
                        ui.label(egui::RichText::new(&message.sender).color(color).strong());
                        ui.label(egui::RichText::new(":").color(egui::Color32::WHITE));
                    });
                    
                    ui.label(egui::RichText::new(&message.message).color(egui::Color32::WHITE));
                    ui.add_space(5.0);
                }
            });
    });
}

fn render_chat_input(
    ui: &mut egui::Ui,
    user_input: &mut String,
    _assistant: &mut Assistant,
    animation_state: &mut AnimationState,
    chat_history: &mut Vec<ChatMessage>,
    llm_service: &mut LLMService,
    chat_context: &mut ChatContext,
    response_receiver: &mut Option<Receiver<String>>,
    is_processing: &mut bool,
    _tts_service: &mut TTSService,
    task_manager: &mut TaskManager,
    task_parser: &mut TaskCommandParser,
) {
    // Add a subtle background for the input area
    let frame = egui::Frame::none()
        .fill(egui::Color32::from_rgba_premultiplied(20, 20, 20, 180))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(8.0));
    
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(user_input)
                    .hint_text("Ask Codsworth for help...")
                    .desired_width(250.0),
            );
            
            let send_clicked = ui.button("Send").clicked();
            
            if (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || send_clicked {
                if !user_input.trim().is_empty() && !*is_processing {
                    // Check for immediate task actions in user input
                    let task_actions = task_parser.parse_llm_response(user_input);
                    let mut immediate_task_response = String::new();
                    
                    if !task_actions.is_empty() {
                    let task_results = task_parser.execute_task_actions(task_actions, task_manager);
                    if !task_results.is_empty() {
                        immediate_task_response = task_results;
                        
                        // Add immediate task response to chat
                        chat_history.push(ChatMessage {
                            sender: "Codsworth".to_string(),
                            message: immediate_task_response.clone(),
                        });
                    }
                }
                
                // Add user message to chat
                chat_history.push(ChatMessage {
                    sender: "You".to_string(),
                    message: user_input.clone(),
                });
                
                // Only proceed with LLM if we didn't handle it as a direct task command
                // or if the user wants a conversational response too
                let should_send_to_llm = immediate_task_response.is_empty() || 
                    user_input.to_lowercase().contains("please") || 
                    user_input.to_lowercase().contains("can you") ||
                    user_input.to_lowercase().contains("what") ||
                    user_input.to_lowercase().contains("how") ||
                    user_input.to_lowercase().contains("why");
                
                if should_send_to_llm {
                    // Add to LLM context
                    chat_context.add_message("user", user_input);
                    
                    // Start listening animation
                    animation_state.start_listening();
                    *is_processing = true;
                    
                    // Start async LLM request using channel
                    let llm_service_clone = llm_service.clone();
                    let chat_context_clone = chat_context.clone();
                    let user_message = user_input.clone();
                    
                    let (sender, receiver) = mpsc::channel();
                    *response_receiver = Some(receiver);
                    
                    thread::spawn(move || {
                        // Create a simple runtime for this thread
                        let rt = tokio::runtime::Runtime::new().unwrap();
                        let result = rt.block_on(async {
                            match llm_service_clone.generate_response(&chat_context_clone, &user_message).await {
                                Ok(response) => response,
                                Err(e) => {
                                    log::error!("LLM request failed: {}", e);
                                    "Sorry, I'm having trouble processing that right now. Please try again.".to_string()
                                }
                            }
                        });
                        let _ = sender.send(result);
                    });
                }
                
                user_input.clear();
                }
            }
        });
        
        // Quick action buttons
        ui.horizontal(|ui| {
            if ui.small_button("New Task").clicked() {
                user_input.clone_from(&"Create a new task".to_string());
            }
            if ui.small_button("Show Tasks").clicked() {
                user_input.clone_from(&"Show my tasks".to_string());
            }
            if ui.small_button("Tips").clicked() {
                user_input.clone_from(&"Give me productivity tips".to_string());
            }
        });
    });
}

fn render_task_management_panel(
    ui: &mut egui::Ui,
    task_manager: &mut TaskManager,
    assistant: &Assistant,
) {
    ui.label(egui::RichText::new("Task Management").size(16.0).strong());
    
    // Task statistics
    render_task_statistics(ui, task_manager);
    
    ui.separator();
    
    // Quick task creation
    render_quick_task_creation(ui, task_manager);
    
    ui.separator();
    
    // Task list
    render_task_list(ui, task_manager);
    
    // Proactive suggestions
    if let Some(suggestion) = assistant.suggest_proactive_action(&task_manager.get_all_tasks().into_iter().cloned().collect::<Vec<_>>()) {
        ui.separator();
        ui.label(egui::RichText::new("💡 Suggestion").color(egui::Color32::from_rgb(255, 200, 100)).strong());
        ui.label(&suggestion);
    }
}

fn render_task_statistics(ui: &mut egui::Ui, task_manager: &TaskManager) {
    let stats = task_manager.get_statistics();
    
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(format!("{}", stats.total)).size(20.0).strong());
            ui.label("Total");
        });
        
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(format!("{}", stats.completed)).size(20.0).color(egui::Color32::from_rgb(100, 200, 100)));
            ui.label("Completed");
        });
        
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(format!("{}", stats.in_progress)).size(20.0).color(egui::Color32::from_rgb(100, 150, 255)));
            ui.label("In Progress");
        });
        
        if stats.overdue > 0 {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(format!("{}", stats.overdue)).size(20.0).color(egui::Color32::from_rgb(255, 100, 100)));
                ui.label("Overdue");
            });
        }
    });
    
    // Progress bar
    if stats.total > 0 {
        let progress = stats.completion_rate;
        ui.add(egui::ProgressBar::new(progress).text(format!("{:.1}% Complete", progress * 100.0)));
    }
}

fn render_quick_task_creation(ui: &mut egui::Ui, task_manager: &mut TaskManager) {
    ui.label(egui::RichText::new("Quick Add Task").strong());
    
    // Use a static to persist the input across frames
    use std::sync::Mutex;
    use std::sync::OnceLock;
    
    static QUICK_TASK_INPUT: OnceLock<Mutex<String>> = OnceLock::new();
    let quick_task_input = QUICK_TASK_INPUT.get_or_init(|| Mutex::new(String::new()));
    
    ui.horizontal(|ui| {
        let mut task_text = quick_task_input.lock().unwrap();
        
        let response = ui.add(
            egui::TextEdit::singleline(&mut *task_text)
                .hint_text("Enter task title...")
                .desired_width(200.0),
        );
        
        let add_clicked = ui.button("Add").clicked();
        
        if (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || add_clicked {
            if !task_text.trim().is_empty() {
                task_manager.create_quick_task(&task_text);
                task_text.clear();
            }
        }
    });
}

fn render_task_list(ui: &mut egui::Ui, task_manager: &mut TaskManager) {
    ui.label(egui::RichText::new("Tasks").strong());
    
    // Filter controls
    ui.horizontal(|ui| {
        ui.label("Filter:");
        
        // Status filter
        egui::ComboBox::from_label("")
            .selected_text("All Status")
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut task_manager.current_filter.status, None, "All");
                ui.selectable_value(&mut task_manager.current_filter.status, Some(TaskStatus::Todo), "To Do");
                ui.selectable_value(&mut task_manager.current_filter.status, Some(TaskStatus::InProgress), "In Progress");
                ui.selectable_value(&mut task_manager.current_filter.status, Some(TaskStatus::Completed), "Completed");
            });
    });
    
    // Task list
    egui::ScrollArea::vertical()
        .id_source("task_list_scroll")
        .max_height(300.0)
        .show(ui, |ui| {
            let tasks = task_manager.get_filtered_tasks();
            let task_count = tasks.len();
            
            // Collect task actions to apply after iteration
            let mut task_actions = Vec::new();
            
            for task in &tasks {
                let action = render_task_item_readonly(ui, task);
                if let Some(action) = action {
                    task_actions.push(action);
                }
            }
            
            // Apply task actions
            for action in task_actions {
                match action {
                    TaskAction::Complete(id) => { task_manager.complete_task(&id); }
                    TaskAction::Start(id) => { task_manager.start_task(&id); }
                    TaskAction::MarkTodo(id) => { 
                        task_manager.update_task(&id, |t| t.status = TaskStatus::Todo); 
                    }
                }
            }
            
            if task_count == 0 {
                ui.centered_and_justified(|ui| {
                    ui.label("No tasks found. Create your first task!");
                });
            }
        });
}

fn render_task_item_readonly(ui: &mut egui::Ui, task: &Task) -> Option<TaskAction> {
    let mut action = None;
    
    ui.group(|ui| {
        ui.horizontal(|ui| {
            // Status checkbox
            let mut is_completed = task.status == TaskStatus::Completed;
            if ui.checkbox(&mut is_completed, "").changed() {
                if is_completed {
                    action = Some(TaskAction::Complete(task.id));
                } else {
                    action = Some(TaskAction::MarkTodo(task.id));
                }
            }
            
            ui.vertical(|ui| {
                // Title with status color
                let title_color = task.status.color();
                ui.label(egui::RichText::new(&task.title).color(title_color).strong());
                
                // Priority and due date
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(task.priority.as_str()).color(task.priority.color()).small());
                    
                    if let Some(due_date) = task.due_date {
                        let due_text = if task.is_overdue() {
                            format!("⚠ Overdue: {}", due_date.format("%m/%d %H:%M"))
                        } else {
                            format!("Due: {}", due_date.format("%m/%d %H:%M"))
                        };
                        
                        let due_color = if task.is_overdue() {
                            egui::Color32::from_rgb(255, 100, 100)
                        } else {
                            egui::Color32::GRAY
                        };
                        
                        ui.label(egui::RichText::new(due_text).color(due_color).small());
                    }
                });
                
                // Description if present
                if !task.description.is_empty() {
                    ui.label(egui::RichText::new(&task.description).small().color(egui::Color32::GRAY));
                }
            });
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Action buttons
                if task.status != TaskStatus::Completed {
                    if ui.small_button("▶").on_hover_text("Start").clicked() {
                        action = Some(TaskAction::Start(task.id));
                    }
                }
                
                if ui.small_button("✓").on_hover_text("Complete").clicked() {
                    action = Some(TaskAction::Complete(task.id));
                }
            });
        });
    });
    
    ui.add_space(5.0);
    action
}
