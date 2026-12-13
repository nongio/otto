#[cfg(feature = "udev")]
use smithay::{
    backend::input::{
        Event, GestureBeginEvent, GestureEndEvent, GesturePinchUpdateEvent as _,
        GestureSwipeUpdateEvent as _, InputBackend,
    },
    input::pointer::{
        GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent,
        GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent,
        GestureSwipeUpdateEvent,
    },
    utils::SERIAL_COUNTER as SCOUNTER,
};

#[cfg(feature = "udev")]
impl<BackendData: crate::state::Backend + 'static> crate::Otto<BackendData> {
    pub(crate) fn on_gesture_swipe_begin<B: InputBackend>(
        &mut self,
        evt: B::GestureSwipeBeginEvent,
    ) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();

        // 3-finger swipe: start detecting direction. Show desktop takes the
        // gesture instead — swiping with the windows pushed aside brings them
        // back, animated, rather than silently doing nothing.
        // Neither does anything on a locked session — the swipe would switch
        // workspaces or open exposé under the lock. The event still goes on
        // to the pointer, whose focus is the lock surface.
        let is_show_desktop_active = self.workspaces.get_show_desktop();
        if evt.fingers() == 3 && !self.is_pinching && !self.is_session_locked() {
            if is_show_desktop_active {
                self.workspaces.expose_show_desktop(-2.0, true);
            } else {
                self.gesture_swipe_begin_3finger();
            }
        }

        pointer.gesture_swipe_begin(
            self,
            &GestureSwipeBeginEvent {
                serial,
                time: evt.time(),
                fingers: evt.fingers(),
            },
        );
    }

    pub(crate) fn on_gesture_swipe_update<B: InputBackend>(
        &mut self,
        evt: B::GestureSwipeUpdateEvent,
    ) {
        let pointer = self.pointer.clone();
        let delta = evt.delta();
        self.gesture_swipe_update(delta.x, delta.y);

        pointer.gesture_swipe_update(
            self,
            &GestureSwipeUpdateEvent {
                time: evt.time(),
                delta,
            },
        );
    }

    pub(crate) fn on_gesture_swipe_end<B: InputBackend>(&mut self, evt: B::GestureSwipeEndEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        self.gesture_swipe_end(evt.cancelled());

        pointer.gesture_swipe_end(
            self,
            &GestureSwipeEndEvent {
                serial,
                time: evt.time(),
                cancelled: evt.cancelled(),
            },
        );
    }

    pub(crate) fn on_gesture_pinch_begin<B: InputBackend>(
        &mut self,
        evt: B::GesturePinchBeginEvent,
    ) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();

        if evt.fingers() == 4 {
            self.gesture_pinch_begin_4finger();
        }

        pointer.gesture_pinch_begin(
            self,
            &GesturePinchBeginEvent {
                serial,
                time: evt.time(),
                fingers: evt.fingers(),
            },
        );
    }

    pub(crate) fn on_gesture_pinch_update<B: InputBackend>(
        &mut self,
        evt: B::GesturePinchUpdateEvent,
    ) {
        let pointer = self.pointer.clone();
        self.gesture_pinch_update(evt.scale());

        pointer.gesture_pinch_update(
            self,
            &GesturePinchUpdateEvent {
                time: evt.time(),
                delta: evt.delta(),
                scale: evt.scale(),
                rotation: evt.rotation(),
            },
        );
    }

    pub(crate) fn on_gesture_pinch_end<B: InputBackend>(&mut self, evt: B::GesturePinchEndEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();

        self.gesture_pinch_end();
        pointer.gesture_pinch_end(
            self,
            &GesturePinchEndEvent {
                serial,
                time: evt.time(),
                cancelled: evt.cancelled(),
            },
        );
    }

    pub(crate) fn on_gesture_hold_begin<B: InputBackend>(&mut self, evt: B::GestureHoldBeginEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_hold_begin(
            self,
            &GestureHoldBeginEvent {
                serial,
                time: evt.time(),
                fingers: evt.fingers(),
            },
        );
    }

    pub(crate) fn on_gesture_hold_end<B: InputBackend>(&mut self, evt: B::GestureHoldEndEvent) {
        let serial = SCOUNTER.next_serial();
        let pointer = self.pointer.clone();
        pointer.gesture_hold_end(
            self,
            &GestureHoldEndEvent {
                serial,
                time: evt.time(),
                cancelled: evt.cancelled(),
            },
        );
    }
}

