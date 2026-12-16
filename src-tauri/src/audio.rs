//! Audio playback engine: device management, decoding, metering and file storage.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::BufReader,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use cpal::traits::{DeviceTrait, HostTrait};
use ogg::PacketReader;
use opus::{Channels, Decoder as OpusDecoder};
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use serde::Serialize;
use symphonia::core::{
    audio::SampleBuffer,
    codecs::{Decoder as SymphoniaDecoder, DecoderOptions},
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
    units::Time,
};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::AppError;

const OPUS_MAX_FRAME_SIZE: usize = 5760;
const OPUS_ESTIMATED_BITRATE: f64 = 128_000.0;
const LEVEL_WINDOW_SIZE: usize = 512;
const METER_STALE_TIMEOUT: Duration = Duration::from_millis(200);
const METER_INTERVAL: Duration = Duration::from_millis(16);
const METER_IDLE_INTERVAL: Duration = Duration::from_millis(250);
const PROGRESS_INTERVAL: Duration = Duration::from_millis(30);
const SINK_EMPTY_RECHECK_DELAY: Duration = Duration::from_millis(10);

/// Returns `true` when `path` points to an Ogg container carrying an Opus stream.
fn is_opus_ogg(path: &Path) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut packet_reader = PacketReader::new(BufReader::new(file));
    matches!(
        packet_reader.read_packet(),
        Ok(Some(packet)) if packet.data.starts_with(b"OpusHead")
    )
}

/// Opens `path` with the matching decoder and boxes it as a rodio `Source`.
fn open_source(path: &Path, is_opus: bool) -> Result<Box<dyn Source<Item = f32> + Send>, AppError> {
    if is_opus {
        Ok(Box::new(OpusOggSource::new(path)?))
    } else {
        Ok(Box::new(SymphoniaSource::new(path, None)?))
    }
}

/// Probes a sound file for its duration, returning `None` when it cannot be decoded.
fn probe_duration(path: &Path, is_opus: bool) -> Option<Duration> {
    if is_opus {
        OpusOggSource::new(path)
            .ok()
            .and_then(|source| source.total_duration())
    } else {
        SymphoniaSource::new(path, None)
            .ok()
            .and_then(|source| source.total_duration())
    }
}

/// Streaming `Source` decoding an Opus stream from an Ogg container.
struct OpusOggSource {
    packet_reader: PacketReader<BufReader<File>>,
    decoder: OpusDecoder,
    sample_buffer: Vec<f32>,
    buffer_offset: usize,
    channels: u16,
    sample_rate: u32,
    total_duration: Option<Duration>,
    eos: bool,
}

impl OpusOggSource {
    /// Opens `path`, reads the `OpusHead` header and prepares the Opus decoder.
    fn new(path: &Path) -> Result<Self, AppError> {
        let file = File::open(path)?;
        let file_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mut packet_reader = PacketReader::new(BufReader::new(file));

        let mut channels = 2u16;
        let mut sample_rate = 48_000u32;

        if let Ok(Some(packet)) = packet_reader.read_packet() {
            let data = &packet.data;
            if data.len() >= 19 && data.starts_with(b"OpusHead") && data[8] == 1 {
                channels = u16::from(data[9]);
                sample_rate = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
            }
        }

        packet_reader.seek_absgp(None, 0).ok();

        let decoder = OpusDecoder::new(
            sample_rate,
            if channels == 1 {
                Channels::Mono
            } else {
                Channels::Stereo
            },
        )
        .map_err(|e| AppError::OpusDecoder(e.to_string()))?;

        let estimated_duration = (sample_rate > 0 && file_size > 0)
            .then(|| Duration::from_secs_f64(file_size as f64 * 8.0 / OPUS_ESTIMATED_BITRATE));

        Ok(Self {
            packet_reader,
            decoder,
            sample_buffer: Vec::new(),
            buffer_offset: 0,
            channels,
            sample_rate,
            total_duration: estimated_duration,
            eos: false,
        })
    }
}

