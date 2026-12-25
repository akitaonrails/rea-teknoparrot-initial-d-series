//! The window: the SDK's hub look (`rea_launcher_ui::hub`) over Initial D's
//! games. What stays here is the launcher's: its colours, its games as
//! hub tiles, the NAOMI 2 BIOS field, and [`Launcher`], the
//! [`HubBackend`] that scans the library, loads a game's settings,
//! prepares its session (the lindbergh-loader build and Visual C++ 2008
//! setup stages included) and shows the controllers.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use initiald_core::catalog::{GAMES, Game, Route};
#[cfg(test)]
use initiald_core::input::apply_default_h_shifter;
use initiald_core::input::{Button, describe_h_shifter};
use initiald_core::settings::{self, Settings};
use rea_launcher::catalog::{Host, Support};
use rea_launcher::cfg::OptionSpec;
use rea_launcher::fsx;
use rea_launcher::hub::bindings::{Bindings, WheelRebind, WheelRebindStep, reset_wheel_file};
use rea_launcher::hub::{HubConfig, HubPaths, Input};
use rea_launcher::library::{self, HashCache, Library, Scan};
use rea_launcher::log::Log;
use rea_launcher::pad::PadNav;
use rea_launcher::wheel::wizard::{self, Status, Step, Wizard};
use rea_launcher::wheel::{Control, DeviceId, DeviceState, PadInput, WheelProfile};
use rea_launcher_native::feeder::{self, InputService};
use rea_launcher_ui::egui::Color32;
use rea_launcher_ui::hub::{
    self, ButtonView, ControlsView, Device, Found, HubBackend, HubGame, HubLayout, HubSpec,
    HubTheme, HubWords, Note, Reporter, Scanner, Session, WheelCapture,
};

use crate::form::Form;
use crate::paths::FIELDS;
use crate::session::{self, Display, Feed, Setup};

/// A mountain pass at night: dark asphalt, headlight amber and the
/// blue-and-white of Japanese mountain road signs.
pub const THEME: HubTheme = HubTheme {
    base: Color32::from_rgb(0x0B, 0x12, 0x1A),
    panel: Color32::from_rgb(0x14, 0x1E, 0x2A),
    line: Color32::from_rgb(0x6B, 0x7A, 0x8C),
    lamp: Color32::from_rgb(0xFF, 0xC8, 0x57),
    lamp_hover: Color32::from_rgb(0xFF, 0xD7, 0x84),
    sign: Color32::from_rgb(0x1D, 0x4F, 0x8F),
    ink: Color32::from_rgb(0xF4, 0xF7, 0xF2),
    muted: Color32::from_rgb(0x8A, 0x97, 0xA6),
    signal: Color32::from_rgb(0xB3, 0x26, 0x1E),
    error: Color32::from_rgb(0xFF, 0x8A, 0x80),
    disabled: Color32::from_rgb(0x5E, 0x6B, 0x7A),
    focus_fill: Color32::from_rgb(0x1F, 0x2C, 0x3B),
    scrim: 240,
    brand: "ID",
    title: "Initial D Launcher",
    app_id: "rea-initiald",
};

pub const WORDS: HubWords = HubWords {
    setup_intro: "Type the path of a folder that holds your Initial D game folders and add it. \
         The launcher looks inside for each game and never changes what's there.",
    folders_button: "Folders and BIOS",
    ..HubWords::DEFAULT
};

/// What the window is, besides its backend.
pub fn spec(paths: HubPaths) -> HubSpec {
    HubSpec {
        theme: THEME,
        layout: HubLayout::COMPACT_ROWS,
        words: WORDS,
        fields: &FIELDS,
        paths,
        version: env!("CARGO_PKG_VERSION"),
    }
}

