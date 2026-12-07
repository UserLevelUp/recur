use anyhow::ensure;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn uuid7() -> anyhow::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("UUID randomness: {e}"))?;
    let millis = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    ensure!(millis < (1u128 << 48), "UUIDv7 timestamp out of range");
    bytes[..6].copy_from_slice(&(millis as u64).to_be_bytes()[2..]);
    bytes[6] = (bytes[6] & 0x0f) | 0x70;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}