impl Iterator for OpusOggSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.eos {
            return None;
        }

        while self.buffer_offset >= self.sample_buffer.len() {
            self.sample_buffer.clear();
            self.buffer_offset = 0;

            match self.packet_reader.read_packet() {
                Ok(Some(packet)) => {
                    if packet.data.starts_with(b"OpusTags") || packet.data.is_empty() {
                        continue;
                    }

                    let frame_size = if self.channels == 1 {
                        OPUS_MAX_FRAME_SIZE
                    } else {
                        OPUS_MAX_FRAME_SIZE * 2
                    };
                    let mut output = vec![0.0f32; frame_size];

                    let Ok(samples_decoded) =
                        self.decoder.decode_float(&packet.data, &mut output, false)
                    else {
                        continue;
                    };
                    let total_samples = samples_decoded * self.channels as usize;
                    self.sample_buffer
                        .extend_from_slice(&output[..total_samples]);
                }
                Ok(None) | Err(_) => {
                    self.eos = true;
                    return None;
                }
            }
        }

        let sample = self.sample_buffer[self.buffer_offset];
        self.buffer_offset += 1;
        Some(sample)
    }
}

impl Source for OpusOggSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }
}

/// Streaming `Source` backed by Symphonia for all supported non-Opus formats.
struct SymphoniaSource {
    reader: Box<dyn FormatReader + Send>,
    decoder: Box<dyn SymphoniaDecoder + Send>,
    track_id: u32,
    sample_buffer: Vec<f32>,
    current_sample_offset: usize,
    channels: u16,
    sample_rate: u32,
    total_duration: Option<Duration>,
}

impl SymphoniaSource {
    /// Opens `path`, probes its container and codec and optionally seeks to `start_time`.
    fn new(path: &Path, start_time: Option<Duration>) -> Result<Self, AppError> {
        let file = File::open(path)?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();

        if let Some(ext) = path.extension().and_then(|extension| extension.to_str()) {
            hint.with_extension(ext);
        }

        let format_opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };

        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &format_opts, &MetadataOptions::default())
            .map_err(|e| AppError::UnsupportedFormat(e.to_string()))?;

        let mut reader = probed.format;

        let track = reader
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
            .ok_or(AppError::NoSupportedTrack)?;

        let track_id = track.id;
        let codec = track.codec_params.codec;
        let channels = track.codec_params.channels.map_or(2, |c| c.count() as u16);
        let sample_rate = track.codec_params.sample_rate.unwrap_or(44_100);

        let total_duration = track
            .codec_params
            .n_frames
            .map(|frames| Duration::from_secs_f64(frames as f64 / f64::from(sample_rate)));

        let decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|_| AppError::UnsupportedCodec {
                codec: format!("{codec:?}"),
            })?;

        if let Some(seek_time) = start_time {
            let _ = reader.seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time: Time::from(seek_time.as_secs_f64()),
                    track_id: Some(track_id),
                },
            );
        }

        Ok(Self {
            reader,
            decoder,
            track_id,
            sample_buffer: Vec::new(),
            current_sample_offset: 0,
            channels,
            sample_rate,
            total_duration,
        })
    }
}

impl Iterator for SymphoniaSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_sample_offset >= self.sample_buffer.len() {
            loop {
                let Ok(packet) = self.reader.next_packet() else {
                    return None;
                };

                if packet.track_id() != self.track_id {
                    continue;
                }

                let Ok(decoded) = self.decoder.decode(&packet) else {
                    continue;
                };

                let spec = *decoded.spec();
                let duration = decoded.capacity() as u64;
                let mut sample_buf = SampleBuffer::<f32>::new(duration, spec);
                sample_buf.copy_interleaved_ref(decoded);

                self.sample_buffer.clear();
                self.sample_buffer.extend_from_slice(sample_buf.samples());
                self.current_sample_offset = 0;

                if !self.sample_buffer.is_empty() {
                    break;
                }
            }
        }

        let sample = *self.sample_buffer.get(self.current_sample_offset)?;
        self.current_sample_offset += 1;
        Some(sample)
    }
}

impl Source for SymphoniaSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }
}

