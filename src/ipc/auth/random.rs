// SPDX-License-Identifier: GPL-3.0-or-later

//! Random token generation from the OS entropy device.

use std::io::Read;

use super::super::error::IpcError;

pub(crate) fn random_token() -> Result<String, IpcError> {
    let mut bytes = [0_u8; 24];
    fill_entropy(&mut bytes)?;
    Ok(hex(&bytes))
}

#[cfg(unix)]
fn fill_entropy(bytes: &mut [u8]) -> Result<(), IpcError> {
    use std::fs::File;
    let mut file = File::open("/dev/urandom").map_err(IpcError::Io)?;
    file.read_exact(bytes).map_err(IpcError::Io)
}

#[cfg(not(unix))]
fn fill_entropy(bytes: &mut [u8]) -> Result<(), IpcError> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| IpcError::Protocol("no system time for token".into()))?
        .as_nanos();
    let mut state = nanos as u64 ^ (u64::from(std::process::id()) << 32);
    for slot in bytes {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *slot = state as u8;
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}
