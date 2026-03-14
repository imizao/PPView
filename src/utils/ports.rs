use serialport::available_ports;

/// 获取当前系统所有串口名
pub fn list_ports() -> Vec<String> {
    available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|p| p.port_name)
        .collect()
}