/// Wrapper allowing a rodio [`OutputStream`] to be stored in [`AudioState`].
///
/// `OutputStream` is `!Send` because some audio backends bind the stream to the
/// creating thread. Claket never interacts with the stream after creation; it
/// only keeps it alive in a `Mutex`-protected map so its handle stays valid.
struct SendOutputStream {
    // Keeps the stream alive for as long as the device entry exists.
    _stream: OutputStream,
}

// SAFETY: the stream is only created, stored and dropped while holding the
// `active_streams` mutex; it is never used concurrently from another thread.
unsafe impl Send for SendOutputStream {}

/// Shared live level measurements of one playback instance.
type SharedLevels = Arc<Mutex<LevelData>>;

/// One active meter: its level data and the sink it measures.
type ActiveMeter = (SharedLevels, Arc<Sink>);

/// One output stream kept alive for a device, with its handle.
type ActiveStream = (SendOutputStream, OutputStreamHandle);

/// Live level measurements for one playing instance.
#[derive(Clone)]
pub struct LevelData {
    /// Highest absolute sample value in the last window.
    pub peak: f32,
    /// Root mean square of the last window.
    pub rms: f32,
    /// Per-instance volume applied to the signal.
    pub volume: f32,
    /// Timestamp of the last meter update.
    pub last_update: Instant,
}

impl Default for LevelData {
    fn default() -> Self {
        Self {
            peak: 0.0,
            rms: 0.0,
            volume: 1.0,
            last_update: Instant::now(),
        }
    }
}

/// `Source` adapter computing peak/RMS levels over fixed-size sample windows.
struct LevelMeter<S> {
    source: S,
    levels: SharedLevels,
    window_samples: Vec<f32>,
    window_index: usize,
}

impl<S> LevelMeter<S>
where
    S: Source<Item = f32>,
{
    fn new(source: S, levels: SharedLevels) -> Self {
        Self {
            source,
            levels,
            window_samples: vec![0.0; LEVEL_WINDOW_SIZE],
            window_index: 0,
        }
    }

    fn update_levels(&mut self) {
        if self.window_index < self.window_samples.len() {
            return;
        }

        let peak = self
            .window_samples
            .iter()
            .map(|sample| sample.abs())
            .fold(0.0f32, f32::max);

        let rms = (self
            .window_samples
            .iter()
            .map(|sample| sample * sample)
            .sum::<f32>()
            / self.window_samples.len() as f32)
            .sqrt();

        if let Ok(mut levels) = self.levels.lock() {
            levels.peak = peak;
            levels.rms = rms;
            levels.last_update = Instant::now();
        }

        self.window_index = 0;
    }
}

impl<S> Iterator for LevelMeter<S>
where
    S: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.source.next()?;

        self.window_samples[self.window_index] = sample;
        self.window_index += 1;

        if self.window_index >= self.window_samples.len() {
            self.update_levels();
        }

        Some(sample)
    }
}

impl<S> Source for LevelMeter<S>
where
    S: Source<Item = f32>,
{
    fn current_frame_len(&self) -> Option<usize> {
        self.source.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.source.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }
}

/// Payload of the `master-level` event sent to the frontend.
#[derive(Clone, Serialize)]
pub struct MasterLevelEvent {
    /// Aggregated peak across all active sinks.
    pub peak: f32,
    /// Aggregated RMS across all active sinks.
    pub rms: f32,
}

/// Spawns the background thread aggregating per-instance meters into master levels.
pub struct MeterManager {
    app_handle: tauri::AppHandle,
    active_meters: Arc<Mutex<Vec<ActiveMeter>>>,
    master_volume: Arc<Mutex<f32>>,
}

impl MeterManager {
    pub fn new(app_handle: tauri::AppHandle, master_volume: Arc<Mutex<f32>>) -> Self {
        Self {
            app_handle,
            active_meters: Arc::new(Mutex::new(Vec::new())),
            master_volume,
        }
    }

    pub fn add_meter(&self, meter: SharedLevels, sink: Arc<Sink>) {
        if let Ok(mut meters) = self.active_meters.lock() {
            meters.push((meter, sink));
        }
    }

