# Audio Routing

**Status:** draft
**Related specs:** [settings-app.md](./settings-app.md) (the Sound pane),
[dynamic-island.md](./dynamic-island.md) (the music island),
[portal-access-dialog.md](./portal-access-dialog.md) (microphone and camera use)

## Summary

`otto-mixer` is a standalone app for the sound on the computer, organised
around what people come to do: see and set where each app plays and how
loud (Mixer), make a device sound right (Devices), and find out what is
wrong (Status). Under an Advanced heading it keeps the sound server's own
objects: the live PipeWire graph as a patchbay, effects, the engine's rate
and latency, and virtual devices. A companion service, `otto-mixer-service`,
keeps what the app sets up in force across app launches, device plugs and
restarts of the sound server, so a route made once stays made.

## Goals

- Every audio, MIDI and video node of the PipeWire graph, its ports and its
  links are shown live, and any two compatible ports can be linked or
  unlinked by hand.
- A link made in the app can be saved. A saved link comes back whenever both
  ends exist again: after an app relaunches, a device is plugged back in, the
  sound server restarts or the session starts.
- The engine's sample rate and buffer size (quantum) can be read and changed
  live, and the latency, load and dropouts (xruns) of every node are visible
  while they happen.
- Each card's profile, port, Bluetooth codec and allowed sample rates can be
  set from one place.
- Effects (equaliser, dynamics, noise suppression, convolution) and virtual
  devices (combined outputs, null sinks, loopbacks) can be created, edited
  live and removed, and exist in every later session.
- Every app playing has its own volume and output, and a choice of output
  can be kept as a rule that routes the app there whenever it plays,
  without the user moving it by hand each time.
- While an app uses the microphone, other apps can be lowered, and a
  Bluetooth headset can switch to its microphone profile and back.
- Problems (dropouts, a device that is gone, an equaliser that clips) are
  listed with a fix each.
- Named setups capture the whole routing and switch it in one action.
- Nothing the app does needs a terminal, a hand-edited configuration file or
  a restart of the sound server, except where Behaviour says so.

## Non-Goals

- Replacing the Settings Sound pane. That pane stays the everyday mixer;
  this app is where routing and the engine live.
- A digital audio workstation: no recording, timelines or plugin hosting
  beyond the effects listed here.
- LV2/LADSPA plugin browsing and arbitrary filter-chain graphs in the first
  version. The effects are a fixed, curated set (see Open Questions).
- Managing JACK or PulseAudio servers that are not PipeWire. With no
  PipeWire server the app explains that and shows nothing else.
- Network audio set-up beyond finding AirPlay speakers: no RTP, ROC or
  AES67 senders and receivers, no AirPlay receiving and no AirPlay
  passwords.

## Behavior

### The app

`otto-mixer` opens one window, called Mixer. Running it again raises that
window. It has a desktop entry so it appears in the launcher and can be
kept in the dock. The Settings Sound pane ends with a row that opens it;
nothing else in Settings depends on it.

The window has a sidebar: **Mixer** and **Devices** first, then an
**Advanced** heading over **Graph**, **Effects**, **Engine** and **Virtual
devices**, and a status line pinned to the sidebar's foot that opens
**Status**: a green dot and *Audio service on* when nothing needs a look;
otherwise an orange dot and the first problem named in a few words
(*Audio service off*, *Speakers isn't connected*, *Dropouts on Speakers*,
*Headphone EQ is clipping*, *Firefox has no output*), with *+N* when there
are more. The heading and the pinned foot are otto-kit
source list features (`SourceListItem::heading`, `pinned_to_bottom`), not
drawn by the app. A setup switcher sits in the title bar (see Setups). It
opens on Mixer, or on the section that was open when it was last closed.

### Mixer

Where sound plays and how loud, by device and by app.

- **Outputs**, as cards: the device's name, its kind (Built-in, USB,
  Bluetooth, HDMI, AirPlay, Virtual), a radio before the name that is
  chosen on the default one, mute, a volume slider and its percentage, and a line with the
  device's tuning, the effects on it in the order sound meets them
  (*Framework 13 (AutoEQ) · Limiter*), or *No tuning*. Pressing a card's
  radio or name makes it the default. Otto's own effects are not outputs here; they
  show as an output's tuning, and while one is the default the radio marks
  the device under it.