// ── Backend-agnostic gesture steps ───────────────────────────────────
// These take raw values rather than InputBackend events: the udev handlers
// above call them, and headless tests drive them directly. Available for any
// backend (not just udev).
impl<B: crate::state::Backend> crate::Otto<B> {
    /// Start a 3-finger swipe: wait for enough travel to tell its direction.
    pub fn gesture_swipe_begin_3finger(&mut self) {
        // A locked session has no desktop gestures. Left `Idle`, every update
        // and the end of this swipe are ignored too.
        if self.is_session_locked() {
            return;
        }
        self.swipe_gesture = crate::state::SwipeGestureState::Detecting {
            accumulated: (0.0, 0.0),
        };
    }

    /// Advance the swipe gesture by one update of raw deltas: detect the
    /// direction, then drive the workspace switch or exposé. The libinput
    /// handler forwards here; tests call it with synthetic deltas.
    pub fn gesture_swipe_update(&mut self, dx: f64, dy: f64) {
        let delta = smithay::utils::Point::<f64, smithay::utils::Logical>::from((dx, dy));

        match &mut self.swipe_gesture {
            crate::state::SwipeGestureState::Detecting { accumulated } => {
                accumulated.0 += delta.x;
                accumulated.1 += delta.y;

                let direction = crate::state::SwipeDirection::from_accumulated(
                    accumulated.0.abs(),
                    accumulated.1.abs(),
                );

                match direction {
                    crate::state::SwipeDirection::Horizontal(_) => {
                        // Detect the output under the pointer at gesture start
                        let pointer_loc = self.pointer.current_location();
                        let output_name = self
                            .workspaces
                            .output_under(pointer_loc)
                            .next()
                            .map(|o| o.name())
                            .or_else(|| self.workspaces.primary_output().map(|o| o.name()))
                            .unwrap_or_default();

                        self.swipe_gesture = crate::state::SwipeGestureState::WorkspaceSwitching {
                            velocity_samples: vec![delta.x],
                            output_name: output_name.clone(),
                        };
                        self.workspaces
                            .workspace_swipe_update(&output_name, delta.x as f32);
                    }
                    crate::state::SwipeDirection::Vertical(_) => {
                        self.dismiss_all_popups();

                        if !self.workspaces.get_show_all() {
                            self.demote_all_scanout_windows();
                            self.enter_expose_focus();
                            self.canvas_enter_expose();
                            self.workspaces.expose_gesture_start();
                        } else {
                            self.workspaces.expose_gesture_close_start();
                        }
                        self.swipe_gesture = crate::state::SwipeGestureState::Expose {
                            velocity_samples: vec![-delta.y],
                        };
                        // Apply the current frame's delta (not accumulated)
                        let expose_delta =
                            (-delta.y / crate::state::EXPOSE_DELTA_MULTIPLIER) as f32;
                        self.workspaces.expose_update(expose_delta);
                    }
                    crate::state::SwipeDirection::Undetermined => {}
                }
            }
            crate::state::SwipeGestureState::WorkspaceSwitching {
                velocity_samples,
                output_name,
            } => {
                velocity_samples.push(delta.x);
                if velocity_samples.len() > crate::state::VELOCITY_SAMPLE_COUNT {
                    velocity_samples.remove(0);
                }
                let name = output_name.clone();
                self.workspaces
                    .workspace_swipe_update(&name, delta.x as f32);
            }
            crate::state::SwipeGestureState::Expose { velocity_samples } => {
                // Collect velocity samples for momentum-based spring animation
                velocity_samples.push(-delta.y);
                if velocity_samples.len() > crate::state::VELOCITY_SAMPLE_COUNT {
                    velocity_samples.remove(0);
                }
                let expose_delta = (-delta.y / crate::state::EXPOSE_DELTA_MULTIPLIER) as f32;
                self.workspaces.expose_update(expose_delta);
            }
            crate::state::SwipeGestureState::Idle => {}
        }
    }