    /// Starts the monitor thread that emits `master-level` events.
    pub fn start_monitoring(&self) {
        let app_handle = self.app_handle.clone();
        let active_meters = Arc::clone(&self.active_meters);
        let master_vol_ref = Arc::clone(&self.master_volume);

        std::thread::spawn(move || loop {
            let mut master_peak = 0.0f32;
            let mut master_rms = 0.0f32;
            let mut has_any_active_sink = false;

            let meters_snapshot = {
                if let Ok(mut meters) = active_meters.lock() {
                    meters.retain(|(meter, sink)| {
                        if sink.empty() {
                            return false;
                        }
                        let Ok(levels) = meter.lock() else {
                            return false;
                        };
                        levels.last_update.elapsed() < METER_STALE_TIMEOUT
                    });

                    if meters.is_empty() {
                        None
                    } else {
                        Some(
                            meters
                                .iter()
                                .map(|(meter, sink)| (Arc::clone(meter), Arc::clone(sink)))
                                .collect::<Vec<_>>(),
                        )
                    }
                } else {
                    None
                }
            };

            if let Some(meters) = meters_snapshot {
                let global_vol = master_vol_ref.lock().map_or(1.0, |volume| *volume);
                for (meter, sink) in &meters {
                    if let Ok(levels) = meter.lock() {
                        if !sink.is_paused() {
                            let vol = levels.volume * global_vol;
                            master_peak = master_peak.max(levels.peak * vol);
                            master_rms = master_rms.max(levels.rms * vol);
                        }
                        has_any_active_sink = true;
                    }
                }
            }

            if has_any_active_sink {
                let _ = app_handle.emit(
                    "master-level",
                    MasterLevelEvent {
                        peak: master_peak,
                        rms: master_rms,
                    },
                );
                std::thread::sleep(METER_INTERVAL);
            } else {
                let _ = app_handle.emit(
                    "master-level",
                    MasterLevelEvent {
                        peak: 0.0,
                        rms: 0.0,
                    },
                );
                std::thread::sleep(METER_IDLE_INTERVAL);
            }
        });
    }
}

/// Payload of the `audio-progress` event emitted while a sound is playing.
#[derive(Clone, Serialize)]
struct AudioProgress {
    id: String,
    instance_id: u32,
    name: String,
    position_ms: u64,
    duration_ms: u64,
    is_paused: bool,
}

/// Cached metadata for a sound file.
#[derive(Clone, Copy)]
struct CachedSound {
    duration: Duration,
}

/// State of one playing or paused sound instance.
struct PlaybackInstance {
    button_id: String,
    path: PathBuf,
    sink: Arc<Sink>,
    volume: f32,
    start_time: Instant,
    base_offset: Duration,
    levels: SharedLevels,
}

/// Shared backend state managed by Tauri.
pub struct AudioState {
    current_device_name: Arc<Mutex<String>>,
    master_volume: Arc<Mutex<f32>>,
    sinks: Arc<Mutex<HashMap<u32, PlaybackInstance>>>,
    active_streams: Arc<Mutex<HashMap<String, ActiveStream>>>,
    instance_counter: Arc<Mutex<u32>>,
    cache: Arc<Mutex<HashMap<PathBuf, CachedSound>>>,
    meter_manager: Arc<MeterManager>,
}

impl AudioState {
    /// Creates the shared audio state and starts the master level monitor thread.
    pub fn new(app_handle: AppHandle) -> Self {
        let master_volume = Arc::new(Mutex::new(1.0));
        let meter_manager = Arc::new(MeterManager::new(app_handle, Arc::clone(&master_volume)));
        meter_manager.start_monitoring();

        Self {
            current_device_name: Arc::new(Mutex::new("Default".to_string())),
            master_volume,
            sinks: Arc::new(Mutex::new(HashMap::new())),
            active_streams: Arc::new(Mutex::new(HashMap::new())),
            instance_counter: Arc::new(Mutex::new(0)),
            cache: Arc::new(Mutex::new(HashMap::new())),
            meter_manager,
        }
    }

