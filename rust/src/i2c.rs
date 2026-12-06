use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::io::AsRawFd;

const I2C_SLAVE: std::ffi::c_ulong = 0x0703;

pub struct I2cBus {
    file: File,
}

impl I2cBus {
    pub fn open(path: &str, address: u8) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let bus = I2cBus { file };
        bus.select(address)?;
        Ok(bus)
    }

    pub fn select(&self, address: u8) -> io::Result<()> {
        extern "C" {
            fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32;
        }
        let rc = unsafe { ioctl(self.file.as_raw_fd(), I2C_SLAVE, address as std::ffi::c_ulong) };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn read_byte(&self, register: u8) -> io::Result<u8> {
        (&self.file).write_all(&[register])?;
        let mut value = [0u8; 1];
        (&self.file).read_exact(&mut value)?;
        Ok(value[0])
    }

    pub fn write_byte(&self, register: u8, value: u8) -> io::Result<()> {
        (&self.file).write_all(&[register, value])
    }
}
