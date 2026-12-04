//! Stepped sliders: a setting stored as a number, offered as a short row of
//! stops rather than a continuous range.
//!
//! The idle timeouts (`power_management.{ac,battery}.{screen_off,lock,
//! sleep}`) are seconds from 30 to a day, of which a handful are worth
//! choosing. The slider's own value is the index of a stop, so a drag lands
//! only on those; what is sent and stored is the stop's seconds. "Never" (`0`)
//! is the stop at the far end, past the longest interval. The hibernate delay
//! (`power_management.hibernate_delay`) is stepped the same way, over longer
//! stops and with no Never.

/// The idle timeouts' stops, in seconds, in slider order. `0` is never.
const IDLE_STOPS: &[u32] = &[60, 120, 300, 600, 900, 1800, 3600, 7200, 10800, 0];

/// The hibernate delay's stops, in seconds: from a short break to a night.
const HIBERNATE_DELAY_STOPS: &[u32] = &[600, 1800, 3600, 7200, 10800, 21600, 43200];

/// The stops `id` is offered as, if it is a stepped setting.
pub fn stops(id: &str) -> Option<&'static [u32]> {
    if id == "power_management.hibernate_delay" {
        return Some(HIBERNATE_DELAY_STOPS);
    }
    is_idle_timeout(id).then_some(IDLE_STOPS)
}

/// Whether `id` is one of the idle stages' timeouts.
fn is_idle_timeout(id: &str) -> bool {
    let Some(rest) = id
        .strip_prefix("power_management.ac.")
        .or_else(|| id.strip_prefix("power_management.battery."))
    else {
        return false;
    };
    matches!(rest, "lock" | "screen_off" | "sleep")
}

/// The stop for `seconds`: the one it is, or for a value written into the
/// configuration by hand, the nearest one — never, only for never.
pub fn index_of(stops: &[u32], seconds: u32) -> usize {
    if let Some(index) = stops.iter().position(|&s| s == seconds) {
        return index;
    }
    stops
        .iter()
        .enumerate()
        .filter(|(_, &s)| s != 0)
        .min_by_key(|(_, &s)| s.abs_diff(seconds))
        .map(|(index, _)| index)
        .unwrap_or(0)
}

/// The seconds at stop `index`, clamped to the slider's ends.
pub fn seconds_at(stops: &[u32], index: f32) -> u32 {
    let last = stops.len().saturating_sub(1);
    stops[(index.round().max(0.0) as usize).min(last)]
}

/// What the readout says for `seconds`.
pub fn label(seconds: u32) -> String {
    match seconds {
        0 => otto_kit::t_owned!("settings-lock-never"),
        s if s % 3600 == 0 => {
            otto_kit::t_owned!("settings-interval-hours", count = f64::from(s / 3600))
        }
        s if s % 60 == 0 => {
            otto_kit::t_owned!("settings-interval-minutes", count = f64::from(s / 60))
        }
        s => otto_kit::t_owned!("settings-interval-seconds", count = f64::from(s)),
    }
}

/// The slider control for `id` showing `seconds`: its value is the stop's
/// index, its readout the stop's name.
pub fn control(stops: &[u32], seconds: u32) -> crate::model::Control {
    crate::model::Control::Slider {
        value: index_of(stops, seconds) as f32,
        min: 0.0,
        max: (stops.len() - 1) as f32,
        readout: label(seconds),
    }
}

/// The widest readout any stop can show, so the track keeps its place while
/// the label under the knob changes from "Never" to "30 minutes".
pub fn readout_width(stops: &[u32], measure: impl Fn(&str) -> f32) -> f32 {
    stops
        .iter()
        .map(|&s| measure(&label(s)))
        .fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_idle_timeouts_and_the_hibernate_delay_are_stepped() {
        assert!(stops("power_management.ac.lock").is_some());
        assert!(stops("power_management.battery.sleep").is_some());
        assert!(stops("power_management.battery.hibernate").is_none());
        assert_eq!(
            stops("power_management.hibernate_delay"),
            Some(HIBERNATE_DELAY_STOPS)
        );
        assert!(stops("power_management.sleep").is_none());
        assert!(stops("power_management.ac.nonsense").is_none());
        assert!(stops("cursor_size").is_none());
    }

    #[test]
    fn never_is_the_far_end() {
        assert_eq!(*IDLE_STOPS.last().unwrap(), 0);
        assert_eq!(index_of(IDLE_STOPS, 0), IDLE_STOPS.len() - 1);
        assert!(IDLE_STOPS[..IDLE_STOPS.len() - 1]
            .windows(2)
            .all(|w| w[0] < w[1]));
    }

    #[test]
    fn a_hand_written_value_shows_at_the_nearest_stop_but_not_at_never() {
        assert_eq!(IDLE_STOPS[index_of(IDLE_STOPS, 600)], 600);
        assert_eq!(IDLE_STOPS[index_of(IDLE_STOPS, 420)], 300);
        assert_eq!(IDLE_STOPS[index_of(IDLE_STOPS, 30)], 60);
        assert_eq!(IDLE_STOPS[index_of(IDLE_STOPS, 86400)], 10800);
    }

    #[test]
    fn a_drag_lands_on_a_stop_and_stays_on_the_track() {
        assert_eq!(seconds_at(IDLE_STOPS, 3.4), 600);
        assert_eq!(seconds_at(IDLE_STOPS, -2.0), 60);
        assert_eq!(seconds_at(IDLE_STOPS, 42.0), 0);
    }

    #[test]
    fn the_hibernate_delay_has_no_never() {
        assert!(!HIBERNATE_DELAY_STOPS.contains(&0));
        assert_eq!(
            HIBERNATE_DELAY_STOPS[index_of(HIBERNATE_DELAY_STOPS, 7200)],
            7200
        );
        assert_eq!(
            HIBERNATE_DELAY_STOPS[index_of(HIBERNATE_DELAY_STOPS, 5000)],
            3600
        );
    }
}
