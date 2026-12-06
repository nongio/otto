//! What the indicator and the menu do: volumes, mutes, defaults, effect
//! switches, moving an app, and what a chosen row launches.

use super::*;

fn connection() -> Option<&'static Connection> {
    CONNECTION.get()
}

/// Set node `id`'s volume, remembering it until the graph catches up.
fn set_volume(id: u32, volume: f32) {
    let volume = volume.clamp(0.0, 1.0);
    *PENDING.lock().unwrap() = Some((id, volume, Instant::now()));
    if let Some(connection) = connection() {
        connection.set_volume(id, volume);
    }
}

/// The volume a new step starts from: the one just asked for while the
/// graph may still report the old one.
fn current_volume(device: &Device) -> f32 {
    match *PENDING.lock().unwrap() {
        Some((id, volume, at)) if id == device.id && at.elapsed() < PENDING_FOR => volume,
        _ => device.volume,
    }
}

/// Scroll over the indicator: `value120` from a wheel, else `absolute`
/// travel. Up is louder.
pub fn scroll(value120: i32, absolute: f64) {
    let steps = WHEEL.lock().unwrap().add(value120, absolute);
    if steps == 0 {
        return;
    }
    let Some(output) = snapshot().output else {
        return;
    };
    let from = current_volume(&output);
    // Back on the 5 % grid, so a volume of 43 % steps to 45 % and 40 %.
    let to = ((from - steps as f32 * STEP) / STEP).round() * STEP;
    set_volume(output.id, to);
}

/// Mute the default output, or unmute it.
pub fn toggle_mute() {
    if let (Some(output), Some(connection)) = (snapshot().output, connection()) {
        connection.set_mute(output.id, !output.muted);
    }
}

/// A slider in the menu changed.
pub fn slider_changed(action_id: &str, change: SliderChange) {
    let snapshot = snapshot();
    let nodes: Vec<u32> = match action_id {
        "output" => snapshot.output.map(|d| vec![d.id]).unwrap_or_default(),
        "input" => snapshot.input.map(|d| vec![d.id]).unwrap_or_default(),
        _ => match action_id.strip_prefix("app:") {
            Some(name) => snapshot
                .apps
                .into_iter()
                .find(|a| a.name == name)
                .map(|a| a.nodes)
                .unwrap_or_default(),
            None => Vec::new(),
        },
    };
    let Some(connection) = connection() else {
        return;
    };
    for id in nodes {
        match change {
            SliderChange::Value(volume) => set_volume(id, volume),
            // The toggle is lit while sound passes.
            SliderChange::Toggled(on) => connection.set_mute(id, !on),
        }
    }
}

/// What a chosen row asks the bar to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// The Mixer app, through [`audio_app`].
    Mixer,
    /// Settings on its Dictation pane.
    DictationSettings,
}

/// A row of the menu was chosen. Returns what the caller opens, if
/// anything; everything else is done here.
pub fn activate(action_id: &str) -> Option<Launch> {
    match action_id {
        "mixer" => return Some(Launch::Mixer),
        recording::STOP_DICTATION => {
            recording::stop_dictation();
            return None;
        }
        recording::DICTATION_SETTINGS => return Some(Launch::DictationSettings),
        _ => {}
    }
    if let Some(id) = action_id.strip_prefix(EFFECT_SWITCH) {
        toggle_effect(id);
        return None;
    }
    if let Some(rest) = action_id.strip_prefix(APP_OUTPUT) {
        if let Some((app, output)) = rest.split_once(FIELD) {
            let target = (!output.is_empty()).then_some(output);
            move_app(app, target);
        }
        return None;
    }
    let (endpoint, name) = if let Some(name) = action_id.strip_prefix("output:") {
        (Endpoint::Output, name)
    } else {
        (Endpoint::Input, action_id.strip_prefix("input:")?)
    };
    if let Some(connection) = connection() {
        connection.set_default(endpoint, name);
    }
    None
}

/// Turn the effect `id` on or off in the routing file, which the Mixer's
/// service follows, and show the switch moved at once.
fn toggle_effect(id: &str) {
    let mut routing = match Routing::load() {
        Ok(routing) => routing,
        Err(e) => {
            tracing::warn!("sound menu: {e}");
            return;
        }
    };
    let on = routing.effect(id).is_some_and(|e| !e.enabled);
    if !routing.set_effect_enabled(id, on) {
        return;
    }
    if let Err(e) = routing.save() {
        tracing::warn!("sound menu: {e}");
        return;
    }
    let graph = GRAPH.lock().unwrap();
    let next = Snapshot::of(&graph, &self::routing());
    drop(graph);
    publish(next);
}

/// Move every stream of `app` to the output called `target`, or back to
/// following the default with `None`.
fn move_app(app: &str, target: Option<&str>) {
    let Some(nodes) = snapshot()
        .apps
        .into_iter()
        .find(|a| a.name == app)
        .map(|a| a.nodes)
    else {
        return;
    };
    // The session manager links each stream anew; the `target.object` it
    // is set by comes back as an event and moves the check.
    if let Some(connection) = connection() {
        for id in nodes {
            connection.set_target(id, target);
        }
    }
}

/// The program "Open Mixer…" runs, and the arguments that open it on its
/// Mixer section.
pub fn audio_app() -> (&'static str, &'static [&'static str]) {
    (AUDIO_APP, &[])
}
