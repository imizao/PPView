use anyhow::{bail, Result};

/// "01 03 00 00 00 02" → [0x01, 0x03, 0x00, 0x00, 0x00, 0x02]
pub fn hex_to_bytes(input: &str) -> Result<Vec<u8>> {
    let cleaned = input.replace([' ', '\n', '\t'], "");

    if cleaned.len() % 2 != 0 {
        bail!("HEX 字符串长度必须是偶数");
    }

    (0..cleaned.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&cleaned[i..i + 2], 16)
                .map_err(|_| anyhow::anyhow!("非法 HEX 字符"))
        })
        .collect()
}

/// [0x01, 0x03] → "01 03"
pub fn bytes_to_hex(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

