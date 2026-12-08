use steel::rvals::{as_underlying_type, Custom, CustomType, Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

#[cfg(feature = "audio")]
use std::cell::RefCell;
#[cfg(feature = "audio")]
use std::collections::HashMap;
#[cfg(feature = "audio")]
use std::path::PathBuf;
#[cfg(feature = "audio")]
use steel::rvals::{FromSteelVal, IntoSteelVal};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MqSound(pub u64);

impl Custom for MqSound {
    fn fmt(&self) -> Option<std::result::Result<String, std::fmt::Error>> {
        Some(Ok(format!("#<sound #{}>", self.0)))
    }

    fn equality_hint(&self, other: &dyn CustomType) -> bool {
        as_underlying_type::<Self>(other)
            .map(|o| self == o)
            .unwrap_or(false)
    }
}

#[cfg(feature = "audio")]
mod backend {
    use super::*;
    use crate::runtime::assets;
    use crate::types::{steel_to_bool, steel_to_f32, steel_to_symbol_or_str};
    use macroquad::audio::{
        load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
    };

    #[derive(Default)]
    struct SoundRegistry {
        next_id: u64,
        sounds: HashMap<u64, Sound>,
        paths: HashMap<PathBuf, u64>,
    }

    fn block_on_sync<F: std::future::Future>(fut: F) -> F::Output {
        use std::pin::pin;
        use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
        const VTABLE: RawWakerVTable =
            RawWakerVTable::new(|p| RawWaker::new(p, &VTABLE), |_| {}, |_| {}, |_| {});
        let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(fut);
        loop {
            if let Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                return out;
            }
            std::thread::yield_now();
        }
    }

    thread_local! {
        static SOUNDS: RefCell<SoundRegistry> = RefCell::new(SoundRegistry::default());
    }

    pub fn register_audio(module: &mut BuiltInModule) {
        module
            .register_fn("audio-enabled?", || -> bool { true })
            .register_fn("load-sound", |path: SteelVal| -> Result<SteelVal> {
                let raw = steel_to_symbol_or_str(&path)?;
                let resolved = assets::resolve_asset_path(&raw);
                let canonical =
                    std::fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());

                if let Some(id) = SOUNDS.with(|s| s.borrow().paths.get(&canonical).copied()) {
                    return MqSound(id).into_steelval();
                }

                let bytes = std::fs::read(&resolved).map_err(|e| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Io,
                        format!("load-sound: failed to read {:?}: {}", resolved, e),
                    )
                })?;
                let sound = block_on_sync(load_sound_from_bytes(&bytes)).map_err(|e| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("load-sound: failed to decode {:?}: {}", resolved, e),
                    )
                })?;

                let id = SOUNDS.with(|s| {
                    let mut reg = s.borrow_mut();
                    reg.next_id += 1;
                    let id = reg.next_id;
                    reg.sounds.insert(id, sound);
                    reg.paths.insert(canonical, id);
                    id
                });
                MqSound(id).into_steelval()
            })
            .register_fn(
                "play-sound",
                |sound: SteelVal, looped: SteelVal, volume: SteelVal| -> Result<()> {
                    let handle = MqSound::from_steelval(&sound)?;
                    let lp = steel_to_bool(&looped)?;
                    let vol = steel_to_f32(&volume)?;
                    SOUNDS
                        .with(|s| {
                            s.borrow().sounds.get(&handle.0).map(|snd| {
                                play_sound(
                                    snd,
                                    PlaySoundParams {
                                        looped: lp,
                                        volume: vol,
                                    },
                                );
                            })
                        })
                        .ok_or_else(|| {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("play-sound: invalid sound handle #{}", handle.0),
                            )
                        })
                },
            )
            .register_fn("stop-sound", |sound: SteelVal| -> Result<()> {
                let handle = MqSound::from_steelval(&sound)?;
                SOUNDS
                    .with(|s| s.borrow().sounds.get(&handle.0).map(stop_sound))
                    .ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!("stop-sound: invalid sound handle #{}", handle.0),
                        )
                    })
            })
            .register_fn(
                "set-sound-volume!",
                |sound: SteelVal, volume: SteelVal| -> Result<()> {
                    let handle = MqSound::from_steelval(&sound)?;
                    let vol = steel_to_f32(&volume)?;
                    SOUNDS
                        .with(|s| {
                            s.borrow()
                                .sounds
                                .get(&handle.0)
                                .map(|snd| set_sound_volume(snd, vol))
                        })
                        .ok_or_else(|| {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("set-sound-volume!: invalid sound handle #{}", handle.0),
                            )
                        })
                },
            )
            .register_fn("unload-sound!", |sound: SteelVal| -> Result<bool> {
                let handle = MqSound::from_steelval(&sound)?;
                Ok(SOUNDS.with(|s| {
                    let mut reg = s.borrow_mut();
                    if reg.sounds.remove(&handle.0).is_some() {
                        reg.paths.retain(|_, v| *v != handle.0);
                        true
                    } else {
                        false
                    }
                }))
            });
    }
}

#[cfg(not(feature = "audio"))]
mod backend {
    use super::*;

    pub fn register_audio(module: &mut BuiltInModule) {
        module
            .register_fn("audio-enabled?", || -> bool { false })
            .register_fn("load-sound", |_path: SteelVal| -> Result<SteelVal> {
                stop!(
                    Generic => "audio support is disabled; rebuild scheme_3d with `--features audio`"
                )
            })
            .register_fn(
                "play-sound",
                |_sound: SteelVal, _looped: SteelVal, _volume: SteelVal| -> Result<()> {
                    stop!(
                        Generic => "audio support is disabled; rebuild scheme_3d with `--features audio`"
                    )
                },
            )
            .register_fn("stop-sound", |_sound: SteelVal| -> Result<()> {
                stop!(
                    Generic => "audio support is disabled; rebuild scheme_3d with `--features audio`"
                )
            })
            .register_fn(
                "set-sound-volume!",
                |_sound: SteelVal, _volume: SteelVal| -> Result<()> {
                    stop!(
                        Generic => "audio support is disabled; rebuild scheme_3d with `--features audio`"
                    )
                },
            )
            .register_fn("unload-sound!", |_sound: SteelVal| -> Result<bool> {
                Ok(false)
            });
    }
}

pub fn register(module: &mut BuiltInModule) {
    module.register_type::<MqSound>("sound?");
    backend::register_audio(module);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "sound?",
            "audio-enabled?",
            "load-sound",
            "play-sound",
            "stop-sound",
            "set-sound-volume!",
            "unload-sound!",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing audio fn: {expected}"
            );
        }
    }
}
