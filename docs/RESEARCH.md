# Research — Initial D series launcher

Phase 1 of `rea-launcher-sdk/docs/playbooks/new-launcher.md`. Observations,
inferences and decisions are kept apart. Everything below was read from the
files, upstream repositories and profiles named in each row on 2026-11-13.
Nothing in `.work/` is committed.

Sister project: `rea-teknoparrot-wangan-series` (same owner, same approach:
a hub over community loaders, our own SDL input, headless verification).

## 1. The owner's games (read-only, never copied)

Library: `/mnt/nas/TeknoParrot/` (NFS,
case-sensitive path; `roms_rare/teknoparrot` does not exist).

| Game | Board | Main executable | SHA-256 | Size | Dump size |
|---|---|---|---|---|---|
| Initial D Arcade Stage 4 Export (1.5, 2008-03-05) | Sega Lindbergh Yellow (Linux) | `id4.elf` (ELF32 i386) | `9e05b93215714e0dab38ee5e2819bfe62090f7ec8e0c1f9d5ef695ed4baf3859` | 12 902 049 | 2.5 GB |
| Initial D Arcade Stage 5 Export 2.0 (2008-12-25) | Sega Lindbergh Yellow (Linux) | `id5.elf` (ELF32 i386) | `5bef53f3b9fd38e3b27d450866468301626515b17d01c77e3c720a42f33cb6ad` | 17 063 263 | 3.4 GB |
| Initial D Arcade Stage 6 AA (Japan, 2011, SBUU) | Sega RingEdge (Win32, OpenGL/Cg) | `id6_dump_.exe` | `90716d7e27901628e620ad15ebffca22038b28f89da79eb7f24c9b91d58a7cff` | 22 220 800 | 3.6 GB |
| | | `InitialD6_GLW_RE_SBUU.exe` (encrypted original) | `f74209b623ff4e3398de54dbbb73bd692067963bb336bde886b7c8353378b1cc` | 8 127 488 | |
| Initial D Arcade Stage 7 AAX (Japan, 2012, SBYD) | Sega RingEdge | `InitialD7_GLW_RE_SBYD.exe` | `961b50a5689f773a43058b23e3fa754d666bcc3f686d841cd121dd2af7c826ab` | 22 761 472 | 4.4 GB |
| | | `InitialD7_GLW_RE_SBYD old.exe` | `b3854a9ed77b76b7ef0e2d4c77a21cff5416b8ef44fff760af70eb6c0b322eb4` | 9 625 600 | |
| Initial D Arcade Stage 8 Infinity (Japan, 2014, SBZZ) | Sega RingEdge | `InitialD8_GLW_RE_SBZZ_redumped_.exe` | `ce8e3c35cf41b08c922e42400187ddd525d27c2f1aae6d634659f918c63d7fec` | 25 677 824 | 5.2 GB |
| | | `InitialD8_GLW_RE_SBZZ_dumped_.exe` | `6cdcbc765689df2acc9bf3d62911161495eedbb1ce66b14121a386c8c15c4b1f` | 25 673 728 | |
| Initial D Arcade Stage Zero Ver.2 (2.30.00, 2017, SDDF) | Sega Nu (Win x64, D3D11) | `InitialD0_DX11_Nu.exe` | `baf84728c06ab3d13e9c067199501e6d109c9cf83cd2aca6f6e47a15a0f04ab0` | 27 395 584 | 11 GB |
| Initial D THE ARCADE Season 3 (2.31.00 Rev.1, 2024, SDGT) | Sega ALLS UX (UE4, x64, D3D11) | `App/DAC/…` (hash pending, Phase 2) | — | — | 19 GB |
| Initial D THE ARCADE Season 5 (3.10.00 Rev 1, 2025, SDGT) | Sega ALLS UX | `App/DAC/…` (hash pending) | — | — | 19 GB |
| Initial D Arcade Stage (Export, GDS-0025/0025A) | Sega NAOMI 2 GD-ROM | `initdexp-chd/gds-0025{,a}.chd` | pending | — | 323 MB |

