//! How loud a node is right now, for a level meter.
//!
//! A connection asked with
//! [`Connection::watch_levels`](crate::Connection::watch_levels) opens a
//! capture stream on each node named and reports its level as
//! [`Event::Level`], about 30 times a second while
//! there is sound and once when it falls silent. A capture stream keeps its
//! node running, so a meter is open only while it is shown.
//!
//! A meter follows its node by name: it opens when the node appears and
//! closes when it goes, so a node made again, such as an effect whose
//! settings changed, is metered again.
//!
//! The streams carry `stream.monitor`, which marks them as meters: they
//! are not app streams, so nobody counts them as an app recording.

// Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use pipewire as pw;
use pw::spa;

use crate::model::Event;

/// How often a level is reported while it moves: enough for a meter to
/// look live, few enough to leave the window idle between frames.
const REPORTS_PER_SECOND: u32 = 30;
/// How fast a shown level falls once the sound stops, in dB a second, so a
/// peak stays readable for a moment.
const FALL_DB_PER_SECOND: f32 = 30.0;
/// A level below this is silence: about -80 dBFS.
const SILENCE: f32 = 1e-4;
/// The `node.name` every meter's stream has.
pub(crate) const METER_NODE: &str = "otto-mixer.level-meter";

/// The meters open on one connection, by the node they listen to.
#[derive(Default)]
pub(crate) struct Meters {
    /// The nodes asked for, by `node.name`, whether present or not.
    wanted: Vec<String>,
    open: HashMap<String, Meter>,
}

impl Meters {
    /// Meter exactly the nodes in `nodes`, by `node.name`: those `present`
    /// says exist now, and the rest as they appear. A meter closed reports
    /// silence, so nothing shows a stale level.
    pub(crate) fn sync(
        &mut self,
        core: &pw::core::CoreRc,
        nodes: &[String],
        present: impl Fn(&str) -> bool,
        emit: &Rc<dyn Fn(Event)>,
    ) {
        self.wanted = nodes.to_vec();
        self.open.retain(|node, _| {
            let keep = nodes.contains(node);
            if !keep {
                emit(Event::Level {
                    node: node.clone(),
                    peak: 0.0,
                });
            }
            keep
        });
        for node in nodes {
            if !self.open.contains_key(node) && present(node) {
                self.open_on(core, node, emit);
            }
        }
    }

    /// A node named `node` appeared: meter it if it is wanted, in place of
    /// any meter on a node of that name that went before.
    pub(crate) fn appeared(
        &mut self,
        core: &pw::core::CoreRc,
        node: &str,
        emit: &Rc<dyn Fn(Event)>,
    ) {
        if self.wanted.iter().any(|n| n == node) {
            self.open_on(core, node, emit);
        }
    }

    /// The last node named `node` went: close its meter, reporting silence.
    pub(crate) fn gone(&mut self, node: &str, emit: &Rc<dyn Fn(Event)>) {
        if self.open.remove(node).is_some() {
            emit(Event::Level {
                node: node.to_string(),
                peak: 0.0,
            });
        }
    }

    fn open_on(&mut self, core: &pw::core::CoreRc, node: &str, emit: &Rc<dyn Fn(Event)>) {
        match Meter::open(core, node, emit) {
            Ok(meter) => {
                self.open.insert(node.to_string(), meter);
            }
            Err(error) => tracing::debug!(%error, node, "opening a level meter failed"),
        }
    }

    /// Close every meter: the connection is going.
    pub(crate) fn clear(&mut self) {
        self.wanted.clear();
        self.open.clear();
    }
}

/// One capture stream and its listener; dropping it closes the stream.
struct Meter {
    // The listener goes before the stream it listens to.
    _listener: pw::stream::StreamListener<Reading>,
    _stream: pw::stream::StreamRc,
}

