use std::time::{Duration, Instant};
use std::sync::mpsc::Receiver;
use std::num::NonZeroU32;

use winit::{
    event::{Event, WindowEvent, ElementState, KeyEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
    dpi::LogicalSize,
    keyboard::{ModifiersState, KeyCode},
};

use glutin::{
    config::ConfigTemplateBuilder,
    context::{ContextApi, ContextAttributesBuilder, Version},
    display::GetGlDisplay,
    prelude::*,
    surface::{SurfaceAttributesBuilder, WindowSurface},
};

use glutin_winit::DisplayBuilder;
use raw_window_handle::HasRawWindowHandle;

mod assistant;
mod tasks;
mod animation;
mod ui;
mod llm;
mod tts;
mod task_parser;
mod transparency;

use assistant::Assistant;
use tasks::TaskManager;
use animation::AnimationState;
use llm::{LLMService, ChatContext};
use tts::TTSService;
use task_parser::TaskCommandParser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    let event_loop = EventLoop::new();
    
    let window_builder = WindowBuilder::new()
        .with_title("Codsworth - Your Personal Assistant")
        .with_inner_size(LogicalSize::new(420.0, 500.0))
        .with_min_inner_size(LogicalSize::new(420.0, 500.0))
        .with_decorations(false)
        .with_transparent(true)  // Enable transparency through winit
        .with_always_on_top(true);

    let template = ConfigTemplateBuilder::new()
        .with_alpha_size(8)  // Enable alpha channel for transparency
        .with_transparency(true)
        .build();

    let display_builder = DisplayBuilder::new().with_window_builder(Some(window_builder));

    let (mut window, gl_config) = display_builder
        .build(&event_loop, template, |configs| {
            configs
                .reduce(|accum, config| {
                    let transparency_check = config.supports_transparency().unwrap_or(false);
                    
                    if transparency_check {
                        config
                    } else {
                        accum
                    }
                })
                .unwrap()
        })?;

    let window = window.take().unwrap();

    let gl_display = gl_config.display();

    let context_attributes = ContextAttributesBuilder::new()
        .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
        .build(Some(window.raw_window_handle()));

    let mut not_current_gl_context = Some(
        unsafe { gl_display.create_context(&gl_config, &context_attributes) }?
    );

    let surface_attributes = SurfaceAttributesBuilder::<WindowSurface>::new()
        .build(
            window.raw_window_handle(),
            NonZeroU32::new(420).unwrap(),
            NonZeroU32::new(500).unwrap(),
        );

    let surface = unsafe {
        gl_config
            .display()
            .create_window_surface(&gl_config, &surface_attributes)?
    };

    let gl_context = not_current_gl_context
        .take()
        .unwrap()
        .make_current(&surface)?;

    let gl = unsafe {
        glow::Context::from_loader_function_cstr(|s| {
            gl_display.get_proc_address(s) as *const _
        })
    };

    // Initialize egui
    let mut egui_ctx = egui::Context::default();
    let mut egui_winit = egui_winit::State::new(&event_loop);
    let mut egui_glow = egui_glow::EguiGlow::new(&event_loop, &gl, None);

    // Initialize our application
    let mut app = CodsworthApp::new();
    
    // Configure egui for transparency
    unsafe {
        use glow::HasContext as _;
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
    }

    let mut modifiers = ModifiersState::default();

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::RedrawRequested(_) => {
                let size = window.inner_size();
                
                let raw_input = egui_winit.take_egui_input(&window);
                let output = egui_ctx.run(raw_input, |ctx| {
                    app.update(ctx);
                });

                egui_winit.handle_platform_output(&window, &egui_ctx, output.platform_output);

                let paint_jobs = egui_ctx.tessellate(output.shapes, 1.0);

                unsafe {
                    use glow::HasContext as _;
                    gl.viewport(0, 0, size.width as i32, size.height as i32);
                    gl.clear_color(0.0, 0.0, 0.0, 0.0); // Transparent background
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }

                egui_glow.paint(&gl, [size.width, size.height], &paint_jobs, &output.textures_delta);

                surface.swap_buffers(&gl_context).unwrap();

                if output.repaint_after.is_zero() {
                    window.request_redraw();
                }
            }
            Event::MainEventsCleared => {
                window.request_redraw();
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::Resized(physical_size) => {
                    surface.resize(
                        &gl_context,
                        NonZeroU32::new(physical_size.width.max(1)).unwrap(),
                        NonZeroU32::new(physical_size.height.max(1)).unwrap(),
                    );
                }
                WindowEvent::CloseRequested => {
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::ModifiersChanged(new_modifiers) => {
                    modifiers = new_modifiers;
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if let winit::event::KeyEvent {
                        physical_key: winit::keyboard::PhysicalKey::Code(keycode),
                        state: ElementState::Pressed,
                        ..
                    } = event {
                        match keycode {
                            winit::keyboard::KeyCode::KeyM if modifiers.ctrl() => {
                                app.toggle_interface_mode();
                                
                                // Resize window based on interface mode
                                let new_size = if app.show_full_interface {
                                    LogicalSize::new(800.0, 600.0)
                                } else {
                                    LogicalSize::new(420.0, 500.0)
                                };
                                window.set_inner_size(new_size);
                            }
                            winit::keyboard::KeyCode::KeyT => {
                                app.toggle_debug_transparency();
                            }
                            _ => {}
                        }
                    }
                }
                _ => {
                    let response = egui_winit.on_event(&egui_ctx, &event);
                    if response.repaint {
                        window.request_redraw();
                    }
                }
            }
            _ => {}
        }
    });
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
    show_full_interface: bool,
    last_interface_mode: bool,
    debug_transparency: bool,
    transparency_applied: bool,
}

#[derive(Clone)]
struct ChatMessage {
    sender: String,
    message: String,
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
            last_interface_mode: false,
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
        
        // Set transparent background BEFORE any UI rendering in compact mode
        if !self.show_full_interface {
            // Force transparent background for the entire context
            ctx.memory_mut(|mem| {
                mem.options.tessellation_options.feathering = false;
            });
        }
        
        // Apply minimal styling once in compact mode
        if !self.show_full_interface && !self.transparency_applied {
            self.transparency_applied = true;
        }
        
        // Reset styling flag when switching to full interface
        if self.show_full_interface && self.transparency_applied {
            self.transparency_applied = false;
        }
        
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
            visuals.window_stroke = egui::Stroke::NONE; // Remove window border
            
            // Make widgets semi-transparent but visible
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgba_premultiplied(40, 40, 45, 120);
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgba_premultiplied(35, 35, 40, 140);
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgba_premultiplied(60, 60, 80, 160);
            visuals.widgets.active.bg_fill = egui::Color32::from_rgba_premultiplied(80, 80, 120, 180);
            
            // Make text more readable with slight background
            visuals.override_text_color = Some(egui::Color32::WHITE);
            
            ctx.set_visuals(visuals);
            
            egui::CentralPanel::default()
                .frame(egui::Frame {
                    fill: compact_bg,
                    stroke: egui::Stroke::NONE, // Remove frame border
                    inner_margin: egui::Margin::same(12.0),
                    outer_margin: egui::Margin::ZERO,
                    shadow: egui::Shadow::NONE, // Remove shadow for transparency
                    rounding: egui::Rounding::same(8.0),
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