    /// Returns the output stream handle for `device_name`, creating it on first use.
    pub fn get_or_create_stream_handle(
        &self,
        device_name: &str,
    ) -> Result<OutputStreamHandle, AppError> {
        let mut streams = self
            .active_streams
            .lock()
            .map_err(|_| AppError::LockPoisoned("active streams"))?;

        if let Some((_, handle)) = streams.get(device_name) {
            return Ok(handle.clone());
        }

        let host = cpal::default_host();
        let device = if device_name == "Default" {
            host.default_output_device()
        } else {
            host.output_devices()
                .map_err(|e| AppError::DeviceEnumeration(e.to_string()))?
                .find(|d| d.name().map(|n| n == device_name).unwrap_or(false))
        }
        .ok_or_else(|| AppError::DeviceNotFound(device_name.to_string()))?;

        let (stream, handle) = OutputStream::try_from_device(&device)
            .map_err(|e| AppError::StreamCreation(e.to_string()))?;
        streams.insert(
            device_name.to_string(),
            (SendOutputStream { _stream: stream }, handle.clone()),
        );

        Ok(handle)
    }

    /// Drops streams that do not belong to `except_device`.
    pub fn cleanup_streams(&self, except_device: &str) -> Result<(), AppError> {
        let mut streams = self
            .active_streams
            .lock()
            .map_err(|_| AppError::LockPoisoned("active streams"))?;
        streams.retain(|name, _| name == except_device);
        Ok(())
    }

    /// Recreates every active sink on `handle`, preserving position and pause state.
    pub fn migrate_active_sinks(&self, handle: &OutputStreamHandle) -> Result<(), AppError> {
        let master_vol = *self
            .master_volume
            .lock()
            .map_err(|_| AppError::LockPoisoned("master volume"))?;
        let mut sinks_guard = self
            .sinks
            .lock()
            .map_err(|_| AppError::LockPoisoned("sinks"))?;

        for instance in sinks_guard.values_mut() {
            let elapsed = if instance.sink.is_paused() {
                Duration::ZERO
            } else {
                instance.start_time.elapsed()
            };
            let current_pos = elapsed + instance.base_offset;

            let Ok(new_sink) = Sink::try_new(handle) else {
                continue;
            };
            let Ok(source) = SymphoniaSource::new(&instance.path, Some(current_pos)) else {
                continue;
            };

            let new_sink = Arc::new(new_sink);
            let new_levels = Arc::new(Mutex::new(LevelData {
                peak: 0.0,
                rms: 0.0,
                volume: instance.volume,
                last_update: Instant::now(),
            }));
            let metered_source = LevelMeter::new(source, Arc::clone(&new_levels));

            self.meter_manager
                .add_meter(Arc::clone(&new_levels), Arc::clone(&new_sink));

            new_sink.set_volume(instance.volume * master_vol);
            new_sink.append(metered_source);

            if instance.sink.is_paused() {
                new_sink.pause();
            }

            instance.sink.stop();
            instance.sink = new_sink;
            instance.start_time = Instant::now();
            instance.base_offset = current_pos;
            instance.levels = new_levels;
        }

        Ok(())
    }
}

/// Returns the sorted list of user-facing output devices, with `Default` first.
#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<String>, String> {
    let host = cpal::default_host();
    let devices = host
        .output_devices()
        .map_err(|e| AppError::DeviceEnumeration(e.to_string()))?;
    let mut names: Vec<String> = devices.filter_map(|d| d.name().ok()).collect();

    names.retain(|name| is_user_facing_device(name));

    names.sort();
    names.dedup();

    names.insert(0, "Default".to_string());
    Ok(names)
}

/// Filters out Linux backend plumbing devices and virtual upmix/rate plugins.
fn is_user_facing_device(name: &str) -> bool {
    let lower = name.to_lowercase();
    !lower.starts_with("hw:")
        && !lower.starts_with("plughw:")
        && !lower.starts_with("dmix:")
        && !lower.starts_with("dsnoop:")
        && !lower.ends_with("rate")
        && !lower.starts_with("speex")
        && !lower.contains("surround")
        && !lower.contains("upmix")
        && !lower.contains("vdownmix")
}