impl Meter {
    fn open(
        core: &pw::core::CoreRc,
        node: &str,
        emit: &Rc<dyn Fn(Event)>,
    ) -> Result<Self, pw::Error> {
        let mut props = pw::properties::PropertiesBox::new();
        props.insert(*pw::keys::MEDIA_TYPE, "Audio");
        props.insert(*pw::keys::MEDIA_CATEGORY, "Capture");
        props.insert(*pw::keys::NODE_NAME, METER_NODE);
        props.insert(*pw::keys::MEDIA_NAME, "Level meter");
        props.insert("target.object", node);
        props.insert("stream.monitor", "true");
        // When the node goes, the session manager would otherwise move the
        // meter to the default input and show the wrong level.
        props.insert(*pw::keys::NODE_DONT_RECONNECT, "true");
        props.insert("node.dont-fallback", "true");
        let stream = pw::stream::StreamRc::new(core.clone(), METER_NODE, props)?;

        let reading = Reading {
            node: node.to_string(),
            ballistics: Ballistics::default(),
            emit: Rc::downgrade(emit),
        };
        let listener = stream
            .add_local_listener_with_user_data(reading)
            .process(|stream, reading| {
                let Some(mut buffer) = stream.dequeue_buffer() else {
                    return;
                };
                let Some(data) = buffer.datas_mut().first_mut() else {
                    return;
                };
                let chunk = data.chunk();
                let (start, size) = (chunk.offset() as usize, chunk.size() as usize);
                let Some(bytes) = data.data() else { return };
                let end = start.saturating_add(size).min(bytes.len());
                let peak = peak_of(bytes.get(start..end).unwrap_or_default());
                if let Some(level) = reading.ballistics.step(peak, Instant::now()) {
                    if let Some(emit) = reading.emit.upgrade() {
                        emit(Event::Level {
                            node: reading.node.clone(),
                            peak: level,
                        });
                    }
                }
            })
            .register()?;

        let mut info = spa::param::audio::AudioInfoRaw::new();
        info.set_format(spa::param::audio::AudioFormat::F32LE);
        let format = spa::pod::Object {
            type_: spa::utils::SpaTypes::ObjectParamFormat.as_raw(),
            id: spa::param::ParamType::EnumFormat.as_raw(),
            properties: info.into(),
        };
        let bytes = spa::pod::serialize::PodSerializer::serialize(
            std::io::Cursor::new(Vec::new()),
            &spa::pod::Value::Object(format),
        )
        .map_err(|_| pw::Error::CreationFailed)?
        .0
        .into_inner();
        let pod = spa::pod::Pod::from_bytes(&bytes).ok_or(pw::Error::CreationFailed)?;
        // Not RT_PROCESS: the buffers arrive on the connection's thread,
        // where reporting an event is safe.
        stream.connect(
            spa::utils::Direction::Input,
            None,
            pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS,
            &mut [pod],
        )?;
        Ok(Self {
            _listener: listener,
            _stream: stream,
        })
    }
}

/// What a meter's listener keeps.
struct Reading {
    node: String,
    ballistics: Ballistics,
    emit: Weak<dyn Fn(Event)>,
}

/// The loudest sample in `bytes`, little-endian `f32`s of every channel,
/// as 0.0 to 1.0 and above for a signal over full scale.
fn peak_of(bytes: &[u8]) -> f32 {
    bytes
        .chunks_exact(4)
        .map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]).abs())
        .filter(|s| s.is_finite())
        .fold(0.0, f32::max)
}

/// Turns buffer peaks into the level a meter shows: the loudest peak since
/// the last report, or the last level falling at [`FALL_DB_PER_SECOND`],
/// whichever is higher.
#[derive(Debug, Default)]
struct Ballistics {
    /// The loudest peak since the last report.
    held: f32,
    /// The level last reported, and when.
    shown: f32,
    at: Option<Instant>,
}

impl Ballistics {
    /// Take one buffer's peak at `now`; the level to report, when one is due.
    fn step(&mut self, peak: f32, now: Instant) -> Option<f32> {
        self.held = self.held.max(peak);
        let interval = Duration::from_secs(1) / REPORTS_PER_SECOND;
        let elapsed = match self.at {
            Some(at) if now.duration_since(at) < interval => return None,
            Some(at) => now.duration_since(at),
            None => interval,
        };
        let fall = 10f32.powf(-FALL_DB_PER_SECOND * elapsed.as_secs_f32() / 20.0);
        let mut level = self.held.max(self.shown * fall);
        if level < SILENCE {
            level = 0.0;
        }
        self.held = 0.0;
        self.at = Some(now);
        // Silence after silence says nothing new.
        let quiet = level == 0.0 && self.shown == 0.0;
        self.shown = level;
        (!quiet).then_some(level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(values: &[f32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    #[test]
    fn the_peak_is_the_loudest_sample_either_way() {
        assert_eq!(peak_of(&samples(&[0.1, -0.5, 0.3])), 0.5);
        assert_eq!(peak_of(&[]), 0.0);
    }

    #[test]
    fn a_level_is_reported_at_most_every_interval() {
        let start = Instant::now();
        let mut b = Ballistics::default();
        assert_eq!(b.step(0.5, start), Some(0.5));
        // Too soon: held, not reported.
        assert_eq!(b.step(0.8, start + Duration::from_millis(5)), None);
        assert_eq!(b.step(0.1, start + Duration::from_millis(40)), Some(0.8));
    }

    #[test]
    fn a_level_falls_back_and_silence_is_said_once() {
        let start = Instant::now();
        let mut b = Ballistics::default();
        b.step(1.0, start);
        let after = b.step(0.0, start + Duration::from_secs(1)).unwrap();
        // 30 dB down a second later.
        assert!((after - 10f32.powf(-1.5)).abs() < 1e-3);
        assert_eq!(b.step(0.0, start + Duration::from_secs(10)), Some(0.0));
        assert_eq!(b.step(0.0, start + Duration::from_secs(11)), None);
    }
}
