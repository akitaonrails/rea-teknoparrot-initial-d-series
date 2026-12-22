//! The cabinet's buttons, the default pad layout, and the step from the
//! SDK's device-independent controls to what each loader reads.
//!
//! windowsarcadeloader's payloads read a virtual arcade stick per player
//! (its `wal_protocol`): buttons as bits, six axes. Which bit is which
//! cabinet button depends on the system profile; [`StickLayout`] holds the
//! two the Initial D profiles use (read from their `native_map`/`gamepad`
//! sections at the pinned commit).

use rea_launcher::wal::{self, Stick, button};
use rea_launcher::wheel::{
    Action, Binding, Control, Controls as Read, PadInput, PadMap, Source, WheelProfile,
};

/// `wal_protocol::button::KP0 << n` (`kp1`..`kp6`), read as the 6-speed
/// H-shifter gates by windowsarcadeloader's `hshifter::gear`.
const KP0: u32 = 1 << 17;
const KP1: u32 = KP0 << 1;
const KP2: u32 = KP0 << 2;
const KP3: u32 = KP0 << 3;
const KP4: u32 = KP0 << 4;
const KP5: u32 = KP0 << 5;
const KP6: u32 = KP0 << 6;

/// Every button an Initial D cabinet has (besides wheel and pedals), plus
/// the sequential shift a pad or paddles use instead of the H lever, and the
/// 6-speed H-shifter gates of Zero and THE ARCADE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Button {
    GearUp,
    GearDown,
    View,
    Start,
    Card,
    Coin,
    Test,
    Service,
    Gear1,
    Gear2,
    Gear3,
    Gear4,
    Gear5,
    Gear6,
}

impl Button {
    /// The six gates of Zero's and THE ARCADE's H-pattern shifter, in order.
    pub const H_SHIFTER: [Self; 6] = [
        Button::Gear1,
        Button::Gear2,
        Button::Gear3,
        Button::Gear4,
        Button::Gear5,
        Button::Gear6,
    ];
}

impl Control for Button {
    const ALL: &'static [Self] = &[
        Button::GearUp,
        Button::GearDown,
        Button::View,
        Button::Start,
        Button::Card,
        Button::Coin,
        Button::Test,
        Button::Service,
        Button::Gear1,
        Button::Gear2,
        Button::Gear3,
        Button::Gear4,
        Button::Gear5,
        Button::Gear6,
    ];

    fn key(self) -> &'static str {
        match self {
            Button::GearUp => "gear_up",
            Button::GearDown => "gear_down",
            Button::View => "view",
            Button::Start => "start",
            Button::Card => "card",
            Button::Coin => "coin",
            Button::Test => "test",
            Button::Service => "service",
            Button::Gear1 => "gear_1",
            Button::Gear2 => "gear_2",
            Button::Gear3 => "gear_3",
            Button::Gear4 => "gear_4",
            Button::Gear5 => "gear_5",
            Button::Gear6 => "gear_6",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Button::GearUp => "Shift up",
            Button::GearDown => "Shift down",
            Button::View => "View change",
            Button::Start => "Start",
            Button::Card => "Insert / remove card",
            Button::Coin => "Insert coin",
            Button::Test => "Operator test menu",
            Button::Service => "Service",
            Button::Gear1 => "Gear 1",
            Button::Gear2 => "Gear 2",
            Button::Gear3 => "Gear 3",
            Button::Gear4 => "Gear 4",
            Button::Gear5 => "Gear 5",
            Button::Gear6 => "Gear 6",
        }
    }

    fn bit(self) -> u32 {
        1 << Self::ALL.iter().position(|&b| b == self).expect("in ALL")
    }
}

/// Seeds Logitech Driving Force Shifter gates (buttons 12..=17 on G25, G27,
/// G29, G920 and G923 wheel bases) when `profile` has no H-shifter gate bound
/// yet and all six buttons are present and free.
pub fn apply_default_h_shifter(profile: &mut WheelProfile<Button>, button_count: usize) -> bool {
    const LOGITECH: u16 = 0x046d;
    const LOGITECH_SHIFTER_BASES: [u16; 6] = [0xc299, 0xc29b, 0xc24f, 0xc262, 0xc266, 0xc26e];
    if profile.wheel.vid != LOGITECH
        || !LOGITECH_SHIFTER_BASES.contains(&profile.wheel.pid)
        || button_count < 18
    {
        return false;
    }
    if profile
        .buttons
        .iter()
        .any(|(b, _)| Button::H_SHIFTER.contains(b))
    {
        return false;
    }
    if profile
        .buttons
        .iter()
        .any(|(_, bind)| bind.source == Source::Wheel && (12..=17).contains(&bind.button))
    {
        return false;
    }
    for (offset, gear) in Button::H_SHIFTER.into_iter().enumerate() {
        profile.buttons.push((
            gear,
            Binding {
                source: Source::Wheel,
                button: 12 + offset,
            },
        ));
    }
    true
}