/// Opens the hub and runs it until it is closed.
pub fn run(paths: HubPaths) -> Result<(), String> {
    let log = Log::new(paths.log());
    let bindings = crate::input::bindings(&paths, |w| log.warn(w));
    let mut launcher = Launcher::new(paths.clone(), Some(crate::input::start(&paths, &bindings)));
    launcher.bindings = bindings;
    hub::run(spec(paths), launcher)
}

/// Initial D's games as the hub's tiles.
fn hub_games() -> Vec<HubGame> {
    GAMES
        .iter()
        .map(|g| HubGame {
            slug: g.slug,
            title: g.title,
            short: g.short,
            board: g.board,
            year: g.year,
        })
        .collect()
}

const WHEEL_HEADER: &str = "wheel.ini - written by the launcher";

enum ActiveWheelRebind {
    Single(WheelRebind<Button>),
    HShifter {
        wizard: Wizard<Button>,
        devices: Vec<DeviceId>,
    },
}

fn h_shifter_row(bindings: &Bindings<Button>) -> usize {
    bindings.layout().len()
}

fn h_shifter_prompt(gear: Button, index: usize, secs: u64) -> String {
    format!(
        "Shift into {} ({}/{}, {secs} s). Esc: keep it as it is.",
        gear.label(),
        index + 1,
        Button::H_SHIFTER.len(),
    )
}

fn match_live_states(
    devices: &[DeviceId],
    live: &[(DeviceId, DeviceState)],
) -> Option<Vec<DeviceState>> {
    let (wheel_id, wheel_state) = live.first()?;
    if (wheel_id.vid, wheel_id.pid) != (devices[0].vid, devices[0].pid) {
        return None;
    }
    let mut states = Vec::with_capacity(devices.len());
    states.push(wheel_state.clone());
    for wanted in &devices[1..] {
        let found = live[1..]
            .iter()
            .find(|(id, _)| {
                (id.vid, id.pid) == (wanted.vid, wanted.pid)
                    && id.guid.eq_ignore_ascii_case(&wanted.guid)
            })
            .or_else(|| {
                live[1..]
                    .iter()
                    .find(|(id, _)| (id.vid, id.pid) == (wanted.vid, wanted.pid))
            })
            .map(|(_, st)| st.clone())
            .unwrap_or_default();
        states.push(found);
    }
    Some(states)
}

fn save_wheel_profile(
    profile: &WheelProfile<Button>,
    said: String,
    file: &Path,
) -> Result<String, String> {
    let write = (|| -> io::Result<()> {
        let existing = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fsx::write_atomic(file, profile.to_cfg(&existing, WHEEL_HEADER))
    })();
    match write {
        Ok(()) => Ok(format!("{said}. Saved.")),
        Err(e) => Err(format!(
            "{said}, until the launcher closes: {} can't be written ({e})",
            file.display()
        )),
    }
}

/// The launcher behind the hub.
pub struct Launcher {
    paths: HubPaths,
    log: Log,
    games: Vec<HubGame>,
    /// Each game's support on this system (the tests set others).
    supports: Vec<Support>,
    /// Digests shared by every scan (a rescan reuses a running one's).
    cache: HashCache,
    /// Owns SDL; `None` in the headless tests.
    input: Option<InputService>,
    /// The pad's menu buttons, held between frames.
    pad: PadNav,
    /// The player's pad layout (`controls.cfg`).
    bindings: Bindings<Button>,
    /// Active interactive wheel / pedal / button-box / H-shifter capture on Controls.
    wheel_rebind: Option<ActiveWheelRebind>,
    /// The controllers the tests show instead of the input thread's.
    #[cfg(test)]
    snapshot: feeder::Snapshot,
    /// Live wheel profile and raw device axes/buttons for headless tests.
    #[cfg(test)]
    wheel_state: Option<(WheelProfile<Button>, feeder::WheelLiveDevices)>,
    /// The session the tests start instead of a game's.
    #[cfg(test)]
    next: Option<Session>,
}

