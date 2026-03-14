#[derive(Debug)]
pub enum SerialEvent {
    Received(Vec<u8>),
    Error(String),
}
