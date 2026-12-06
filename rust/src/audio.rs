use alsa::pcm::{Access, Format, HwParams, PCM};
use alsa::{Direction, ValueOr};
use std::io;

#[derive(Clone, Copy)]
pub struct Format16 {
    pub rate: u32,
    pub channels: u32,
}

impl Format16 {
    pub fn new(rate: u32, channels: u32) -> Self {
        Format16 { rate, channels }
    }
}

pub fn open(direction: Direction, device: &str, fmt: Format16) -> io::Result<PCM> {
    let pcm = PCM::new(device, direction, false).map_err(to_io)?;
    {
        let hwp = HwParams::any(&pcm).map_err(to_io)?;
        hwp.set_channels(fmt.channels).map_err(to_io)?;
        hwp.set_rate(fmt.rate, ValueOr::Nearest).map_err(to_io)?;
        hwp.set_format(Format::s16()).map_err(to_io)?;
        hwp.set_access(Access::RWInterleaved).map_err(to_io)?;
        let _ = hwp.set_period_size_near(1024, ValueOr::Nearest);
        let _ = hwp.set_buffer_size_near(4096);
        pcm.hw_params(&hwp).map_err(to_io)?;
    }
    pcm.prepare().map_err(to_io)?;
    Ok(pcm)
}

pub fn to_io(err: alsa::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, err)
}

pub fn rms_level(samples: &[i16]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples
        .iter()
        .map(|value| {
            let sample = *value as f64;
            sample * sample
        })
        .sum();
    (sum / samples.len() as f64).sqrt()
}

pub fn db(amplitude: f64) -> f64 {
    if amplitude <= 0.0 {
        return f64::NEG_INFINITY;
    }
    20.0 * (amplitude / i16::MAX as f64).log10()
}

pub fn is_overrun(err: &alsa::Error) -> bool {
    matches!(err.errno(), 32 | -32 | 11 | -11) && err.errno() != 0
}

pub fn recover(pcm: &PCM) -> io::Result<()> {
    match pcm.prepare() {
        Ok(()) => Ok(()),
        Err(err) => Err(to_io(err)),
    }
}
