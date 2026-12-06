//! The sound menu's tests, on a graph made of events.

use super::glyph::waves;
use super::*;
use otto_audio_graph::{NodeState, Volume};

fn node(id: u32, props: &[(&str, &str)]) -> Event {
    Event::Node(Node {
        id,
        props: props
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        state: NodeState::Running,
    })
}

fn volume(id: u32, linear: f32, mute: bool) -> Event {
    Event::Volume {
        node: id,
        volume: Volume {
            channels: vec![otto_audio_graph::to_cubic(linear); 2],
            mute,
        },
    }
}

/// Speakers (default) and a virtual mix out, one microphone in, and two
/// apps, one with two streams.
fn graph() -> Graph {
    let mut graph = Graph::new();
    graph.apply(Event::Connected);
    let events = [
        node(
            1,
            &[
                ("media.class", "Audio/Sink"),
                ("node.name", "speakers"),
                ("node.description", "Built-in Speakers"),
                ("device.id", "40"),
            ],
        ),
        node(
            2,
            &[
                ("media.class", "Audio/Sink"),
                ("node.name", "mix"),
                ("node.description", "Stream mix"),
            ],
        ),
        node(
            3,
            &[
                ("media.class", "Audio/Source"),
                ("node.name", "mic"),
                ("node.description", "Scarlett 2i2"),
                ("device.id", "41"),
                ("device.bus", "usb"),
            ],
        ),
        node(
            10,
            &[
                ("media.class", "Stream/Output/Audio"),
                ("application.name", "Firefox"),
            ],
        ),
        node(
            11,
            &[
                ("media.class", "Stream/Output/Audio"),
                ("application.name", "Firefox"),
            ],
        ),
        node(
            12,
            &[
                ("media.class", "Stream/Output/Audio"),
                ("application.name", "Spotify"),
            ],
        ),
        volume(1, 0.7, false),
        volume(2, 1.0, false),
        volume(3, 0.55, true),
        volume(10, 0.65, false),
        volume(11, 0.65, false),
        volume(12, 0.8, false),
        Event::Default {
            endpoint: Endpoint::Output,
            name: Some("speakers".into()),
        },
        Event::Default {
            endpoint: Endpoint::Input,
            name: Some("mic".into()),
        },
        Event::Synced,
    ];
    for event in events {
        graph.apply(event);
    }
    graph
}

fn labels(items: &[KitMenuItem]) -> Vec<String> {
    items
        .iter()
        .map(|i| {
            if i.slider_data().is_some() {
                format!("[{}]", i.label().unwrap_or_default())
            } else {
                i.label().unwrap_or("—").to_string()
            }
        })
        .collect()
}

#[test]
fn the_menu_reads_output_input_apps_then_audio() {
    let snapshot = Snapshot::of(&graph(), &Routing::default());
    let items = menu_items(&snapshot);
    let expected = vec![
        otto_kit::t!("bar-sound-output").to_string(),
        format!("[{}]", otto_kit::t!("bar-sound-output-volume")),
        "Built-in Speakers".to_string(),
        "Stream mix".to_string(),
        "—".to_string(),
        otto_kit::t!("bar-sound-input").to_string(),
        format!("[{}]", otto_kit::t!("bar-sound-input-volume")),
        "Scarlett 2i2".to_string(),
        "—".to_string(),
        otto_kit::t!("bar-sound-apps").to_string(),
        format!(
            "[{}]",
            otto_kit::t_owned!("bar-sound-app-volume", app = "Firefox")
        ),
        format!(
            "[{}]",
            otto_kit::t_owned!("bar-sound-app-volume", app = "Spotify")
        ),
        "—".to_string(),
        otto_kit::t!("bar-sound-open-mixer").to_string(),
    ];
    assert_eq!(labels(&items), expected);
}

#[test]
fn the_default_is_ticked_and_each_device_says_what_it_is() {
    let items = menu_items(&Snapshot::of(&graph(), &Routing::default()));
    let speakers = items
        .iter()
        .find(|i| i.label() == Some("Built-in Speakers"))
        .expect("the speakers");
    assert_eq!(speakers.checked, Some(true));
    assert_eq!(speakers.action_id(), Some("output:speakers"));
    assert_eq!(
        speakers.shortcut(),
        Some(otto_kit::t!("bar-sound-kind-built-in"))
    );
    let mix = items
        .iter()
        .find(|i| i.label() == Some("Stream mix"))
        .expect("the mix");
    assert_eq!(mix.checked, Some(false));
    assert_eq!(mix.shortcut(), Some(otto_kit::t!("bar-sound-kind-virtual")));
    let mic = items
        .iter()
        .find(|i| i.label() == Some("Scarlett 2i2"))
        .expect("the mic");
    assert_eq!(mic.shortcut(), Some(otto_kit::t!("bar-sound-kind-usb")));
}