/// Short summary of `profile`'s H-shifter bindings for the Controls page
/// (`"BUTTON 13-18"`, `"AUX BUTTON 1-6"`, `"6 GEARS"`, `"5/6 GEARS"`, `"-"`).
pub fn describe_h_shifter(profile: &WheelProfile<Button>) -> String {
    let gates: Vec<Binding> = Button::H_SHIFTER
        .into_iter()
        .filter_map(|gear| {
            profile
                .buttons
                .iter()
                .find_map(|&(b, bind)| (b == gear).then_some(bind))
        })
        .collect();
    if gates.is_empty() {
        return "-".into();
    }
    if gates.len() == Button::H_SHIFTER.len() {
        let first = gates[0];
        let consecutive = gates
            .iter()
            .enumerate()
            .all(|(i, b)| b.source == first.source && b.button == first.button + i);
        if consecutive {
            let prefix = match first.source {
                Source::Wheel => "BUTTON",
                Source::Aux => "AUX BUTTON",
            };
            return format!("{prefix} {}-{}", first.button + 1, first.button + 6);
        }
        return "6 GEARS".into();
    }
    format!("{}/6 GEARS", gates.len())
}

/// The cabinet buttons the Controls page lists although the default pad
/// layout leaves them free: the operator test menu and the service button,
/// so a player can put them on a wheel button, a USB button box or a spare
/// pad input (#54).
pub const UNBOUND: &[Button] = &[Button::Test, Button::Service];

/// The pad layout a player gets before changing anything: triggers for the
/// pedals, the left stick steers, shoulders shift, Y changes the view.
pub fn default_pad_map() -> PadMap<Button> {
    PadMap::with(&[
        (Action::Accelerate, &[PadInput::RightTrigger]),
        (Action::Brake, &[PadInput::LeftTrigger]),
        (Action::Press(Button::GearUp), &[PadInput::RightShoulder]),
        (Action::Press(Button::GearDown), &[PadInput::LeftShoulder]),
        (Action::Press(Button::View), &[PadInput::Y]),
        (
            Action::Press(Button::Start),
            &[PadInput::Start, PadInput::A],
        ),
        (Action::Press(Button::Card), &[PadInput::X]),
        (Action::Press(Button::Coin), &[PadInput::Back]),
    ])
}

/// Which virtual stick buttons a family of system profiles reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickLayout {
    /// RingEdge (ID6–ID8): b1/b2 shift up/down, b3 view change.
    RingEdge,
    /// Nu and ALLS (Zero, THE ARCADE): b7/b6 shift up/down, b1 view change.
    Alls,
}

impl StickLayout {
    fn bit(self, b: Button) -> u32 {
        use StickLayout::*;
        match (self, b) {
            (RingEdge, Button::GearUp) => button::B1,
            (RingEdge, Button::GearDown) => button::B2,
            (RingEdge, Button::View) => button::B3,
            (Alls, Button::GearUp) => button::B7,
            (Alls, Button::GearDown) => button::B6,
            (Alls, Button::View) => button::B1,
            (_, Button::Start) => button::START,
            (_, Button::Card) => button::CARD,
            (_, Button::Coin) => button::COIN,
            (_, Button::Test) => button::TEST,
            (_, Button::Service) => button::SERVICE,
            (Alls, Button::Gear1) => KP1,
            (Alls, Button::Gear2) => KP2,
            (Alls, Button::Gear3) => KP3,
            (Alls, Button::Gear4) => KP4,
            (Alls, Button::Gear5) => KP5,
            (Alls, Button::Gear6) => KP6,
            (
                RingEdge,
                Button::Gear1
                | Button::Gear2
                | Button::Gear3
                | Button::Gear4
                | Button::Gear5
                | Button::Gear6,
            ) => 0,
        }
    }

    /// Player 1's line for `arcade-launcher --input-pipe`
    /// (`p1 <buttons hex> <lx> <ly> <rx> <ry> <accel> <brake>`).
    pub fn pipe_line(self, r: &Read) -> String {
        self.pipe_line_with_dpad(r, 0)
    }

