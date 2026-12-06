//! Who is recording from a microphone now, for an indicator.
//!
//! [`Graph::recorders`] is what a recording indicator shows: every app with
//! a running capture stream that takes sound from a source (a microphone, a
//! virtual input, an input effect or a duplex device's capture side), one
//! entry per app however many streams it has open.
//!
//! A link is read down to the port it comes from, so a recording of an
//! output's monitor never counts, even from a duplex node that has both.
//! Level meters (`stream.monitor`, which peak detectors such as Otto's own
//! meters and pavucontrol's carry), filters' and loopbacks' own streams and
//! otto-bar's streams are left out.
//!
//! Everything here comes from properties a client sets on its own streams.
//! It tells apps that say who they are apart; it is no guard against a
//! program that hides itself.

// Rust guideline compliant 2026-02-21

use crate::levels::METER_NODE;
use crate::mixer::Endpoint;
use crate::model::{Graph, Link, Node};

/// otto-bar's program name. The bar follows the graph and shows the
/// indicator, so a stream of its own is never one to show.
const BAR_BINARY: &str = "otto-bar";

/// One app recording from a microphone now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorder {
    /// The app's name: `application.name`, else its program, else the
    /// stream's own name.
    pub app: String,
    /// `application.process.binary`, which tells two apps of the same name
    /// apart and names an icon when the app gives none.
    pub binary: Option<String>,
    /// `application.icon-name`, from the first of its streams that says.
    pub icon: Option<String>,
    /// Its recording streams, by node id, in id order.
    pub streams: Vec<u32>,
    /// The sources it records from, by node id, in id order.
    pub sources: Vec<u32>,
}

impl Graph {
    /// The apps recording from a microphone now, in the order their first
    /// stream appeared.
    ///
    /// A stream counts while it is running and linked from a source's
    /// capture port. Streams with the same app name and program are one
    /// app, so a browser recording in two tabs is listed once.
    #[must_use]
    pub fn recorders(&self) -> Vec<Recorder> {
        let mut recorders: Vec<Recorder> = Vec::new();
        for stream in self.streams(Endpoint::Input) {
            if !stream.running || self.node(stream.id).is_none_or(is_own_probe) {
                continue;
            }
            let sources = self.microphones_of(stream.id);
            if sources.is_empty() {
                continue;
            }
            let same = recorders
                .iter_mut()
                .find(|r| r.app == stream.app && r.binary == stream.binary);
            match same {
                Some(recorder) => {
                    recorder.streams.push(stream.id);
                    recorder.sources.extend(sources);
                    recorder.sources.sort_unstable();
                    recorder.sources.dedup();
                    if recorder.icon.is_none() {
                        recorder.icon = stream.icon;
                    }
                }
                None => recorders.push(Recorder {
                    app: stream.app,
                    binary: stream.binary,
                    icon: stream.icon,
                    streams: vec![stream.id],
                    sources,
                }),
            }
        }
        recorders
    }

    /// Whether any app records from a microphone now.
    #[must_use]
    pub fn is_recording(&self) -> bool {
        !self.recorders().is_empty()
    }

    /// The sources stream `stream` records from, by node id.
    fn microphones_of(&self, stream: u32) -> Vec<u32> {
        let mut sources: Vec<u32> = self
            .links()
            .filter(|link| link.input_node == stream && self.is_capture_link(link))
            .map(|link| link.output_node)
            .collect();
        sources.sort_unstable();
        sources.dedup();
        sources
    }

    /// Whether `link` comes from a source's capture port rather than from a
    /// sink's monitor.
    ///
    /// A port not reported yet counts: the indicator may then show a moment
    /// before the port arrives, which is better than missing a recording.
    fn is_capture_link(&self, link: &Link) -> bool {
        let Some(source) = self.node(link.output_node) else {
            return false;
        };
        let class = source.media_class();
        let captures = class.starts_with("Audio/Source") || class == "Audio/Duplex";
        captures && self.port(link.output_port).is_none_or(|port| !port.monitor)
    }
}

