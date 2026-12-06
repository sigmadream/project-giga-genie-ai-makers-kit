use crate::audio;
use crate::mic::Mic;
use std::io;
use std::time::{Duration, Instant};

pub fn record(seconds: u64, device: &str) -> io::Result<Vec<i16>> {
    let mic = Mic::open(device)?;
    let frames = audio::Format16::new(mic.rate(), mic.channels());
    let pcm = audio::open(alsa::Direction::Capture, device, frames)?;

    let rate = frames.rate as u64;
    let mut buffer = vec![0i16; (rate * frames.channels as u64 / 10) as usize];
    let mut recorded: Vec<i16> = Vec::new();
    let start = Instant::now();

    while start.elapsed() < Duration::from_secs(seconds) {
        match pcm.io_i16() {
            Ok(io) => match io.readi(&mut buffer) {
                Ok(frames_read) => {
                    let count = frames_read * frames.channels as usize;
                    recorded.extend_from_slice(&buffer[..count]);
                }
                Err(err) if audio::is_overrun(&err) => {
                    audio::recover(&pcm)?;
                }
                Err(err) => return Err(audio::to_io(err)),
            },
            Err(err) => return Err(audio::to_io(err)),
        }
    }

    pcm.drain().map_err(audio::to_io)?;
    Ok(recorded)
}

pub fn write_wav(path: &str, samples: &[i16], rate: u32, channels: u16) -> io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    let data_len = (samples.len() * 2) as u32;
    let byte_rate = rate * channels as u32 * 2;
    let block_align = channels * 2;

    use std::io::Write;
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data_len).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&channels.to_le_bytes())?;
    file.write_all(&rate.to_le_bytes())?;
    file.write_all(&byte_rate.to_le_bytes())?;
    file.write_all(&block_align.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data_len.to_le_bytes())?;
    for sample in samples {
        file.write_all(&sample.to_le_bytes())?;
    }
    Ok(())
}

pub fn play_wav(path: &str, device: &str) -> io::Result<()> {
    let data = std::fs::read(path)?;
    if data.len() < 44 || &data[0..4] != b"RIFF" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a wav file",
        ));
    }
    let channels = u16::from_le_bytes([data[22], data[23]]) as u32;
    let rate = u32::from_le_bytes([data[24], data[25], data[26], data[27]]);
    let mut offset = 12;
    let mut body: &[u8] = &[];
    while offset + 8 <= data.len() {
        let id = &data[offset..offset + 4];
        let size = u32::from_le_bytes([
            data[offset + 4],
            data[offset + 5],
            data[offset + 6],
            data[offset + 7],
        ]) as usize;
        if id == b"data" {
            let start = offset + 8;
            let end = (start + size).min(data.len());
            body = &data[start..end];
            break;
        }
        offset += 8 + size;
    }
    if body.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "no data chunk"));
    }

    let samples: Vec<i16> = body
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect();

    let frames = audio::Format16::new(rate, channels);
    let pcm = audio::open(alsa::Direction::Playback, device, frames)?;
    let io = pcm.io_i16().map_err(audio::to_io)?;
    let frame_len = channels as usize;
    let total_frames = samples.len() / frame_len;
    let mut written = 0;
    while written < total_frames {
        let start = written * frame_len;
        let end = (start + 1024 * frame_len).min(samples.len());
        match io.writei(&samples[start..end]) {
            Ok(0) => break,
            Ok(count) => written += count,
            Err(err) if err.errno() == 11 => std::thread::sleep(std::time::Duration::from_millis(5)),
            Err(err) => return Err(audio::to_io(err)),
        }
    }
    pcm.drain().map_err(audio::to_io)?;
    Ok(())
}