    /// [`Self::pipe_line`] with the pad's d-pad or wheel hat in XInput bits
    /// (`rea_launcher::pad::DPAD_*`) mapped to the virtual stick's directions
    /// (the cabinets' menu buttons).
    pub fn pipe_line_with_dpad(self, r: &Read, dpad: u16) -> String {
        let buttons = wal::buttons(r.buttons, |b| self.bit(b)) | wal::dpad(dpad);
        Stick::driving(buttons, r).line()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{PadSettings, PadState, read_pad};

    #[test]
    fn bits_are_distinct() {
        let mut seen = 0u32;
        for b in Button::ALL {
            assert_eq!(seen & b.bit(), 0);
            seen |= b.bit();
        }
    }

    #[test]
    fn each_layout_maps_every_supported_button_to_its_own_bit() {
        for layout in [StickLayout::RingEdge, StickLayout::Alls] {
            let mut seen = 0u32;
            for &b in Button::ALL {
                let bit = layout.bit(b);
                if layout == StickLayout::RingEdge && Button::H_SHIFTER.contains(&b) {
                    assert_eq!(bit, 0, "RingEdge cabinets are sequential only");
                    continue;
                }
                assert_ne!(bit, 0, "{layout:?} {b:?}");
                assert_eq!(seen & bit, 0, "{layout:?} {b:?}");
                seen |= bit;
            }
        }
    }

    #[test]
    fn alls_maps_six_speed_h_shifter_gates_and_logitech_g920_seeds_them() {
        use rea_launcher::wheel::{DeviceId, DeviceState, WheelSettings};

        let g920 = DeviceId {
            name: "Logitech G920 Driving Force Racing Wheel".into(),
            vid: 0x046d,
            pid: 0xc262,
            guid: "030000006d04000062c2000000000000".into(),
        };
        let rest = DeviceState {
            axes: vec![0, 32767, 32767],
            buttons: vec![false; 19],
        };
        let mut profile =
            WheelProfile::guess(g920, &rest, Some((Button::GearUp, Button::GearDown)));
        assert!(apply_default_h_shifter(&mut profile, rest.buttons.len()));
        assert_eq!(describe_h_shifter(&profile), "BUTTON 13-18");
        assert!(!apply_default_h_shifter(&mut profile, rest.buttons.len()));

        for (idx, (&gear, expected_bit)) in Button::H_SHIFTER
            .iter()
            .zip([KP1, KP2, KP3, KP4, KP5, KP6])
            .enumerate()
        {
            let mut active = rest.clone();
            active.buttons[12 + idx] = true;
            let read = profile.read(&WheelSettings::default(), &active, None);
            assert!(read.is_pressed(gear), "{gear:?}");
            assert_eq!(
                StickLayout::Alls.pipe_line(&read),
                format!("p1 {expected_bit:x} 0 0 0 0 0 0")
            );
            assert_eq!(StickLayout::RingEdge.pipe_line(&read), "p1 0 0 0 0 0 0 0");
        }

        let mut custom = WheelProfile::guess(
            DeviceId {
                name: "USB Wheel".into(),
                vid: 0x346e,
                pid: 0x0005,
                guid: "0300".into(),
            },
            &rest,
            None,
        );
        assert_eq!(describe_h_shifter(&custom), "-");
        for (i, gear) in Button::H_SHIFTER.into_iter().enumerate() {
            custom.buttons.push((
                gear,
                Binding {
                    source: Source::Aux,
                    button: i,
                },
            ));
        }
        assert_eq!(describe_h_shifter(&custom), "AUX BUTTON 1-6");
        custom.buttons.last_mut().unwrap().1.button = 9;
        assert_eq!(describe_h_shifter(&custom), "6 GEARS");
        custom.buttons.pop();
        assert_eq!(describe_h_shifter(&custom), "5/6 GEARS");
    }

    #[test]
    fn view_and_shifts_follow_the_profile_family() {
        let r = Read {
            buttons: Button::View.bit() | Button::GearUp.bit(),
            ..Read::default()
        };
        assert_eq!(StickLayout::RingEdge.pipe_line(&r), "p1 50 0 0 0 0 0 0");
        assert_eq!(StickLayout::Alls.pipe_line(&r), "p1 410 0 0 0 0 0 0");
    }

    #[test]
    fn a_pad_steers_and_presses_the_pedals() {
        let settings = PadSettings::new(default_pad_map());
        let pad = PadState {
            left_x: -32768,
            right_trigger: 32767,
            start: true,
            ..PadState::default()
        };
        let read = read_pad(&settings, &pad, None);
        let line = StickLayout::RingEdge.pipe_line(&read);
        assert_eq!(line, "p1 1000 -32767 0 0 0 32767 0");
    }

    #[test]
    fn dpad_directions_reach_both_layouts() {
        use rea_launcher::pad;
        let r = Read::default();
        for layout in [StickLayout::RingEdge, StickLayout::Alls] {
            assert_eq!(
                layout.pipe_line_with_dpad(&r, pad::DPAD_UP | pad::DPAD_LEFT),
                "p1 5 0 0 0 0 0 0"
            );
            assert_eq!(
                layout.pipe_line_with_dpad(&r, pad::DPAD_DOWN | pad::DPAD_RIGHT),
                "p1 a 0 0 0 0 0 0"
            );
        }
    }
}