/// Whether `node` is a stream Otto itself opens to watch sound rather than
/// record it: a level meter, or anything of otto-bar's.
fn is_own_probe(node: &Node) -> bool {
    node.name() == METER_NODE || node.prop("application.process.binary") == Some(BAR_BINARY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Direction, Event, NodeState, Port};

    fn node(id: u32, state: NodeState, props: &[(&str, &str)]) -> Event {
        Event::Node(Node {
            id,
            props: props
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect(),
            state,
        })
    }

    fn stream(id: u32, props: &[(&str, &str)]) -> Event {
        let mut all = vec![("media.class", "Stream/Input/Audio")];
        all.extend_from_slice(props);
        node(id, NodeState::Running, &all)
    }

    fn port(id: u32, node: u32, monitor: bool) -> Event {
        Event::Port(Port {
            id,
            node,
            direction: Some(Direction::Output),
            monitor,
            ..Port::default()
        })
    }

    /// A link from port `from` of node `source` into node `stream`.
    fn link(id: u32, source: u32, from: u32, stream: u32) -> Event {
        Event::Link(Link {
            id,
            output_node: source,
            output_port: from,
            input_node: stream,
            input_port: id * 10,
            client: None,
        })
    }

    /// A microphone (1, capture port 10), speakers (2, monitor port 20) and
    /// a duplex interface (3, capture port 30 and monitor port 31).
    fn devices() -> Graph {
        let mut graph = Graph::new();
        graph.apply(Event::Connected);
        let mic = [("media.class", "Audio/Source"), ("node.name", "mic")];
        let speakers = [("media.class", "Audio/Sink"), ("node.name", "speakers")];
        let duplex = [("media.class", "Audio/Duplex"), ("node.name", "pro")];
        graph.apply(node(1, NodeState::Running, &mic));
        graph.apply(node(2, NodeState::Running, &speakers));
        graph.apply(node(3, NodeState::Running, &duplex));
        graph.apply(port(10, 1, false));
        graph.apply(port(20, 2, true));
        graph.apply(port(30, 3, false));
        graph.apply(port(31, 3, true));
        graph
    }

    fn apps(graph: &Graph) -> Vec<String> {
        graph.recorders().into_iter().map(|r| r.app).collect()
    }

    #[test]
    fn nothing_records_from_a_quiet_graph() {
        let graph = devices();
        assert!(graph.recorders().is_empty());
        assert!(!graph.is_recording());
    }

    #[test]
    fn an_app_recording_the_microphone_is_listed_once_with_its_details() {
        let mut graph = devices();
        let firefox = [
            ("application.name", "Firefox"),
            ("application.process.binary", "firefox"),
        ];
        graph.apply(stream(100, &firefox));
        let mut second = firefox.to_vec();
        second.push(("application.icon-name", "firefox"));
        graph.apply(stream(101, &second));
        graph.apply(link(200, 1, 10, 100));
        graph.apply(link(201, 1, 10, 101));
        assert_eq!(
            graph.recorders(),
            vec![Recorder {
                app: "Firefox".into(),
                binary: Some("firefox".into()),
                icon: Some("firefox".into()),
                streams: vec![100, 101],
                sources: vec![1],
            }]
        );
        assert!(graph.is_recording());
    }

    #[test]
    fn two_apps_of_one_name_but_different_programs_stay_apart() {
        let mut graph = devices();
        graph.apply(stream(
            100,
            &[
                ("application.name", "Recorder"),
                ("application.process.binary", "a"),
            ],
        ));
        graph.apply(stream(
            101,
            &[
                ("application.name", "Recorder"),
                ("application.process.binary", "b"),
            ],
        ));
        graph.apply(link(200, 1, 10, 100));
        graph.apply(link(201, 1, 10, 101));
        assert_eq!(graph.recorders().len(), 2);
    }

    #[test]
    fn a_recording_of_an_output_is_not_a_microphone() {
        let mut graph = devices();
        graph.apply(stream(100, &[("application.name", "OBS")]));
        graph.apply(stream(101, &[("application.name", "Ardour")]));
        graph.apply(link(200, 2, 20, 100));
        graph.apply(link(201, 3, 31, 101));
        assert!(apps(&graph).is_empty());
    }

    #[test]
    fn a_duplex_device_capture_side_and_a_virtual_input_count() {
        let mut graph = devices();
        let virtual_mic = [
            ("media.class", "Audio/Source/Virtual"),
            ("node.name", "otto-virtual.v"),
        ];
        graph.apply(node(4, NodeState::Running, &virtual_mic));
        graph.apply(stream(100, &[("application.name", "Ardour")]));
        graph.apply(stream(101, &[("application.name", "Discord")]));
        graph.apply(link(200, 3, 30, 100));
        // Port 40 is not reported yet: it counts.
        graph.apply(link(201, 4, 40, 101));
        assert_eq!(apps(&graph), vec!["Ardour", "Discord"]);
    }

    #[test]
    fn meters_peak_detectors_the_bar_and_filters_are_left_out() {
        let mut graph = devices();
        graph.apply(stream(
            100,
            &[("node.name", METER_NODE), ("stream.monitor", "true")],
        ));
        graph.apply(stream(
            101,
            &[
                ("application.name", "pavucontrol"),
                ("stream.monitor", "true"),
            ],
        ));
        graph.apply(stream(102, &[("application.process.binary", BAR_BINARY)]));
        graph.apply(stream(
            103,
            &[
                ("node.name", "otto-effect.voice.rec"),
                ("node.link-group", "fc"),
            ],
        ));
        for id in 100..=103 {
            graph.apply(link(id + 100, 1, 10, id));
        }
        assert!(apps(&graph).is_empty());
    }

    #[test]
    fn a_paused_or_unlinked_stream_is_not_recording() {
        let mut graph = devices();
        let paused = [
            ("media.class", "Stream/Input/Audio"),
            ("application.name", "Zoom"),
        ];
        graph.apply(node(100, NodeState::Idle, &paused));
        graph.apply(link(200, 1, 10, 100));
        graph.apply(stream(101, &[("application.name", "Waiting")]));
        assert!(apps(&graph).is_empty());

        graph.apply(node(100, NodeState::Running, &paused));
        assert_eq!(apps(&graph), vec!["Zoom"]);
        graph.apply(Event::Removed(200));
        assert!(apps(&graph).is_empty());
    }
}
