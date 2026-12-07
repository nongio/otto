//! How loud each speech band of the microphone is, for the equaliser bars
//! that clients draw.

// Rust guideline compliant 2026-02-21

use std::f32::consts::PI;

use crate::SAMPLE_RATE;

/// Samples analysed per reading: 32 ms, a power of two so bins land on round
/// frequencies (31.25 Hz apart).
const WINDOW: usize = 512;
/// Samples between readings: about 24 a second.
const EVERY: usize = SAMPLE_RATE as usize / 24;

/// One reading per band, low to high, in Hz. Octaves across the range that
/// carries speech: voice pitch at the bottom, sibilants at the top.
pub(crate) const BANDS: [(f32, f32); 5] = [
    (100.0, 250.0),
    (250.0, 500.0),
    (500.0, 1000.0),
    (1000.0, 2000.0),
    (2000.0, 4000.0),
];

/// Turns the microphone into band levels about 24 times a second.
pub(crate) struct Levels {
    /// Hann window, so a band doesn't leak into its neighbours.
    window: Vec<f32>,
    /// The last [`WINDOW`] samples heard.
    recent: Vec<f32>,
    /// Samples heard since the last reading.
    since: usize,
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            window: (0..WINDOW)
                .map(|n| 0.5 - 0.5 * (2.0 * PI * n as f32 / (WINDOW - 1) as f32).cos())
                .collect(),
            recent: Vec::with_capacity(WINDOW * 2),
            since: 0,
        }
    }
}

impl Levels {
    /// Takes the next `samples` (16 kHz mono) and returns a reading when one
    /// is due: each band's energy in dB relative to full scale.
    pub(crate) fn push(&mut self, samples: &[f32]) -> Option<[f32; BANDS.len()]> {
        self.recent.extend_from_slice(samples);
        let excess = self.recent.len().saturating_sub(WINDOW);
        self.recent.drain(..excess);
        self.since += samples.len();
        if self.since < EVERY || self.recent.len() < WINDOW {
            return None;
        }
        self.since %= EVERY;
        Some(self.band_db())
    }

    fn band_db(&self) -> [f32; BANDS.len()] {
        let frame: Vec<f32> = self
            .recent
            .iter()
            .zip(&self.window)
            .map(|(s, w)| s * w)
            .collect();
        let bin_hz = SAMPLE_RATE as f32 / WINDOW as f32;
        let mut out = [0.0; BANDS.len()];
        for (out, (low, high)) in out.iter_mut().zip(BANDS) {
            let bins = (low / bin_hz).ceil() as usize..=(high / bin_hz).floor() as usize;
            let count = bins.clone().count().max(1) as f32;
            // A direct DFT of the few bins a band needs is cheaper here than a
            // full FFT, and needs no crate.
            let power: f32 = bins.map(|k| bin_power(&frame, k)).sum::<f32>() / count;
            // Normalised so a full-scale sine in a bin reads 0 dB.
            *out = 10.0 * (power / (WINDOW as f32 / 4.0).powi(2) + 1e-12).log10();
        }
        out
    }
}

/// Power of DFT bin `k` of `frame`.
fn bin_power(frame: &[f32], k: usize) -> f32 {
    let step = 2.0 * PI * k as f32 / frame.len() as f32;
    let (mut re, mut im) = (0.0f32, 0.0f32);
    for (n, sample) in frame.iter().enumerate() {
        let angle = step * n as f32;
        re += sample * angle.cos();
        im -= sample * angle.sin();
    }
    re * re + im * im
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(hz: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|n| 0.1 * (2.0 * PI * hz * n as f32 / SAMPLE_RATE as f32).sin())
            .collect()
    }

    #[test]
    fn a_tone_is_loudest_in_its_own_band() {
        let db = Levels::default().push(&sine(1500.0, EVERY)).unwrap();
        let loudest = (0..db.len())
            .max_by(|a, b| db[*a].total_cmp(&db[*b]))
            .unwrap();
        assert_eq!(loudest, 3, "1.5 kHz is in the fourth band: {db:?}");
    }

    #[test]
    fn readings_come_about_24_times_a_second() {
        let mut levels = Levels::default();
        let readings = sine(400.0, SAMPLE_RATE as usize)
            .chunks(160)
            .filter_map(|chunk| levels.push(chunk))
            .count();
        assert_eq!(readings, 24);
    }
}