#[test]
fn sliders_carry_the_volume_and_a_lit_toggle_while_sound_passes() {
    let items = menu_items(&Snapshot::of(&graph(), &Routing::default()));
    let slider = |id: &str| {
        items
            .iter()
            .find_map(|i| i.slider_data().filter(|s| s.action_id == id))
            .cloned()
            .expect("a slider")
    };
    let output = slider("output");
    assert!((output.value - 0.7).abs() < 1e-4);
    assert_eq!(output.toggle.map(|t| t.on), Some(true));
    let input = slider("input");
    assert_eq!(input.toggle.map(|t| t.on), Some(false));
    let firefox = slider("app:Firefox");
    assert_eq!(firefox.label.as_deref(), Some("Firefox"));
}

/// The picker of `app`'s slider row in `items`.
fn picker<'a>(
    items: &'a [KitMenuItem],
    app: &str,
) -> &'a otto_kit::components::menu_item::SliderPicker {
    items
        .iter()
        .find_map(|i| {
            i.slider_data()
                .filter(|s| s.action_id == format!("app:{app}"))
                .and_then(|s| s.picker.as_ref())
        })
        .expect("a picker")
}

/// The label of the checked row of `picker`'s list.
fn checked(picker: &otto_kit::components::menu_item::SliderPicker) -> Vec<&str> {
    picker
        .items
        .iter()
        .filter(|i| i.checked == Some(true))
        .filter_map(KitMenuItem::label)
        .collect()
}

#[test]
fn an_app_following_the_default_says_default_and_lists_every_output() {
    let items = menu_items(&Snapshot::of(&graph(), &Routing::default()));
    let firefox = picker(&items, "Firefox");
    assert_eq!(firefox.label, otto_kit::t!("bar-sound-app-output-default"));
    let rows: Vec<&str> = firefox
        .items
        .iter()
        .map(|i| i.label().unwrap_or("—"))
        .collect();
    assert_eq!(
        rows,
        vec![
            otto_kit::t!("bar-sound-app-follow-default"),
            "—",
            "Built-in Speakers",
            "Stream mix",
        ]
    );
    assert_eq!(
        checked(firefox),
        vec![otto_kit::t!("bar-sound-app-follow-default")]
    );
    assert_eq!(
        firefox.items[2].action_id(),
        Some("app-output\u{1f}Firefox\u{1f}speakers")
    );
}

#[test]
fn an_app_moved_elsewhere_shows_that_output_and_ticks_it() {
    let mut graph = graph();
    // Moved elsewhere, by the Mixer app or another mixer.
    graph.apply(Event::Target {
        stream: 10,
        target: Some("mix".into()),
    });
    graph.apply(Event::Target {
        stream: 12,
        target: Some("speakers".into()),
    });
    let items = menu_items(&Snapshot::of(&graph, &Routing::default()));
    let firefox = picker(&items, "Firefox");
    assert_eq!(firefox.label, "Stream mix");
    assert_eq!(checked(firefox), vec!["Stream mix"]);
    // Held on the default output is not the same as following it.
    let spotify = picker(&items, "Spotify");
    assert_eq!(spotify.label, "Built-in Speakers");
    assert_eq!(checked(spotify), vec!["Built-in Speakers"]);

    // Following the default again.
    graph.apply(Event::Target {
        stream: 10,
        target: None,
    });
    let items = menu_items(&Snapshot::of(&graph, &Routing::default()));
    assert_eq!(
        picker(&items, "Firefox").label,
        otto_kit::t!("bar-sound-app-output-default")
    );
}

#[test]
fn with_nothing_to_show_the_menu_still_opens_the_app() {
    let items = menu_items(&Snapshot::default());
    assert_eq!(labels(&items), vec![otto_kit::t!("bar-sound-open-mixer")]);
}

#[test]
fn the_glyph_lights_a_wave_per_third_and_none_when_muted() {
    assert_eq!(waves(0.0, false), 0);
    assert_eq!(waves(0.2, false), 1);
    assert_eq!(waves(0.5, false), 2);
    assert_eq!(waves(0.9, false), 3);
    assert_eq!(waves(0.9, true), 0);
}

#[test]
fn choosing_a_device_names_it_and_the_mixer_launches() {
    assert_eq!(activate("mixer"), Some(Launch::Mixer));
    assert_eq!(activate("output:speakers"), None);
    assert_eq!(activate("nonsense"), None);
    // With no connection and no such app, a picker row does nothing.
    assert_eq!(activate("app-output\u{1f}Nobody\u{1f}speakers"), None);
    assert_eq!(
        activate(recording::DICTATION_SETTINGS),
        Some(Launch::DictationSettings)
    );
}