impl Launcher {
    pub fn new(paths: HubPaths, input: Option<InputService>) -> Launcher {
        Launcher {
            log: Log::new(paths.log()),
            paths,
            games: hub_games(),
            supports: GAMES
                .iter()
                .map(|g| g.support_on(Host::current()))
                .collect(),
            cache: HashCache::default(),
            input,
            pad: PadNav::with_repeat(Duration::from_millis(400), Duration::from_millis(120)),
            bindings: crate::input::default_bindings(),
            wheel_rebind: None,
            #[cfg(test)]
            snapshot: feeder::Snapshot::default(),
            #[cfg(test)]
            wheel_state: None,
            #[cfg(test)]
            next: None,
        }
    }

    /// Hands the changed pad layout to the input thread; what the
    /// Controls page says (a save that failed also goes to `launcher.log`).
    fn bindings_changed(&self, done: Result<String, String>) -> Note {
        if let Some(i) = &self.input {
            i.set_pad_map(self.bindings.map().clone());
            crate::input::apply_key_overrides(&self.paths, &self.bindings, i);
        }
        match done {
            Ok(said) => Note::ok(said),
            Err(e) => {
                self.log.error(&e);
                Note::error(e)
            }
        }
    }

    fn snapshot(&self) -> feeder::Snapshot {
        #[cfg(test)]
        return self.snapshot.clone();
        #[cfg(not(test))]
        self.input
            .as_ref()
            .map(InputService::snapshot)
            .unwrap_or_default()
    }

    fn wheel_state(&self) -> Option<(WheelProfile<Button>, feeder::WheelLiveDevices)> {
        #[cfg(test)]
        if let Some((mut p, live)) = self.wheel_state.clone() {
            if let Some((_, st)) = live.first() {
                apply_default_h_shifter(&mut p, st.buttons.len());
            }
            return Some((p, live));
        }
        if let Some(i) = &self.input {
            crate::input::ensure_default_h_shifter(i);
            return i.wheel_state();
        }
        None
    }

    fn active_wheel(&self) -> Option<WheelProfile<Button>> {
        let snap = self.snapshot();
        let wheel_drives = snap
            .driver
            .and_then(|i| snap.devices.get(i))
            .is_some_and(|d| d.kind == rea_launcher::wheel::Kind::Wheel);
        wheel_drives
            .then(|| self.wheel_state().map(|(p, _)| p))
            .flatten()
    }
}

/// What the running overlay says while a first start sets something up.
fn stage(setup: Setup) -> (&'static str, &'static str) {
    match setup {
        Setup::Lindbergh => (
            "Building lindbergh-loader…",
            "Initial D 4 and 5 run in lindbergh-loader, built once on your computer \
             (its licence forbids shipping it). This takes a few minutes.",
        ),
        Setup::VisualCpp2008 => (
            "Installing Microsoft Visual C++ 2008…",
            "Initial D 6, 7 and 8 need this Microsoft runtime, installed once. \
             Windows asks for your permission first.",
        ),
        Setup::DirectX => (
            "Installing Microsoft DirectX audio…",
            "Initial D 6, 7 and 8 play their sound through DirectX's XAudio2 2.3, \
             installed once from Microsoft's DirectX setup. Windows asks for your \
             permission first.",
        ),
    }
}

impl HubBackend for Launcher {
    type Library = Scan<Game>;
    type Form = Form;

    fn games(&self) -> &[HubGame] {
        &self.games
    }

