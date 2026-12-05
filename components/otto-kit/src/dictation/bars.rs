//! The equaliser: one bar per speech band, each as tall as that band is loud
//! in otto-stt's latest reading of the microphone.

// Rust guideline compliant 2026-02-21

/// The bands otto-stt measures, one bar each: octaves from 100 Hz to 4 kHz,
/// voice pitch at the bottom, sibilants at the top.
const BANDS: usize = 5;

/// How far above a band's noise floor, in dB, a sound starts to show and
/// fills the bar.
const ABOVE_FLOOR_DB: f32 = 6.0;
const RANGE_DB: f32 = 40.0;
/// How fast a band's noise floor creeps up towards a steady sound, in dB per
/// frame (about 10 dB a second at 24 fps). It drops at once to anything
/// quieter, so it settles on the background within a few seconds and speech,
/// which comes and goes, stays above it.
const FLOOR_RISE_DB: f32 = 0.4;
/// Lowest a noise floor goes. The first frames of a capture can be digital
/// silence; a floor that followed them down would take the bars to the top
/// for as long as it takes to climb back to the room.
const MIN_FLOOR_DB: f32 = -70.0;
/// Shortest a bar is drawn, as a fraction of the tallest.
const REST: f32 = 0.1;

/// The bars' current heights, 0.0 to 1.0.
#[derive(Debug)]
pub struct Bars {
    levels: [f32; BANDS],
    /// Each band's background level in dB; `None` until the first frame.
    floors: Option<[f32; BANDS]>,
    frames: u32,
}

impl Default for Bars {
    fn default() -> Self {
        Self {
            levels: [REST; BANDS],
            floors: None,
            frames: 0,
        }
    }
}

impl Bars {
    /// Advance one frame from each band's level in dB, as otto-stt sends
    /// them. A reading with another number of bands is ignored.
    pub fn step_levels(&mut self, db: &[f32]) {
        if let Ok(db) = <[f32; BANDS]>::try_from(db) {
            self.step_db(db);
        }
    }

    fn step_db(&mut self, db: [f32; BANDS]) {
        let floors = self.floors.get_or_insert(db.map(|d| d.max(MIN_FLOOR_DB)));
        let mut targets = [REST; BANDS];
        for ((target, floor), db) in targets.iter_mut().zip(floors.iter_mut()).zip(db) {
            *floor = if db < *floor {
                db
            } else {
                *floor + FLOOR_RISE_DB
            }
            .max(MIN_FLOOR_DB);
            let t = ((db - *floor - ABOVE_FLOOR_DB) / RANGE_DB).clamp(0.0, 1.0);
            *target = REST + (1.0 - REST) * t;
        }
        self.frames += 1;
        // Twice a second, for tuning the constants against a real room.
        if self.frames.is_multiple_of(12) {
            tracing::debug!(db = ?db.map(|d| d.round()), floor = ?floors.map(|f| f.round()), "bands");
        }
        for (bar, target) in self.levels.iter_mut().zip(targets) {
            // Rise fast, fall slower, like a VU needle.
            *bar += (target - *bar) * if target > *bar { 0.6 } else { 0.2 };
        }
    }

    /// The bars' heights, 0.0 to 1.0, low band first.
    pub fn levels(&self) -> &[f32] {
        &self.levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steady_noise_settles_to_rest() {
        let mut bars = Bars::default();
        for _ in 0..24 * 10 {
            bars.step_levels(&[-40.0; BANDS]);
        }
        assert!(
            bars.levels.iter().all(|l| *l < REST + 0.05),
            "{:?}",
            bars.levels
        );
    }

    #[test]
    fn silence_at_the_start_does_not_hold_the_bars_up() {
        let mut bars = Bars::default();
        for _ in 0..3 {
            bars.step_levels(&[-120.0; BANDS]);
        }
        for _ in 0..24 * 4 {
            bars.step_levels(&[-35.0; BANDS]);
        }
        assert!(
            bars.levels.iter().all(|l| *l < REST + 0.05),
            "{:?}",
            bars.levels
        );
    }

    #[test]
    fn speech_over_noise_stands_out() {
        let mut bars = Bars::default();
        for _ in 0..24 * 3 {
            bars.step_levels(&[-50.0; BANDS]);
        }
        for _ in 0..4 {
            bars.step_levels(&[-50.0, -15.0, -50.0, -50.0, -50.0]);
        }
        assert!(bars.levels[1] > 0.6, "second band: {:?}", bars.levels);
        assert!(
            bars.levels[4] < 0.3,
            "top band stays low: {:?}",
            bars.levels
        );
    }

    #[test]
    fn a_reading_with_other_bands_is_ignored() {
        let mut bars = Bars::default();
        bars.step_levels(&[0.0; 3]);
        assert_eq!(bars.levels(), &[REST; BANDS]);
    }
}
