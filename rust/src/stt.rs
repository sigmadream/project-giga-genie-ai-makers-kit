use crate::audio;
use crate::mic;
use crate::resample::StereoToMono16k;
use std::io;
use std::time::{Duration, Instant};
use vosk::{CompleteResult, DecodingState, Model, Recognizer};

pub const SAMPLE_RATE: u32 = 16_000;
pub const MODEL_DIR: &str = "vosk-model-small-ko-0.22";

/// Finds the model relative to the executable so the deployment folder can be
/// moved anywhere: <deploy>/models, <project>/models, or the current directory.
pub fn default_model_path() -> String {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("../models").join(MODEL_DIR));
            candidates.push(dir.join("../../models").join(MODEL_DIR));
            candidates.push(dir.join("../../../models").join(MODEL_DIR));
        }
    }
    candidates.push(std::path::PathBuf::from("models").join(MODEL_DIR));

    for candidate in &candidates {
        if candidate.is_dir() {
            return candidate.to_string_lossy().into_owned();
        }
    }
    candidates[0].to_string_lossy().into_owned()
}

pub struct Transcriber {
    model: Model,
}

impl Transcriber {
    pub fn open(model_path: &str) -> io::Result<Self> {
        let model = Model::new(model_path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("vosk model not found: {model_path}"),
            )
        })?;
        Ok(Transcriber { model })
    }

    pub fn run(&self, device: &str, seconds: u64) -> io::Result<String> {
        let pcm = audio::open(
            alsa::Direction::Capture,
            device,
            audio::Format16::new(48_000, 2),
        )?;
        let pcm_io = pcm.io_i16().map_err(audio::to_io)?;

        let mut recognizer = Recognizer::new(&self.model, SAMPLE_RATE as f32).ok_or_else(|| {
            io::Error::new(io::ErrorKind::Other, "recognizer initialization failed")
        })?;
        recognizer.set_words(true);
        recognizer.set_partial_words(true);

        let mut resampler = StereoToMono16k::new(48_000);
        let mut mono: Vec<i16> = Vec::new();
        let mut buffer = vec![0i16; 2400 * 2];
        let start = Instant::now();
        let mut last_partial = String::new();

        while start.elapsed() < Duration::from_secs(seconds) {
            let frames = match pcm_io.readi(&mut buffer) {
                Ok(frames) => frames,
                Err(err) if audio::is_overrun(&err) => {
                    audio::recover(&pcm)?;
                    continue;
                }
                Err(err) => return Err(audio::to_io(err)),
            };
            mono.clear();
            resampler.push(&buffer[..frames * 2], &mut mono);

            match recognizer.accept_waveform(&mono) {
                Ok(DecodingState::Failed) => {
                    return Err(io::Error::new(io::ErrorKind::Other, "recognizer failed"));
                }
                Ok(_) => {
                    let partial = recognizer.partial_result().partial.to_string();
                    if partial != last_partial && !partial.is_empty() {
                        print!("\r  {partial}            ");
                        use std::io::Write;
                        let _ = io::stdout().flush();
                        last_partial = partial;
                    }
                }
                Err(err) => {
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        format!("accept_waveform failed: {err:?}"),
                    ))
                }
            }
        }

        let mut text = String::new();
        if let CompleteResult::Single(result) = recognizer.final_result() {
            text = result.text.trim().to_string();
        }
        println!();
        Ok(text)
    }

    pub fn transcribe_until_silence(
        &self,
        device: &str,
        max_seconds: u64,
        silence_db: f64,
        silence_ms: u64,
    ) -> io::Result<String> {
        let pcm = audio::open(
            alsa::Direction::Capture,
            device,
            audio::Format16::new(48_000, 2),
        )?;
        let pcm_io = pcm.io_i16().map_err(audio::to_io)?;

        let mut recognizer = Recognizer::new(&self.model, SAMPLE_RATE as f32).ok_or_else(|| {
            io::Error::new(io::ErrorKind::Other, "recognizer initialization failed")
        })?;
        recognizer.set_words(true);
        recognizer.set_partial_words(true);

        let mut resampler = StereoToMono16k::new(48_000);
        let mut mono: Vec<i16> = Vec::new();
        let mut buffer = vec![0i16; 2400 * 2];
        let start = Instant::now();
        let mut last_partial = String::new();
        let mut heard_voice = false;
        let mut silent_since = Instant::now();

        while start.elapsed() < Duration::from_secs(max_seconds) {
            let frames = match pcm_io.readi(&mut buffer) {
                Ok(frames) => frames,
                Err(err) if audio::is_overrun(&err) => {
                    audio::recover(&pcm)?;
                    continue;
                }
                Err(err) => return Err(audio::to_io(err)),
            };
            let chunk = &buffer[..frames * 2];
            let level = audio::db(audio::rms_level(chunk));
            if level > silence_db {
                heard_voice = true;
                silent_since = Instant::now();
            }

            mono.clear();
            resampler.push(chunk, &mut mono);
            match recognizer.accept_waveform(&mono) {
                Ok(DecodingState::Failed) => {
                    return Err(io::Error::new(io::ErrorKind::Other, "recognizer failed"));
                }
                Ok(_) => {
                    let partial = recognizer.partial_result().partial.to_string();
                    if partial != last_partial && !partial.is_empty() {
                        print!("\r  {partial}            ");
                        use std::io::Write;
                        let _ = io::stdout().flush();
                        last_partial = partial;
                    }
                }
                Err(err) => {
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        format!("accept_waveform failed: {err:?}"),
                    ))
                }
            }

            if heard_voice && silent_since.elapsed() >= Duration::from_millis(silence_ms) {
                break;
            }
        }

        let mut text = String::new();
        if let CompleteResult::Single(result) = recognizer.final_result() {
            text = result.text.trim().to_string();
        }
        println!();
        Ok(text)
    }
}

pub fn enable_mic() -> io::Result<mic::Mic> {
    let mut capture = mic::Mic::open(mic::DEFAULT_CAPTURE_DEVICE)?;
    capture
        .enable()
        .map_err(|err| io::Error::new(io::ErrorKind::Other, format!("{err:?}")))?;
    Ok(capture)
}