    fn blurb(&self, i: usize) -> Option<&'static str> {
        Some(GAMES[i].blurb)
    }

    fn options(&self) -> &'static [OptionSpec] {
        settings::OPTIONS
    }

    fn support(&self, game: usize) -> Support {
        self.supports[game]
    }

    fn note(&self, game: usize, config: &HubConfig) -> Option<Note> {
        (matches!(GAMES[game].route, Route::Flycast { .. }) && config.paths[0].is_none())
            .then(|| Note::error("Needs the NAOMI 2 BIOS: add it in Settings."))
    }

    fn scanner(&self) -> Scanner<Scan<Game>> {
        let library = Library::new(GAMES).with_cache(self.cache.clone());
        Box::new(move |roots| library.scan(roots))
    }

    fn found(scan: &Scan<Game>, game: usize) -> Option<Found> {
        let entry = *scan.by_game().get(&GAMES[game].id)?;
        let library::Found::Known { edition, .. } = entry.found else {
            return None;
        };
        Some(Found {
            dir: entry.dir.clone(),
            edition: Some(edition.label.into()),
        })
    }

    fn unknown(scan: &Scan<Game>) -> Vec<String> {
        let unknown = scan.entries.iter().filter_map(|e| match &e.found {
            library::Found::Unknown { file, digest } => Some(format!(
                "unknown build {file} {digest} in {}",
                e.dir.display()
            )),
            library::Found::Known { .. } => None,
        });
        let problems = scan.problems.iter().map(|p| format!("warning: {p}"));
        unknown.chain(problems).collect()
    }

    fn form(&mut self, game: usize, screen: Option<(u32, u32)>) -> Form {
        let g = &GAMES[game];
        let file = self.paths.settings(g.slug);
        let settings = match Settings::load(&file, g.native, screen) {
            Ok((s, problems)) => {
                for p in problems {
                    self.log.line(&format!("{}: {p}", file.display()));
                }
                s
            }
            // shown with the defaults; a save refuses to write over it
            Err(e) => {
                self.log.error(&format!("{}: {e}", file.display()));
                Settings::default()
            }
        };
        let mut form = Form::new(settings, g.native, screen);
        form.feeds_input = matches!(g.route, Route::Wal { .. });
        form.render_fixed = g.render_fixed();
        if form.render_fixed {
            form.settings.render = None;
        }
        form
    }

    fn session(
        &mut self,
        game: usize,
        library: &Scan<Game>,
        config: &HubConfig,
        screen: Option<(u32, u32)>,
    ) -> Result<Session, String> {
        #[cfg(test)]
        if let Some(next) = self.next.take() {
            return Ok(next);
        }
        let g: &'static Game = &GAMES[game];
        let entry = (*library
            .by_game()
            .get(&g.id)
            .ok_or("it is not in your library folders")?)
        .clone();
        let file = self.paths.settings(g.slug);
        let (settings, _) = Settings::load(&file, g.native, screen)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        let feed = match (g.route, &self.input) {
            (Route::Wal { .. }, Some(input)) => {
                crate::input::ensure_default_h_shifter(input);
                Feed::Devices {
                    tx: input.sender(),
                    tuning: crate::input::tuning(&settings),
                }
            }
            _ => Feed::None,
        };
        let (paths, config) = (self.paths.clone(), config.clone());
        Ok(Box::new(move |r: &Reporter| {
            let report = |setup| {
                let (title, body) = stage(setup);
                r.setting_up(title, body);
            };
            let ran = session::play(
                &paths,
                g,
                &entry,
                &settings,
                &config,
                Display::Screen,
                &feed,
                &r.stop_flag(),
                report,
                || r.playing(),
            )
            .map_err(|e| format!("{e:#}"))?;
            ran.map_or(Ok(()), |(prepared, out)| session::verdict(&prepared, &out))
        }))
    }

    fn game_log(&self, game: usize) -> Option<PathBuf> {
        Some(session::log_path(&self.paths.runtime(GAMES[game].slug)))
    }

    fn ended(&mut self) {
        if let Some(input) = &self.input {
            let _ = input.sender().send(feeder::Command::Detach);
        }
    }

    fn controls(&self) -> ControlsView {
        controls_view(
            &self.snapshot(),
            &self.bindings,
            self.active_wheel().as_ref(),
        )
    }

    fn pad(&mut self) -> Vec<Input> {
        let bits = self.snapshot().nav;
        Input::from_pad(&mut self.pad, bits)
    }

    fn pad_now(&self) -> Option<(u16, Option<PadInput>)> {
        let snap = self.snapshot();
        Some((snap.nav, snap.held))
    }

    fn rebindable(&self) -> Vec<usize> {
        if self.wheel_rebind_active() {
            let mut rows = self.bindings.wheel_rebindable();
            rows.push(h_shifter_row(&self.bindings));
            rows
        } else {
            self.bindings.rebindable()
        }
    }

    fn rebind(&mut self, row: usize, input: PadInput) -> Note {
        let file = self.paths.controls_file();
        let done = self.bindings.rebind_saved(row, input, &file);
        self.bindings_changed(done)
    }

    fn reset_bindings(&mut self) -> Note {
        if self.wheel_rebind_active() {
            self.wheel_rebind = None;
            let file = self.paths.wheel_file();
            let done = reset_wheel_file(&file);
            if let Some(i) = &self.input {
                i.reset_wheel_profile();
                crate::input::ensure_default_h_shifter(i);
            }
            #[cfg(test)]
            if let Some((p, live)) = &mut self.wheel_state
                && let Some((id, st)) = live.first()
            {
                *p = WheelProfile::guess(id.clone(), st, Some((Button::GearUp, Button::GearDown)));
                apply_default_h_shifter(p, st.buttons.len());
            }
            return match done {
                Ok(said) => Note::ok(said),
                Err(e) => {
                    self.log.error(&e);
                    Note::error(e)
                }
            };
        }
        let file = self.paths.controls_file();
        let done = self.bindings.reset_saved(&file);
        self.bindings_changed(done)
    }

    fn wheel_rebind_active(&self) -> bool {
        self.active_wheel().is_some()
    }

    fn start_wheel_rebind(&mut self, row: usize) -> Option<String> {
        let (profile, live) = self.wheel_state()?;
        if row == h_shifter_row(&self.bindings) {
            let (wheel_id, _) = live.first()?;
            if (wheel_id.vid, wheel_id.pid) != (profile.wheel.vid, profile.wheel.pid) {
                return None;
            }
            let devices: Vec<DeviceId> = live.iter().take(4).map(|(id, _)| id.clone()).collect();
            let steps = Button::H_SHIFTER.map(Step::Button).to_vec();
            self.wheel_rebind = Some(ActiveWheelRebind::HShifter {
                wizard: Wizard::new(steps, profile.steer_axis),
                devices,
            });
            return Some(h_shifter_prompt(
                Button::Gear1,
                0,
                wizard::BUTTON_TIMEOUT_MS / 1000,
            ));
        }
        let (rebind, prompt) = WheelRebind::start(&self.bindings, row, &profile, &live)?;
        self.wheel_rebind = Some(ActiveWheelRebind::Single(rebind));
        Some(prompt)
    }

    fn tick_wheel_rebind(&mut self, now_ms: u64) -> WheelCapture {
        let Some((mut profile, live)) = self.wheel_state() else {
            self.wheel_rebind = None;
            return WheelCapture::Cancelled;
        };
        let Some(rebind) = self.wheel_rebind.as_mut() else {
            return WheelCapture::Cancelled;
        };
        let file = self.paths.wheel_file();
        let finish = |profile: WheelProfile<Button>,
                      done: Result<String, String>,
                      input: &Option<InputService>,
                      log: &Log| {
            if let Some(i) = input {
                i.set_wheel_profile(profile);
            }
            match done {
                Ok(said) => Note::ok(said),
                Err(e) => {
                    log.error(&e);
                    Note::error(e)
                }
            }
        };
        match rebind {
            ActiveWheelRebind::Single(single) => {
                match single.tick(now_ms, &self.bindings, &mut profile, &live, &file) {
                    WheelRebindStep::Waiting(prompt) => WheelCapture::Waiting(prompt),
                    WheelRebindStep::Saved(done) => {
                        self.wheel_rebind = None;
                        #[cfg(test)]
                        if let Some((stored, _)) = &mut self.wheel_state {
                            *stored = profile.clone();
                        }
                        WheelCapture::Done(finish(profile, done, &self.input, &self.log))
                    }
                    WheelRebindStep::TimedOut => {
                        self.wheel_rebind = None;
                        WheelCapture::TimedOut
                    }
                    WheelRebindStep::Disconnected => {
                        self.wheel_rebind = None;
                        WheelCapture::Cancelled
                    }
                }
            }
            ActiveWheelRebind::HShifter { wizard, devices } => {
                let Some(states) = match_live_states(devices, &live) else {
                    self.wheel_rebind = None;
                    return WheelCapture::Cancelled;
                };
                match wizard.tick(now_ms, &states) {
                    Status::WarmingUp => {
                        let gear = match wizard.current() {
                            Some(Step::Button(b)) => b,
                            _ => Button::Gear1,
                        };
                        WheelCapture::Waiting(h_shifter_prompt(
                            gear,
                            0,
                            wizard::BUTTON_TIMEOUT_MS / 1000,
                        ))
                    }
                    Status::Waiting {
                        step: Step::Button(gear),
                        index,
                        remaining_ms,
                    } => WheelCapture::Waiting(h_shifter_prompt(
                        gear,
                        index,
                        remaining_ms.div_ceil(1000),
                    )),
                    Status::Waiting { .. } | Status::Pressing { .. } => {
                        WheelCapture::Waiting("Let go. Esc: keep it as it is.".into())
                    }
                    Status::Done(captures) => {
                        if captures.buttons.is_empty() {
                            self.wheel_rebind = None;
                            return WheelCapture::TimedOut;
                        }
                        profile
                            .buttons
                            .retain(|(b, _)| !Button::H_SHIFTER.contains(b));
                        profile.apply(&captures, devices);
                        let said = format!("H-shifter: {}", describe_h_shifter(&profile));
                        let done = save_wheel_profile(&profile, said, &file);
                        self.wheel_rebind = None;
                        #[cfg(test)]
                        if let Some((stored, _)) = &mut self.wheel_state {
                            *stored = profile.clone();
                        }
                        WheelCapture::Done(finish(profile, done, &self.input, &self.log))
                    }
                }
            }
        }
    }

    fn cancel_wheel_rebind(&mut self) {
        self.wheel_rebind = None;
    }
}

