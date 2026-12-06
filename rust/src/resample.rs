pub struct StereoToMono16k {
    position: f64,
    step: f64,
    previous: i16,
}

impl StereoToMono16k {
    pub fn new(source_rate: u32) -> Self {
        StereoToMono16k {
            position: 0.0,
            step: source_rate as f64 / 16_000.0,
            previous: 0,
        }
    }

    pub fn push(&mut self, interleaved: &[i16], mono_out: &mut Vec<i16>) {
        let step = self.step;
        let mut position = self.position;
        let mut previous = self.previous;
        let frames = interleaved.len() / 2;

        for index in 0..frames {
            let left = interleaved[index * 2];
            let right = interleaved[index * 2 + 1];
            let mono = ((left as i32 + right as i32) / 2) as i16;

            while position < 1.0 {
                let fraction = position;
                let value = previous as f64 + (mono as f64 - previous as f64) * fraction;
                mono_out.push(value.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16);
                position += step;
            }
            position -= 1.0;
            previous = mono;
        }

        self.position = position;
        self.previous = previous;
    }
}
