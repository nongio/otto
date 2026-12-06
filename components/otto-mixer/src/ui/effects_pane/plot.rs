//! The equaliser's numbers: where a frequency and a gain sit on the plot,
//! the band values the cards scrub, and how they read.

use super::*;

/// A band for Add band: a flat peak in the widest gap between the bands.
pub(super) fn new_band(bands: &[Band]) -> Band {
    let mut freqs: Vec<f32> = bands.iter().map(|b| b.freq.ln()).collect();
    freqs.push(MIN_FREQ.ln());
    freqs.push(MAX_FREQ.ln());
    freqs.sort_by(f32::total_cmp);
    let (low, high) = freqs
        .windows(2)
        .map(|w| (w[0], w[1]))
        .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
        .unwrap_or((MIN_FREQ.ln(), MAX_FREQ.ln()));
    Band {
        kind: BandType::Peaking,
        freq: ((low + high) / 2.0).exp(),
        gain: 0.0,
        q: 1.0,
    }
}

pub(super) fn field_value(effect: &Effect, band: usize, field: Field) -> f32 {
    match field {
        Field::Preamp => effect.preamp,
        Field::Freq => effect.bands.get(band).map_or(1000.0, |b| b.freq),
        Field::Gain => effect.bands.get(band).map_or(0.0, |b| b.gain),
        Field::Q => effect.bands.get(band).map_or(1.0, |b| b.q),
    }
}

/// `start` moved by `dx` points of scrubbing.
pub(super) fn scrubbed(field: Field, start: f32, dx: f32) -> f32 {
    match field {
        Field::Freq => (start * (dx * SCRUB_RATIO).exp()).clamp(MIN_FREQ, MAX_FREQ),
        Field::Q => (start * (dx * SCRUB_RATIO).exp()).clamp(MIN_Q, MAX_Q),
        Field::Gain | Field::Preamp => {
            let value = ((start + dx * SCRUB_DB) * 10.0).round() / 10.0;
            value.clamp(-MAX_GAIN, MAX_GAIN)
        }
    }
}

pub(super) fn set_field(effect: &mut Effect, band: usize, field: Field, value: f32) {
    match field {
        Field::Preamp => effect.preamp = value,
        _ => {
            let Some(b) = effect.bands.get_mut(band) else {
                return;
            };
            match field {
                Field::Freq => b.freq = value,
                Field::Gain => b.gain = value,
                _ => b.q = value,
            }
        }
    }
    effect.preset = None;
}

/// The plot's x for `freq`, on a log scale from 20 Hz to 20 kHz.
pub(super) fn x_of(plot: Rect, freq: f32) -> f32 {
    let t = (freq.max(MIN_FREQ) / MIN_FREQ).ln() / (MAX_FREQ / MIN_FREQ).ln();
    plot.left + plot.width() * t.clamp(0.0, 1.0)
}

/// The frequency at the plot's `x`.
pub(super) fn freq_at(plot: Rect, x: f32) -> f32 {
    let t = ((x - plot.left) / plot.width().max(1.0)).clamp(0.0, 1.0);
    MIN_FREQ * (MAX_FREQ / MIN_FREQ).powf(t)
}

pub(super) fn y_of(plot: Rect, range: f32, db: f32) -> f32 {
    plot.center_y() - db / range * plot.height() / 2.0
}

pub(super) fn db_at(plot: Rect, range: f32, y: f32) -> f32 {
    (plot.center_y() - y) / (plot.height() / 2.0).max(1.0) * range
}

/// The dB above and below 0 that shows all of `effect`'s curve across
/// `plot` and every band's gain, with a little room, in [`DB_STEP`]s.
pub(super) fn plot_range(effect: &Effect, plot: Rect) -> f32 {
    let steps = (plot.width() / 4.0).max(8.0) as usize;
    let curve = (0..=steps)
        .map(|i| {
            let x = plot.left + plot.width() * i as f32 / steps as f32;
            response_db(effect.preamp, &effect.bands, freq_at(plot, x)).abs()
        })
        .fold(0.0_f32, f32::max);
    let gains = effect
        .bands
        .iter()
        .filter(|b| b.kind.has_gain())
        .map(|b| b.gain.abs())
        .fold(0.0_f32, f32::max);
    let needed = curve.max(gains) + 2.0;
    ((needed / DB_STEP).ceil() * DB_STEP).clamp(DB_RANGE, MAX_DB_RANGE)
}

/// How far apart the plot's dB lines are: 6 dB, or 12 once the range is wide.
pub(super) fn grid_step(range: f32) -> f32 {
    if range > 24.0 {
        12.0
    } else {
        6.0
    }
}

/// A gain as people read it: +4.0 dB, −3.0 dB, with a true minus sign.
pub(super) fn db_text(db: f32) -> String {
    let value = format!("{db:+.1}").replace('-', "\u{2212}");
    t_owned!("audio-effects-db", value = value)
}

/// A frequency: 105 Hz, 1.1 kHz, 18 kHz.
pub(super) fn freq_text(freq: f32) -> String {
    if freq < 1000.0 {
        t_owned!("audio-effects-hz", value = format!("{freq:.0}"))
    } else if freq < 10_000.0 {
        t_owned!("audio-effects-khz", value = format!("{:.1}", freq / 1000.0))
    } else {
        t_owned!("audio-effects-khz", value = format!("{:.0}", freq / 1000.0))
    }
}

/// A grid frequency's short label: 50, 200, 1k, 10k.
pub(super) fn freq_short(freq: f32) -> String {
    if freq < 1000.0 {
        format!("{freq:.0}")
    } else {
        t_owned!("audio-khz-short", value = format!("{:.0}", freq / 1000.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plot_maps_frequencies_and_gains_both_ways() {
        let plot = Rect::from_xywh(10.0, 20.0, 600.0, 200.0);
        for freq in [20.0, 100.0, 1000.0, 20_000.0] {
            assert!((freq_at(plot, x_of(plot, freq)) - freq).abs() / freq < 1e-3);
        }
        assert_eq!(x_of(plot, 20.0), plot.left);
        assert_eq!(x_of(plot, 20_000.0), plot.right);
        for range in [DB_RANGE, 30.0] {
            assert!((db_at(plot, range, y_of(plot, range, 6.0)) - 6.0).abs() < 1e-4);
            assert_eq!(y_of(plot, range, range), plot.top);
        }
    }

    #[test]
    fn a_new_band_goes_in_the_widest_gap() {
        let bands = flat_bands();
        let band = new_band(&bands);
        assert_eq!(band.kind, BandType::Peaking);
        // The widest gap of the flat set is below its low shelf.
        assert!(band.freq > MIN_FREQ && band.freq < 105.0, "{}", band.freq);
        assert!((new_band(&[]).freq - 632.0).abs() < 1.0);
    }

    #[test]
    fn scrubbing_stays_in_range() {
        assert_eq!(scrubbed(Field::Freq, 19_000.0, 500.0), MAX_FREQ);
        assert_eq!(scrubbed(Field::Q, 0.2, -500.0), MIN_Q);
        assert_eq!(scrubbed(Field::Gain, 1.0, 20.0), 2.0);
        assert_eq!(scrubbed(Field::Preamp, 0.0, -10_000.0), -MAX_GAIN);
    }
}