/// The Controls page and the top bar from the input thread's snapshot and
/// the player's pad or wheel layout.
fn controls_view(
    snap: &feeder::Snapshot,
    bindings: &Bindings<Button>,
    wheel: Option<&WheelProfile<Button>>,
) -> ControlsView {
    let (layout, layout_note) = match wheel {
        Some(profile) => {
            let mut rows = bindings.wheel_layout(profile);
            rows.push(("H-shifter".into(), describe_h_shifter(profile)));
            (
                rows,
                "Click Change beside any axis, button or H-shifter to remap it on your wheel, pedals or shifter."
                    .into(),
            )
        }
        None => (
            bindings.layout(),
            "A wheel steers with its wheel and pedals, and its paddles or H-shifter shift.".into(),
        ),
    };
    let c = &snap.controls;
    ControlsView {
        error: snap.error.clone(),
        devices: snap
            .devices
            .iter()
            .map(|d| Device {
                name: d.name.clone(),
                kind: d.kind,
            })
            .collect(),
        driver: snap.driver,
        layout,
        layout_note,
        steer: c.steer,
        accel: c.accel,
        brake: c.brake,
        buttons: Button::ALL
            .iter()
            .map(|b| ButtonView {
                key: b.key(),
                label: b.label().into(),
                pressed: c.is_pressed(*b),
            })
            .collect(),
        feeding: snap.feeding,
        lines: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
