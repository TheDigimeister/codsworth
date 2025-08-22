use reqwest::Client;
use serde::Serialize;
use std::io::Cursor;
use rodio::{Decoder, OutputStream, Sink};
use anyhow::{Result, anyhow};

#[derive(Debug, Clone)]
pub struct TTSService {
    client: Client,
    api_key: String,
    voice_id: String,
    model_id: String,
}

#[derive(Serialize)]
struct ElevenLabsRequest {
    text: String,
    model_id: String,
    voice_settings: VoiceSettings,
}

#[derive(Serialize)]
struct VoiceSettings {
    stability: f32,
    similarity_boost: f32,
    style: f32,
    use_speaker_boost: bool,
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            stability: 0.5,
            similarity_boost: 0.75,
            style: 0.0,
            use_speaker_boost: true,
        }
    }
}

impl TTSService {
    pub fn new() -> Result<Self> {
        let api_key = std::env::var("ELEVENLABS_API_KEY")
            .unwrap_or_else(|_| "your_elevenlabs_api_key_here".to_string());
        
        let voice_id = std::env::var("ELEVENLABS_VOICE_ID")
            .unwrap_or_else(|_| "21m00Tcm4TlvDq8ikWAM".to_string()); // Default to Rachel voice
        
        let model_id = std::env::var("ELEVENLABS_MODEL_ID")
            .unwrap_or_else(|_| "eleven_monolingual_v1".to_string());

        Ok(Self {
            client: Client::new(),
            api_key,
            voice_id,
            model_id,
        })
    }

    pub async fn speak_text(&self, text: &str) -> Result<()> {
        // Skip if no API key is configured
        if self.api_key == "your_elevenlabs_api_key_here" || self.api_key.is_empty() {
            log::info!("ElevenLabs API key not configured, skipping TTS");
            return Ok(());
        }

        // Skip very short messages
        if text.trim().len() < 3 {
            return Ok(());
        }

        let request_body = ElevenLabsRequest {
            text: text.to_string(),
            model_id: self.model_id.clone(),
            voice_settings: VoiceSettings::default(),
        };

        let url = format!(
            "https://api.elevenlabs.io/v1/text-to-speech/{}/stream",
            self.voice_id
        );

        let response = self.client
            .post(&url)
            .header("Accept", "audio/mpeg")
            .header("Content-Type", "application/json")
            .header("xi-api-key", &self.api_key)
            .json(&request_body)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(anyhow!("ElevenLabs API error: {}", error_text));
        }

        let audio_data = response.bytes().await?;
        
        // Play the audio in a separate thread to avoid blocking
        let audio_data = audio_data.to_vec();
        tokio::task::spawn_blocking(move || {
            if let Err(e) = play_audio_data(&audio_data) {
                log::error!("Failed to play audio: {}", e);
            }
        });

        Ok(())
    }
}

fn play_audio_data(audio_data: &[u8]) -> Result<()> {
    // Get an output stream handle to the default physical sound device
    let (_stream, stream_handle) = OutputStream::try_default()?;
    
    // Create a sink to play audio
    let sink = Sink::try_new(&stream_handle)?;
    
    // Create a cursor from the audio data
    let cursor = Cursor::new(audio_data.to_vec());
    
    // Decode the MP3 data
    let source = Decoder::new(cursor)?;
    
    // Play the audio
    sink.append(source);
    
    // Wait for the audio to finish playing
    sink.sleep_until_end();
    
    Ok(())
}

impl Default for TTSService {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            client: Client::new(),
            api_key: "your_elevenlabs_api_key_here".to_string(),
            voice_id: "21m00Tcm4TlvDq8ikWAM".to_string(),
            model_id: "eleven_monolingual_v1".to_string(),
        })
    }
}
