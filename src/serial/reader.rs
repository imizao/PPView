use serialport::SerialPort;
use std::io::Read;
use std::time::Duration;
use crossbeam_channel::Sender;

use crate::serial::types::SerialEvent;
use crate::model::serial_state::SerialState;
use std::sync::{Arc, Mutex};

pub fn open(
    state: Arc<Mutex<SerialState>>,
    tx: Sender<SerialEvent>,
) -> anyhow::Result<()> {
    let s = state.lock().unwrap();

    let mut port = serialport::new(
        s.selected_port.as_ref().unwrap(),
        s.baud_rate,
    )
    .timeout(Duration::from_millis(100))
    .open()?;

    std::thread::spawn(move || {
        let mut buf = [0u8; 1024];
        loop {
            match port.read(&mut buf) {
                Ok(n) if n > 0 => {
                    tx.send(SerialEvent::Received(buf[..n].to_vec())).ok();
                }
                Err(_) => break,
                _ => {}
            }
        }
    });

    Ok(())
}
