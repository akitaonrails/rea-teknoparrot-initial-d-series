# Changelog

All notable changes to this launcher. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## Unreleased

## 0.12.1 - 2026-12-30

### Changed

- Updated `rea-launcher-sdk` to `v0.21.1`.
- Updated the bundled Linux Wine runner (`components/runner`) from
  `GE-Proton11-19` to `GE-Proton11-20`
  ([#56](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/56)).
- Documented in `README.md` how **Steering lock** interacts with wheel-driver
  rotation settings (use `Full` when your wheel software already limits
  rotation to 270° or 360°;
  [#58](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/58)).

### Fixed

- Windows DirectInput8 wheels (such as Logitech G29): refreshed joystick axes
  immediately after opening devices in `Devices::scan` and populated missing
  gas or brake pedals incrementally when DirectInput reports zeroed axes on
  startup or a saved `wheel.ini` omits pedal entries (`rea-launcher-sdk`
  `v0.21.1`;
  [#57](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/57)).

## 0.12.0 - 2026-12-27

### Added

- **Invert force feedback** (`invert_ffb` / `--invert-ffb`): flips the sign of
  the steering constant force channel for wheels whose Windows DirectInput
  driver reverses force feedback polarity (such as the Thrustmaster T300RS;
  [rea-teknoparrot-sega-series#17](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/17)).

### Changed

- Updated `rea-launcher-sdk` to `v0.21.0`.

### Fixed

- Corrected Thrustmaster T300RS (`044f:b66e`) default shift paddle indices to
  button 2 (right paddle / shift up) and button 1 (left paddle / shift down)
  and rendered the hub's running and error overlays in foreground areas so
  clicking `OK` always dismisses error dialogs
  ([rea-teknoparrot-sega-series#17](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/17)).

## 0.11.1 - 2026-12-25

### Changed

- Embedded `VS_VERSION_INFO` version metadata (and `asInvoker` application
  manifests on `.exe` targets) into `windowsarcadeloader`'s Windows binaries
  (`arcade-launcher.exe`, `wal-loader.exe`, `wal-loader64.exe`,
  `wal_ringedge.dll`, `wal_alls.dll`, `wal_alls32.dll`), and documented Chrome
  and Brave download verification in `README.md`
  ([rea-teknoparrot-sega-series#15](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/15)).

### Fixed

- Windows (Intel 11th+ Gen and AMD Zen 1 to Zen 5 CPUs with SHA-NI): masked
  out SHA-NI (`OPENSSL_ia32cap="~0:~0x20000000"`) for Sega Nu and ALLS runs so
  `amdaemon.exe`'s statically linked OpenSSL 1.0.2h
  `sha1_block_data_order_shaext` routine no longer clobbers its saved stack
  pointer and crashes with an access violation at startup in Initial D Arcade
  Stage Zero Ver. 2 and THE ARCADE Seasons 3 and 5
  ([#51](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/51),
  [#47](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/47)).
- Windows (4Kn / 4096-byte logical-sector NVMe SSDs, including Apple Boot Camp
  drives): stripped `FILE_FLAG_NO_BUFFERING` on regular file opens in
  `windowsarcadeloader` (`drive.rs` and `daemon.rs`) while keeping
  `FILE_FLAG_WRITE_THROUGH`, so `amdaemon.exe`'s 512-byte record reads and
  writes on `sysfile.dat` and `appfile.dat` no longer fail with `ErrCode -5`
  and trigger in-game error `0087 Storage Device Malfunctioning` in Initial D
  THE ARCADE Seasons 3 and 5
  ([#55](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/55)).
- Initial D Arcade Stage 6 AA, 7 AAX and 8 Infinity now apply the **Game render
  size** setting (`render` / `--render`) on both Windows and Linux: updated
  `initialD.ini` and scaled `renderer.ini` render targets inside the private
  run directory (`WAL_RINGEDGE_INITIALD_RES`), raised the games' INI
  resolution ceilings via `WAL_PATCHES`, enabled Per-Monitor V2 DPI awareness
  so Windows display scaling never shrinks the window, redirected OpenGL
  framebuffer `0` to an offscreen `<w>x<h>` framebuffer when supersampling
  above the window size, and marked Zero Ver. 2's fixed 1920x1080 render layout
  as fixed in the Settings page
  ([#52](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/52)).

## 0.11.0 - 2026-12-22

### Added

- The Controls page lists the cabinet's **Operator test menu** and
  **Service** buttons, free by default, so they can be put on a wheel button,
  a USB button box or a spare pad button (L3/R3); Stage 6 through THE ARCADE
  get them on windowsarcadeloader's virtual stick, Stage 4 and 5 as wheel
  buttons in lindbergh-loader's controls
  ([#54](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/54)).

### Changed

- Updated `rea-launcher-sdk` to `v0.19.0`.

### Fixed

- Windows: DirectInput wheels (such as the Moza R3) are found again, with
  DirectInput force feedback, instead of "No controller found"; the SDL3
  build had lost DirectInput support in SDK `v0.17.0`
  ([#53](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/53)).

## 0.10.2 - 2026-12-21

### Changed

- Updated the bundled Linux Wine runner (`GE-Proton`) from `GE-Proton11-17` to
  `GE-Proton11-19`
  ([#50](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/50)).

## 0.10.1 - 2026-12-20

### Changed

- Updated `rea-launcher-sdk` to `v0.18.0`.

### Fixed

- Isolated Sega ALLS cabinet processes (`amdaemon.exe` and Unreal Engine 4's
  `GameProject-Win64-Shipping.exe`) from host Windows system HTTP proxies and
  persistent user `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` environment
  variables (both in `patches/wal/0017` and on the parent session command via
  `rea_launcher::session::scrub_proxy_env`, before the child C runtime snapshots
  `_environ`) so *Initial D THE ARCADE* Season 3 and Season 5 connect directly
  to the local `idac` card and profile server instead of routing
  `http://192.168.158.254/...` through a desktop proxy and falling back to
  offline guest mode (`"Aime is not available"`, `ERROR 6503`), and mapped
  `amdaemon.exe` subnet socket binds to `0.0.0.0` on Windows
  ([#48](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/48)).
- Linux / CachyOS / SteamOS / Arch (Initial D Arcade Stage 4 and 5,
  [#49](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/49)):
  - `scripts/lindbergh-in-container.sh` and `scripts/build-components.sh` now
    copy `libssl.so.0.9.7`, `libcrypto.so.0.9.7`, `libopenal.so.0` and
    `LICENSE.md` inside the build container and match `/out` ownership to
    `stat -c '%u:%g' /src` instead of passing `-e OWNER=$(id -u):$(id -g)`,
    which mapped container UID `1000` to host subuid `100999:100999` under
    rootless Podman and caused host `cp` of `libssl.so.0.9.7` to fail with
    `Permission denied`.
  - Existing incomplete `components/lindbergh` folders missing
    `libssl.so.0.9.7`, `libcrypto.so.0.9.7` or `libopenal.so.0` (including
    folders previously stranded with `100999:100999` ownership) are now
    detected automatically on Play and rebuilt cleanly without manual commands.
  - Per-game Linux environment variables (`LD_LIBRARY_PATH`, `XDG_*`, `WINE`)
    are now injected inside `bwrap` (`--setenv`) or after `gamescope --` via
    `CommandLine::argv_with_env` (`rea-launcher-sdk` `v0.18.0`), so
    `cap_sys_nice=eip` (`AT_SECURE=1`) on `/usr/bin/gamescope` or a setuid
    `bwrap` never strips `LD_LIBRARY_PATH` before `id4.elf` / `id5.elf` starts.

## 0.10.0 - 2026-12-19

### Added

- Focus-gated keyboard driving for Stage 6, 7, 8, Zero Ver. 2, and THE ARCADE
  Seasons 3 and 5, with smooth digital-to-analog steering ramp, fast
  counter-steering, auto-centring, conflict-free `Arrows` + `WASD` arcade
  defaults (`Left`/`Right` or `A`/`D` steer, `Up`/`W` gas, `Down`/`S` brake,
  `E`/`Q` shift, `Numpad 1` to `Numpad 6` 6-speed gears, `V` view, `Enter`
  start, `5` coin, `F7`/`Tab` card, `I`/`J`/`K`/`L` menu D-pad, `F1`/`F2`
  test/service), and optional `key_*` overrides in `controls.cfg`
  ([#34](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/34)).

### Changed

- Updated `rea-launcher-sdk` to `v0.17.0`, moving controller and wheel input
  from dynamically linked SDL2 to statically linked SDL 3.4.22 (`sdl3-sys`)
  with dynamic `libusb-1.0` loading (`libusb-1.0.dll` 1.0.30 bundled on
  Windows, system `libusb-1.0.so.0` on Linux) so USB HID gamepads including the
  Nintendo Switch 2 Pro Controller (`057e:2069`) initialize over USB out of the
  box
  ([#32](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/32)).

### Fixed

- Direct-drive wheel force feedback now applies 250 Hz software
  steering-velocity damping, a 3% centre ramp for quantised arcade drive-board
  bytes, and a 50% minimum hardware damper floor via `rea-launcher-sdk v0.17.0`
  ([rea-teknoparrot-sega-series#6](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/6)).

## 0.9.1 - 2026-12-19

### Added

- `--remove-library <folder>` CLI flag (alongside the Remove button on the
  Folders and BIOS page) to remove a saved game library folder without editing
  `launcher.cfg` by hand.
- Added Logitech RS50 Direct Drive base (`046d:c276`) and dual-clutch rim
  pedal axis recognition via `rea-launcher-sdk v0.16.0`.

### Changed

- Updated `rea-launcher-sdk` to `v0.16.0`.
- Clarified per-generation cabinet steering lock guidance in the `Steering
  lock` description and `README.md` (`270` for Zero, THE ARCADE and NAOMI 2
  cabinets; `540` often preferred for Stage 6, 7 and 8 on 900 or 1080 degree
  wheels)
  ([#45](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/45)).

### Fixed

- Linux / SteamOS / Bazzite Gaming Mode: when the launcher is already running
  inside an outer `gamescope` session (`GAMESCOPE_WAYLAND_DISPLAY`), it no
  longer spawns a nested `gamescope` wrapper while keeping `NO_WSI` and
  read-only `bwrap` binds, fixing `CreateSwapchainKHR` WSI popups and black
  screens when launching games from Steam Gaming Mode
  ([#46](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/46)).
- Windows (`winhost` in `patches/wal/0016-winhost-supervise-background-processes.patch`):
  background helper processes (`amdaemon.exe` in Zero and THE ARCADE) are now
  supervised across startup and gameplay, and if one exits early (`0xC0000135`
  `STATUS_DLL_NOT_FOUND` or `0xC000007B` `STATUS_INVALID_IMAGE_FORMAT`) the
  launcher stops the session immediately and lists any missing imported DLLs
  from the PE import table instead of leaving the game stuck at `INITIALIZING`
  ([#47](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/47)).
- Enabled `WAL_WINDOW_CLOSE=1` across all `windowsarcadeloader` games (Stage 6,
  7, 8, Zero Ver. 2, and THE ARCADE Season 3 and 5) so `Alt+F4` and window
  close requests cleanly exit every Windows-built cabinet game.

## 0.9.0 - 2026-12-14

### Added

- THE ARCADE Season 3 and 5: `--profile <ta3|ta5> show | unlock <groups> |
  give <list>=<ids>` owns, on your Aime card, the items the local game
  server can never give (online battles, limited and collaboration events):
  avatar parts, titles, chat stamps, keyholders, paper cups, meters, auras
  (shape, colour, white lines) and start menu backgrounds
  ([#43](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/43),
  requested by `@JellyCatto`). `unlock` owns only the items the game's own
  data tables name, without their unfinished "dummy" rows and the numbers
  past the tables; `give` takes any number a list has room for. The card is
  backed up to `saves/<game>/profile-backups/` first, replaced in one step,
  left alone when nothing changes, and never changed while the launcher or
  a game runs. Not yet seen in the game's own customize screens.

### Changed

- Initial D 6 AA, 7 AAX and 8 Infinity: the game's own DirectInput now gets
  windowsarcadeloader's fake one, with no devices (`WAL_DINPUT_DISABLE=1` in
  the launcher's profile layer). The launcher already drives these games
  through the JVS board. Without this, the game could also read the PC's
  keyboard, mouse and pads itself, for example the keyboard and mouse layout
  Steam Input sends while the game window has focus
  ([#32](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/32)).
  Headless runs of all three on Linux (`docs/RUNTIME_NOTES.md`): each game
  got the fake DirectInput, polled the JVS board, and Initial D 8 took
  Start through it. Not yet tried with Steam Input or on Windows.

## 0.8.0 - 2026-12-14

### Added

- Per-game `Steering lock` (`180`, `270` arcade cabinet default, `360`, `540`,
  `900`, `full`) and `Force feedback` (`Auto`, `Off`, `10%` to `200%`) settings
  in the Settings tab and CLI (`--steering-lock`, `--force-feedback`) for Stage
  6, 7, 8, Zero Ver. 2, and THE ARCADE Season 3 and 5
  ([#40](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/40)).
- 6-speed H-pattern shifter support (`Gear 1` through `Gear 6`, mapped to
  `windowsarcadeloader` `kp1` through `kp6`) for Arcade Stage Zero Ver. 2 and
  THE ARCADE Season 3 and 5, with automatic default bindings (`BUTTON 13-18`)
  on Logitech G25, G27, G29, G920, and G923 bases and a 6-gate `H-shifter`
  capture wizard on the Controls tab supporting wheel-port and standalone USB
  shifters
  ([#40](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/40)).

### Changed

- Updated `rea-launcher-sdk` to `v0.15.0`.
- Pruned `components/wal/payloads/` and `components/wal/systemprofiles/` to ship
  only the five Initial D loader and payload binaries (`wal-loader.exe`,
  `wal-loader64.exe`, `wal_ringedge.dll`, `wal_alls.dll`, `wal_alls32.dll`) and
  three profile directories (`ringedge`, `seganu`, `alls`), all linked with LLD,
  and documented release archive SHA-256 and GitHub build-attestation
  verification in `README.md`
  ([#38](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/38)).
- Documented which RingEdge executables Initial D 6, 7, and 8 actually run,
  why HyperTech CrackProof cabinet binaries (`InitialD8_GLW_RE_SBZZ.exe`,
  `ServerBoxD8_RE_SBZZ.exe`, `mtype_SBZZ.exe`) can be omitted, and that a
  dump's `winmm.dll` English patch is optional
  ([#37](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/37)).

### Fixed

- A pad that drives now rumbles with the game's vibration, at the force
  feedback strength; before, the vibration went to the wheel's haptic path,
  which a pad doesn't have, and was lost. Wheels keep their force feedback
  ([rea-launcher-sdk#7](https://github.com/akitaonrails/rea-launcher-sdk/issues/7)).
- Arcade Stage Zero Ver. 2 and THE ARCADE Season 3 and 5: fixed inverted
  constant-force direction and full-left `84 00 00` resting pull in
  `wal_alls.dll` (`patches/wal/0015-alls-ffb-constant-force-direction.patch`)
  so Sega `838-15069` command `0x84` opposes turns instead of pulling the wheel
  into full lock
  ([#40](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/40)).

## 0.7.2 - 2026-12-07

### Changed

- Updated bundled Linux Wine runner to GE-Proton 11-17
  ([#35](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/35)).
- Documented existing keyboard bindings for Stage 4 and 5 (lindbergh-loader)
  alongside Ver. 1-3 (Flycast), and noted that the windowsarcadeloader titles
  require a gamepad or steering wheel
  ([#34](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/34)).

### Fixed

- Narrowed `flycast-win` in `packaging/upstream-watch.txt` to
  `flycast-win64-*.zip` so the weekly watch compares the Windows archive
  instead of matching `flycast-macOS-*.zip` first
  ([#36](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/36)).

## 0.7.1 - 2026-12-06

### Fixed

- Force feedback no longer rocks a direct-drive wheel (Fanatec CSL DD…):
  the constant force of the games run in windowsarcadeloader (the ALLS
  games, THE ARCADE Seasons 3 and 5, among them) is now smoothed and
  played over a damper and a little friction, stronger on a direct-drive
  base, whatever the strength (the same fix as
  rea-teknoparrot-sega-series#6, rea-launcher-sdk v0.14.0's
  `ffb::Shaping`). README: the direct-drive note says to raise the base's
  own damper, not lower it.
- Updated rea-launcher-sdk to v0.14.0.

## 0.7.0 - 2026-12-06

### Fixed

- Initial D Arcade Stage Ver. 1–3 (Flycast) read the player's wheel: the
  launcher writes Flycast's arcade mapping for it from `wheel.ini`
  (steering, accelerator and brake as full-axis triggers in the direction
  they press, the paddles on the cabinet's gear up and down, Start, Coin)
  before every start (same cause as rea-teknoparrot-sega-series#7).
- Initial D 4 and 5 (lindbergh-loader) take the pedals' direction from the
  calibration: a pedal resting in the middle reads its half instead of the
  whole axis.
- Direct-drive wheels get the Windows-built games' force feedback at 50 %
  (rea-launcher-sdk's default; rea-teknoparrot-sega-series#6); README: what
  to do when one oscillates.
- Linux on Intel and AMD graphics (Mesa): Initial D Arcade Stage 6 AA, 7 AAX
  and 8 Infinity drew stages without some of their textures
  ([#33](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/33)).
  Mesa refuses the games' NVIDIA shader programs, so windowsarcadeloader
  translates them; the pinned translator could not translate 53 of each game's
  385 `data/V5SHADER` programs (all 24 stage background ones, the course and
  road side ones) and 16 of the 20 `shader/Cg/vs` ones, and the game fell back
  to compiling those shaders itself.
  `patches/wal/0014` carries windowsarcadeloader's newer translator (`516fa0d`)
  with two fixes of our own for Mesa (one address register; the programs'
  comments kept so the fixed copies keep their size). Mesa 26.3's parser now
  takes all 410 NVIDIA programs of each game (llvmpipe, headless). NVIDIA
  graphics cards keep the original programs and are not affected.

### Changed

- Updated rea-launcher-sdk to v0.13.0 (`hub::wheel_map`,
  `feeder::Tuning::direct_drive_gain`; the hub measures the screen in pixels
  on Wayland and draws 10 frames a second while a game runs,
  [#33](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/33)).

## 0.6.12 - 2026-12-04

### Added

- Racing wheels (`rea-launcher-sdk v0.12.10`): when a racing wheel drives the
  car, the Controls tab now displays its live wheel layout (`Steer`, `Gas`,
  `Brake`, and every cabinet button) with interactive remapping across all 128
  SDL / `DIJOYSTATE2` buttons (such as 127-button Moza R3 bases), steering and
  pedal axes, and separate USB pedal sets or button boxes (`Source::Aux`),
  saving to `wheel.ini` and passing the mapped wheel axes and buttons to
  `lindbergh-loader` for Stage 4 and Stage 5 as well as `windowsarcadeloader`
  ([#31](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/31)).

### Fixed

- Initial D THE ARCADE Season 5: bypassed three secondary `IndRun.dll`
  anti-tamper checks (`0x0e8a1`, `0x1c54c`, `0x2876f`) that multiplied car
  turn rate by `0.67` roughly halfway through a race on non-ALLS PCs
  ([#23](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/23),
  [#30](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/pull/30);
  contributed by `@anreren`).
- Linux / SteamOS: bundled `cabextract 1.11` inside the Linux package
  (`components/bin/cabextract`) and prepended it to session `PATH` so
  `winetricks xact` succeeds out of the box on SteamOS and Steam Machine
  installs without requiring a system `cabextract` package.

## 0.6.11 - 2026-12-04

### Fixed

- Windows / RingEdge: fixed `Initial D Arcade Stage 8 Infinity` crashing at
  `exe+0x7096ce` (`seqInitWheel`) and running uncapped on Windows PCs with
  security hooks or overlays such as Comodo `guard32.dll`
  ([#29](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/29)).
  `patches/wal/0012` chains onto existing hot patches, adds `HeapAlloc` and
  `HeapReAlloc` IAT zeroing hooks across the game executable and C runtimes
  (`msvcr90.dll`, `msvcrt.dll`, `ucrtbase.dll`) so `WAL_RINGEDGE_ZERO_HEAP=1`
  always zeroes allocated memory even when `ntdll.dll!RtlAllocateHeap` cannot
  be hot-patched, detects NVIDIA GPUs on native Windows via
  `EnumDisplayDevicesW` (`VEN_10DE`) so `WAL_RINGEDGE_CG_FIX=auto` leaves
  native NVIDIA Cg shaders untouched, and adds a 60 FPS cabinet frame limiter
  (`WAL_RINGEDGE_MAX_FPS=60`) with `SwapBuffers` IAT fallback for Stage 6 AA,
  Stage 7 AAX, and Stage 8 Infinity.

### Changed

- Updated bundled Linux Wine runner from `GE-Proton11-13` to `GE-Proton11-16` ([#17](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/17)).

## 0.6.10 - 2026-12-03

### Fixed

- Windows: `amdaemon.exe` in Initial D THE ARCADE (Season 3 / Season 5) and
  Arcade Stage Zero Ver. 2 can no longer remove `127.0.0.1` from the host PC's
  loopback interface (`Loopback Pseudo-Interface 1`) when run elevated (#19,
  #24, #25, #27). `patches/wal/0011` intercepts `amdaemon.exe`'s `netsh` child
  calls in `wal_alls` so localhost sockets (`127.0.0.1:33700` input/IO4 pipe
  and `ALL.Net` servers) stay connected throughout boot and across sessions,
  and `arcade-launcher.exe` attempts to restore `127.0.0.1` (or prints the
  one-line `netsh` recovery command) if an earlier run already removed it.
- Windows: cabinet drive letters (`E:` and `Y:`) are now redirected in-process
  by the payload (`WAL_DRIVES`, upstream `fe8375e` + `3934b50`), and
  `arcade-launcher.exe` leaves any drive letter already in use on the player's
  PC untouched instead of shadowing it with `DefineDosDevice` (#22, #27).
  External or secondary `E:` drives stay visible in Windows Explorer, running
  as Administrator is no longer needed when `E:` is a real disk, and both
  `arcade-launcher.exe` and `initiald-launcher.exe` sweep leftover `subst` /
  `DefineDosDevice` mappings at startup and session exit (#22).
- Initial D 8: RingEdge PCP services (`mxgcatcher` on `127.0.0.1:40110`, #28)
  no longer abort 32-bit games after ~40 s with `failed to spawn thread`
  (`0xc0000409`, Win32 `ERROR_NOT_ENOUGH_MEMORY`) under rapid `request=isupdate`
  polling. `patches/wal/0011` bounds concurrent PCP handler threads with 64 KiB
  stacks, falls back to inline handling instead of panicking on spawn failure,
  and throttles repetitive PCP poll logs.
- Arcade Stage Zero Ver. 2 and Stage 6 / 7 / 8: ported upstream `WAL_PATCHES`
  fixes skipping Zero's `STEER ADJUSTMENTS` boot wait (`37db076`, #24) and the
  fresh-install card stocker / roller cleaning prompt on Stage 6, 7, and 8
  (`e1dd527`), and preserved both the daemon startup head and the game exit tail
  when appending long `wal-*.log` files into `session.log` (#24).

## 0.6.9 - 2026-12-02

### Fixed

- Windows: Initial D THE ARCADE Season 5 and Arcade Stage Zero Ver. 2 no
  longer miss `HKLM\SYSTEM\SEGA\SystemProperty` registry reads made from
  dynamically loaded `IndRun.dll` or multi-step `HKLM` -> `SYSTEM` -> `SEGA`
  key opens when run without Administrator privileges (#8, #13, #21).
  `patches/wal/0010` hooks `IndRun.dll`'s import table on load, tracks parent
  handles across multi-step `RegOpenKey*` / `RegCreateKeyEx*` / `RegCloseKey`
  calls, and covers `kernel32.dll` and `api-ms-win-core-registry-l1-1-1.dll` /
  `l2-1-0.dll`.
- Windows: windowsarcadeloader's local TCP and UDP services (`allnet`,
  `aimedb`, `billing`, `gs`, `idac`, `idz`) no longer abort when Hyper-V or
  WinNAT reserves a port inside the chosen block (`os error 10049` on ports
  such as `33780`, #13, #21). `patches/wal/0010` binds synchronously before
  spawning each service thread and falls back to an OS-assigned loopback port,
  and the launcher checks both TCP and UDP availability across the full block
  including Zero's `+111`/`+112` echo ports.
- Windows: Arcade Stage Zero Ver. 2's UDP broadcast redirection maps subnet
  and global broadcasts to `127.0.0.1` on native Windows (where winsock drops
  sends to `127.255.255.255`) while keeping `127.255.255.255` under Wine, and
  read-only attributes inherited from game dump folders are cleared on copied
  runtime and run-folder files (#21).
- `runtimes/<game>/session.log` now appends fresh lines from
  windowsarcadeloader's `wal-<system>.log` (including `run/alls/<profile>/`
  for Zero Ver. 2) and `amdaemon.log` at the end of each run (#21).
- Documented in `README.md` that the hub's **Zero** tile targets **Arcade
  Stage Zero Ver. 2 (2.30.00)** (`InitialD0_DX11_Nu.exe` `baf84728…`, #20).

## 0.6.8 - 2026-12-01

### Fixed

- Windows: Initial D 8 no longer crashes now and then about 13 s in or
  when Start is pressed on the card cleaning screen (`0xc0000005`). The
  global holding its texture class could be cleared while that class was
  in use; `patches/wal/0008` adds windowsarcadeloader's
  `WAL_RINGEDGE_ADOPT_GLOBALS` (and `WAL_RINGEDGE_WAIT_GLOBALS`), on in the
  ID8 profile, which gives the global back the class in use.
- Initial D 8: closing the game (Alt+F4, Stop, a crash) while it writes
  the card, on the distance screen after a race, no longer leaves a
  half-written card that the next start rejects ("create a new card").
  `patches/wal/0009`: windowsarcadeloader's card reader writes `card.ic`
  only with a whole write in it and keeps the card before as
  `card.ic.bak` (also copied to the saves folder), and Alt+F4 waits for a
  write in progress (at most 30 s) before it ends the game.

## 0.6.7 - 2026-11-26

### Fixed

- Windows: Alt+F4 (or closing the game's window) now ends Initial D 8, as
  the launcher's Stop does (#14, #15). The game only noted the request and kept
  running, and on its borderless window Alt+F4 never reached it.
  `patches/wal/0007` adds windowsarcadeloader's `WAL_WINDOW_CLOSE`, on in
  the ID8 profile.

## 0.6.6 - 2026-11-23

### Changed

- Updated bundled Linux Wine runner from `GE-Proton11-12` to `GE-Proton11-13` (#12).

## 0.6.5 - 2026-11-23

### Fixed

- Windows: Initial D THE ARCADE Season 3 / Season 5 no longer fail with
  Error 0032 ("Main board Malfunctioning") when run unelevated (#13).
  `patches/wal/0005-windows-alls-hkcu-registry.patch` now installs the
  `HKLM\SYSTEM\SEGA\SystemProperty` → `HKCU\Software\WAL\ALLS\...`
  redirection in the game process (`GameProject-Win64-Shipping.exe`) as
  well as `amdaemon.exe`, and hooks `RegGetValueW`/`RegGetValueA` in
  addition to `RegOpenKeyEx*`/`RegCreateKeyEx*` across `advapi32.dll`,
  `kernelbase.dll`, and `api-ms-win-core-registry-l1-1-0.dll`.

## 0.6.4 - 2026-11-22

### Fixed

- Windows: Initial D 8 no longer fails to open now and then (`0xc0000005`
  right after Play, the next try working). windowsarcadeloader's payload
  made its heap hook live before storing the original `RtlAllocateHeap`,
  and one of Windows' loader threads could call it in between.
  `patches/wal/0006` stores the original first; Wine was never affected (#9, #10).
- Upgraded to `rea-launcher-sdk v0.12.7`: automatically falls back to the
  shared `wheel.ini` profile (`%LOCALAPPDATA%\rea\wheel.ini` on Windows,
  `~/.local/share/rea/wheel.ini` on Linux) when no per-launcher `wheel.ini`
  exists.

## 0.6.3 - 2026-11-21

### Fixed

- Upgraded to `rea-launcher-sdk v0.12.6`: `InputService` now uses
  `wheel::pick_wheel()` (preferring the haptic HID collection on
  multi-collection wheels like the Fanatec CSL DD), inspects the live post-pump
  axis state when SDL's initial sample arrives all-zero, and prefers a saved
  `wheel.ini` profile in the data folder when present.

## 0.6.0 - 2026-11-21

### Added

- Desktop shortcut icon: custom high-contrast 256×256 Initial D AE86 touge
  icon embedded in `initiald-launcher.exe` via `rea-launcher-build` and
  bundled with `initiald-launcher.desktop` in the Linux package.

### Fixed

- Read-only `--check` now runs alongside an open launcher without blocking on
  the single-instance lock, and the already-open error message mentions ending
  an unresponsive instance from Task Manager.

## 0.5.1 - 2026-11-21

### Fixed

- Packaging: regenerated `patches/wal/0005-windows-alls-hkcu-registry.patch`
  so it only touches `daemon.rs` and `registry.rs` and applies cleanly on top
  of `0001..0004`.

## 0.5.0 - 2026-11-21

### Added

- Games page: short trivia card over the top-right quarter of each game's
  hero art (`HubBackend::blurb`).

### Fixed

- Windows: ALLS titles (`ta3`, `ta5`) no longer hang at "initializing" when
  launched unelevated (#8). `patches/wal/0005-windows-alls-hkcu-registry.patch`
  falls back to `HKCU\Software\WAL\ALLS\SYSTEM\SEGA\SystemProperty` and
  redirects `amdaemon.exe`'s registry reads there when `HKLM` returns
  `ERROR_ACCESS_DENIED`.
- Updated `rea-launcher-sdk` to v0.12.4 so wheel buttons (Start, Coin,
  face buttons) map automatically from `PadMap` and pedals re-guess on live
  axis state (rea-launcher-sdk#3).

## 0.4.2 - 2026-11-20

### Fixed

- Windows: Initial D 8 no longer crashes with `0xc0000005` in `ntdll.dll`
  a few seconds after Play (#1). windowsarcadeloader makes the dump's
  `.rdata` read-only, and the dump declares no import address table, so
  Windows' loader could not fill the game's imports there. `patches/wal/0004`
  declares that table when it makes such a section read-only; Wine was
  never affected.

## 0.4.1 - 2026-11-20

### Fixed

- Windows: removed the two unused WAL profile files with colons in their
  names (`SegaRally2Resolution-4:3.cfg`, `SegaRally2Resolution-16:9.cfg`)
  from the Windows zip so extraction succeeds cleanly (#4).
- Windows: updated `rea-launcher-sdk` to v0.12.2 and WAL's `winhost` patch
  so dumps on mapped network drives and UNC shares link cleanly (or mirror
  with a notice) instead of failing with `ERROR_INVALID_REPARSE_DATA` or
  `Access is denied` (rea-launcher-sdk#2).
- Windows: `winhost` now propagates non-zero game exit codes (such as
  `0xc0000005`) and surfaces `crash:` lines from `wal-<system>.log` instead
  of masking crashes as `exit code: 0` (#6).

## 0.4.0 - 2026-11-19

### Added

- Unified card and progress saves under `<data>/saves/<game>/` for all 11
  Initial D games (Flycast `.card`/`.nvmem`/`.eeprom`, Lindbergh
  `InidCrd*.crd`/`InidCard*.crd`/`sram.bin`/`eeprom.bin`, RingEdge
  `sv/card.ic`/`SRAM.bin`/`E2PROM.bin`, Zero `AppData/idz2/`, and
  THE ARCADE `AppData/idac/` + `SDGT/appfile.dat` + ghosts), mirrored before
  launch and after exit with `rea_launcher::saves::Mirror` so backups stay in
  one folder and restored backups always win.
- Flycast keyboard mapping now binds `F7` to `insert_card` for Initial D
  Ver. 1–3 magnetic card prompts.

### Fixed

- Initial D 6, 7 and 8 (RingEdge): no longer draw in the bottom-left corner
  at 4K or other non-native render sizes. `WAL_RINGEDGE_GL_SCALE` is left at
  the profile's `1360x768` (the game's own framebuffer size) and gamescope
  scales `1360x768` to the output size.
- Initial D THE ARCADE Season 3 and Season 5 (ALLS): no longer clip to the
  top-left corner when the render size is above 1080p. The launcher now
  passes `-ResX` and `-ResY` matching the render size to Unreal Engine 4.
- Gamepad D-pad and wheel hat directions now reach menu navigation in
  Initial D 4 and 5 (Lindbergh `controls.ini`) and Initial D 6, 7, 8, Zero,
  Season 3 and Season 5 (windowsarcadeloader `UP`/`DOWN`/`LEFT`/`RIGHT`
  stick bits via `rea_launcher_native::feeder::Frame::dpad`).

### Changed

- Updated rea-launcher-sdk to v0.12.0.

## 0.3.2 - 2026-11-19

### Fixed

- Linux: gamescope no longer crashes a few seconds into a game on NVIDIA
  cards under Wayland (gamescope 3.17). The game now presents through
  gamescope's Xwayland instead of gamescope's Vulkan layer, which crashed
  with Initial D 6, 7 and 8's 32-bit DXVK.

### Changed

- Updated rea-launcher-sdk to v0.11.2.

## 0.3.1 - 2026-11-19

The first published release with everything in 0.3.0 below: 0.3.0 was
tagged, but its Windows package build stopped (CI's cabextract 1.9 kept
only the last file of the DirectX setup), so it was never published.

### Fixed

- CI: the Windows package takes the DirectX setup's files out one at a
  time, which every cabextract version does.

## 0.3.0 - 2026-11-19

### Changed

- Updated rea-launcher-sdk to v0.11.1.

### Fixed

- A PXN wheel (the VD6 and other models with PXN's own USB ID) was
  listed as "Other" and nothing drove the car ("No controller"); it is a
  wheel now (#2).
- Controls: pressing the pad's buttons to try them on the Controls page
  switched pages (LB/RB) or left it (B). The pad's presses now only light
  up the live check there; press Back and Start together to move through
  the menu with the pad, and "Test the pad" to try the buttons again.
- Windows: Initial D 6, 7 and 8 closed a few seconds after starting
  (0xc0000005) on a PC without Microsoft's DirectX End-User Runtime (June
  2010), which Windows 10 and 11 don't include: their sound engine,
  XAudio2 2.3, comes only from it. The package now carries Microsoft's
  DirectX setup with just that part (about 2.5 MB), and the first start
  of one of these games installs it (Windows asks for your permission
  once), as it does Visual C++ 2008. Without it, `--check` and the start
  say what's missing and where Microsoft publishes it (#1).
- The weekly check for new GE-Proton and Flycast releases compared the
  wrong file and reported an update every week.

### Added

- Controls: change a button. Choose a row of the pad layout (Gas,
  Brake, a cabinet button), then press the pad button or trigger it
  should use; Reset goes back to the launcher's layout. The layout is
  saved in the data folder's `controls.cfg` and used by the window and
  `--play`.

## 0.2.1 - 2026-11-18

The first published release with everything in 0.2.0 below: 0.2.0 was
tagged, but its release build stopped on a CI setup problem (the Windows
tests needed a Wine tool the pinned GE-Proton doesn't ship), so it was
never published.

### Fixed

- CI: the Windows tests run through the pinned GE-Proton's `wine`, as the
  Sega launcher's do.

## 0.2.0 - 2026-11-18

### Fixed

- Settings: a value the launcher couldn't read (`fullscreen = maybe`) is
  kept as you wrote it and reported, never replaced by the default when the
  launcher saves; saving changes only the settings you changed (a dead zone
  of `0.123` is no longer rewritten as `0.12`). A settings file or
  `launcher.cfg` that can't be read is never written over.
- `launcher.cfg` keeps your comments and other lines when the launcher adds
  a library folder or the BIOS; a library listed twice is saved once; a file
  saved with a byte order mark (Notepad) reads correctly.
- Linux: a game no longer outlives a launcher that was killed.
- Linux: stopping a NAOMI 2 game asks Flycast alone to quit, so it saves
  before gamescope closes (gamescope used to kill it first).
- Windows: Stop asks Flycast to close its window, so it saves, instead of
  waiting 8 seconds and ending it.
- `--no-input` no longer makes windowsarcadeloader quit at once.
- A missing gamescope is named plainly ("gamescope is not installed")
  instead of "No such file or directory".
- Errors are written to `launcher.log` too, from the window and from the
  command line, and a refusal from the command line is shown in a message
  window when it was started without a terminal.
- Only one launcher runs at a time; a second start says so (Windows: brings
  the open window forward). `--list` still works while the window is open.
- `--game id6` without options did nothing and exited 0; it now says which
  options it needs (exit 2). An option value is checked before anything is
  saved, with the values it takes.
- `--check <game>` reports only that game.
- `--play` says why a game that closed by itself right after starting
  didn't start, as the window does.
- A library file that can't be read is reported (`--list`, `launcher.log`)
  instead of skipped silently; a rescan during a scan reuses its work.
- Paths are shown with the system's separator on Windows; `~` in a typed
  path works on Windows too; an empty or relative `XDG_DATA_HOME` or
  `LOCALAPPDATA` no longer puts the data folder in the current folder.
- Read-only files in a game folder no longer break the runtime folder's
  copies on Windows.
- Linux: a library folder that isn't there (an unplugged drive) no longer
  stops the games of the other folders; a launcher data folder inside a
  library folder stays writable for the game.
- Stopping Initial D 4 or 5's first start while lindbergh-loader is being
  built also stops its build container.
- Windows: a real file in a game's runtime folder that differs from the
  game folder's and wasn't copied there by the launcher is no longer
  overwritten: the start is refused and the message says to move it away
  (it may be yours or the game's).
- A Stop during a first start's setup (the lindbergh-loader build, the
  Visual C++ 2008 installer) is honoured: the build is ended, the launcher
  stops waiting for the installer, and the game isn't started; a Stop
  while Season 5's first start restarts no longer starts it again. A
  killed launcher ends the lindbergh-loader build script with it.
- Windows: `--play` of Initial D 4 or 5 says they are Linux games instead
  of trying to build lindbergh-loader.
- The Windows package carries Flycast's licence (GPL-2.0).
- Building the packages: a download cut short no longer wedges every later
  build (pinned downloads through the SDK's `pins.sh`); releases wait for
  the checks and the Windows tests under Wine.

### Added

- The window works with a pad: the d-pad moves, A chooses, B goes back,
  LB/RB switch pages, Start plays, Y opens a game's settings (the pad
  belongs to the game while it runs).
- Looks, as the other rea launchers have them: Original (the cabinet's
  own picture), Recommended (drawn at your screen's size in the cabinet's
  shape, FSR 1) and Steam Deck (1280×800), in the settings window's new
  Look row and as `--look`. Changing a picture setting by hand makes the
  look Custom, in the window and on the command line alike (`--look
  steam_deck --upscaler nis` too: the look's values with NIS, Custom).
- A game whose settings set no look and no picture value gets the look for
  your screen (Steam Deck on a Deck): the window decides it from your
  monitor and saves it; on Windows the command line knows the screen and
  saves it too. On Linux the command line doesn't know the screen: `--play`
  uses the look for 1920×1080 for that run only and saves nothing, so the
  window decides it later.
- `--check [<game>]` says whether each game (or one) could start now,
  without starting it (exit 1 when one couldn't).

### Changed

- On Windows, the settings that only apply to gamescope on Linux (output
  size, upscaler, sharpness, full screen) are shown switched off with the
  reason, instead of being hidden.
- If you never changed a game's picture settings (no settings file, or
  one without picture values), it now plays with the recommended look for
  your screen instead of a 3840×2160 output with the cabinet's own size.
- The window's fonts are built into the launcher; the packages no longer
  carry a `components/fonts/` folder.
- A new settings file starts with a comment for each setting saying what it
  does and the values it takes.
- `--help` lists the options from the same table as the settings window;
  `--set <game>` is the new name of `--game <game>` (which still works).
- Updated rea-launcher-sdk to v0.10.0: the window, the command line, the
  game's processes, the controller input and the runtime folders now come
  from the SDK's shared code for the arcade hub launchers (Initial D,
  Nintendo, Sega, Wangan). The window looks the same.

## 0.1.1 - 2026-11-16

### Fixed

- Windows: Initial D 6, 7 and 8 need Microsoft's Visual C++ 2008 runtime
  (x86), which a fresh Windows 11 doesn't have. The package carries
  Microsoft's installer and the launcher installs it the first time you
  play one of those games (Windows asks for your permission once). If you
  refuse, the launcher says what's missing and where to get it (#1).
- windowsarcadeloader used fixed ports (33700 and up), which Hyper-V, WSL
  or another program can hold. The launcher now picks free ones.
- A game that closes by itself within 20 seconds is reported as a failed
  start, with the error lines from its log and the log's path, instead of
  returning silently to the menu; these errors also go to `launcher.log`.

## 0.1.0 - 2026-11-14

### Added

- One launcher for the Initial D arcade series: Arcade Stage Ver. 1–3
  (NAOMI 2, in Flycast), 4 and 5 (Lindbergh, lindbergh-loader built on
  first use), 6 AA, 7 AAX, 8 Infinity, Zero Ver. 2, THE ARCADE Season 3
  and 5 (windowsarcadeloader), for Linux and Windows.
