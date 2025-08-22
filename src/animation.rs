use std::time::Duration;
use serde::{Deserialize, Serialize};
use crate::assistant::Mood;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationState {
    pub current_animation: Animation,
    pub animation_time: f32,
    pub eye_blink_timer: f32,
    pub idle_timer: f32,
    pub bounce_offset: f32,
    pub scale_pulse: f32,
    pub mouth_animation: MouthAnimation,
    pub speaking_duration: f32,
    pub speaking_timer: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Animation {
    Idle,
    Speaking,
    Listening,
    Thinking,
    Happy,
    Excited,
    Concerned,
    Processing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouthAnimation {
    pub is_speaking: bool,
    pub mouth_open_amount: f32,
    pub speech_intensity: f32,
}

impl AnimationState {
    pub fn new() -> Self {
        Self {
            current_animation: Animation::Idle,
            animation_time: 0.0,
            eye_blink_timer: 0.0,
            idle_timer: 0.0,
            bounce_offset: 0.0,
            scale_pulse: 1.0,
            mouth_animation: MouthAnimation {
                is_speaking: false,
                mouth_open_amount: 0.0,
                speech_intensity: 0.0,
            },
            speaking_duration: 0.0,
            speaking_timer: 0.0,
        }
    }
    
    pub fn update(&mut self, delta_time: Duration) {
        let dt = delta_time.as_secs_f32();
        self.animation_time += dt;
        self.eye_blink_timer += dt;
        self.idle_timer += dt;
        
        // Update speaking animation
        if self.mouth_animation.is_speaking {
            self.speaking_timer += dt;
            if self.speaking_timer >= self.speaking_duration {
                self.stop_speaking();
            } else {
                self.update_speech_animation(dt);
            }
        }
        
        // Update based on current animation
        match self.current_animation {
            Animation::Idle => self.update_idle_animation(dt),
            Animation::Speaking => self.update_speaking_animation(dt),
            Animation::Listening => self.update_listening_animation(dt),
            Animation::Thinking => self.update_thinking_animation(dt),
            Animation::Happy => self.update_happy_animation(dt),
            Animation::Excited => self.update_excited_animation(dt),
            Animation::Concerned => self.update_concerned_animation(dt),
            Animation::Processing => self.update_processing_animation(dt),
        }
        
        // Update eye blink (periodic)
        if self.eye_blink_timer > 3.0 + (self.animation_time * 0.1).sin() * 2.0 {
            self.eye_blink_timer = 0.0;
        }
        
        // Update idle bounce
        self.bounce_offset = (self.animation_time * 0.5).sin() * 2.0;
        
        // Update scale pulse for emphasis
        self.scale_pulse = 1.0 + (self.animation_time * 2.0).sin() * 0.02;
    }
    
    pub fn set_animation_from_mood(&mut self, mood: &Mood) {
        self.current_animation = match mood {
            Mood::Happy => Animation::Happy,
            Mood::Excited => Animation::Excited,
            Mood::Focused => Animation::Listening,
            Mood::Concerned => Animation::Concerned,
            Mood::Pleased => Animation::Happy,
            Mood::Thinking => Animation::Thinking,
            Mood::Idle => Animation::Idle,
        };
        self.animation_time = 0.0;
    }
    
    pub fn start_speaking(&mut self, duration_seconds: f32) {
        self.current_animation = Animation::Speaking;
        self.mouth_animation.is_speaking = true;
        self.speaking_duration = duration_seconds;
        self.speaking_timer = 0.0;
        self.animation_time = 0.0;
    }
    
    pub fn stop_speaking(&mut self) {
        self.mouth_animation.is_speaking = false;
        self.mouth_animation.mouth_open_amount = 0.0;
        self.mouth_animation.speech_intensity = 0.0;
        self.current_animation = Animation::Idle;
    }
    
    pub fn start_listening(&mut self) {
        self.current_animation = Animation::Listening;
        self.animation_time = 0.0;
    }
    
    pub fn start_processing(&mut self) {
        self.current_animation = Animation::Processing;
        self.animation_time = 0.0;
    }
    
    fn update_idle_animation(&mut self, _dt: f32) {
        // Gentle breathing-like movement
        self.scale_pulse = 1.0 + (self.animation_time * 0.8).sin() * 0.03;
    }
    
    fn update_speaking_animation(&mut self, _dt: f32) {
        // More pronounced movement while speaking
        self.scale_pulse = 1.0 + (self.animation_time * 1.5).sin() * 0.05;
    }
    
    fn update_listening_animation(&mut self, _dt: f32) {
        // Attentive pose with slight head movement
        self.bounce_offset = (self.animation_time * 1.2).sin() * 1.0;
        self.scale_pulse = 1.0 + (self.animation_time * 1.0).sin() * 0.02;
    }
    
    fn update_thinking_animation(&mut self, _dt: f32) {
        // Slow, contemplative movement
        self.bounce_offset = (self.animation_time * 0.3).sin() * 3.0;
        self.scale_pulse = 1.0 + (self.animation_time * 0.7).sin() * 0.04;
    }
    
    fn update_happy_animation(&mut self, _dt: f32) {
        // Bouncy, energetic movement
        self.bounce_offset = (self.animation_time * 2.0).sin() * 4.0;
        self.scale_pulse = 1.0 + (self.animation_time * 2.5).sin() * 0.07;
    }
    
    fn update_excited_animation(&mut self, _dt: f32) {
        // Very energetic movement
        self.bounce_offset = (self.animation_time * 3.0).sin() * 6.0;
        self.scale_pulse = 1.0 + (self.animation_time * 4.0).sin() * 0.1;
    }
    
    fn update_concerned_animation(&mut self, _dt: f32) {
        // Subtle, worried movement
        self.bounce_offset = (self.animation_time * 0.8).sin() * 1.5;
        self.scale_pulse = 1.0 + (self.animation_time * 1.2).sin() * 0.025;
    }
    
    fn update_processing_animation(&mut self, _dt: f32) {
        // Steady, focused movement
        self.bounce_offset = (self.animation_time * 1.5).sin() * 2.0;
        self.scale_pulse = 1.0 + (self.animation_time * 1.8).sin() * 0.04;
    }
    
    fn update_speech_animation(&mut self, _dt: f32) {
        // Animate mouth movement while speaking
        let progress = self.speaking_timer / self.speaking_duration;
        let intensity = 1.0 - progress.powf(2.0); // Fade out over time
        
        self.mouth_animation.speech_intensity = intensity;
        self.mouth_animation.mouth_open_amount = 
            (self.animation_time * 8.0).sin().abs() * intensity * 0.5;
    }
    
    pub fn get_eye_state(&self) -> EyeState {
        let blink_progress = if self.eye_blink_timer < 0.15 {
            self.eye_blink_timer / 0.15
        } else {
            1.0
        };
        
        let openness = if blink_progress < 0.5 {
            1.0 - (blink_progress * 2.0)
        } else {
            (blink_progress - 0.5) * 2.0
        };
        
        EyeState {
            openness: openness.clamp(0.0, 1.0),
            pupil_size: match self.current_animation {
                Animation::Excited => 1.2,
                Animation::Concerned => 0.8,
                Animation::Thinking => 0.9,
                _ => 1.0,
            },
        }
    }
    
    pub fn get_mouth_state(&self) -> MouthState {
        let base_openness = if self.mouth_animation.is_speaking {
            self.mouth_animation.mouth_open_amount
        } else {
            0.0
        };
        
        let expression = match self.current_animation {
            Animation::Happy | Animation::Excited => MouthExpression::Smile,
            Animation::Concerned => MouthExpression::Worried,
            Animation::Thinking => MouthExpression::Neutral,
            Animation::Speaking => MouthExpression::Speaking,
            _ => MouthExpression::Neutral,
        };
        
        MouthState {
            openness: base_openness,
            expression,
        }
    }
    
    pub fn get_body_transform(&self) -> BodyTransform {
        BodyTransform {
            position_offset: egui::Vec2::new(0.0, self.bounce_offset),
            scale: self.scale_pulse,
            rotation: (self.animation_time * 0.2).sin() * 0.02, // Very subtle rotation
        }
    }
}

#[derive(Debug, Clone)]
pub struct EyeState {
    pub openness: f32,      // 0.0 = closed, 1.0 = fully open
    pub pupil_size: f32,    // Relative size multiplier
}

#[derive(Debug, Clone)]
pub struct MouthState {
    pub openness: f32,
    pub expression: MouthExpression,
}

#[derive(Debug, Clone)]
pub enum MouthExpression {
    Neutral,
    Smile,
    Worried,
    Speaking,
}

#[derive(Debug, Clone)]
pub struct BodyTransform {
    pub position_offset: egui::Vec2,
    pub scale: f32,
    pub rotation: f32,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self::new()
    }
}