Also present elsewhere on the NAS (not in the TeknoParrot folder):
`roms_rare/naomi2/{initdexp,initdv2e,initdv3e}` — Initial D Arcade Stage
Ver. 1, 2 and 3 Export for NAOMI 2. distrobox-gaming `docs/sega-arcade.md`
records `initdexp` booting in Flycast on 2026-07-13 with `naomi2.zip`.

Observations on the dumps:
- They are TeknoParrot-ready, not pristine: the RingEdge folders carry
  decrypted executables (`*_dump_.exe`, `*_redumped_.exe`) beside the
  encrypted originals; Zero ships `idzhook.dll` (sha256 `32225828…4b9a`) and
  `idzio.dll` (`a146831d…6a6f`) from segatools; ID8 has a `System Volume
  Information` folder; IDAC's `App/DAC` exe and `IndRun.dll` are decrypted
  memory dumps (per windowsarcadeloader's notes, to be confirmed by hash).
- The share is NFS, the project disk btrfs: runtimes are symlink farms
  plus copies of what the game writes (as in the Wangan launcher).

## 2. How TeknoParrot runs them (GameProfiles from TeknoParrotUi 1.0.0.2296)

Read from the profiles the Wangan project already extracted
(`rea-teknoparrot-wangan-series/.work/dl/ui/GameProfiles`).

| Profile | EmulatorType | Profile options that matter here |
|---|---|---|
| `ID4Exp`, `ID4ExpElf2` | Lindbergh / ElfLdr2 | Resolution W/H, FrameBuffer/Shadow/Specular/Glare sizes, Framelimiter, GPU Fix, RealGearshift |
| `ID5`, `ID5Elf2` | Lindbergh / ElfLdr2 | Resolution W/H, RenderResolution W/H, LinearFiltering, Framelimiter |
| `ID6`, `ID7`, `ID8` | TeknoParrot (closed core) | Resolution W/H, RenderResolution, LinearFiltering, Framelimiter, RealGearshift, card code |
| `IDZv2` / `IDZv2TP` | SegaTools / TeknoParrot | Screen W/H, Render Resolution X/Y, WheelRestriction, RealShifter |
| `IDTA` (S3) | TeknoParrot (`GameProject-Win64-Shipping.exe` + `amdaemon.exe`) | Custom Resolution W/H, Render Scale |
| `IDTAS5` | same | same — **`<Patreon>true</Patreon>`** (paid TeknoParrot tier) |
| `teknonaomi_initdexp` | TeknoNaomi (TP's Flycast build) | Internal Resolution, Widescreen, CRT Shader, FFB effects — Patreon-gated |

The TeknoParrot core is closed and not bundleable; the prior attempt to run
TeknoParrotUI under Wine (distrobox-gaming issue #7) was parked on
2026-08-20 and re-confirmed blocked on 2026-10-03 (per-game tuning, Wine 11
new-WoW64 crashes, .NET 4.6.2). TeknoParrot is the fallback only.

## 3. Community projects found

| Project | Licence | Maintained | Covers (our games) | Notes | Proposed decision |
|---|---|---|---|---|---|
| [lindbergh-loader/lindbergh-loader](https://github.com/lindbergh-loader/lindbergh-loader) | **CC BY-NC-SA 4.0** | 2026-05 (`0af606d`) | ID4 Export Rev B/C/D, ID5 Export 2.0 / 2.0A — **native Linux** | `LD_PRELOAD` loader: JVS, security board, ID card reader (`EMULATE_ID_CARDREADER`, card files), drive board (FFB via SDL), `WIDTH`/`HEIGHT`, `BOOST_RENDER_RES`, `FPS_LIMITER_ENABLED`/`FPS_TARGET`, `KEEP_ASPECT_RATIO`, SDL + evdev input with dead zones, `ID_STEERING_REDUCTION_PERCENTAGE` | candidate for ID4/ID5. NC licence is not GPL-compatible: build/download on request, never inside our package (owner decision) |
| [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader) | GPL-3.0 | pushed 2026-11-13 | **ID6, ID7, ID8** (RingEdge payload), **Zero v1/v2** (Nu payload, idzhook reimplemented), **THE ARCADE S3 and S5** (ALLS payload, idachook reimplemented) | Rust: Linux launcher + payload DLLs under Wine; input over TCP from the Linux side (`crates/protocol`); local game servers for cards/saves (IDZ, IDAC); FFB board emulation; gamescope; ReShade. Profiles name exactly our exe files. Status from its docs: Zero/Zero v2 "user 100%"; ID6 works (FFB not felt on a real wheel); ID7/ID8 works (full screen, cards, offline); S3 headless-verified card + race + save; S5 races fixed 2026-11-11 (patches IndRun's anti-tamper verdict) | **main candidate** for six of the nine titles |
| segatools (djhackersdev, TeamTofuShop, Dniel97 forks; `Project-HINATA/segatools-banafix`) | Unlicense | 2026 | Zero (`idzhook`), THE ARCADE up to Season 3 (`idachook`) | Windows-side hooks; reference for the above. No Season 5 | reference |
| [project-sasayaki/kittentools](https://github.com/project-sasayaki/kittentools) | other | 2026-11 | ID4 Rev A/B/G, ID5 Rev A/C, ID5 EXP 2.0 Rev A — on **Windows** | Windows port of the Lindbergh ID games | not used (we run them natively) |
| Flycast (upstream) | GPL-2.0 | active; `flycast-git 2.7` in the box | NAOMI 2 Initial D Ver.1/2/3 Export | Internal resolution up to 4K+, widescreen hack; needs `naomi2.zip` BIOS (owner has it) | candidate if NAOMI 2 titles are in scope |
| TeknoParrot (core + UI) | closed | active | all | parked under Wine | fallback only |
| JConfig | closed freeware | — | RingEdge (Batocera packs) | closed, Windows-side | not used |

## 4. Where the requested options can come from (facts so far)

| Option | ID4 / ID5 (lindbergh-loader) | ID6 / 7 / 8 (RingEdge) | Zero (Nu) | THE ARCADE (UE4) | NAOMI 2 (Flycast) |
|---|---|---|---|---|---|
| **4K** | `WIDTH`/`HEIGHT` + `BOOST_RENDER_RES` | `WAL_RINGEDGE_GL_SCALE` + `renderer.ini` | `initialD.ini` `Width`/`Height` | `-ResX`/`-ResY` | `rend.Resolution` |
| **Upscaling** | gamescope FSR 1 / NIS for all (headless FSR fails in gamescope 3.17; must be checked on a real screen, as in Wangan) |||||
| **CRT shader** | gamescope 3.17 `--reshade-effect` in the box: one CRT `.fx` for every game, native or Wine (licence of the chosen shader to check: CRT-Lottes is public domain, crt-geom GPL) |||||
| **60 fps** | `FPS_LIMITER` 60 | game's own 60 | game's own 60 | game's own 60 | 60 |
| **Above 60 fps** | **not promised.** These are frame-locked arcade games: running faster speeds up the game logic. Nothing above 60 ships unless a test shows correct game speed (lap time vs. wall clock). Each title gets that test in Phase 2 |||||
| **Pad / wheel** | loader reads SDL/evdev itself (generated mapping) or a patch to read the launcher's input (as Wangan's WAL patch) | our SDL input → windowsarcadeloader's TCP protocol (`crates/protocol`) |||| Flycast's own mapping, generated |
| **Force feedback** | drive board emulated → SDL haptic | FFB boards emulated (COM1); not yet felt on a real wheel upstream |||| Flycast FFB (NAOMI 2 driving) |
| **DLSS** | not possible (no motion vectors, no engine integration) |||||

## 5. Owner decisions

Decided by the owner on 2026-11-13:

| # | Decision | Reason |
|---|---|---|
| D1 | **DRM exception approved**, same terms as Wangan's D1: the launcher may use maintained community loaders (lindbergh-loader, windowsarcadeloader, Flycast) that emulate keychips, security boards and card readers, including windowsarcadeloader's Season 5 `IndRun.dll` anti-tamper patch. The launcher writes no crack of its own, ships no game files and never tells players where to get dumps. | No route runs these arcade dumps otherwise; the owner plays their own dumps. |
| D2 | **Hybrid hub**: a Rust hub on rea-launcher-sdk owning SDL pad/wheel input and the options; lindbergh-loader native for ID4/ID5; windowsarcadeloader's loader + payload DLLs (pinned commit, built from source) under Wine for ID6/7/8, Zero, THE ARCADE S3/S5, fed over its TCP input protocol (its GUI not used); Flycast for NAOMI 2. | Same model as the Wangan launcher; avoids the parked TeknoParrot-on-Wine route and its Patreon-gated S5. |
| D3 | **lindbergh-loader is built on request** on the player's machine from a pinned commit; never inside our package. | CC BY-NC-SA 4.0 is not GPL-compatible. |
| D4 | **Scope includes NAOMI 2** Initial D Ver.1/2/3 Export (`roms_rare/naomi2`) through Flycast; the TeknoParrot folder's `initdexp-chd` is the same Ver.1 GD-ROM. | Covers the whole series, 2002–2025. |

Confirmed by the owner (2026-11-13, after being applied as defaults):
**GPL-3.0** for this repository (matches windowsarcadeloader and the Wangan
launcher) and **original illustrations** for the hub art.

Questions that were put to the owner (2026-11-13):

1. **DRM exception.** Every route emulates a keychip / security board /
   card reader, and windowsarcadeloader's Season 5 profile patches
   `IndRun.dll`'s anti-tamper check. As in Wangan's D1, using maintained
   community loaders is the owner's call; the launcher itself never cracks,
   ships or points to game files.
2. **Runtime route.** Proposed: a native Rust hub (rea-launcher-sdk) with
   our own SDL input, running lindbergh-loader natively for ID4/ID5,
   windowsarcadeloader's loader + payloads (built from a pinned commit)
   under Wine for ID6/7/8, Zero, S3, S5, and Flycast for NAOMI 2. Our hub
   speaks windowsarcadeloader's input protocol instead of using its own
   launcher/GUI.
3. **lindbergh-loader's NC licence**: build or download it on the player's
   machine on request, kept out of our package.
4. **Scope**: add the NAOMI 2 Initial D Ver.1/2/3 Export from
   `roms_rare/naomi2`? Drop the duplicate GD-ROM `initdexp-chd`?
5. **Licence of this repository** (GPL-3.0 to match windowsarcadeloader
   and the Wangan launcher) and **art** (original illustrations).

## 6. Fixes of our own

| Problem | Where | Decision |
|---|---|---|
| Initial D 8 crashed on Windows (not Wine) before its entry point: windowsarcadeloader's `readonly_sections` makes `.rdata` read-only, the dump's import thunks are there and it declares no IAT directory (issue #1, `docs/RUNTIME_NOTES.md`) | windowsarcadeloader `crates/launcher/src/rundir.rs` | **Our own** patch, `patches/wal/0004`; upstream draft C1 in `docs/CONTRIBUTIONS.md` |
| Initial D 8 failed to start now and then on Windows (not Wine): the RingEdge payload's `RtlAllocateHeap` hot patch (`WAL_RINGEDGE_ZERO_HEAP`) went live before its original was stored, and a Windows loader thread called it in between (`docs/RUNTIME_NOTES.md`, "warmup") | windowsarcadeloader `crates/payload-ringedge/src/cg.rs`, `lib.rs` | **Our own** patch, `patches/wal/0006`; upstream draft C2 in `docs/CONTRIBUTIONS.md` |
| Initial D 8 ignored Alt+F4 on Windows: its window procedure only sets a flag on `WM_CLOSE`, and on the popup `WAL_WINDOW_POPUP` makes (no system menu) Alt+F4 never became one (`docs/RUNTIME_NOTES.md`, "Initial D 8 ignoring Alt+F4") | windowsarcadeloader `crates/payload-common/src/window.rs`, `close_request.rs`; the ID8 profile | **Our own** patch, `patches/wal/0007`; upstream draft C3 in `docs/CONTRIBUTIONS.md` |
| Initial D 8 crashed about 13 s in on Windows, or on Start at the card cleaning screen, now and then: its texture constructor reads the texture class descriptor from a global that the descriptor's destructor can clear while a registered one is in use (`docs/RUNTIME_NOTES.md`, "a singleton read too early") | windowsarcadeloader `crates/payload-ringedge/src/adopt_globals.rs`, `wait_globals.rs`, `lib.rs`; the ID8 profile | **Our own** patch, `patches/wal/0008`; upstream draft C4 in `docs/CONTRIBUTIONS.md` |
| Initial D 8's card was saved half-written when the game was ended (Alt+F4) during its end-of-session write: the card daemon wrote the chip's file after every write sub-command, counter 0 already decremented and counter 1 not, and the next start offered a new card (`docs/RUNTIME_NOTES.md`, "Initial D 8's card cut by Alt+F4") | windowsarcadeloader `crates/payload-ringedge/src/rfid.rs`, `card.rs`; `crates/payload-common/src/window.rs`, `close_request.rs` | **Our own** patch, `patches/wal/0009`; upstream draft C5 in `docs/CONTRIBUTIONS.md` |
| Initial D 6 / 7 / 8 drew stages without some textures on Intel and AMD graphics (Mesa), #33: the pinned windowsarcadeloader translated 332 of the 385 NVIDIA programs of `data/V5SHADER` (none of the 24 stage background ones) and 4 of 20 in `shader/Cg/vs`; upstream's newer translator declares two address registers in 6 two-bone outline programs, which Mesa refuses (`MAX_VERTEX_PROGRAM_ADDRESS_REGS` is 1), and drops the comments `cg.rs`'s same-size fixed copies need (`docs/RUNTIME_NOTES.md`, "Initial D 6 / 7 / 8 shaders on Mesa") | windowsarcadeloader `crates/payload-ringedge/src/nvasm.rs` | Upstream's translator (`516fa0d`) plus **our own** fixes, `patches/wal/0014`; upstream draft C6 in `docs/CONTRIBUTIONS.md` |
| Initial D THE ARCADE Season 5 lost steering responsiveness roughly halfway through a race: `IndRun.dll`'s upstream `WAL_PATCHES` covered only the boot check, leaving three non-ALLS host checks (`0x0e8a1`, `0x1c54c` multiplying `car+0x54ec`/`+0x54f4` by `0.67f`, and `0x2876f` penalty accumulation) active (#23, PR #30 by `@anreren`) | `systemprofiles/alls/initial-d-the-arcade-s5.yaml` (`IndRun.dll` `WAL_PATCHES`) | Community PR #30 (`patches/wal/0013`) |
| Initial D THE ARCADE Season 3 and Season 5 could fall back to offline guest-only mode (`"Currently, it is not possible to play in networked mode. Aime is not available."`, `ERROR 6503`) on Windows machines with an active OS or environment HTTP proxy, while Zero Ver. 2 and `aimedb` worked on the same PC: Unreal Engine 4's `FWindowsPlatformHttp::GetOperatingSystemProxyAddress()` delay-loads `WINHTTP.dll` via `GetProcAddress` and passes `WinHttpGetIEProxyConfigForCurrentUser`'s `lpszProxy` (or `HTTP_PROXY` / `ALL_PROXY`) to `libcurl`, sending `idac` HTTP requests to the local proxy port instead of `192.168.158.254:80` so `allnet.rs` never redirected them (#48) | windowsarcadeloader `crates/payload-alls/src/proxy.rs`, `allnet.rs`, `udp.rs`, `daemon.rs`, `lib.rs` | **Our own** patch + upstream `c06f4ce` `daemon_bind` backport, `patches/wal/0017`; upstream draft C8 in `docs/CONTRIBUTIONS.md` |
| Initial D Arcade Stage Zero Ver. 2 (`amdaemon.exe+0x459163`) and THE ARCADE Seasons 3 and 5 (`amdaemon.exe+0x483f63`) crash at startup on native Windows on CPUs with SHA-NI (Intel 11th+ Gen, AMD Zen 1 to Zen 5): `amdaemon.exe` statically links OpenSSL 1.0.2h (3 May 2016), whose `sha1_block_data_order_shaext` saves `rsp` in `rax`, clobbers `rax`, and faults at `movaps xmm6, [rax-0x48]` unless `OPENSSL_ia32cap="~0:~0x20000000"` masks bit 29 of `OPENSSL_ia32cap_P[2]` (#51, #47) | `crates/initiald-core/src/launch.rs`; windowsarcadeloader `crates/winhost/src/main.rs`, `crates/launcher/src/wine.rs` (`patches/wal/0018`) | **Our own** patch, `patches/wal/0018`; upstream draft C9 in `docs/CONTRIBUTIONS.md` |
| Initial D THE ARCADE Season 3 and Season 5 fail with in-game error `0087 Storage Device Malfunctioning` (`amBackupRecordReadDup(). ErrCode -5` / `amBackupRecordWriteDup(). ErrCode -5`) on Windows 10/11 PCs whose SSD has 4096-byte native logical sectors (4Kn NVMe drives, such as Apple Boot Camp NVMe SSDs): `amBackupFileInit` opens `E:\sysfile.dat` and `Y:\...\appfile.dat` with `0xA0000000` (`FILE_FLAG_WRITE_THROUGH | FILE_FLAG_NO_BUFFERING`) and performs 512-byte record `ReadFile`/`WriteFile` calls that 4Kn volumes reject with `ERROR_INVALID_PARAMETER` (#55) | windowsarcadeloader `crates/payload-common/src/drive.rs`, `crates/payload-alls/src/daemon.rs` (`patches/wal/0018`) | **Our own** patch, `patches/wal/0018`; upstream draft C10 in `docs/CONTRIBUTIONS.md` |
| Initial D Arcade Stage 6 AA, 7 AAX and 8 Infinity ignored `render` (`1360x768` hardcoded in `launch::game_size`, INI parsers clamping `id6`/`id7` at `1600x1200` and `id8` height at `1900`, Windows DWM DPI virtualization shrinking `GetSystemMetrics` on scaled monitors, and OpenGL FBO `0` clipping when internal render exceeds the physical window) (#52) | `crates/initiald-core/src/launch.rs`; windowsarcadeloader `crates/payload-ringedge/src/inifile.rs`, `glscale.rs`, `cg.rs`, `crates/payload-common/src/desktop.rs`, `systemprofiles/ringedge/initial-d-arcade-stage-{6,7,8}.yaml` (`patches/wal/0018`) | **Our own** patch, `patches/wal/0018`; upstream draft C11 in `docs/CONTRIBUTIONS.md` |

## 7. THE ARCADE profile editor (#43, 2026-12-14)

The owner approved an editor for the Aime card of Season 3 and 5: the
launcher's local game server can't give what online battles and the
limited / collaboration events give. Facts, all read-only from the
owner's dumps and the pinned windowsarcadeloader (`4f42c6d`):

- **Where the card is.** `payload-alls` `idac/store.rs`: one JSON object per
  Aime id, `Y:\idac\<id>.json` (the runtime's `AppData/idac/`, mirrored to
  `saves/<slug>/idac/`), written whole through `<id>.json.tmp` and a
  rename. `stock` holds what the game last sent in `stock_obj` (merged
  key by key, empty strings skipped) and goes back unchanged in
  `stock_data` (`GetData`), so the game owns whatever is set there.
- **The format.** Each list (`<kind>_list`, and `<kind>_new_list` for the
  NEW marks) is an Unreal `TBitArray` in base64: `u32` bit count, then
  `ceil(count / 32)` little-endian `u32` words; bit *n* = item *n*. The
  serializer is S5 `0x1406883b0` (count from the array, words from
  `ceil(n/32)`). A real S5 card (5 plays, 2026-11-19) owns hair 1 and 19,
  body 1 and 2 (the two default male avatars of `DT_AvatarDefault`),
  titles 331 and 336 (their conditions `MizoNum_0` and
  `WallHitStrongNum_0`: earned in its races); glasses / accessories / behind / effect / special own bit 0, the
  "none" row.
- **The lists** (S5 serializer `0x14063feb0`, the same in S3): `mytitle`,
  12 `avatar_*`, `stamp`, `keyholder`, `papercup`, `tachometer`, `aura`,
  `aura_color`, `aura_line`, `bgm`, `dx_color`, `start_menu_bg`, and
  `under_neon` (no new list).
- **Their sizes** come from the game's inventory constructors (bits):
  avatar face 832, eye 1024, mouth 160, hair 1216, glasses / face and
  body accessory / behind / effect / special 160, body 832 (S3 544), bg
  448 (S3 256); title 4864; stamp 1504 (S3 1120); keyholder 1500; paper
  cup 64; meter 256; aura shape, colour and white line 64 each; bgm 256
  (S3 64); dx_color 512; start menu 64; under-neon 256. The map from the
  constructor's members to the JSON names is the inventory-to-`stock_obj`
  copy (S5 `0x140681060`). A list the card lacks is created at that size.
- **Which ids exist** (`scripts/idac-items.py`, output
  `crates/initiald-core/src/profile/items.rs`): the main pak
  (`GameProject-WindowsNoEditor.pak`, index not encrypted) has the data
  tables. Avatar ids are the row index of `DT_AvatarSystemItem_<part>`
  (the default avatars' `PartsList` and the real card agree: row 19 of
  hair is `M0100_02`, Male_02's hair); titles `DT_TitleData.TitleID`;
  stamps `DT_ChatStamp`; keyholders `DT_MirrorAccessory`; cups
  `DT_RaceCup`; meters `DT_RaceParam_Meter`; aura shapes and colours the
  customize screen's panel order (`DT_MenuParam_AuraCustomize`) as enum
  indexes; aura lines `DT_AuraWhiteLineTable`; start menu `DT_StartMenuBG`.
- **The "dummy" parts the reporter saw** are, in the tables: row 0 of each
  avatar table (`Ava_U_Dummy_0000` / `DUMMY_ITEM`, rarity NONE), the
  unnamed title 0, the stamps named `Dummy` (S5 797, 802, 809, 812, 816,
  817), the keyholder slots named `予備枠` / `トヨタ予備N` (reserved), and
  every bit past the tables (the lists are larger than the tables:
  body accessory has one row, its "none", in a 160-bit list). The editor's
  `unlock` sets only table ids without those.
- **Not covered.** The patch pak (`..._0_P.pak`) has an encrypted index;
  it is not decrypted, so items only it adds are not known (`give` can
  still set a number). bgm, dx_color and under_neon have no table read
  here (`give` only). Car paints are per car (`cars[].color_stock_list`,
  colours per car in `Car/Tables/<car>_car_color_info`, categories N / EX /
  DX) and not done.
- **Not yet seen in a game run**: the unlocked items in the game's
  customize screens (see docs/RUNTIME_NOTES.md).
