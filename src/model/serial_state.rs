use crate::utils::ports;

#[derive(Default)]
pub struct SerialState {
    pub ports: Vec<String>,
    pub selected_port: Option<String>,
    pub baud_rate: u32,
    pub opened: bool,
    pub rx_buffer: String,
    pub tx_input: String,
}

impl SerialState {
     pub fn new() -> Self {
        Self {
            ports: ports::list_ports(),
            baud_rate: 115200,
            ..Default::default()
        }
    }
}