/// Switches the output device and migrates active playback to it.
#[tauri::command]
pub async fn set_audio_device(
    state: State<'_, AudioState>,
    device_name: String,
) -> Result<(), String> {
    let old_device = {
        let mut device_name_guard = state
            .current_device_name
            .lock()
            .map_err(|_| AppError::LockPoisoned("current device"))?;
        let old = device_name_guard.clone();
        *device_name_guard = device_name.clone();
        old
    };

    if old_device != device_name {
        // Pre-initialize the stream for the new device before migrating sinks.
        let handle = state.get_or_create_stream_handle(&device_name)?;
        state.migrate_active_sinks(&handle)?;
        state.cleanup_streams(&device_name)?;
    }

    Ok(())
}

/// Updates the master volume and applies it to every active sink.
#[tauri::command]
pub async fn update_master_volume(state: State<'_, AudioState>, volume: f32) -> Result<(), String> {
    let master_vol = {
        let mut master_vol = state
            .master_volume
            .lock()
            .map_err(|_| AppError::LockPoisoned("master volume"))?;
        *master_vol = volume;
        volume
    };

    let sinks = state
        .sinks
        .lock()
        .map_err(|_| AppError::LockPoisoned("sinks"))?;
    for instance in sinks.values() {
        instance.sink.set_volume(instance.volume * master_vol);
    }
    Ok(())
}

/// Warms the duration cache for `path` on a background thread.
#[tauri::command]
pub async fn preload_sound(state: State<'_, AudioState>, path: String) -> Result<(), String> {
    let cache = Arc::clone(&state.cache);
    let path = PathBuf::from(path);
    let is_opus = is_opus_ogg(&path);

    std::thread::spawn(move || {
        let Ok(mut cache_guard) = cache.lock() else {
            return;
        };
        if cache_guard.contains_key(&path) {
            return;
        }
        if let Some(duration) = probe_duration(&path, is_opus) {
            cache_guard.insert(path, CachedSound { duration });
        }
    });
    Ok(())
}

