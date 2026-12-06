use gpiocdev::Error;
use std::io;
use std::time::{Duration, Instant};

mod amp;
mod audio;
mod button;
mod i2c;
mod led;
mod mic;
mod recorder;
mod resample;
mod stt;

use amp::Amp;
use button::Button;
use led::Led;
use mic::Mic;

#[derive(Debug)]
pub enum AppError {
    Io(io::Error),
    Gpio(Error),
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        AppError::Io(error)
    }
}

impl From<Error> for AppError {
    fn from(error: Error) -> Self {
        AppError::Gpio(error)
    }
}

fn main() -> Result<(), AppError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("help");

    let mut out = Vec::new();
    run(command, &args, &mut out)?;

    use std::io::Write;
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out)?;
    handle.flush()?;
    Ok(())
}

fn run(command: &str, args: &[String], out: &mut Vec<u8>) -> Result<(), AppError> {
    use std::io::Write;
    macro_rules! outln {
        ($($arg:tt)*) => ({
            writeln!(out, $($arg)*)?;
        });
    }
    match command {
        "amp" => {
            let amp = Amp::open()?;
            let id = amp.device_number()?;
            outln!("AD82011 device number: 0x{id:02x}");
            if id != amp::AD82011_ADDRESS {
                outln!("not an AD82011 at 0x{:02x}", amp::AD82011_ADDRESS);
                return Ok(());
            }
            outln!("master volume: 0x{:02x}", amp.volume()?);
            for (register, expected, actual) in amp.comparison()? {
                let mark = if expected == actual { "ok" } else { "diff" };
                outln!("  0x{register:02x} expected 0x{expected:02x} actual 0x{actual:02x} {mark}");
            }
        }
        "amp-init" => {
            let amp = Amp::open()?;
            if !amp.is_present()? {
                outln!("AD82011 not found at 0x{:02x}", amp::AD82011_ADDRESS);
                return Ok(());
            }
            amp.init()?;
            outln!("AD82011 initialized, master volume 0x{:02x}", amp.volume()?);
        }
        "amp-test" => {
            let led = Led::open()?;
            amp::self_test(&led)?;
        }
        "led" => {
            let times = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(3);
            let led = Led::open()?;
            led.blink(times)?;
            outln!("led blinked {times} times");
        }
        "button" => {
            let seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(10);
            let button = Button::open()?;
            outln!("waiting for button press up to {seconds}s ...");
            let start = std::time::Instant::now();
            let deadline = std::time::Duration::from_secs(seconds);
            let mut pressed = 0;
            loop {
                let elapsed = start.elapsed();
                if elapsed >= deadline {
                    break;
                }
                if button.wait(deadline - elapsed)? {
                    pressed += 1;
                    outln!("press #{pressed} at {:.2}s", start.elapsed().as_secs_f64());
                }
            }
            outln!("pressed {pressed} times");
        }
        "button-poll" => {
            let seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(30);
            let button = Button::open()?;
            outln!("polling button value for {seconds}s ...");
            button.poll(std::time::Duration::from_secs(seconds))?;
        }
        "button-watch" => {
            let button = Button::open()?;
            outln!("watching button edges, Ctrl+C to stop");
            button.watch()?;
        }
        "dictate" => {
            let seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(10);
            let model = args
                .get(2)
                .cloned()
                .unwrap_or_else(stt::default_model_path);
            let _mic = stt::enable_mic()?;
            outln!("loading model {model} ...");
            let transcriber = stt::Transcriber::open(&model)?;
            outln!("speak now ({seconds}s) ...");
            let text = transcriber.run(mic::DEFAULT_CAPTURE_DEVICE, seconds)?;
            if text.is_empty() {
                outln!("(no text)");
            } else {
                outln!("{text}");
            }
        }
        "listen" => {
            let max_seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(20);
            let model = args
                .get(2)
                .cloned()
                .unwrap_or_else(stt::default_model_path);
            let _mic = stt::enable_mic()?;
            outln!("loading model {model} ...");
            let transcriber = stt::Transcriber::open(&model)?;
            outln!("speak, recording stops after 1.2s of silence ...");
            let text = transcriber.transcribe_until_silence(
                mic::DEFAULT_CAPTURE_DEVICE,
                max_seconds,
                -45.0,
                1200,
            )?;
            if text.is_empty() {
                outln!("(no text)");
            } else {
                outln!("{text}");
            }
        }
        "status" => {
            outln!("model: Raspberry Pi 4 Model B Rev 1.4");
            outln!("gpio: LED=BCM6, BUTTON=BCM5 (pull-up, active low), MIC_CTRL=BCM26");
            outln!("i2c: AMP=AD82011 at 0x34 on /dev/i2c-1");
            outln!(
                "audio: capture={} (voicehat I2S), playback={} (voicehat I2S)",
                mic::DEFAULT_CAPTURE_DEVICE,
                mic::DEFAULT_PLAYBACK_DEVICE
            );
        }
        "record" => {
            let seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(5);
            let path = args.get(2).cloned().unwrap_or_else(|| "/tmp/aimk.wav".into());
            let device = args
                .get(3)
                .cloned()
                .unwrap_or_else(|| mic::DEFAULT_CAPTURE_DEVICE.into());

            let mut capture = Mic::open(&device)?;
            capture.enable()?;
            outln!("recording {seconds}s from {device} ...");
            let samples = recorder::record(seconds, &device)?;
            capture.disable()?;

            let level = audio::rms_level(&samples);
            outln!(
                "captured {} samples, rms {:.0} ({:.1} dBFS)",
                samples.len(),
                level,
                audio::db(level)
            );
            recorder::write_wav(&path, &samples, capture.rate(), capture.channels() as u16)?;
            outln!("wrote {path}");
        }
        "play" => {
            let path = args.get(1).cloned().unwrap_or_else(|| "/tmp/aimk.wav".into());
            let device = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| mic::DEFAULT_PLAYBACK_DEVICE.into());
            recorder::play_wav(&path, &device)?;
            outln!("played {path} via {device}");
        }
        "echo" => {
            let seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(3);
            let amp = Amp::open()?;
            if amp.is_present()? {
                amp.init()?;
            }
            let mut capture = Mic::open(mic::DEFAULT_CAPTURE_DEVICE)?;
            capture.enable()?;
            outln!("recording {seconds}s, then playing back ...");
            let samples = recorder::record(seconds, mic::DEFAULT_CAPTURE_DEVICE)?;
            capture.disable()?;
            let level = audio::rms_level(&samples);
            outln!("rms {:.0} ({:.1} dBFS)", level, audio::db(level));
            recorder::write_wav(
                "/tmp/aimk_echo.wav",
                &samples,
                capture.rate(),
                capture.channels() as u16,
            )?;
            recorder::play_wav("/tmp/aimk_echo.wav", mic::DEFAULT_PLAYBACK_DEVICE)?;
            outln!("played back /tmp/aimk_echo.wav");
        }
        "level" => {
            let seconds: u64 = args
                .get(1)
                .and_then(|value| value.parse().ok())
                .unwrap_or(10);
            let device = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| mic::DEFAULT_CAPTURE_DEVICE.into());
            let mut capture = Mic::open(&device)?;
            capture.enable()?;
            outln!("measuring input level for {seconds}s ...");
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(seconds) {
                let chunk = recorder::record(1, &device)?;
                let level = audio::rms_level(&chunk);
                let bars = ((audio::db(level) + 90.0) / 3.0).max(0.0) as usize;
                outln!(
                    "{:>5.1}s rms {:.0} ({:.1} dB) {}",
                    start.elapsed().as_secs_f64(),
                    level,
                    audio::db(level),
                    "#".repeat(bars.min(30))
                );
            }
            capture.disable()?;
        }
        _ => {
            outln!("usage: aimk <command>");
            outln!("  status         print known hardware map");
            outln!("  dictate [s] [model]  offline dictation, fixed duration");
            outln!("  listen [s] [model]   offline dictation, stops on silence");
            outln!("  record [s] [path] [dev]  record from mic to wav");
            outln!("  play [path] [dev]  play wav through output device");
            outln!("  echo [s]       record then play back through speaker");
            outln!("  level [s] [dev]  print input level bars");
            outln!("  amp            dump AD82011 registers");
            outln!("  amp-init       write AD82011 init sequence");
            outln!("  amp-test       register diff, init, then blink LED");
            outln!("  led [times]    blink LED on BCM6");
            outln!("  button [secs]  count arcade button presses");
            outln!("  button-watch   print button edges until Ctrl+C");
        }
    }

    Ok(())
}
