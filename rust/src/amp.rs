use crate::i2c::I2cBus;
use crate::led::Led;
use std::io;

pub const AD82011_ADDRESS: u8 = 0x34;
pub const BUS_PATH: &str = "/dev/i2c-1";

const DEVICE_NUMBER: u8 = 0x25;

pub struct Amp {
    bus: I2cBus,
}

const INIT_SEQUENCE: &[(u8, u8)] = &[
    (0x00, 0x00),
    (0x01, 0x81),
    (0x02, 0x50),
    (0x03, 0x4e),
    (0x04, 0x18),
    (0x05, 0x18),
    (0x06, 0xa2),
    (0x07, 0xfe),
    (0x08, 0x6a),
    (0x09, 0x60),
    (0x0c, 0x32),
    (0x0d, 0x00),
    (0x0e, 0x00),
    (0x0f, 0x00),
    (0x10, 0x20),
    (0x11, 0x00),
    (0x12, 0x00),
    (0x13, 0x20),
    (0x14, 0x00),
    (0x15, 0x00),
    (0x16, 0x00),
    (0x17, 0x00),
    (0x18, 0x40),
    (0x1a, 0x00),
    (0x1b, 0x00),
    (0x1c, 0x1a),
    (0x1d, 0x00),
    (0x1e, 0x00),
    (0x1f, 0x53),
    (0x20, 0x00),
    (0x21, 0x10),
    (0x22, 0x08),
    (0x23, 0x00),
    (0x24, 0x00),
    (0x25, 0x34),
    (0x2e, 0x30),
    (0x2f, 0x06),
];

impl Amp {
    pub fn open() -> io::Result<Self> {
        let bus = I2cBus::open(BUS_PATH, AD82011_ADDRESS)?;
        Ok(Amp { bus })
    }

    pub fn device_number(&self) -> io::Result<u8> {
        self.bus.read_byte(DEVICE_NUMBER)
    }

    pub fn is_present(&self) -> io::Result<bool> {
        let id = self.device_number()?;
        Ok(id == AD82011_ADDRESS)
    }

    pub fn volume(&self) -> io::Result<u8> {
        self.bus.read_byte(0x03)
    }

    pub fn set_volume(&self, value: u8) -> io::Result<()> {
        self.bus.write_byte(0x03, value)
    }

    pub fn init(&self) -> io::Result<()> {
        for (register, value) in INIT_SEQUENCE {
            self.bus.write_byte(*register, *value)?;
        }
        Ok(())
    }

    pub fn read_registers(&self) -> io::Result<Vec<(u8, u8)>> {
        let mut values = Vec::with_capacity(INIT_SEQUENCE.len());
        for (register, _) in INIT_SEQUENCE {
            values.push((*register, self.bus.read_byte(*register)?));
        }
        Ok(values)
    }

    pub fn comparison(&self) -> io::Result<Vec<(u8, u8, u8)>> {
        let mut rows = Vec::with_capacity(INIT_SEQUENCE.len());
        for (register, expected) in INIT_SEQUENCE {
            let actual = self.bus.read_byte(*register)?;
            rows.push((*register, *expected, actual));
        }
        Ok(rows)
    }
}

pub fn self_test(led: &Led) -> Result<(), crate::AppError> {
    let amp = Amp::open()?;
    let id = amp.device_number()?;
    println!("AD82011 device number: 0x{id:02x}");
    if id != AD82011_ADDRESS {
        println!("AD82011 not responding at 0x{AD82011_ADDRESS:02x}");
        return Ok(());
    }

    println!("before init:");
    for (register, expected, actual) in amp.comparison()? {
        let mark = if expected == actual { "ok" } else { "diff" };
        println!("  0x{register:02x} expected 0x{expected:02x} actual 0x{actual:02x} {mark}");
    }

    amp.init()?;
    let volume = amp.volume()?;
    println!("after init: master volume = 0x{volume:02x}");

    led.blink(2)?;
    Ok(())
}
