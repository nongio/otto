//! When a tip shows and when it goes, apart from any surface or clock.
//!
//! [`TooltipState`] is told which control the pointer is over and what time
//! it is, and answers which tip should be up and when it next needs looking
//! at. The rules are the module's in [`super`]: a wait of [`DELAY`] on a
//! fresh control, none on a neighbour while a tip is up or for [`GRACE`]
//! after one hid, and nothing more for a control once it was pressed.

// Rust guideline compliant 2026-02-21

use std::time::{Duration, Instant};

use super::{DELAY, GRACE};

/// Which tip is up, for controls told apart by `K`.
#[derive(Debug, Clone)]
pub struct TooltipState<K> {
    /// The control under the pointer.
    target: Option<K>,
    /// When the target's tip is due, while it is being waited for.
    due: Option<Instant>,
    /// Whether the target's tip is up.
    shown: bool,
    /// Until when a newly hovered control shows its tip without the wait.
    warm_until: Option<Instant>,
    delay: Duration,
    grace: Duration,
}

impl<K> Default for TooltipState<K> {
    fn default() -> Self {
        Self::with_timing(DELAY, GRACE)
    }
}

impl<K> TooltipState<K> {
    /// A state that waits `delay` on a fresh control and stays warm for
    /// `grace` after a tip hides.
    pub fn with_timing(delay: Duration, grace: Duration) -> Self {
        Self {
            target: None,
            due: None,
            shown: false,
            warm_until: None,
            delay,
            grace,
        }
    }
}

impl<K: PartialEq> TooltipState<K> {
    /// The pointer is over `target` at `now`, or over no control at all.
    ///
    /// The same control again changes nothing, so this can be called on
    /// every motion.
    pub fn hover(&mut self, target: Option<K>, now: Instant) {
        if target == self.target {
            return;
        }
        let warm = self.shown || self.warm_until.is_some_and(|until| now < until);
        if self.shown {
            self.warm_until = Some(now + self.grace);
        }
        self.target = target;
        self.due = None;
        self.shown = false;
        if self.target.is_some() {
            if warm {
                self.shown = true;
                self.warm_until = None;
            } else {
                self.due = Some(now + self.delay);
            }
        }
    }

    /// A press or a key: the tip goes, and the control under the pointer
    /// shows none until the pointer moves to another.
    pub fn dismiss(&mut self) {
        self.shown = false;
        self.due = None;
        self.warm_until = None;
    }

    /// Bring the tip up if its wait is over by `now`. Returns whether that
    /// changed what is shown.
    pub fn tick(&mut self, now: Instant) -> bool {
        match self.due {
            Some(due) if now >= due => {
                self.due = None;
                self.shown = true;
                true
            }
            _ => false,
        }
    }

    /// When [`tick`](Self::tick) next has something to do.
    pub fn deadline(&self) -> Option<Instant> {
        self.due
    }

    /// The control whose tip is up.
    pub fn visible(&self) -> Option<&K> {
        self.target.as_ref().filter(|_| self.shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    fn state() -> (TooltipState<u32>, Instant) {
        (TooltipState::default(), Instant::now())
    }

    #[test]
    fn a_tip_waits_for_the_pointer_to_rest() {
        let (mut tips, t0) = state();
        tips.hover(Some(1), t0);
        assert_eq!(tips.visible(), None);
        assert_eq!(tips.deadline(), Some(t0 + DELAY));
        assert!(!tips.tick(t0 + DELAY - MS));
        // Motion over the same control doesn't restart the wait.
        tips.hover(Some(1), t0 + 300 * MS);
        assert!(tips.tick(t0 + DELAY));
        assert_eq!(tips.visible(), Some(&1));
        assert_eq!(tips.deadline(), None);
    }

    #[test]
    fn passing_over_a_control_shows_nothing() {
        let (mut tips, t0) = state();
        tips.hover(Some(1), t0);
        tips.hover(None, t0 + 200 * MS);
        assert_eq!(tips.deadline(), None);
        assert!(!tips.tick(t0 + DELAY * 2));
        assert_eq!(tips.visible(), None);
        // A fresh control after that still waits.
        tips.hover(Some(2), t0 + DELAY * 2);
        assert_eq!(tips.visible(), None);
    }

    #[test]
    fn a_neighbour_shows_at_once_while_warm() {
        let (mut tips, t0) = state();
        tips.hover(Some(1), t0);
        tips.tick(t0 + DELAY);
        // Straight onto the next button.
        tips.hover(Some(2), t0 + DELAY + 10 * MS);
        assert_eq!(tips.visible(), Some(&2));
        // Across a gap between groups, inside the grace.
        let left = t0 + DELAY + 20 * MS;
        tips.hover(None, left);
        assert_eq!(tips.visible(), None);
        tips.hover(Some(3), left + GRACE - MS);
        assert_eq!(tips.visible(), Some(&3));
        // Too long away: the wait comes back.
        let away = left + GRACE + 100 * MS;
        tips.hover(None, away);
        tips.hover(Some(4), away + GRACE);
        assert_eq!(tips.visible(), None);
        assert_eq!(tips.deadline(), Some(away + GRACE + DELAY));
    }

    #[test]
    fn a_press_puts_the_tip_away_until_another_control() {
        let (mut tips, t0) = state();
        tips.hover(Some(1), t0);
        tips.tick(t0 + DELAY);
        tips.dismiss();
        assert_eq!(tips.visible(), None);
        tips.hover(Some(1), t0 + DELAY * 3);
        assert!(!tips.tick(t0 + DELAY * 5));
        assert_eq!(tips.visible(), None);
        // A dismissed tip leaves nothing warm behind it.
        tips.hover(Some(2), t0 + DELAY * 5);
        assert_eq!(tips.visible(), None);
        assert!(tips.tick(t0 + DELAY * 6));
        assert_eq!(tips.visible(), Some(&2));
    }

    #[test]
    fn a_press_while_waiting_cancels_the_wait() {
        let (mut tips, t0) = state();
        tips.hover(Some(1), t0);
        tips.dismiss();
        assert_eq!(tips.deadline(), None);
        assert!(!tips.tick(t0 + DELAY));
    }
}
