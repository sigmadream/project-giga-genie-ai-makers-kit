use gpiocdev::line::Value;
use gpiocdev::{Error, Request};
use std::thread;
use std::time::Duration;

pub const LED_OFFSET: u32 = 6;

pub struct Led {
    request: Request,
}

impl Led {
    pub fn open() -> Result<Self, Error> {
        let request = Request::builder()
            .on_chip("/dev/gpiochip0")
            .with_consumer("aimk-led")
            .with_line(LED_OFFSET)
            .as_output(Value::Inactive)
            .request()?;
        Ok(Led { request })
    }

    pub fn on(&self) -> Result<(), Error> {
        self.request.set_lone_value(Value::Active)
    }

    pub fn off(&self) -> Result<(), Error> {
        self.request.set_lone_value(Value::Inactive)
    }

    pub fn blink(&self, times: usize) -> Result<(), Error> {
        for _ in 0..times {
            self.on()?;
            thread::sleep(Duration::from_millis(300));
            self.off()?;
            thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }
}
