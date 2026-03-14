use serialport::SerialPort;
use std::io::Write;

pub struct SerialWriter {
    port: Box<dyn SerialPort>,
}

impl SerialWriter {
    pub fn new(port: Box<dyn SerialPort>) -> Self {
        Self { port }
    }

    pub fn write(&mut self, data: &[u8]) -> anyhow::Result<()> {
        self.port.write_all(data)?;
        self.port.flush()?;
        Ok(())
    }
}
