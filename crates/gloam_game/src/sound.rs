//! Audio playback for synthesized SFX and music. Synthesis runs on a background thread at
//! startup so the first frame is never delayed.

use crate::persist::Settings;
use bevy::audio::{AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::prelude::*;
use gloam_assets::audio::{Sfx, Track, music_wav, sfx_wav};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Bank = (Vec<(Sfx, Vec<u8>)>, Vec<(Track, Vec<u8>)>);

#[derive(Resource, Default)]
pub struct Audio {
    pending: Option<Arc<Mutex<Option<Bank>>>>,
    sfx: HashMap<Sfx, Handle<AudioSource>>,
    music: HashMap<Track, Handle<AudioSource>>,
    /// What should be playing.
    pub want: Option<Track>,
    playing: Option<Track>,
    queue: Vec<Sfx>,
}

impl Audio {
    pub fn play(&mut self, s: Sfx) {
        if self.queue.len() < 8 && !self.queue.contains(&s) {
            self.queue.push(s);
        }
    }
}

#[derive(Component)]
struct MusicPlayer;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Audio>()
            .add_systems(Startup, start_synthesis)
            .add_systems(Update, (receive_bank, drive_audio).chain());
    }
}

fn start_synthesis(mut audio: ResMut<Audio>) {
    let slot = Arc::new(Mutex::new(None));
    let out = slot.clone();
    std::thread::spawn(move || {
        let sfx = Sfx::ALL.iter().map(|s| (*s, sfx_wav(*s))).collect();
        let music = Track::ALL.iter().map(|t| (*t, music_wav(*t))).collect();
        if let Ok(mut g) = out.lock() {
            *g = Some((sfx, music));
        }
    });
    audio.pending = Some(slot);
}

fn receive_bank(mut audio: ResMut<Audio>, mut sources: ResMut<Assets<AudioSource>>) {
    let Some(slot) = audio.pending.clone() else {
        return;
    };
    let bank = slot.lock().ok().and_then(|mut g| g.take());
    if let Some((sfx, music)) = bank {
        for (s, bytes) in sfx {
            let h = sources.add(AudioSource {
                bytes: Arc::from(bytes),
            });
            audio.sfx.insert(s, h);
        }
        for (t, bytes) in music {
            let h = sources.add(AudioSource {
                bytes: Arc::from(bytes),
            });
            audio.music.insert(t, h);
        }
        audio.pending = None;
    }
}

fn drive_audio(
    mut commands: Commands,
    mut audio: ResMut<Audio>,
    settings: Res<Settings>,
    mut music_q: Query<(Entity, &mut AudioSink), With<MusicPlayer>>,
) {
    let queue = std::mem::take(&mut audio.queue);
    if settings.sfx > 0.01 {
        for s in queue {
            if let Some(h) = audio.sfx.get(&s) {
                commands.spawn((
                    AudioPlayer(h.clone()),
                    PlaybackSettings {
                        volume: Volume::Linear(settings.sfx),
                        ..PlaybackSettings::DESPAWN
                    },
                ));
            }
        }
    }
    if audio.want != audio.playing && !audio.music.is_empty() {
        for (e, _) in &music_q {
            commands.entity(e).despawn();
        }
        if let Some(t) = audio.want
            && let Some(h) = audio.music.get(&t)
        {
            commands.spawn((
                MusicPlayer,
                AudioPlayer(h.clone()),
                PlaybackSettings {
                    volume: Volume::Linear(settings.music),
                    ..PlaybackSettings::LOOP
                },
            ));
        }
        audio.playing = audio.want;
        return;
    }
    if settings.is_changed() {
        for (_, mut sink) in &mut music_q {
            sink.set_volume(Volume::Linear(settings.music));
        }
    }
}

/// Pause/resume all music (Android background).
pub fn set_paused(music_q: &Query<&AudioSink>, paused: bool) {
    for sink in music_q {
        if paused { sink.pause() } else { sink.play() }
    }
}