/// Starts playback of the sound at `path` on the currently selected output device.
///
/// Spawns a thread that owns the sink, tracks progress, emits `audio-progress`
/// events every 30 ms and `audio-finished` when playback ends.
#[tauri::command]
pub async fn play_sound(
    app: AppHandle,
    state: State<'_, AudioState>,
    id: String,
    path: String,
    name: String,
    volume: f32,
) -> Result<u32, String> {
    let device_name = state
        .current_device_name
        .lock()
        .map_err(|_| AppError::LockPoisoned("current device"))?
        .clone();
    let master_vol = *state
        .master_volume
        .lock()
        .map_err(|_| AppError::LockPoisoned("master volume"))?;

    // Reuse the cached stream handle to avoid initialization latency.
    let stream_handle = state.get_or_create_stream_handle(&device_name)?;

    let sinks = Arc::clone(&state.sinks);
    let cache = Arc::clone(&state.cache);
    let meter_manager = Arc::clone(&state.meter_manager);

    let mut counter = state
        .instance_counter
        .lock()
        .map_err(|_| AppError::LockPoisoned("instance counter"))?;
    *counter += 1;
    let instance_id = *counter;
    drop(counter);

    let path = PathBuf::from(path);
    let is_opus = is_opus_ogg(&path);

    std::thread::spawn(move || {
        let duration = {
            let Ok(mut cache_guard) = cache.lock() else {
                return;
            };
            if let Some(cached) = cache_guard.get(&path) {
                cached.duration
            } else {
                let duration = probe_duration(&path, is_opus).unwrap_or(Duration::ZERO);
                cache_guard.insert(path.clone(), CachedSound { duration });
                duration
            }
        };

        let Ok(source) = open_source(&path, is_opus) else {
            return;
        };
        let Ok(sink) = Sink::try_new(&stream_handle) else {
            return;
        };
        let sink = Arc::new(sink);

        let levels = Arc::new(Mutex::new(LevelData {
            peak: 0.0,
            rms: 0.0,
            volume,
            last_update: Instant::now(),
        }));

        let metered_source = LevelMeter::new(source, Arc::clone(&levels));
        sink.append(metered_source);

        meter_manager.add_meter(Arc::clone(&levels), Arc::clone(&sink));
        sink.set_volume(volume * master_vol);

        let start_time = Instant::now();
        let base_offset = Duration::ZERO;

        {
            let Ok(mut sinks_guard) = sinks.lock() else {
                return;
            };
            sinks_guard.insert(
                instance_id,
                PlaybackInstance {
                    button_id: id.clone(),
                    path,
                    sink,
                    volume,
                    start_time,
                    base_offset,
                    levels,
                },
            );
        }

        let duration_ms = duration.as_millis() as u64;
        let mut paused_duration = Duration::ZERO;
        let mut last_pause_start = None;
        let mut last_processed_offset = base_offset;

        loop {
            let (current_sink, current_start_time, current_base_offset) = {
                let Ok(sinks_guard) = sinks.lock() else {
                    break;
                };
                let Some(instance) = sinks_guard.get(&instance_id) else {
                    break;
                };
                (
                    Arc::clone(&instance.sink),
                    instance.start_time,
                    instance.base_offset,
                )
            };

            if current_base_offset != last_processed_offset {
                paused_duration = Duration::ZERO;
                last_processed_offset = current_base_offset;
                if current_sink.is_paused() {
                    last_pause_start = Some(Instant::now());
                } else {
                    last_pause_start = None;
                }
            }

            if current_sink.is_paused() {
                if last_pause_start.is_none() {
                    last_pause_start = Some(Instant::now());
                }
            } else if let Some(pause_start) = last_pause_start {
                paused_duration += pause_start.elapsed();
                last_pause_start = None;
            }

            let elapsed = if let Some(pause_start) = last_pause_start {
                pause_start
                    .duration_since(current_start_time)
                    .saturating_sub(paused_duration)
            } else {
                current_start_time.elapsed().saturating_sub(paused_duration)
            };

            let position_ms = elapsed.as_millis() as u64 + current_base_offset.as_millis() as u64;

            let final_position = std::cmp::min(position_ms, duration_ms);

            let _ = app.emit(
                "audio-progress",
                AudioProgress {
                    id: id.clone(),
                    instance_id,
                    name: name.clone(),
                    position_ms: final_position,
                    duration_ms,
                    is_paused: current_sink.is_paused(),
                },
            );

            std::thread::sleep(PROGRESS_INTERVAL);

            if current_sink.empty() {
                let Ok(sinks_check) = sinks.lock() else {
                    break;
                };
                if !sinks_check.contains_key(&instance_id) {
                    break;
                }

                std::thread::sleep(SINK_EMPTY_RECHECK_DELAY);
                let Some(instance) = sinks_check.get(&instance_id) else {
                    break;
                };
                if instance.sink.empty() {
                    break;
                }
            }
        }

        if let Ok(mut sinks_guard) = sinks.lock() {
            sinks_guard.remove(&instance_id);
        }

        let _ = app.emit("audio-finished", instance_id);
    });

    Ok(instance_id)
}

/// Toggles pause/play for one instance and returns whether it is now paused.
#[tauri::command]
pub async fn toggle_pause_instance(
    state: State<'_, AudioState>,
    instance_id: u32,
) -> Result<bool, String> {
    let sinks = state
        .sinks
        .lock()
        .map_err(|_| AppError::LockPoisoned("sinks"))?;
    let Some(instance) = sinks.get(&instance_id) else {
        return Err(AppError::InstanceNotFound(instance_id).into());
    };

    if instance.sink.is_paused() {
        instance.sink.play();
        Ok(false)
    } else {
        instance.sink.pause();
        Ok(true)
    }
}

/// Stops and removes a playback instance. Succeeds if it was already gone.
#[tauri::command]
pub async fn stop_instance(state: State<'_, AudioState>, instance_id: u32) -> Result<(), String> {
    let mut sinks = state
        .sinks
        .lock()
        .map_err(|_| AppError::LockPoisoned("sinks"))?;
    if let Some(instance) = sinks.remove(&instance_id) {
        instance.sink.stop();
    }
    Ok(())
}