- **Apps playing**: one row per playback stream, not per app: its icon
  (from the person's theme, else its initial), the app's name and what it
  plays (`media.name`), mute, volume and an output picker. The picker
  offers *Follow the default* and every output; picking one moves the
  stream at once (through the output's tuning, if it has one). Its last
  item, *Always play <app> here*, keeps the choice as a rule (see Rules);
  it is ticked while the app has a rule, and picking it again forgets the
  rule. Moving a ruled app's stream updates its rule.
- **Inputs**: input devices with a radio for the default, mute and volume,
  a live level meter under the volume, and the apps recording from each
  (directly, or through the input effects on it). Under them each input
  effect on the device has a row with its name and its On switch, and the
  card grows to fit them. While an effect that is on sits on the input, the
  meter shows what apps hear (the effect at the apps' end of the chain)
  over the microphone's own level in grey. Otto's effects are not inputs
  here, and while one is the default the radio marks the device under it.
- **Level meters** read in dBFS from -60 to 0, green, then yellow from
  -12 dB and red from -3 dB, and fall back at 30 dB a second. Each is a
  capture stream on its node (`Connection::watch_levels`, reported as
  `Event::Level` about 30 times a second while there is sound), open only
  while the meter is drawn in view and the window is shown (a minimised
  window, off every output, closes them all): a capture stream keeps its
  node running, and opening a microphone counts as recording it. The streams carry
  `stream.monitor = true`, so they are not app streams: they are not listed,
  and the service does not treat them as a call.
- **During calls**: *When an app uses the microphone, lower other apps to
  [slider] %*, with an on/off switch, kept in the routing file (see Calls).

The per-app streams are `otto-audio-graph`'s `Graph::streams`, the same
model the top bar's sound menu reads, and the device kinds are
`Node::device_kind`, which the menu uses too.

Everything shown follows the sound server live: a node appearing,
disappearing, changing state or being linked by any program (the app, the
service, WirePlumber, qpwgraph, `pw-link`) shows in the window within one
frame of the server announcing it. The app never polls.

With no PipeWire server answering, the window shows a single message saying
so, with a button to start the user's PipeWire units, and reconnects by
itself when the server appears.

### Graph

A canvas of nodes, each drawn as a card with its input ports on the left
and its output ports on the right, and links as wires between them.

- **Grouping.** Cards are laid out in four columns by role: sources
  (capture devices, apps that produce sound), effects and virtual devices,
  sinks (playback devices, apps that record), and MIDI/video. A card the
  user has moved stays where it was put, remembered by the node's identity
  (see Identity), across launches. A new node with no remembered place is
  placed at the end of its column without moving any other card.
- **Media filter.** Chips for Audio, MIDI and Video show and hide those
  nodes and their links. Audio and MIDI are on by default, Video off. They
  float at the canvas's top left on a rounded material, so the canvas pans
  under them; pressing them, or between them, never pans or selects.
- **Channels.** A node's ports are folded by default into one port per
  direction, and the links between two folded nodes into one wire labelled
  with the channel count when it is not two. Unfolding a card shows every
  port by its channel name (FL, FR, AUX0…).
- **Linking.** Dragging from a port to a compatible port of another node
  links them. Dragging between two folded ports links channels by name
  (FL→FL, FR→FR); when the names do not match, they are linked in order, and
  a mono port fans out to every channel of the other side. Ports of
  different media types never link, and the drag shows that by dimming them.
  A wire can be removed by selecting it and pressing Delete, or from its
  context menu.
- **Meters.** Each audio wire shows the level of the signal on it, and each
  card a peak meter per direction. Meters run only while the window is on
  screen and the Graph is the open section.
- **Card details.** Selecting a card shows a side panel with its name, the
  app or device behind it, media class, format, rate, quantum it asked for,
  latency, state (running, idle, suspended) and every PipeWire property in a
  collapsible list.
- **Save.** A link made by hand is temporary until saved. Temporary wires
  are drawn dashed, saved wires solid; a small legend floating at the
  canvas's bottom left says which is which. **Save link** on a wire, or
  **Save routing** for everything on the canvas, saves them into the current
  setup. A saved link can be **Forgotten**, which keeps the wire until it is
  removed but no longer restores it.
- **Undo.** Linking, unlinking, saving, forgetting and moving cards can be
  undone and redone with Cmd+Z and Cmd+Shift+Z, for the life of the window.
- **Search.** Typing filters the canvas to nodes whose name, app or
  description matches, dimming the others.
- **Navigation.** The canvas pans with two-finger scroll or a middle-button
  drag and zooms with pinch or Cmd+scroll. Cmd+0 fits every visible card.
- **Toolbar.** The view switch on the left and the actions on the right
  (Save routing, Fit on the Patchbay, and a selected wire's Save, Forget
  and Remove); nothing else. The service banner sits under it, and the
  filter chips and legend inside the canvas below that, left of the details
  panel.
- **Views.** A switch in the toolbar shows the routing three ways:
  **Patchbay** (the canvas above), **Matrix** and **Lanes**. The view last
  chosen is remembered across launches. The media filter, the toolbar's
  Save, Forget and Remove, and the details panel work the same in all three.
  - **Matrix.** What makes sound down the side, what takes it across the
    top, each header a node's name and what it is, sources first as the
    patchbay's columns run. A row or column is one of the patchbay's rows of
    ports, so it is per channel when the card is unfolded. Each cell marks
    whether the pair is linked: a filled dot when the link is saved, a ring
    when it is not, an empty ring when it is not linked; a node's own cell
    is hatched, and pairs of different media are blank. The filter chips
    sit in a band above the headers and the legend (filled dot, ring) in
    one under the grid, so neither covers a header or cell. Pressing an empty
    ring links the pair with the channels paired as a patchbay drag pairs
    them; pressing a linked cell selects that wire. Pressing a header
    selects the node. The grid scrolls both ways when it does not fit, the
    headers staying in place.
  - **Lanes.** One lane per path the sound takes, built from the links: from
    a node nothing links into, through whatever it is linked to, to a node
    that links nowhere further. Each step is a pill, effects and virtual
    devices tinted, with arrows between; an arrow is dashed when that hop is
    not saved, and each lane says whether all of it is saved. A loop ends
    the lane where it would come back. Pressing a step selects the node.
    Lanes are read-only for linking: links are made on the Patchbay or the
    Matrix. The list scrolls when it does not fit, under a band at the top
    that holds the filter chips; each lane says in words whether it is saved,
    so Lanes have no legend.

A link the app did not make, such as one WirePlumber made, is drawn like a
temporary wire and can be saved like one.

### Saved links and the service

`otto-mixer-service` runs once per session, started with it, independent of
the window. It is on by default in Otto sessions and only there: packages
install it wanted by and part of `otto-session.target`, which Otto starts as
the session (see [session-target.md](./session-target.md)), so it starts and
stops with Otto and never runs under another desktop.
Masking the unit (`systemctl --user mask otto-mixer-service`) turns it off.
It holds the saved routing of the current setup and keeps it in force:

- When both ends of a saved link exist and are not linked, it links them
  within 100 ms of the second end appearing.
- When a saved link is removed by another program, it is put back, unless
  it was removed from the app, which forgets it or, with the link temporary,
  just removes it.
- A saved route from an app stream replaces the automatic route the session
  manager would give it: the stream is not also played on the default
  device. A saved route from a device to another node adds to whatever the
  device is already linked to.
- When one end of a saved link is gone, the link waits. It is never deleted
  because a device is unplugged.

With the service not running, the app shows a banner on Graph and Rules
saying saved links and rules are not being kept, with a button to start it.
The button enables the unit as well as starting it, so it is on again at
the next login.
The routing the service set up stays as it was until something else changes
it.

### Identity

Nodes come and go with new ids every time, so everything saved names nodes
by identity instead:

- A device node by its node name, which stays the same across plugs and
  boots for the same device.
- An app stream by its app (application name, falling back to the process
  binary) and its role: playback or capture, plus the media role when the
  app gives one. An app with several streams of the same role matches each
  of them.
- A port by its node's identity and its channel or port name.

The details panel shows a node's identity, and every saved item can be
edited to match more loosely (any stream of this app, any node whose name
starts with…) or more tightly (only the stream titled…).

### Devices

A list of the sound devices beside the selected one's detail, with
AirPlay speakers as the list's last entry. The detail has:

- **Sound**, for a device with an output: *Tuning*, a pop-up of None, every
  output equaliser and speaker correction in the routing file, and *New
  equaliser*; choosing one moves that effect onto this device, at the top of
  its chain (so a limiter already there stays after it), and None takes it
  off the device without deleting it (it stays in the file on no device,
  shown as *Not in use* in Effects, and is not made). *Edit…* opens it in
  Effects. *Compare* (Off, Tuned) is the tuning's On switch, so the device
  can be heard with and without it; off, the tuning is not made, so each
  switch takes a moment. *Loudness* is the tuning's preamp (a
  speaker correction's output gain), −12 to +12 dB. *Protect from clipping*
  is a limiter in the device's chain, after the tuning; turning it off
  removes the chain's limiters. It is offered only when the limiter plugin
  is installed.
- **Best sound or microphone**, for a Bluetooth device: a line on the
  trade-off (the best sound needs the microphone off; the headset profile
  turns it on at call quality), the two profiles as a choice (*Best sound*,
  the playback profile the device prefers; *Headset with microphone*), and
  *Switch to headset when a call needs the microphone, and back after*,
  kept in the routing file (see Calls).
- **Profile, codec and ports**, folded away: the rows below.

The rows, per device:

- **Profile**, among the profiles that can run now, including Pro Audio.
- **Port** for each of its sinks and sources, with unplugged jacks marked.
- **Sample rates** the device may be opened at, from those it supports.
- **Volume control**: hardware mixer, or software only.
- **Bluetooth codec** (SBC, SBC-XQ, AAC, aptX, aptX HD, LDAC, LC3…) and,
  for headsets, the headset profile used while a microphone is open. Only
  codecs both sides support are offered. A codec that needs the device to
  reconnect says so before switching.

Changes apply at once and are kept by the sound server's own device state,
so they hold without the service.

### Engine

- **Sample rate** in force and the rates the engine may switch between.
  Choosing *Follow the content* lets the engine switch to the rate a stream
  plays at when nothing else is running at another rate.
- **Quantum**: the buffer size the engine runs at now, and its range
  (minimum, default, maximum), or *Fixed* at one value. Each value shows
  the latency it gives at the current rate in milliseconds.
- **Live table**, as `pw-top` shows it, one row per running node: quantum,
  rate, wait and busy time, load as a share of the cycle, and the number of
  dropouts since the window opened, highlighted for a second when it goes
  up. The table updates once a second.
- A **DSP load** graph of the last minute.

Rate and quantum changes apply live. The service puts them back when the
sound server restarts, so they hold across sessions. **Reset** returns each
value to the server's own default and stops the service from setting it.

### Effects

An effect is a virtual device that processes what goes through it. It is
either an **output effect** (apps play into it, and it plays on a device)
or an **input effect** (it records from a device, and apps record from it).
The kinds are:

- **Equaliser**: parametric, up to 16 bands (10 in the first version) of
  peak, shelf, high-pass and low-pass filters, with a frequency response curve the bands are dragged
  on, and presets that can be saved and loaded (including AutoEQ headphone
  profiles from a file).
- **Dynamics**: compressor and limiter, for loudness levelling.
- **Noise suppression**: for microphones. Offered only when a suppression
  plugin is installed; otherwise the kind says which package provides it.
  Its sliders are Voice threshold, Hold and Strength; lowering Strength
  lets some of the untouched sound back in. Its Cleaned meter has a dot
  beside it saying whether the mic is let through (*Mic open*) or held
  back (*Muted*) while the microphone picks up sound.
- **Voice cleanup**: for microphones. Takes out what the speakers play
  (echo cancellation), and as chosen steady noise, keyboard clicks,
  rumble and uneven loudness.
- **Speaker correction**: an impulse response file (convolution), for the
  speaker tuning a laptop maker ships, room correction or headphone
  virtualisation, with an optional high-pass before it.

An input effect's editor shows the microphone's level over the cleaned
voice's, the Cleaned bar shading in grey the sound taken out, so what each
setting takes away shows, and a Listen switch plays the cleaned voice on
the default output while the editor is shown, with a note to use
headphones.

Effects can be chained: an effect's output can be another effect. Every
parameter change is heard immediately, without a gap in the sound. Each
effect has an On switch: off, it keeps its settings but is not made, so
the sound passes between the device and the apps as if it were not there.
A made effect shows on the graph as a card like any device.

Effects exist while the service runs and are created when it starts. They
are part of the current setup.

### Virtual devices

- **Combined output**: one output that plays on several devices at once,
  each with its own volume and delay to line them up.
- **Null sink**: an output that goes nowhere, for routing between apps
  (its monitor is a source any app can record).
- **Loopback**: plays a source on a sink, to hear a microphone or an input
  live, with its own volume and latency.

Like effects, they exist while the service runs and belong to the current
setup. Each can be renamed; the name is what apps and the Sound pane show.

### AirPlay speakers

The Devices section ends with an **AirPlay speakers** card: a switch, a
line saying what it does, and, while it is on, the speakers found on the
network. Turning it on has the service look for AirPlay receivers through
Avahi; each one it finds becomes an output, shown on the card, on Graph
(as an *AirPlay speaker* among the destinations), in the Sound pane and in
the top bar's sound menu (marked *AirPlay*). Turning it off removes those
outputs. AirPlay plays about 2 seconds late, which the card and the
Graph's details panel say, so it suits music rather than video.

The switch is kept in the routing file and follows the service like
effects do: with the service off the card says the speakers need it.
When AirPlay cannot work here the card says what is missing, and the switch
cannot be turned on: PipeWire's RAOP modules not installed (it names the
package), or Avahi not running (it gives the command that starts it).

### Status

*Worth a look*: each item with a fix button.

- The audio service is off (fix: start it).
- A rule plays an app on a device that is not there, or a stream was sent
  to one (fix: follow the default).
- Dropouts on a driver in the last 10 minutes, with the count (fix: run
  the engine at the next larger buffer).
- An equaliser boosting past 0 dB, bands and preamp together, which clips
  loud passages (fix: lower its preamp by the boost, rounded up to a half
  dB).

Then *Playing now*, one line per playback stream: the app, the effects it
passes and the device, as chips. And *Facts*: dropouts in the last 10
minutes, the delay (the engine's buffer as milliseconds), whether the
audio service runs, and where AirPlay stands (off, missing a part, or how
many speakers it found).

Dropouts are counted by PipeWire's profiler: the window binds it while it
is open (`Connection::watch_dropouts`), and each driver's count since it
started arrives when it changes. The window keeps the counts it sees, so
"the last 10 minutes" counts from when the window opened.

### Calls

`[calls]` in the routing file says what the service does while any app
records from a microphone (a running recording stream linked from a
source: a device's, a virtual one or an input effect; recording an
output's monitor does not count):

- **Lower other apps**, `lower_others` and `level` (percent, default 30):
  every other app's playback stream is set to `level` % of its volume; the
  apps recording keep theirs, and so do streams that start during the call.
  When the last recording stops, each lowered stream gets its volume back,
  unless someone changed it meanwhile; the service only touches volumes it
  lowered.
- **Switch headsets**, `headset`, a list of Bluetooth devices by
  `device.name`: when an app starts recording while one of them plays the
  default output in a playback profile, it switches to its headset profile;
  when recording stops it switches back, unless it was switched by hand
  meanwhile.

### Rules

A rule matches app streams by identity and, while it is enabled:

- routes them to a device, effect or virtual device, falling back to the
  default when that target does not exist;
- optionally sets their starting volume and mute;
- optionally keeps them from being moved by the session manager when the
  default device changes.

Rules are applied when a matching stream appears. A rule never moves a
stream the user has moved by hand since it appeared. The list is ordered,
and the first matching rule wins. A stream that is playing can be turned
into a rule from its context menu on the graph.

### Setups

A setup is a named routing: its saved links, effects, virtual devices and
rules. There is always a current setup; the first is called *Default*.
The switcher in the title bar can create, duplicate, rename, delete and
switch setups. Switching applies the new setup within half a second without
restarting the sound server: links, effects and virtual devices the new
setup does not have are removed, and ones it has are created. Engine and
device settings are shared by every setup.

A setup can be exported to a file and imported from one.

### The top bar sound menu

The top bar carries a sound indicator, the everyday control for what the
app does in depth. It follows the graph live, like the app, and never polls.

- **The indicator.** A speaker glyph showing the default output's volume
  in three steps, struck through while muted. Scrolling over it changes the
  volume in steps of 5 %; a middle click mutes and unmutes.
- **Recording.** While any app records from a microphone, the indicator
  is a filled microphone in the theme's red instead of the speaker, in
  light and dark alike (on an open menu's pill it takes the pill's text
  colour, as the pill already marks it). It shows even when
  `topbar.show_sound` hides the speaker: a recording always shows. A
  screen reader hears "Microphone in use by" and the apps. An app records
  when it has a running capture stream (`Stream/Input/Audio`) linked from
  a source's capture port: a microphone, a virtual input, an input effect
  or a duplex device's capture side. A recording of an output's monitor
  port is not one. Level meters and peak detectors (`stream.monitor`, as
  Otto's own and pavucontrol's carry), filters' and loopbacks' own streams
  (`node.link-group`, Otto's effect and virtual nodes) and otto-bar's
  streams are left out. Those are properties a client sets itself, so this
  shows what apps that say who they are do; it is no guard against a
  program that hides itself. `Graph::recorders` in `otto-audio-graph` is
  the rule; the bar reads it from the graph it already follows.
- **Recording section.** While apps record, the menu opens on a
  *Recording* caption and a row per app, by `application.name` (else its
  program), with its icon (`application.icon-name`, else its program's,
  else a microphone; dictation's, and an app's that names neither, is a
  microphone drawn in the text colour). An app with several recording streams shows once;
  two apps of one name but different programs show apart. A row opens the
  Mixer. Dictation (otto-stt, program `otto-stt`) is listed like any app,
  followed by *Stop Dictation*, which stops the active session through
  `org.otto.Dictation1`, and *Dictation Settings…*, which opens Settings
  on its Dictation pane.
- **Output.** A slider for the default output's volume, with its mute
  button, and the output's name. Under it, every output device and virtual
  output by its name, the default one check-marked; picking one makes it
  the default, and playing streams move to it unless a rule or a saved link
  holds them. Otto's effects are never listed as devices: under the
  check-marked device, each effect placed on it (straight or through other
  effects) has a row with its name and a switch that turns it on or off in
  the routing file, as the Mixer's switches do, and the menu stays open.
  While an effect's node is the default, the device under it is the one
  check-marked and the slider is that device's. The menu reads the effects
  from the routing file through `otto-audio-graph`, again only when the
  file changed.
- **Input.** The same for the default input: a slider with mute, and the
  inputs to pick from, the chosen one's effects as switches under it. A
  level meter under the slider, moving while the menu is open so a person
  can see the microphone hears them, comes later (see First version).
- **Apps.** Every stream playing sound, by app, each with its own slider
  and mute. An app with several streams shows once. Event sounds
  (`media.role` `Event`, such as the click a volume key plays, which
  Otto's sound player tags so) are not listed: each lasts a moment, and
  showing it would grow the open menu by a row and shrink it again.
  After the slider, a
  compact button names the output the app plays to, or *Default* while it
  follows the default output. It opens a list under it: *Follow the
  default*, then every output by its name, the current one checked.
  Picking one moves the app's streams there at once, by setting each
  stream's `target.object`, as the Mixer does; *Follow the default*
  clears it. A move made in the Mixer app or another mixer shows here
  live, so the menu and the Mixer always agree.
- **Setup.** When more than one setup exists, the active setup and the
  others to switch to.
- **Open Mixer…** The last row opens the app on its Mixer section.

Volumes are the session manager's: a change here shows in the app, in
Settings and in any other mixer, and the server remembers it. The menu
reads and changes the same graph as the app through `otto-audio-graph`.

### Interactions with the rest of Otto

- Meters record from nodes, but the app never counts as an app using the
  microphone or camera: the bar's recording indicator leaves them out, and
  no portal prompt asks.
- The Sound pane and the top bar's sound menu show effects and virtual
  devices like any device, by their names.
- Default device changes from anywhere are reflected in the app, and the
  graph marks the default sink and source.

## Constraints & Edge Cases

- **Other routers.** WirePlumber, qpwgraph's own patchbay or a script may
  also make and remove links. The service only restores links it owns and
  only removes links a setup switch removes; it must not fight another
  program over a link in a loop. A link removed again within 2 s of being
  restored three times is left removed and reported once on Graph.
- **Exclusive apps.** A node that refuses to be linked (a device opened
  exclusively, a stream marked not to be linked) shows its ports dimmed and
  saved links to it wait.
- **Rate changes mid-stream.** Changing the rate or quantum while audio
  plays may glitch once; it must never drop a stream or a link.
- **Bluetooth reconnects.** A Bluetooth device reconnecting gets new nodes;
  identity by node name must still match them.
- **Hot unplug.** A device unplugged with effects or combined outputs on it
  leaves those effects in place, idle, and they resume when it returns.
- **Large graphs.** The canvas stays smooth with 200 nodes and 1000 links,
  and meters cost nothing while the window is hidden.
- **Feedback loops.** Linking that closes a loop (an output fed back to its
  own input) is allowed but warned about on the wire, since it can be loud.
- **Service crash.** Effects, virtual devices and AirPlay speakers vanish
  with the service;
  streams on them move to the default device. The service restarts once
  on failure and recreates them.
- **Video nodes.** Cameras and screencasts appear under the Video filter;
  linking them works like audio, but they have no meters.

## First version

The first version builds Mixer, Devices, Status, Graph, Effects, Engine,
Virtual devices and the service, with app rules made from the Mixer;
Setups, a rules list and meters come later, and the sidebar shows only the
sections that exist. Where it consciously differs from the above:

- **Saved routing file.** The saved links live in
  `$XDG_CONFIG_HOME/otto/audio/routing.toml`, written by the app (and by
  the top bar's effect switches) and followed by the service through a
  file watch. The window reads the file again when it changed on disk
  since the window last read or wrote it, before drawing and before
  handling a press, key or file dialog's answer, so it never writes back a
  stale copy; a change being dragged waits until it is saved; card positions live in
  `$XDG_STATE_HOME/otto/audio/layout.toml`. There is one implicit setup.
- **Links the service makes are its own.** They last while the service runs
  and go with it when it stops; the service makes them again when it
  starts. Links made in the app outlive the app.
- **App streams.** A saved route from an app stream is added to the session
  manager's automatic route rather than replacing it.
- **Loop guard.** A link the service gives up on is reported in the
  service's log, not on Graph.
- **Engine.** Rate and quantum can be forced to one value each or left to
  the engine (*Auto*); there is no *Follow the content*, rate list, quantum
  range or live table. Forced values are kept in the routing file, and the
  service puts them back when the sound server starts. Each value shows its
  latency; the defaults and range are shown as text.
- **Graph.** No undo, search, context menus or feedback-loop warnings. A
  wire is removed with Delete or the toolbar's Remove. The details panel
  shows the name, state, app, format, latency, media class and identity,
  every connection with whether it is saved (an unsaved one can be saved
  there), and every property, folded away until opened. The title bar
  shows the engine's rate, buffer and latency; whether the service is
  keeping saved links is a Status item and fact. The view (Patchbay, Matrix,
  Lanes) is kept beside the card positions in `layout.toml`. The matrix
  has no channel-by-channel expansion of a row, no Shift-click per channel
  and no reordering of rows and columns; a cell is unlinked by selecting it
  and pressing Remove or Delete. Lanes have no volume, meters, "Add effect"
  or dragging an app onto a lane, and list at most 400 paths.
- **Devices.** One card per sound device (cameras are left out), cards
  first and Bluetooth devices after. Each shows its name, its kind (built-in,
  USB, Bluetooth headphones…), the channels it records and plays now or
  *Off*, and these rows, all following the server live:
  - **Profile**: a pop-up of the profiles that can run now, plus the one
    running. A Bluetooth device lists one entry per family (playback,
    headset, off) rather than one per codec.
  - **Codec**, on a Bluetooth device: the codecs its running profile family
    offers, as segments; picking one switches to that codec's profile. The
    codec in use comes from the profile's name, or from the node's
    `api.bluez5.codec` when BlueZ chose it. A note under it says switching
    interrupts the sound for a moment.
  - **Output port** and **Input port**, one per sink and source in use: the
    ports it can switch between under the running profile, unplugged ones
    shown dimmed and marked *(unplugged)*; segments when they fit, else a
    pop-up.
  - **Volume control**: hardware or software, read from the port in use
    (`route.hw-volume`). Shown, not set.

  Not there yet, because nothing the server reports backs them: sample
  rates a device may open at, switching volume control, battery level, the
  codec's quality (LDAC bitrate) and the headset profile used while a
  microphone is open, and warnings for profile clashes such as HDMI on the
  built-in card. The default output and input are not marked either; that
  waits for the `default` metadata (Plan, step 3).
- **Rules.** Kept in the routing file as `[[rule]]`: `app` (an
  `application.name` or `application.process.binary`, compared in any
  case) and `output` (a `node.name`; left out, the app follows the
  default). They are made from the Mixer's output picker, one per app, and
  the first that matches wins. The service applies a rule when a matching
  stream appears and again when the rule's output comes back after being
  unplugged, by setting the stream's `target.object`; to an output with a
  tuning it targets the top of the effect chain. A *Follow the default*
  rule clears a remembered target when the stream appears. There is no
  rules list yet, no starting volume or mute, no matching by media role and
  no keeping a stream from being moved when the default changes.
- **Calls.** As above. A service stopped during a call leaves the lowered
  volumes as they are, and the session manager remembers them for those
  apps.
- **Status.** As above. A dropout fix forces the buffer through the
  Engine's own setting.
- **Mixer.** The inputs have level meters (`Connection::watch_levels`);
  the app rows have none yet, and the inputs have no picker of their own.
- **Engine.** A *Low latency* button beside Reset forces 128 frames at 48
  kHz (about 2.7 ms).
- **Top bar.** The sound indicator and menu are in `otto-bar`, as above,
  with three differences. The input has no level meter yet, though
  `Connection::watch_levels` could provide one. There is no setup row,
  since there is one implicit setup. Each output and input shows what kind of device it is (Bluetooth,
  USB, HDMI, Built-in or Virtual) beside its name. The defaults are read
  from `default.audio.sink` and `.source` in the `default` metadata, and a
  choice is written to `default.configured.audio.sink` and `.source`, as
  `wpctl set-default` does. Volume and mute are read from each node's
  `Props`; a change goes through the card's `Route` (saved with the route)
  when the node belongs to a card, and through the node's `Props`
  otherwise, as `wpctl` and the PulseAudio server do. Volumes are cubic on
  the wire and shown linear. Sliders reach 100 %, never past it. An app is
  shown by `application.name`; its streams move together, and filters'
  own streams and level monitors are left out. The sliders, toggles and
  captions are otto-kit menu rows, so the menu is drawn by the same
  `ContextMenu` as every other bar menu.
- **Virtual devices.** Three kinds: an *output* (a null sink, whose monitor
  carries what apps play into it), an *input* (a virtual source apps record
  from) and a *loopback* (a recording stream and a playing stream that pass
  sound through). Each has a name and 1, 2, 4, 6 or 8 channels (mono, stereo,
  quad, 5.1, 7.1). They are kept in the routing file as `[[virtual]]` and made
  by the service while it runs, with nodes named `otto-virtual.<id>` (a
  loopback's sides `.in` and `.out`); the id is made from the first name and
  never changes, so saved links to a device survive a rename and a service
  restart. Renaming makes the device again under its new description, so
  streams on it move for a moment. Removing one forgets every saved link to
  it. A loopback starts unlinked rather than from the default input to the
  default output, which could howl; it is linked on Graph like any node.
  There is no combined output yet, no per-device volume or latency, and the
  list does not scroll. *Mix for Recording*, beside the form's heading,
  adds a stereo output called *Recording mix*. Every virtual output's card
  lists the apps playing now and the apps it hears, as ticks: ticking one
  saves a link from each of the app's playback streams to the output,
  channel by channel, which the service keeps; the app still plays on its
  own output too, so the output's monitor carries a mix of just the ticked
  apps for a recorder. Unticking forgets those links and removes them. The section lists each device's state from its node;
  with the service off it says the devices need it, and they are still
  added, renamed and removed in the file.
- **Effects.** Six kinds: a parametric *equaliser* of up to 10 bands (low
  shelf, peak, high shelf, low-pass, high-pass) and a preamp, a *limiter*, a
  *compressor*, *noise suppression*, *voice cleanup* and *speaker
  correction*. Each is a filter
  chain (`libpipewire-module-filter-chain`) the service loads into its own
  context, kept in the routing file as `[[effect]]` with its kind, name,
  side, the `node.name` of the device it sits on, On, and its values
  (`[[effect.band]]`, `preamp`, `params`). On is `enabled`, true when the
  file leaves it out. An effect that is off keeps every value but is not
  made: no filter chain and no node, so apps play to or record from the
  device itself, the service moves no streams onto it, and an effect that
  sat on it is made on the device it sat on instead (it keeps its place in
  the file). Turning it on makes it again. An output effect is a sink named
  `otto-effect.<id>` whose stream `otto-effect.<id>.play` targets its device;
  an input effect records from its device on `otto-effect.<id>.rec` and is a
  source named `otto-effect.<id>`. A device can be another effect of the same
  side, which chains them; removing an effect moves any effect sitting on it
  onto its device. The chain runs at 48 kHz, resampled when the engine runs
  at another rate.
  - **Live changes.** Every chain has the same shape: an equaliser is always
    10 PipeWire `bq_raw` biquads per channel whose coefficients the app and
    service compute (Audio EQ Cookbook), unused ones passing sound
    unchanged, and every kind ends in a mixer carrying its gain (an
    equaliser's preamp, a speaker correction's output gain). So moving, adding and removing a band, changing
    its type, the preamp and any parameter are all control changes set
    through the filter node's `Props`, heard without a gap. On is not: off,
    the effect is not made at all. While a value is being dragged the window sets the controls
    on the node itself and writes the file when the drag ends; the service
    sets them from the file otherwise. Only a new name, kind, side or device
    makes the chain again, which interrupts the sound on it for a moment.
  - **Speaker correction.** PipeWire's builtins only: per channel two
    `bq_raw` biquads (a 24 dB/octave Butterworth high-pass, passing sound
    unchanged while the high-pass is off), then the `convolver` builtin,
    then the mixer, whose gain is the output gain (±12 dB). The
    high-pass switch and frequency (20 to 300 Hz) and the output gain
    are controls; the impulse response is the convolver's `config`
    (`filename`, `channel` = the chain's channel, a mono file's one channel
    for both), read when the chain is made, so choosing another file makes
    the chain again. PipeWire resamples the file to the chain's rate. With
    no file chosen the convolver is PipeWire's `/dirac`, which passes sound
    unchanged. A chosen file is copied into
    `$XDG_DATA_HOME/otto/audio/impulses/` (a clash with other bytes gets a
    free name, `room-2.wav`) and `[[effect]]` keeps its file name as
    `impulse` (an absolute path written by hand is read where it is), with
    `highpass = true` while the high-pass is on and `gain` and
    `highpass-freq` under `params`; both fields are optional, so files
    without them still read. A file missing from that folder is not made,
    and the editor says so. The kind is offered when the installed filter
    chain's builtins (`libspa-filter-graph-plugin-builtin.so`, or the
    module before PipeWire 1.4) have the convolver.
  - **Voice cleanup.** Not a filter chain: PipeWire's echo canceller
    (`libpipewire-module-echo-cancel`) with the WebRTC library
    (`aec/libspa-aec-webrtc`), in `monitor.mode`, so the default output's
    monitor is what it cancels. Its capture stream is
    `otto-effect.<id>.rec` on its device and its source
    `otto-effect.<id>`, mono, as any input effect. Four switches, kept
    under `params` as 0 or 1: *Noise suppression*
    (`webrtc.noise_suppression`, on), *Keyboard clicks*
    (`webrtc.transient_suppression`, off), *Cut rumble*
    (`webrtc.high_pass_filter`, on) and *Even out loudness*
    (`webrtc.gain_control`, off); echo cancellation is always on. The
    module has no live controls, so any change makes it again. The kind is offered when `libspa-aec-webrtc.so` is installed
    (the `pipewire` package).
    Listen is the window's, not the service's: its connection makes a copy
    of the effect, `otto-effect.<id>.listen`, with the same switches on the
    same microphone and its echo reference left unlinked (silence), and a
    loopback from it to the default output. The effect itself cannot be
    listened to: it would cancel its own voice coming back out of the
    output. Listen stops when the editor is no longer shown, the effect is
    turned off, the window is hidden or it closes, and a level meter
    follows its node by name, so it reopens on an effect made again.
  - **Plugins.** The equaliser uses PipeWire's builtins. The limiter is SWH's
    `fast_lookahead_limiter_1913` and the compressor SWH's `sc4_1882`
    (`swh-plugins`), noise suppression RNNoise's `librnnoise_ladspa`
    (`noise-suppression-for-voice`, `noise_suppressor_mono` once per
    channel; `threshold`, `grace` and `strength` under `params` set its
    *VAD Threshold (%)*, *VAD Grace Period (ms)* and *Dry Mix*, which is
    1 - `strength` / 100, so a file without `strength` is fully processed),
    found on `LADSPA_PATH` or the usual
    LADSPA directories. PipeWire's builtins have no compressor or limiter. A
    kind whose plugin is missing is offered dimmed in the New effect form
    with the package it needs, and an effect of that kind in the file says
    so and is not made. Speaker correction needs no plugin.
  - **Streams.** The service moves the app streams playing to an output
    effect's device (or recording from an input effect's device) onto the
    effect by setting each stream's `target.object` in the `default`
    metadata, as moving a stream in the Sound pane does, and the session
    manager relinks it. A stream is moved once per appearance, so one moved
    back by hand stays where it was put; a filter's or loopback's own
    streams, level monitors and streams marked `node.dont-move` are left
    alone. A new stream starts on the device and is moved within a moment,
    so its first instant is not processed. A stream moved onto an effect
    stays on it when the default device changes. Removing an effect moves its
    streams back onto its device first. Because the session manager records
    moves, an app it remembers on an effect goes to the default when that
    effect is gone.
  - **Defaults.** An effect's node never stays the default output or input.
    When the session manager makes one the default (a new filter source can
    outrank the microphone), the service makes the device under it the
    default instead, once per change, so a refusal is not retried in a loop.
    Apps still reach the effect: the service moves the streams on the device
    onto it.
  - **Hot unplug.** While an effect's device is gone, the session manager
    plays (or records) the effect on the default device, as it does any
    stream, and moves it back when the device returns. A chain that ends by
    itself is made again on the service's next change or reconnect.
  - **The section.** A list of output and input effects with the device each
    sits on, and a New effect form (kind, output or input, device). The
    editor has the chain line (apps, the effect, the effects and device it
    plays on), an On switch and Remove. An equaliser has its response curve
    with a point per band (drag for frequency and gain, scroll for Q), band
    cards whose type is a pop-up and whose values scrub sideways, Add band,
    and the preamp, scrubbed in the curve's header. Presets are *Flat* and
    an AutoEQ `ParametricEQ.txt` imported through the file chooser portal;
    presets cannot be saved yet. The other kinds have a slider per
    parameter. An input effect's editor has a card above them with the
    Microphone and Cleaned meters (the Cleaned bar drawn over the
    microphone's level in grey) and Listen. The Microphone meter is the
    device under the whole chain. While the effect is off it is not made,
    so the card has the Microphone row alone: no Cleaned row, no dot and
    no Listen. On a noise suppressor's Cleaned
    row a dot says *Mic open* (green) or *Muted* (grey): nothing while the
    microphone is under -60 dBFS, *Muted* when the cleaned peak is more
    than 24 dB under the microphone's, *Mic open* otherwise. A setting
    that needs a word of help shows it inside its own row, under the
    control, in the secondary colour and at most two lines, and the row
    grows to fit: the Cleaned row says what the grey part is, and a noise
    suppressor's Strength, Voice threshold and Hold rows say how to set
    them. The about text follows the sliders. A speaker correction shows
    its impulse response's file name
    with Choose File… (the file chooser portal, filtered to `.irs`, `.wav`
    and `.flac`), the high-pass switch and frequency, and the output gain.
    *Import EasyEffects Preset…* reads an EasyEffects output preset (JSON):
    its active convolver's `kernel-name` (or an older preset's
    `kernel-path`), found as `<kernel-name>.irs` beside the preset, in an
    `irs/` folder beside it or one level up, or in EasyEffects' own `irs/`
    folders, and otherwise asked for with the file chooser; its convolver's
    input and output gain; an active high-pass filter before the convolver;
    and an active limiter after it, which sets the Limiter right after the
    effect or adds one there (when its plugin is installed). Plugins
    switched off in the preset are ignored; the active ones the effect
    cannot do (bass enhancer, multiband compressor, stereo tools, other
    filters) are named in the note line, like an AutoEQ import's. The
    convolver's autogain and stereo width are not taken over. With the
    service off the section says effects need it.
    There is no meter or spectrum under the curve, and no rename.
- **AirPlay speakers.** Kept in the routing file as `airplay = true` (left
  out while off). The service loads `libpipewire-module-raop-discover` into
  its own context, which loads a `libpipewire-module-raop-sink` for each
  receiver Avahi finds; unloading it, when the switch goes off or the
  service stops, removes them. An AirPlay output is a sink whose
  `node.name` starts with `raop_sink.` or that carries `raop.ip`. The
  window checks for itself what is missing, when the Devices section opens
  and when the switch is pressed: the module's file, in
  `PIPEWIRE_MODULE_DIR`, beside the `libpipewire` it runs with or in the
  usual directories (named package `pipewire-zeroconf`), and Avahi's socket
  in `/run/avahi-daemon/`. The service reports where discovery stands
  (on, off, or unable to load or to find Avahi) in its log. The card lists
  each speaker by name, *Playing* while it plays. There is no volume or
  latency setting per speaker and no password entry. A saved link to a
  speaker names its `node.name`, which carries the receiver's address, so
  it waits if the address changes.
- **One window.** Running the app again opens a second window.

## Plan

What is left, in the order it is built. Each step ships on its own and
updates this spec's First version notes.

1. **Graph polish.** Search over node names, which dims what does not
   match and pans to the first that does; a context menu on cards and wires
   (save, forget, remove, fold, show in Devices); undo for links made and
   removed; a warning on a link that closes a feedback loop; the default
   output and input marked on their cards; momentum on the canvas pan.
2. **Meters.** A level bar on every running card and in the details panel,
   read from a monitor stream per visible node while the window is open,
   none while it is hidden. The capture path is built
   (`Connection::watch_levels`, streams that never show as an app using
   the microphone) and meters the Mixer's inputs and the input effects'
   levels card; the Graph's cards and details panel have none yet.
3. **Top bar sound menu.** The indicator and menu above, in `otto-bar`:
   default sink and source from the `default` metadata, volume and mute
   through the node's Props, per-app streams. The meter reuses step 2.
4. **Devices.** One card per device: profile, port, sample rates, volume
   control, and Bluetooth codec and quality, set through the device's
   params. HDMI and other profile clashes are said before they happen.
   Profile, ports, codec and the volume control shown are built; see First
   version for what is still to come.
5. **Engine, live.** The DSP load chart, dropouts, the driver, and the
   table of running nodes from the profiler; the allowed rates and
   *Follow the content*; a quantum range next to the fixed value.
6. **Virtual devices.** Null sinks and sources and loopbacks made and
   owned by the service, kept in the routing file, shown on Graph in
   column 1.
7. **Effects.** A parametric equaliser with presets and AutoEQ import, a
   limiter, a compressor, noise suppression, and speaker correction, hosted by the service as
   filter chains, each inserted between streams and a device. This covers
   what JamesDSP does for most people, and speaker correction with
   EasyEffects preset import. Built; see First version for what is still to
   come (saved presets, a spectrum under the curve, rename, up to 16
   bands).
8. **Rules.** Which device an app goes to, as session manager targets,
   with the app picked from what has played. Built from the Mixer's output
   picker; see First version for what is still to come (a rules list,
   starting volume, media roles).
9. **AirPlay speakers.** Discovery through PipeWire's RAOP module, switched
   from the Devices section and kept by the service; the speakers marked
   on Graph and in the sound menu. Built; see First version for what is
   still to come.
10. **Setups.** Named sets of saved links, rules, effects and engine
   settings; switching from the title bar and the sound menu; export and
   import.

## Rationale

- **A separate app, not a Settings pane.** The graph needs a large,
  resizable canvas, and routing is a tool used in sessions, not a setting
  set once. Settings keeps the everyday mixer.
- **A service, not only WirePlumber configuration.** WirePlumber's rules
  can choose a stream's target but cannot keep arbitrary port-to-port links.
  A service watching the graph can, and it lets effects and virtual devices
  change live without restarting the sound server. Rules use the session
  manager's own targeting so it links the stream itself and does not
  compete with the service.
- **Effects hosted by the service.** Hosting them in the sound server's
  configuration would need a server restart for every effect added or
  removed, cutting all audio. The cost is that they exist only while the
  service runs; the service restarting itself covers that.
- **Device settings stay with the server.** Profiles, ports and codecs are
  already remembered by the session manager; keeping a second copy would let
  them disagree.
- **Identity, not ids.** Ids change on every appearance, so anything saved
  by id would be lost on the first replug.
- **All media types.** MIDI and video share the same graph; leaving them out
  would make the app wrong about what is linked to what.

## Open Questions

- Should arbitrary LV2/LADSPA plugins be insertable as effects in a later
  version, and with which plugin UI?
- Should a setup switch automatically when a device appears (a headset, a
  dock)?
- Should Engine settings be per setup after all, for a low-latency
  recording setup next to a power-saving everyday one?
