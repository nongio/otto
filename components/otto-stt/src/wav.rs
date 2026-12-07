//! Reading a 16 kHz mono 16-bit WAV, for decoding a file in place of the
//! microphone.

// Rust guideline compliant 2026-02-21

use anyhow::{bail, Context, Result};

use crate::SAMPLE_RATE;

/// The samples of a 16 kHz mono 16-bit PCM WAV, scaled to −1..1 as Handy
/// reads them (divided by `i16::MAX`).
///
/// # Errors
///
/// Fails when `bytes` isn't a WAV in that format.
pub(crate) fn samples(bytes: &[u8]) -> Result<Vec<f32>> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        bail!("not a WAV file");
    }
    let mut format_ok = false;
    let mut rest = &bytes[12..];
    while rest.len() >= 8 {
        let id = &rest[..4];
        let size = u32::from_le_bytes(rest[4..8].try_into().expect("four bytes")) as usize;
        let body = rest
            .get(8..8 + size)
            .or_else(|| (id == b"data").then(|| &rest[8..]))
            .context("truncated WAV chunk")?;
        match id {
            b"fmt " => {
                if body.len() < 16 {
                    bail!("short fmt chunk");
                }
                let format = u16::from_le_bytes([body[0], body[1]]);
                let channels = u16::from_le_bytes([body[2], body[3]]);
                let rate = u32::from_le_bytes(body[4..8].try_into().expect("four bytes"));
                let bits = u16::from_le_bytes([body[14], body[15]]);
                if format != 1 || channels != 1 || rate != SAMPLE_RATE || bits != 16 {
                    bail!(
                        "need 16 kHz mono 16-bit PCM, got format {format}, {channels} channels, \
                         {rate} Hz, {bits} bits"
                    );
                }
                format_ok = true;
            }
            b"data" => {
                if !format_ok {
                    bail!("WAV data before its format");
                }
                return Ok(body
                    .chunks_exact(2)
                    .map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / f32::from(i16::MAX))
                    .collect());
            }
            _ => {}
        }
        // Chunks are padded to an even length.
        let next = 8 + size + (size & 1);
        rest = rest.get(next..).unwrap_or_default();
    }
    bail!("WAV has no data chunk")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(rate: u32, channels: u16, data: &[i16]) -> Vec<u8> {
        let mut out = Vec::new();
        let data_len = (data.len() * 2) as u32;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for s in data {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn reads_samples_scaled_by_i16_max() {
        let pcm = samples(&wav(16_000, 1, &[0, i16::MAX, -i16::MAX])).unwrap();
        assert_eq!(pcm, vec![0.0, 1.0, -1.0]);
    }

    #[test]
    fn rejects_other_formats() {
        assert!(samples(&wav(44_100, 1, &[0])).is_err());
        assert!(samples(&wav(16_000, 2, &[0, 0])).is_err());
        assert!(samples(b"not audio").is_err());
    }
}
