//! Device-independent A2D audio resources. Kira and its device are confined to a worker.
use crate::images::Table;
use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween,
    sound::{
        PlaybackState,
        static_sound::{StaticSoundData, StaticSoundHandle},
        streaming::{StreamingSoundData, StreamingSoundHandle},
    },
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Debug, Clone)]
struct Asset {
    path: PathBuf,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Pending,
    Playing,
    Paused,
    Stopped,
    Failed,
}
#[derive(Debug, Clone, Copy)]
struct Snapshot {
    state: State,
    position: f64,
    length: f64,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            state: State::Pending,
            position: 0.0,
            length: 0.0,
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum PlaybackKind {
    Sound,
    Music,
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum Action {
    Stop,
    Pause,
    Resume,
    Volume(f32),
    Pitch(f32),
    Pan(f32),
}
enum Command {
    Initialize,
    LoadSound(i64, PathBuf),
    LoadMusic(i64, PathBuf),
    Unload(i64, PlaybackKind),
    Play(i64, i64, PlaybackKind, bool),
    Control(i64, Action),
    Master(f32),
    Shutdown,
}
struct Worker {
    tx: Sender<Command>,
    join: Option<JoinHandle<()>>,
    snapshots: Arc<Mutex<HashMap<i64, Snapshot>>>,
    ready: Arc<Mutex<bool>>,
}
impl Worker {
    fn new(master: f32) -> Self {
        let (tx, rx) = mpsc::channel();
        let snapshots = Arc::new(Mutex::new(HashMap::new()));
        let ready = Arc::new(Mutex::new(false));
        let s = snapshots.clone();
        let r = ready.clone();
        let join = thread::Builder::new()
            .name("a2d-audio".into())
            .spawn(move || worker_loop(rx, s, r, master))
            .ok();
        Self {
            tx,
            join,
            snapshots,
            ready,
        }
    }
    fn send(&self, command: Command) -> Result<(), String> {
        self.tx
            .send(command)
            .map_err(|_| "audio worker has stopped".into())
    }
    fn close(&mut self) {
        let _ = self.tx.send(Command::Shutdown);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        if let Ok(mut ready) = self.ready.lock() {
            *ready = false;
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.close();
    }
}

/// Typed resource owner. It never initializes a device during construction.
pub struct AudioSystem {
    sounds: Table<Asset>,
    music: Table<Asset>,
    sound_voices: Table<()>,
    music_voices: Table<()>,
    worker: Option<Worker>,
    master: f32,
}
impl std::fmt::Debug for AudioSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioSystem")
            .field("sound_count", &self.sounds.live_ids().len())
            .field("music_count", &self.music.live_ids().len())
            .field("ready", &self.is_ready())
            .finish()
    }
}
impl Default for AudioSystem {
    fn default() -> Self {
        Self {
            sounds: Table::new(3),
            music: Table::new(4),
            sound_voices: Table::new(5),
            music_voices: Table::new(6),
            worker: None,
            master: 1.0,
        }
    }
}
impl AudioSystem {
    fn worker(&mut self) -> &mut Worker {
        let master = self.master;
        self.worker.get_or_insert_with(|| Worker::new(master))
    }
    pub fn initialize(&mut self) -> Result<(), String> {
        self.worker().send(Command::Initialize)
    }
    pub fn is_ready(&self) -> bool {
        self.worker
            .as_ref()
            .and_then(|w| w.ready.lock().ok().map(|r| *r))
            .unwrap_or(false)
    }
    pub fn load_sound(&mut self, path: &Path) -> Result<i64, String> {
        validate_path(path)?;
        let asset = Asset {
            path: path.to_path_buf(),
        };
        let id = self.sounds.insert(asset.clone());
        if let Err(e) = self.worker().send(Command::LoadSound(id, asset.path)) {
            self.sounds.remove(id);
            return Err(e);
        }
        Ok(id)
    }
    pub fn load_music(&mut self, path: &Path) -> Result<i64, String> {
        validate_path(path)?;
        let asset = Asset {
            path: path.to_path_buf(),
        };
        let id = self.music.insert(asset.clone());
        if let Err(e) = self.worker().send(Command::LoadMusic(id, asset.path)) {
            self.music.remove(id);
            return Err(e);
        }
        Ok(id)
    }
    pub fn sound_ready(&self, id: i64) -> Result<bool, String> {
        self.sounds.get(id).ok_or("invalid or stale Sound handle")?;
        Ok(self
            .worker
            .as_ref()
            .and_then(|w| {
                w.snapshots
                    .lock()
                    .ok()?
                    .get(&id)
                    .map(|v| v.state != State::Pending && v.state != State::Failed)
            })
            .unwrap_or(false))
    }
    pub fn music_ready(&self, id: i64) -> Result<bool, String> {
        self.music.get(id).ok_or("invalid or stale Music handle")?;
        Ok(self
            .worker
            .as_ref()
            .and_then(|w| {
                w.snapshots
                    .lock()
                    .ok()?
                    .get(&id)
                    .map(|v| v.state != State::Pending && v.state != State::Failed)
            })
            .unwrap_or(false))
    }
    pub fn unload_sound(&mut self, id: i64) -> Result<(), String> {
        self.sounds
            .remove(id)
            .ok_or("invalid or stale Sound handle")?;
        self.worker()
            .send(Command::Unload(id, PlaybackKind::Sound))?;
        Ok(())
    }
    pub fn unload_music(&mut self, id: i64) -> Result<(), String> {
        self.music
            .remove(id)
            .ok_or("invalid or stale Music handle")?;
        self.worker()
            .send(Command::Unload(id, PlaybackKind::Music))?;
        Ok(())
    }
    pub fn play_sound(&mut self, id: i64) -> Result<i64, String> {
        self.sounds.get(id).ok_or("invalid or stale Sound handle")?;
        let voice = self.sound_voices.insert(());
        self.worker()
            .send(Command::Play(id, voice, PlaybackKind::Sound, false))?;
        Ok(voice)
    }
    pub fn play_music(&mut self, id: i64, looping: bool) -> Result<i64, String> {
        self.music.get(id).ok_or("invalid or stale Music handle")?;
        let voice = self.music_voices.insert(());
        self.worker()
            .send(Command::Play(id, voice, PlaybackKind::Music, looping))?;
        Ok(voice)
    }
    pub(crate) fn control(
        &mut self,
        id: i64,
        kind: PlaybackKind,
        action: Action,
    ) -> Result<(), String> {
        let valid = match kind {
            PlaybackKind::Sound => self.sound_voices.get(id).is_some(),
            PlaybackKind::Music => self.music_voices.get(id).is_some(),
        };
        if !valid {
            return Err("invalid or stale playback handle".into());
        }
        self.worker().send(Command::Control(id, action))
    }
    pub(crate) fn is_playing(&self, id: i64, kind: PlaybackKind) -> Result<bool, String> {
        let valid = match kind {
            PlaybackKind::Sound => self.sound_voices.get(id).is_some(),
            PlaybackKind::Music => self.music_voices.get(id).is_some(),
        };
        if !valid {
            return Err("invalid or stale playback handle".into());
        }
        Ok(self
            .worker
            .as_ref()
            .and_then(|w| {
                w.snapshots
                    .lock()
                    .ok()?
                    .get(&id)
                    .map(|s| s.state == State::Playing)
            })
            .unwrap_or(false))
    }
    pub fn is_sound_playing(&self, id: i64) -> Result<bool, String> {
        self.is_playing(id, PlaybackKind::Sound)
    }
    pub fn is_music_playing(&self, id: i64) -> Result<bool, String> {
        self.is_playing(id, PlaybackKind::Music)
    }
    pub fn music_time(&self, id: i64, length: bool) -> Result<f64, String> {
        self.music_voices
            .get(id)
            .ok_or("invalid or stale MusicPlayback handle")?;
        Ok(self
            .worker
            .as_ref()
            .and_then(|w| {
                w.snapshots
                    .lock()
                    .ok()?
                    .get(&id)
                    .map(|s| if length { s.length } else { s.position })
            })
            .unwrap_or(0.0))
    }
    pub fn set_master(&mut self, value: f32) -> Result<(), String> {
        check_unit(value, "master volume")?;
        self.master = value;
        if let Some(w) = &self.worker {
            w.send(Command::Master(value))?;
        }
        Ok(())
    }
    pub fn master(&self) -> f32 {
        self.master
    }
    pub fn close(&mut self) {
        if let Some(mut w) = self.worker.take() {
            w.close();
        }
        // Bump generations by removing every resource; old handles cannot become valid again.
        for id in self.sounds.live_ids() {
            let _ = self.sounds.remove(id);
        }
        for id in self.music.live_ids() {
            let _ = self.music.remove(id);
        }
        for id in self.sound_voices.live_ids() {
            let _ = self.sound_voices.remove(id);
        }
        for id in self.music_voices.live_ids() {
            let _ = self.music_voices.remove(id);
        }
    }
}
impl Drop for AudioSystem {
    fn drop(&mut self) {
        self.close();
    }
}

pub(crate) fn validate_unit(value: f32, label: &str) -> Result<(), String> {
    check_unit(value, label)
}
pub(crate) fn validate_pitch(value: f32) -> Result<(), String> {
    if value.is_finite() && (0.25..=4.0).contains(&value) {
        Ok(())
    } else {
        Err("pitch must be between 0.25 and 4".into())
    }
}
pub(crate) fn validate_pan(value: f32) -> Result<(), String> {
    if value.is_finite() && (-1.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err("pan must be between -1 and 1".into())
    }
}
fn check_unit(value: f32, label: &str) -> Result<(), String> {
    if value.is_finite() && (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(format!("{label} must be between 0 and 1"))
    }
}
fn validate_path(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("audio file does not exist: {}", path.display()));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !["wav", "ogg", "oga", "mp3", "flac"].contains(&ext.as_str()) {
        return Err(format!("unsupported audio extension: .{ext}"));
    }
    Ok(())
}