#[test]
fn an_effect_is_a_switch_under_its_device_and_never_a_device() {
    let mut graph = graph();
    let mut routing = Routing::default();
    let id = routing.add_effect(
        "Noise suppression",
        otto_audio_graph::EffectKind::NoiseSuppression,
        EffectSide::Input,
        "mic",
    );
    let effect_node = routing.effect(&id).unwrap().node_name();
    graph.apply(node(
        4,
        &[
            ("media.class", "Audio/Source"),
            ("node.name", effect_node.as_str()),
            ("node.description", "Noise suppression"),
        ],
    ));
    graph.apply(volume(4, 1.0, false));
    // The effect became the default input.
    graph.apply(Event::Default {
        endpoint: Endpoint::Input,
        name: Some(effect_node.clone()),
    });
    let snapshot = Snapshot::of(&graph, &routing);
    assert_eq!(snapshot.input.as_ref().map(|d| d.id), Some(3));
    let items = menu_items(&snapshot);
    let rows = labels(&items);
    let mic = rows
        .iter()
        .position(|l| l == "Scarlett 2i2")
        .expect("the mic");
    assert_eq!(rows[mic + 1], "Noise suppression");
    assert_eq!(rows.iter().filter(|l| *l == "Noise suppression").count(), 1);
    assert_eq!(items[mic].checked, Some(true));
    assert_eq!(items[mic + 1].switch, Some(true));
    assert_eq!(
        items[mic + 1].action_id(),
        Some(format!("effect\u{1f}{id}").as_str())
    );

    // Off, it stays a switch, off.
    routing.set_effect_enabled(&id, false);
    let items = menu_items(&Snapshot::of(&graph, &routing));
    assert_eq!(items[mic + 1].switch, Some(false));
}

/// The test graph with `apps` recording from the microphone, each a
/// running stream with these properties, linked from it.
fn recording(apps: &[&[(&str, &str)]]) -> Graph {
    let mut graph = graph();
    for (i, props) in apps.iter().enumerate() {
        let id = 20 + i as u32;
        let mut all = vec![("media.class", "Stream/Input/Audio")];
        all.extend_from_slice(props);
        graph.apply(node(id, &all));
        graph.apply(Event::Link(otto_audio_graph::Link {
            id: 100 + id,
            output_node: 3,
            output_port: 300,
            input_node: id,
            input_port: 400 + id,
            client: None,
        }));
    }
    graph
}

#[test]
fn an_app_recording_opens_the_menu_on_it_and_names_it_aloud() {
    let firefox: &[(&str, &str)] = &[
        ("application.name", "Firefox"),
        ("application.icon-name", "firefox"),
    ];
    let snapshot = Snapshot::of(&recording(&[firefox, firefox]), &Routing::default());
    let items = menu_items(&snapshot);
    assert_eq!(
        labels(&items)[..4],
        [
            otto_kit::t!("bar-sound-recording").to_string(),
            "Firefox".to_string(),
            "—".to_string(),
            otto_kit::t!("bar-sound-output").to_string(),
        ]
    );
    assert_eq!(items[1].action_id(), Some("mixer"));
    assert_eq!(
        recording::label(&snapshot.recorders),
        Some(otto_kit::t_owned!(
            "bar-sound-label-recording",
            apps = "Firefox"
        ))
    );
}

#[test]
fn dictation_can_be_stopped_from_its_row() {
    let dictation: &[(&str, &str)] = &[
        ("application.name", "Otto Dictation"),
        ("application.process.binary", "otto-stt"),
    ];
    let zoom: &[(&str, &str)] = &[("application.name", "Zoom")];
    let snapshot = Snapshot::of(&recording(&[dictation, zoom]), &Routing::default());
    let items = menu_items(&snapshot);
    assert_eq!(
        labels(&items)[..5],
        [
            otto_kit::t!("bar-sound-recording").to_string(),
            "Otto Dictation".to_string(),
            otto_kit::t!("bar-sound-recording-stop-dictation").to_string(),
            otto_kit::t!("bar-sound-recording-dictation-settings").to_string(),
            "Zoom".to_string(),
        ]
    );
    assert_eq!(items[2].action_id(), Some(recording::STOP_DICTATION));
    assert_eq!(
        recording::label(&snapshot.recorders),
        Some(otto_kit::t_owned!(
            "bar-sound-label-recording",
            apps = "Otto Dictation, Zoom"
        ))
    );
}

#[test]
fn nothing_recording_leaves_the_menu_as_it_was() {
    let snapshot = Snapshot::of(&graph(), &Routing::default());
    assert!(snapshot.recorders.is_empty());
    assert_eq!(recording::label(&snapshot.recorders), None);
}