    fn gesture_swipe_end_expose(&mut self, velocity_samples: Vec<f64>) {
        let velocity = if velocity_samples.is_empty() {
            0.0
        } else {
            velocity_samples.iter().sum::<f64>() / velocity_samples.len() as f64
        };
        self.expose_end_with_velocity_and_focus_top(velocity as f32);
    }

    fn gesture_swipe_end_workspace(
        &mut self,
        velocity_samples: Vec<f64>,
        output_name: String,
        cancelled: bool,
    ) {
        let velocity = if !cancelled && !velocity_samples.is_empty() {
            velocity_samples.iter().sum::<f64>() / velocity_samples.len() as f64
        } else {
            0.0
        };
        let target_index = self
            .workspaces
            .workspace_swipe_end(&output_name, velocity as f32);
        self.focus_top_window_or_clear(target_index);
    }

    /// End the swipe gesture: settle the workspace switch or exposé with the
    /// momentum of the last updates.
    pub fn gesture_swipe_end(&mut self, cancelled: bool) {
        match std::mem::replace(
            &mut self.swipe_gesture,
            crate::state::SwipeGestureState::Idle,
        ) {
            crate::state::SwipeGestureState::Expose { velocity_samples } => {
                self.gesture_swipe_end_expose(velocity_samples);
            }
            crate::state::SwipeGestureState::WorkspaceSwitching {
                velocity_samples,
                output_name,
            } => {
                self.gesture_swipe_end_workspace(velocity_samples, output_name, cancelled);
            }
            _ => {}
        }
    }

    /// Start a 4-finger pinch for show desktop — unless a swipe gesture is
    /// under way, exposé is up, or the session is locked.
    pub fn gesture_pinch_begin_4finger(&mut self) {
        if self.is_session_locked() {
            return;
        }
        let is_swiping = !matches!(self.swipe_gesture, crate::state::SwipeGestureState::Idle);
        let is_expose_active = self.workspaces.get_show_all();
        if !is_swiping && !is_expose_active {
            self.is_pinching = true;
            self.pinch_last_scale = 1.0; // Reset to baseline
            self.workspaces.reset_show_desktop_gesture();
        }
    }

    /// Advance the pinch by the gesture's cumulative `scale`.
    pub fn gesture_pinch_update(&mut self, scale: f64) {
        if self.is_pinching {
            // Scale > 1.0 = pinch out (spread fingers) = show desktop (positive delta)
            // Scale < 1.0 = pinch in (close fingers) = hide desktop (negative delta)
            let current_scale = scale as f32;
            let last_scale = self.pinch_last_scale as f32;

            // Calculate the change in scale since last event
            let scale_delta = current_scale - last_scale;

            // Pinching out (positive delta) should show desktop (positive)
            // Amplify the gesture for better sensitivity (reduced from 5.0 to 2.5)
            let delta = scale_delta * 1.5;
            self.pinch_last_scale = scale;
            self.workspaces.expose_show_desktop(delta, false);
        }
    }

    /// Abandon any swipe or pinch under way, settling the desktop back where
    /// the gesture found it. Called when the session locks: the gesture's
    /// remaining updates must not keep driving the desktop under the lock.
    ///
    /// Unlike lifting the fingers, nothing here touches keyboard focus — the
    /// lock has just taken it off the session, and handing it to the top
    /// window would put it back under the lock.
    pub fn cancel_desktop_gestures(&mut self) {
        match std::mem::replace(
            &mut self.swipe_gesture,
            crate::state::SwipeGestureState::Idle,
        ) {
            crate::state::SwipeGestureState::Expose { .. } => {
                // `show_all` still says which side the gesture started from;
                // a strong fling back that way settles it there.
                let back = if self.workspaces.get_show_all() {
                    1.0
                } else {
                    -1.0
                };
                self.workspaces.expose_end_with_velocity(back * 100.0);
            }
            crate::state::SwipeGestureState::WorkspaceSwitching { output_name, .. } => {
                self.workspaces.workspace_swipe_end(&output_name, 0.0);
            }
            _ => {}
        }
        self.gesture_pinch_end();
    }

    /// End the pinch: let show desktop settle where it is heading.
    pub fn gesture_pinch_end(&mut self) {
        if self.is_pinching {
            self.workspaces.expose_show_desktop(0.0, true);
            self.is_pinching = false;
        }
    }
}