enum Voice {
    Sound(StaticSoundHandle),
    Music(StreamingSoundHandle<kira::sound::FromFileError>),
}
fn worker_loop(
    rx: Receiver<Command>,
    snapshots: Arc<Mutex<HashMap<i64, Snapshot>>>,
    ready: Arc<Mutex<bool>>,
    initial_master: f32,
) {
    let mut manager: Option<AudioManager<DefaultBackend>> = None;
    let mut master = initial_master;
    let mut sounds: HashMap<i64, StaticSoundData> = HashMap::new();
    let mut music: HashMap<i64, (PathBuf, f64)> = HashMap::new();
    let mut voices: HashMap<i64, Voice> = HashMap::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(Command::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Command::Initialize) => {
                match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
                    Ok(mut m) => {
                        m.main_track().set_volume(db(master), Tween::default());
                        manager = Some(m);
                        if let Ok(mut r) = ready.lock() {
                            *r = true;
                        }
                    }
                    Err(e) => {
                        tracing::warn!(error=%e,"A2D audio device unavailable");
                        if let Ok(mut r) = ready.lock() {
                            *r = false;
                        }
                    }
                }
            }
            Ok(Command::LoadSound(id, path)) => match StaticSoundData::from_file(path) {
                Ok(data) => {
                    sounds.insert(id, data);
                    put(
                        &snapshots,
                        id,
                        Snapshot {
                            state: State::Stopped,
                            ..Snapshot::default()
                        },
                    );
                }
                Err(e) => {
                    tracing::warn!(error=%e,"A2D sound decode failed");
                    put(
                        &snapshots,
                        id,
                        Snapshot {
                            state: State::Failed,
                            ..Snapshot::default()
                        },
                    );
                }
            },
            Ok(Command::LoadMusic(id, path)) => match StreamingSoundData::from_file(&path) {
                Ok(data) => {
                    let length = data.duration().as_secs_f64();
                    music.insert(id, (path, length));
                    put(
                        &snapshots,
                        id,
                        Snapshot {
                            state: State::Stopped,
                            length,
                            ..Snapshot::default()
                        },
                    );
                }
                Err(e) => {
                    tracing::warn!(error=%e,"A2D music decode failed");
                    put(
                        &snapshots,
                        id,
                        Snapshot {
                            state: State::Failed,
                            ..Snapshot::default()
                        },
                    );
                }
            },
            Ok(Command::Unload(id, kind)) => match kind {
                PlaybackKind::Sound => {
                    sounds.remove(&id);
                }
                PlaybackKind::Music => {
                    music.remove(&id);
                }
            },
            Ok(Command::Play(asset, voice, kind, looping)) => {
                if manager.is_none() {
                    match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
                        Ok(mut m) => {
                            m.main_track().set_volume(db(master), Tween::default());
                            manager = Some(m);
                            if let Ok(mut r) = ready.lock() {
                                *r = true;
                            }
                        }
                        Err(e) => {
                            tracing::warn!(error=%e,"A2D audio device unavailable");
                            put(
                                &snapshots,
                                voice,
                                Snapshot {
                                    state: State::Failed,
                                    ..Snapshot::default()
                                },
                            );
                            continue;
                        }
                    }
                }
                let Some(m) = manager.as_mut() else { continue };
                match kind {
                    PlaybackKind::Sound => {
                        if let Some(data) = sounds.get(&asset) {
                            match m.play(data.clone()) {
                                Ok(h) => {
                                    voices.insert(voice, Voice::Sound(h));
                                    put(
                                        &snapshots,
                                        voice,
                                        Snapshot {
                                            state: State::Playing,
                                            length: data.duration().as_secs_f64(),
                                            ..Snapshot::default()
                                        },
                                    );
                                }
                                Err(e) => {
                                    tracing::warn!(error=%e,"sound playback failed");
                                    put(
                                        &snapshots,
                                        voice,
                                        Snapshot {
                                            state: State::Failed,
                                            ..Snapshot::default()
                                        },
                                    );
                                }
                            }
                        }
                    }
                    PlaybackKind::Music => {
                        if let Some((path, length)) = music.get(&asset) {
                            match StreamingSoundData::from_file(path)
                                .map(|d| if looping { d.loop_region(..) } else { d })
                                .map_err(|e| e.to_string())
                                .and_then(|data| m.play(data).map_err(|e| e.to_string()))
                            {
                                Ok(h) => {
                                    voices.insert(voice, Voice::Music(h));
                                    put(
                                        &snapshots,
                                        voice,
                                        Snapshot {
                                            state: State::Playing,
                                            length: *length,
                                            ..Snapshot::default()
                                        },
                                    );
                                }
                                Err(e) => {
                                    tracing::warn!(error=%e,"music playback failed");
                                    put(
                                        &snapshots,
                                        voice,
                                        Snapshot {
                                            state: State::Failed,
                                            ..Snapshot::default()
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
            }
            Ok(Command::Control(id, action)) => {
                if let Some(v) = voices.get_mut(&id) {
                    match (v, action) {
                        (Voice::Sound(h), Action::Stop) => h.stop(Tween::default()),
                        (Voice::Music(h), Action::Stop) => h.stop(Tween::default()),
                        (Voice::Sound(h), Action::Pause) => h.pause(Tween::default()),
                        (Voice::Music(h), Action::Pause) => h.pause(Tween::default()),
                        (Voice::Sound(h), Action::Resume) => h.resume(Tween::default()),
                        (Voice::Music(h), Action::Resume) => h.resume(Tween::default()),
                        (Voice::Sound(h), Action::Volume(x)) => {
                            h.set_volume(db(x), Tween::default())
                        }
                        (Voice::Music(h), Action::Volume(x)) => {
                            h.set_volume(db(x), Tween::default())
                        }
                        (Voice::Sound(h), Action::Pitch(x)) => {
                            h.set_playback_rate(x as f64, Tween::default())
                        }
                        (Voice::Music(h), Action::Pitch(x)) => {
                            h.set_playback_rate(x as f64, Tween::default())
                        }
                        (Voice::Sound(h), Action::Pan(x)) => h.set_panning(x, Tween::default()),
                        _ => {}
                    }
                }
            }
            Ok(Command::Master(value)) => {
                master = value;
                if let Some(m) = manager.as_mut() {
                    m.main_track().set_volume(db(value), Tween::default());
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if let Ok(mut map) = snapshots.lock() {
            for (id, voice) in &mut voices {
                let s = map.entry(*id).or_default();
                match voice {
                    Voice::Sound(h) => {
                        s.state = convert(h.state());
                        s.position = h.position();
                    }
                    Voice::Music(h) => {
                        s.state = convert(h.state());
                        s.position = h.position();
                        if let Some(error) = h.pop_error() {
                            tracing::warn!(%error, playback_id = id, "A2D streaming decoder error");
                        }
                    }
                }
            }
        }
        voices.retain(|id, v| {
            let state = match v {
                Voice::Sound(h) => h.state(),
                Voice::Music(h) => h.state(),
            };
            let alive = state != PlaybackState::Stopped;
            if !alive {
                if let Ok(mut map) = snapshots.lock() {
                    map.entry(*id).or_default().state = State::Stopped;
                }
            }
            alive
        });
    }
    voices.clear();
    sounds.clear();
    music.clear();
    manager.take();
    if let Ok(mut r) = ready.lock() {
        *r = false;
    }
}
fn put(map: &Arc<Mutex<HashMap<i64, Snapshot>>>, id: i64, value: Snapshot) {
    if let Ok(mut m) = map.lock() {
        m.insert(id, value);
    }
}
fn convert(s: PlaybackState) -> State {
    match s {
        PlaybackState::Playing
        | PlaybackState::Pausing
        | PlaybackState::Resuming
        | PlaybackState::Stopping => State::Playing,
        PlaybackState::Paused | PlaybackState::WaitingToResume => State::Paused,
        PlaybackState::Stopped => State::Stopped,
    }
}
fn db(v: f32) -> Decibels {
    if v <= 0.0 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * v.log10())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread, time::Instant};
    fn asset(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("examples/assets")
            .join(name)
    }
    #[test]
    fn invalid_paths_and_unsupported_extensions_are_rejected() {
        assert!(validate_path(Path::new("missing.wav")).is_err());
        assert!(validate_path(Path::new("unsupported.xyz")).is_err());
    }
    #[test]
    fn asynchronous_load_handles_are_typed_and_stale_after_unload() {
        let mut audio = AudioSystem::default();
        let id = audio.load_sound(&asset("audio_click.wav")).unwrap();
        assert!(audio.music_ready(id).is_err());
        let started = Instant::now();
        while !audio.sound_ready(id).unwrap() && started.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(audio.sound_ready(id).unwrap());
        let music_id = audio.load_music(&asset("music_loop.wav")).unwrap();
        let started = Instant::now();
        while !audio.music_ready(music_id).unwrap() && started.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(audio.music_ready(music_id).unwrap());
        assert!(audio.unload_sound(id).is_ok());
        assert!(audio.sound_ready(id).is_err());
        assert!(audio.play_sound(id).is_err());
        audio.close();
        assert!(audio.music_ready(music_id).is_err());
    }
    #[test]
    fn volume_pan_pitch_and_master_validation_are_bounded() {
        assert!(check_unit(0.0, "volume").is_ok());
        assert!(check_unit(1.0, "volume").is_ok());
        assert!(check_unit(-0.1, "volume").is_err());
        assert!(check_unit(f32::NAN, "volume").is_err());
        assert!(validate_pan(-1.0).is_ok());
        assert!(validate_pan(1.0).is_ok());
        assert!(validate_pan(1.01).is_err());
        assert!(validate_pitch(0.25).is_ok());
        assert!(validate_pitch(4.0).is_ok());
        assert!(validate_pitch(0.0).is_err());
        assert!(validate_pitch(f32::INFINITY).is_err());
        assert_eq!(db(0.0), Decibels::SILENCE);
        let mut audio = AudioSystem::default();
        audio.set_master(0.35).unwrap();
        assert_eq!(audio.master(), 0.35);
        assert!(audio.set_master(1.1).is_err());
    }
    #[test]
    fn streamed_track_duration_is_reported_from_decoder_metadata() {
        let stream = StreamingSoundData::from_file(asset("music_loop.wav")).unwrap();
        assert!((7.99..=8.01).contains(&stream.duration().as_secs_f64()));
    }
    #[test]
    fn close_invalidates_asset_generations_without_a_device() {
        let mut audio = AudioSystem::default();
        let sound = audio.load_sound(&asset("audio_click.wav")).unwrap();
        audio.close();
        assert!(audio.sound_ready(sound).is_err());
        let next = audio.load_sound(&asset("audio_click.wav")).unwrap();
        assert_ne!(sound, next);
        audio.close();
    }
    #[test]
    fn playback_handle_tables_reject_stale_generations() {
        let mut voices = Table::new(5);
        let first = voices.insert(());
        assert!(voices.remove(first).is_some());
        let second = voices.insert(());
        assert_ne!(first, second);
        assert!(voices.get(first).is_none());
        assert!(voices.get(second).is_some());
    }
    #[test]
    fn mock_backend_playback_owns_data_after_the_asset_slot_is_unloaded() {
        use kira::backend::mock::{MockBackend, MockBackendSettings};
        let mut manager = AudioManager::<MockBackend>::new(AudioManagerSettings {
            backend_settings: MockBackendSettings {
                sample_rate: 44_100,
            },
            ..AudioManagerSettings::default()
        })
        .unwrap();
        let mut assets = Table::new(3);
        let asset = assets.insert(StaticSoundData::from_file(asset("audio_chime.wav")).unwrap());
        let data = assets
            .remove(asset)
            .expect("asset is resident before playback");
        let mut handle = manager
            .play(data)
            .expect("mock backend accepts playback without a device");
        assert_ne!(handle.state(), PlaybackState::Stopped);
        handle.stop(Tween::default());
        drop(manager);
    }
    #[test]
    fn backend_playback_phases_map_to_stable_queries() {
        assert_eq!(convert(PlaybackState::Playing), State::Playing);
        assert_eq!(convert(PlaybackState::Pausing), State::Playing);
        assert_eq!(convert(PlaybackState::Paused), State::Paused);
        assert_eq!(convert(PlaybackState::WaitingToResume), State::Paused);
        assert_eq!(convert(PlaybackState::Resuming), State::Playing);
        assert_eq!(convert(PlaybackState::Stopping), State::Playing);
        assert_eq!(convert(PlaybackState::Stopped), State::Stopped);
    }
}
