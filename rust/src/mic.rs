use gpiocdev::line::Value;
use gpiocdev::{Error, Request};

pub const MIC_CTRL_OFFSET: u32 = 26;
pub const DEFAULT_CAPTURE_DEVICE: &str = "plughw:3";
pub const DEFAULT_PLAYBACK_DEVICE: &str = "plughw:2";

pub struct Mic {
    request: Option<Request>,
}

impl Mic {
    pub fn open(device: &str) -> std::io::Result<Self> {
        let _ = device;
        Ok(Mic { request: None })
    }

    pub fn enable(&mut self) -> Result<(), Error> {
        let request = Request::builder()
            .on_chip("/dev/gpiochip0")
            .with_consumer("aimk-mic")
            .with_line(MIC_CTRL_OFFSET)
            .as_output(Value::Active)
            .request()?;
        self.request = Some(request);
        Ok(())
    }

    pub fn disable(&mut self) -> Result<(), Error> {
        if let Some(request) = self.request.take() {
            request.set_lone_value(Value::Inactive)?;
        }
        Ok(())
    }

    pub fn rate(&self) -> u32 {
        48_000
    }

    pub fn channels(&self) -> u32 {
        2
    }
}
