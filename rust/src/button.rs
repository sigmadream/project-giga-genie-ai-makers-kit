use gpiocdev::line::{Bias, EdgeDetection, EdgeKind, Value};
use gpiocdev::{Error, Request};
use std::thread;
use std::time::{Duration, Instant};

pub const BUTTON_OFFSET: u32 = 5;
const DEBOUNCE: Duration = Duration::from_millis(80);

pub struct Button {
    request: Request,
}

impl Button {
    pub fn open() -> Result<Self, Error> {
        let request = Request::builder()
            .on_chip("/dev/gpiochip0")
            .with_consumer("aimk-button")
            .with_line(BUTTON_OFFSET)
            .with_bias(Bias::PullUp)
            .with_edge_detection(EdgeDetection::BothEdges)
            .request()?;
        Ok(Button { request })
    }

    pub fn is_pressed(&self) -> Result<bool, Error> {
        Ok(self.request.value(BUTTON_OFFSET)? == Value::Inactive)
    }

    pub fn wait(&self, timeout: Duration) -> Result<bool, Error> {
        let mut buffer = self.request.new_edge_event_buffer(16);
        let deadline = Instant::now() + timeout;
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Ok(false);
            }
            let ready = self.request.wait_edge_event(deadline - now)?;
            if !ready {
                return Ok(false);
            }
            let mut pressed = false;
            while buffer.has_event()? {
                if buffer.read_event()?.kind == EdgeKind::Falling {
                    pressed = true;
                }
            }
            if pressed {
                thread::sleep(DEBOUNCE);
                if self.is_pressed()? {
                    return Ok(true);
                }
            }
        }
    }

    pub fn poll(&self, duration: Duration) -> Result<(), Error> {
        let start = Instant::now();
        let mut last = self.is_pressed()?;
        println!("start: {}", if last { "pressed" } else { "released" });
        while start.elapsed() < duration {
            let now_pressed = self.is_pressed()?;
            if now_pressed != last {
                let label = if now_pressed { "pressed" } else { "released" };
                println!("{:>8.3}s {label}", start.elapsed().as_secs_f64());
                last = now_pressed;
            }
            thread::sleep(Duration::from_millis(5));
        }
        Ok(())
    }

    pub fn watch(&self) -> Result<(), Error> {
        let mut buffer = self.request.new_edge_event_buffer(16);
        let start = Instant::now();
        loop {
            if !buffer.has_event()? {
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            let event = buffer.read_event()?;
            let label = match event.kind {
                EdgeKind::Rising => "released",
                EdgeKind::Falling => "pressed",
            };
            println!("{:>8.3}s {label}", start.elapsed().as_secs_f64());
        }
    }
}
