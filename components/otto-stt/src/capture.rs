//! The microphone: 16 kHz mono f32 from the default source, so PipeWire does
//! any resampling and mixing down before the samples reach us. With
//! `OTTO_STT_WAV` set, that file plays in real time in its place.

// Rust guideline compliant 2026-02-21

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::SAMPLE_RATE;

/// A running capture. Dropping it stops the stream; the callback is dropped
/// with it, which is how its receiver learns that the audio has ended.
pub(crate) struct Capture {
    stop: Stop,
}

enum Stop {
    Microphone(pipewire::channel::Sender<()>),
    File(Arc<AtomicBool>),
}

impl Capture {
    /// Starts capturing on a thread of its own, handing each buffer to
    /// `on_audio`. A capture that fails to start logs why and ends at once.
    pub(crate) fn start(on_audio: impl FnMut(&[f32]) + Send + 'static) -> Self {
        if let Some(path) = std::env::var_os("OTTO_STT_WAV") {
            return Self::from_wav(path.as_ref(), on_audio);
        }
        let (stop, stop_rx) = pipewire::channel::channel();
        thread::Builder::new()
            .name("otto-stt-capture".into())
            .spawn(move || {
                if let Err(error) = run(on_audio, stop_rx) {
                    tracing::error!(%error, "microphone capture failed");
                }
            })
            .expect("spawning the capture thread");
        Self {
            stop: Stop::Microphone(stop),
        }
    }

    /// Plays a 16 kHz mono 16-bit WAV, 20 ms every 20 ms, then goes quiet
    /// until stopped, as a microphone would.
    fn from_wav(path: &Path, mut on_audio: impl FnMut(&[f32]) + Send + 'static) -> Self {
        let stopped = Arc::new(AtomicBool::new(false));
        let clip = std::fs::read(path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| crate::wav::samples(&bytes))
            .unwrap_or_else(|error| {
                tracing::error!(error = format!("{error:#}"), path = %path.display(), "can't play OTTO_STT_WAV");
                Vec::new()
            });
        tracing::info!(path = %path.display(), "playing a file in place of the microphone");
        let thread_stopped = stopped.clone();
        thread::spawn(move || {
            let chunk = SAMPLE_RATE as usize / 50;
            let silence = vec![0.0; chunk];
            let mut chunks = clip.chunks(chunk);
            while !thread_stopped.load(Ordering::Relaxed) {
                on_audio(chunks.next().unwrap_or(&silence));
                thread::sleep(Duration::from_millis(20));
            }
        });
        Self {
            stop: Stop::File(stopped),
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        match &self.stop {
            Stop::Microphone(stop) => {
                let _ = stop.send(());
            }
            Stop::File(stopped) => stopped.store(true, Ordering::Relaxed),
        }
    }
}

fn run(
    on_audio: impl FnMut(&[f32]) + 'static,
    stop: pipewire::channel::Receiver<()>,
) -> Result<(), pipewire::Error> {
    use pipewire as pw;
    use pw::spa;
    use spa::pod::Pod;

    pw::init();

    let mainloop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_rc(None)?;
    let _stop = stop.attach(mainloop.loop_(), {
        let mainloop = mainloop.clone();
        move |()| mainloop.quit()
    });

    let props = pw::properties::properties! {
        *pw::keys::MEDIA_TYPE => "Audio",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::MEDIA_ROLE => "Communication",
        *pw::keys::APP_NAME => "Otto Dictation",
    };
    let stream = pw::stream::StreamBox::new(&core, "otto-dictation", props)?;

    let _listener = stream
        .add_local_listener_with_user_data(on_audio)
        .process(|stream, on_audio| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };
            let Some(data) = buffer.datas_mut().first_mut() else {
                return;
            };
            let chunk = data.chunk();
            let start = chunk.offset() as usize;
            let size = chunk.size() as usize;
            let Some(bytes) = data.data() else { return };
            let end = start.saturating_add(size).min(bytes.len());
            if end <= start {
                return;
            }
            let samples: Vec<f32> = bytes[start..end]
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect();
            on_audio(&samples);
        })
        .register()?;

    let mut audio_info = spa::param::audio::AudioInfoRaw::new();
    audio_info.set_format(spa::param::audio::AudioFormat::F32LE);
    audio_info.set_rate(SAMPLE_RATE);
    audio_info.set_channels(1);
    let obj = spa::pod::Object {
        type_: spa::utils::SpaTypes::ObjectParamFormat.as_raw(),
        id: spa::param::ParamType::EnumFormat.as_raw(),
        properties: audio_info.into(),
    };
    let values: Vec<u8> = spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &spa::pod::Value::Object(obj),
    )
    .expect("serialising a fixed format pod")
    .0
    .into_inner();
    let mut params = [Pod::from_bytes(&values).expect("a pod we just serialised")];

    // Not RT_PROCESS: the callback computes levels and sends on channels,
    // which has no place on PipeWire's realtime thread.
    stream.connect(
        spa::utils::Direction::Input,
        None,
        pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS,
        &mut params,
    )?;

    mainloop.run();
    Ok(())
}