/// Restarts playback of `instance_id` at `position_ms`, preserving pause state.
#[tauri::command]
pub async fn seek_instance(
    state: State<'_, AudioState>,
    instance_id: u32,
    position_ms: u64,
) -> Result<(), String> {
    let master_vol = *state
        .master_volume
        .lock()
        .map_err(|_| AppError::LockPoisoned("master volume"))?;
    let mut sinks = state
        .sinks
        .lock()
        .map_err(|_| AppError::LockPoisoned("sinks"))?;

    let Some(instance) = sinks.get_mut(&instance_id) else {
        return Ok(());
    };

    let was_paused = instance.sink.is_paused();
    instance.sink.stop();

    let device_name = state
        .current_device_name
        .lock()
        .map_err(|_| AppError::LockPoisoned("current device"))?
        .clone();
    let handle = state.get_or_create_stream_handle(&device_name)?;
    let Ok(new_sink) = Sink::try_new(&handle) else {
        return Ok(());
    };
    let Ok(source) = SymphoniaSource::new(&instance.path, Some(Duration::from_millis(position_ms)))
    else {
        return Ok(());
    };

    let new_sink = Arc::new(new_sink);
    let new_levels = Arc::new(Mutex::new(LevelData {
        peak: 0.0,
        rms: 0.0,
        volume: instance.volume,
        last_update: Instant::now(),
    }));

    let metered_source = LevelMeter::new(source, Arc::clone(&new_levels));
    new_sink.append(metered_source);

    state
        .meter_manager
        .add_meter(Arc::clone(&new_levels), Arc::clone(&new_sink));

    new_sink.set_volume(instance.volume * master_vol);

    if was_paused {
        new_sink.pause();
    }

    instance.sink = new_sink;
    instance.start_time = Instant::now();
    instance.base_offset = Duration::from_millis(position_ms);
    instance.levels = new_levels;

    Ok(())
}

/// Stops every playing instance and clears the active sinks map.
#[tauri::command]
pub async fn stop_all(state: State<'_, AudioState>) -> Result<(), String> {
    let mut sinks = state
        .sinks
        .lock()
        .map_err(|_| AppError::LockPoisoned("sinks"))?;
    for instance in sinks.values() {
        instance.sink.stop();
    }
    sinks.clear();
    Ok(())
}

/// Updates the stored volume of every instance belonging to `button_id`.
#[tauri::command]
pub async fn update_button_volume(
    state: State<'_, AudioState>,
    button_id: String,
    volume: f32,
) -> Result<(), String> {
    let master_vol = *state
        .master_volume
        .lock()
        .map_err(|_| AppError::LockPoisoned("master volume"))?;
    let mut sinks = state
        .sinks
        .lock()
        .map_err(|_| AppError::LockPoisoned("sinks"))?;

    for instance in sinks
        .values_mut()
        .filter(|instance| instance.button_id == button_id)
    {
        instance.volume = volume;
        instance.sink.set_volume(volume * master_vol);
        if let Ok(mut levels_data) = instance.levels.lock() {
            levels_data.volume = volume;
        }
    }

    Ok(())
}

/// Copies a user-selected sound into the app sounds directory and returns its path.
///
/// Existing files with the same name get a Unix timestamp suffix to avoid overwrites.
#[tauri::command]
pub async fn save_sound_file(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let source_path = Path::new(&path);
    if !source_path.exists() {
        return Err(AppError::SourceNotFound(path).into());
    }

    let file_name = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| AppError::InvalidFileName(path.clone()))?;

    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::AppDataDir(e.to_string()))?;
    let sounds_dir = app_data_dir.join("sounds");

    if !sounds_dir.exists() {
        fs::create_dir_all(&sounds_dir).map_err(AppError::CreateSoundsDir)?;
    }

    let mut dest_path = sounds_dir.join(file_name);

    if dest_path.exists() {
        let stem = source_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("sound");
        let extension = source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);

        let new_file_name = format!("{stem}_{timestamp}.{extension}");
        dest_path = sounds_dir.join(new_file_name);
    }

    fs::copy(source_path, &dest_path).map_err(AppError::CopyFile)?;

    Ok(dest_path.to_string_lossy().to_string())
}

/// Deletes a sound file from disk; missing files are ignored.
#[tauri::command]
pub fn delete_sound_file(_app: tauri::AppHandle, path: String) -> Result<(), String> {
    let file_path = Path::new(&path);

    if !file_path.exists() {
        return Ok(());
    }

    fs::remove_file(file_path).map_err(AppError::DeleteFile)?;

    Ok(())
}
