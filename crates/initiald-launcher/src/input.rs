//! The input thread (`rea_launcher_native::feeder`) with the cabinet's pad
//! layout, and windowsarcadeloader's line format as a [`Wire`]: while a
//! Windows game runs, its stick lines go to the loader's input pipe and
//! the force feedback it sends back to the wheel. The native loaders read
//! SDL themselves.

use initiald_core::input::{Button, StickLayout, apply_default_h_shifter, default_pad_map};
use initiald_core::launch::PlayerWheel;
use initiald_core::settings::Settings;
use rea_launcher::hub::HubPaths;
use rea_launcher::hub::bindings::Bindings;
use rea_launcher::wheel::{Source, WheelProfile};
use rea_launcher_native::feeder::{self, Frame, InputService, Tuning, Wire};

/// The player's pad layout: the cabinet's, with the changes saved in the
/// data folder's `controls.cfg`. A file that can't be read leaves the
/// cabinet's layout, and `warn` hears why.
pub fn bindings(paths: &HubPaths, warn: impl FnOnce(&str)) -> Bindings<Button> {
    let file = paths.controls_file();
    Bindings::load(&file, default_pad_map()).unwrap_or_else(|e| {
        warn(&format!(
            "{}: {e}; the default pad layout is used",
            file.display()
        ));
        Bindings::new(default_pad_map())
    })
}

/// Starts the input thread with the player's pad layout `bindings`,
/// preferring a saved `wheel.ini` in the data folder when present.
pub fn start(paths: &HubPaths, bindings: &Bindings<Button>) -> InputService {
    InputService::start_with_wheel_file(
        bindings.map().clone(),
        Some((Button::GearUp, Button::GearDown)),
        Some(paths.wheel_file()),
    )
}

/// Seeds Logitech Driving Force Shifter gates (buttons 12..=17) on the
/// input thread's active wheel profile when a compatible Logitech wheel base
/// is connected and has no H-shifter bound yet.
pub fn ensure_default_h_shifter(svc: &InputService) {
    if let Some((mut profile, live)) = svc.wheel_state()
        && let Some((_, state)) = live.first()
        && apply_default_h_shifter(&mut profile, state.buttons.len())
    {
        svc.set_wheel_profile(profile);
    }
}

/// The player's wheel and pad options for one run. An unset force
/// feedback strength is the game's own, or half of it on a direct-drive
/// base; a strength the player set plays on every wheel.
pub fn tuning(s: &Settings) -> Tuning {
    Tuning {
        deadzone: s.deadzone,
        lock: s.steering_lock,
        ffb_gain: s.force_feedback_gain(),
        direct_drive_gain: match s.force_feedback {
            Some(_) => None,
            None => Tuning::default().direct_drive_gain,
        },
        ..Tuning::default()
    }
}

/// The first wheel SDL sees, as lindbergh-loader and Flycast read it: its
/// calibration from `wheel.ini` (the data folder's, else the shared one;
/// else the SDK's guess), the cabinet buttons saved on it, and its paddles
/// (the saved gear buttons, else the known model's). `None` while the
/// input thread holds SDL, or without a wheel.
pub fn player_wheel(paths: &HubPaths) -> Option<PlayerWheel> {
    let w = feeder::find_wheel_with_profile(Some(&paths.wheel_file()))?;
    let saved = [paths.wheel_file(), HubPaths::shared_wheel_file()]
        .into_iter()
        .find_map(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| WheelProfile::<Button>::from_cfg(&t))
        .filter(|p| (p.wheel.vid, p.wheel.pid) == (w.vid, w.pid));
    let buttons: Vec<(Button, u32)> = saved
        .map(|p| {
            p.buttons
                .into_iter()
                .filter_map(|(b, bind)| {
                    (bind.source == Source::Wheel).then_some((b, bind.button as u32))
                })
                .collect()
        })
        .unwrap_or_default();
    let on_wheel = |target: Button| {
        buttons
            .iter()
            .find_map(|&(b, n)| (b == target).then_some(n as usize))
    };
    let paddles = on_wheel(Button::GearUp).zip(on_wheel(Button::GearDown));
    Some(PlayerWheel {
        emu: w.emu(paddles),
        buttons,
    })
}

/// windowsarcadeloader's stick line for one system profile family.
pub struct Wal(pub StickLayout);

impl Wire for Wal {
    fn encode(&mut self, f: &Frame) -> String {
        self.0.pipe_line_with_dpad(&f.controls, f.dpad) + "\n"
    }

    fn quit(&self) -> Option<&'static str> {
        Some("quit")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{Control, Controls, SteeringLock};

    #[test]
    fn settings_reach_the_input_thread_tuning() {
        let s = Settings {
            steering_lock: SteeringLock::Degrees(540),
            force_feedback: Some(50),
            deadzone: 0.1,
            ..Settings::default()
        };
        let t = tuning(&s);
        assert_eq!(t.lock, SteeringLock::Degrees(540));
        assert!((t.deadzone - 0.1).abs() < 1e-6);
        assert_eq!(t.ffb_gain, 0.5);
        assert_eq!(t.gain_for(0x0eb7, 0x0020), 0.5);

        let t = tuning(&Settings::default());
        assert_eq!(t.lock, SteeringLock::Degrees(270));
        assert_eq!(t.gain_for(0x046d, 0xc262), 1.0);
        assert_eq!(t.gain_for(0x0eb7, 0x0020), 0.5);
    }

    #[test]
    fn a_frame_is_one_line_of_the_profiles_stick() {
        let frame = Frame {
            controls: Controls {
                buttons: Button::View.bit(),
                accel: 1.0,
                ..Controls::default()
            },
            dpad: rea_launcher::pad::DPAD_UP | rea_launcher::pad::DPAD_RIGHT,
            ..Frame::default()
        };
        assert_eq!(
            Wal(StickLayout::RingEdge).encode(&frame),
            "p1 49 0 0 0 0 32767 0\n"
        );
        assert_eq!(
            Wal(StickLayout::Alls).encode(&frame),
            "p1 19 0 0 0 0 32767 0\n"
        );
        assert_eq!(Wal(StickLayout::Alls).quit(), Some("quit"));
    }
}
