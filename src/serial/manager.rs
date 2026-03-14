use std::sync::{Arc, Mutex};
use crossbeam_channel::{Sender, Receiver, unbounded};

use crate::model::serial_state::SerialState;
use crate::serial::{reader, types::SerialEvent, writer::SerialWriter};

pub struct SerialManager {
    state: Arc<Mutex<SerialState>>,
    tx: Sender<SerialEvent>,
    rx: Receiver<SerialEvent>,
    pub writer: Arc<Mutex<Option<SerialWriter>>>,
}

impl SerialManager {
    pub fn new(state: Arc<Mutex<SerialState>>) -> Self {
        let (tx, rx) = unbounded();
        Self { state, tx, rx, writer: todo!() }
    }

    pub fn toggle(&self) {
        let mut s = self.state.lock().unwrap();
        if s.opened {
            s.opened = false;
        } else {
            reader::open(self.state.clone(), self.tx.clone()).ok();
            s.opened = true;
        }
    }

    pub fn poll(&self) {
        while let Ok(e) = self.rx.try_recv() {
            let mut s = self.state.lock().unwrap();
            match e {
                SerialEvent::Received(d) => {
                    s.rx_buffer.push_str(&String::from_utf8_lossy(&d));
                }
                SerialEvent::Error(err) => {
                    s.rx_buffer.push_str(&format!("[ERR] {err}\n"));
                }
            }
        }
    }

    pub fn send_text(&self, text: &str) {
        if let Some(writer) = &mut *self.writer.lock().unwrap() {
            let _ = writer.write(text.as_bytes());
        }
    }
}
