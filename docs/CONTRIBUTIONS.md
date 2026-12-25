# Contributions back

Drafts of what this launcher's own work found, for the places players and
upstream projects look (`sdk/docs/playbooks/contribute-back.md`). The
owner reviews and posts each one; nothing here has been posted unless its
status says so.

| Id | Target | What | Evidence | Status |
|---|---|---|---|---|
| C1 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | `readonly_sections` breaks Initial D 8 on Windows itself: the dump's import thunks are in `.rdata` and it declares no IAT directory | `docs/RUNTIME_NOTES.md`, "Issue #1, still crashing on 0.4.1"; `patches/wal/0004` | draft, for the owner. Verified on a Windows 11 PC with the header changed by hand; a build with the patch not yet run there. Not in upstream as of 2026-11-20 (`master` at `9c927a0`) |
| C2 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | the RingEdge payload's hot patches go live before their original is stored: Initial D 8 (`WAL_RINGEDGE_ZERO_HEAP`) crashes at start now and then on Windows | `docs/RUNTIME_NOTES.md`, "warmup"; `patches/wal/0006` | draft, for the owner; **needs verification** (a build with the patch over many starts on Windows). Not in upstream as of 2026-11-21 (`master` at `9c927a0`, where `hotpatch` moved to `wal_payload_common::cg`: the patch needs adapting there) |
| C3 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | Initial D 8 can't be closed with Alt+F4 on Windows: it only sets a flag on `WM_CLOSE`, and Alt+F4 never reaches its `WAL_WINDOW_POPUP` window; a `WAL_WINDOW_CLOSE` option ends the game on close requests | `docs/RUNTIME_NOTES.md`, "Initial D 8 ignoring Alt+F4"; `patches/wal/0007` | draft, for the owner. Verified on a Windows 11 PC with a CI build of the patch (Alt+F4 ended ID8, exit code 0, no leftovers). Not in upstream as of 2026-11-25 (`master` at `2bfe069`) |
| C4 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | Initial D 8 crashes now and then on Windows, about 13 s in or on Start at the card cleaning screen: its texture class descriptor's global is cleared while a registered descriptor is in use; a `WAL_RINGEDGE_ADOPT_GLOBALS` option gives it back | `docs/RUNTIME_NOTES.md`, "a singleton read too early"; `patches/wal/0008` | draft, for the owner; **needs verification** (the second version on Windows; the first, a wait, was seen not to work) |
| C5 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | the RingEdge card daemon saves the RFID chip after every write sub-command, so a game ended during Initial D's card write leaves a half-written card (counter 0 decremented, counter 1 not) that the game rejects; the chip is now saved only when its write is complete, and `WAL_WINDOW_CLOSE` waits for it | `docs/RUNTIME_NOTES.md`, "Initial D 8's card cut by Alt+F4"; `patches/wal/0009` | draft, for the owner; **needs verification** (a CI build on Windows, Alt+F4 on the distance screen, the card served at the next start). Depends on 0007 (`WAL_WINDOW_CLOSE`, C3) for the close hold |
| C6 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | nvasm declares two address registers (`ADDRESS A0; ADDRESS A1;`) in Initial D 6 / 7 / 8's two-bone outline programs (`vedge*W2`), which Mesa refuses ("too many address registers declared"): one register, loaded again from each `ARL`'s saved source before a read | `docs/RUNTIME_NOTES.md`, "Initial D 6 / 7 / 8 shaders on Mesa"; `patches/wal/0014` (`single_address`) | draft, for the owner; **needs verification** in the game on Intel or AMD graphics (checked only by loading the translations in Mesa 26.3 llvmpipe). Not in upstream as of 2026-12-06 (`master` at `516fa0d`) |
| C7 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | `payload-alls` `ffb.rs` decodes `0x84` constant-force direction backwards against Sega `838-15069` (`payload-ringedge/src/driveboard.rs`), so Zero and THE ARCADE push the wheel into corners instead of resisting them and pull full left on `84 00 00` | issue `#40` (Logitech G920 on Zero / Season 5); `patches/wal/0015` | draft, for the owner; unit-tested under Wine (`ffb::tests::constant_force_matches_838_15069_polarity_and_zero_rest`) |
| C8 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | `payload-alls` `proxy.rs` isolates Unreal Engine 4 HTTP game-server requests from host Windows/env HTTP proxies (`ERROR 6503`) | issue `#48`; `patches/wal/0017` | draft, for the owner; verified on Windows 10 with FlClash active and unit-tested under Wine |
| C9 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | Sega Nu and ALLS `amdaemon.exe` statically links OpenSSL 1.0.2h, crashing in `sha1_block_data_order_shaext` (`amdaemon.exe+0x459163` / `+0x483f63`) on SHA-NI CPUs on Windows unless `OPENSSL_ia32cap="~0:~0x20000000"` is set | issues `#51` (`i7-14700K`) and `#47` (`Ryzen 5 5500`); `patches/wal/0018` | draft, for the owner; disassembly-confirmed across Zero Ver. 2, Season 3 and Season 5 `amdaemon.exe`, pending reporter confirmation on Windows |
| C10 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | `amdaemon.exe` opens `sysfile.dat` and `appfile.dat` with `FILE_FLAG_NO_BUFFERING` (`0x20000000`) and performs 512-byte record I/O, failing with `ErrCode -5` (`0087 Storage Device Malfunctioning`) on 4Kn 4096-byte sector NVMe SSDs | issue `#55` (Windows 10 on Apple Boot Camp NVMe SSD); `patches/wal/0018` | draft, for the owner; unit-tested with unaligned 512-byte `OVERLAPPED` Win32 I/O under Wine (`drive::tests`), pending reporter confirmation on 4Kn drive |
| C11 | [aderumier/windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader): an issue with the patch (or a PR) | RingEdge Initial D 6 / 7 / 8 internal render resolution scaling (`WAL_RINGEDGE_INITIALD_RES`, INI clamp patches, Per-Monitor V2 DPI awareness, and `glscale` offscreen FBO redirect when render exceeds window size) | issue `#52`; `docs/RUNTIME_NOTES.md`; `patches/wal/0018` | draft, for the owner; verified headlessly in `gamescope --backend headless` at 3840x2160 on ID8 |

## C1: windowsarcadeloader, `readonly_sections` and Windows' loader

Title: `readonly_sections`: Initial D 8 crashes in ntdll on Windows (dump without an IAT directory)

> On Windows itself (not Wine), Initial D Arcade Stage 8 Infinity
> (`InitialD8_GLW_RE_SBZZ_redumped_.exe`, sha256
> `ce8e3c35cf41b08c922e42400187ddd525d27c2f1aae6d634659f918c63d7fec`)
> exits with `0xc0000005` in `ntdll.dll` about 3 s after start, before its
> entry point: the payload is never loaded and no `wal-ringedge.log` is
> written. Seen on Windows 11 (build 26300), the same `ntdll+0x4db0c`
> every time.
>
> The dump's import descriptors were rebuilt in `.mackt`, but its 23 thunk
> arrays are still at the start of `.rdata` (`0xb29000`–`0xb29e28`), and
> the IAT data directory (entry 12) is empty. The profile makes `.rdata`
> read-only (`readonly_sections`, needed against R6002). Windows' loader
> makes only the IAT directory's pages writable while it fills the thunks,
> so it writes into read-only memory. Wine's loader unprotects each thunk
> array itself, so Linux never shows it.
>
> Checked on that PC: the read-only exe started directly (no loader)
> crashes at the same address; with the IAT directory set to `0xb29000`,
> `0xe28` bytes, it loads, and `arcade-launcher run` reaches the game's
> startup checks with the payload connected.
>
> The patch below makes `readonly_sections` fill the IAT directory, when the
> image declares none, with the span of the thunk arrays that lie in the
> sections it makes read-only (null entries included); an image that has
> one, or whose imports are elsewhere, is unchanged. Three tests with
> synthetic PE32 images. On the real dump its output is identical to the
> exe that started. ID6, ID7 and Transformers use `readonly_sections` too;
> their dumps were not checked.
>
> (attach `patches/wal/0004-windows-iat-for-readonly-sections.patch`,
> made on top of this repository's other patches; the hunk applies to
> `crates/launcher/src/rundir.rs`)

## C2: windowsarcadeloader, a hot patch live before its original

Title: RingEdge payload: `RtlAllocateHeap` hook live before its original is stored (Initial D 8 crashes at start now and then on Windows)

> On Windows itself (not Wine), Initial D Arcade Stage 8 Infinity sometimes
> exits with `0xc0000005` right after start; the next start usually works.
> The payload's log of a failed start (Windows 11, build 26300), in the
> same millisecond as `ringedge: heap blocks zeroed`:
>
> ```
> crash: [tid 6824] access violation
> crash: access violation (reading 0x0) at 0x0
> crash: eip=00000000 eax=000c0008 ... (stack: heap handle, flags 0x000c0008, size 0x14, a return into wal_ringedge.dll)
> ```
>
> `zero_heap` (`WAL_RINGEDGE_ZERO_HEAP=1`, the ID8 profile) hot patches
> `ntdll!RtlAllocateHeap`: `hotpatch` writes the entry's short jump, which
> makes `allocate_heap` live for every thread, and returns; only then does
> `zero_heap` store the original in `ORIG_ALLOCATE_HEAP`. A thread
> allocating in between calls the original through a null pointer. Windows
> 10/11 run loader worker threads in each new process, and they allocate
> while the payload starts; Wine has none, so Linux never shows it. The
> `wglSwapBuffers` and `kernelbase` `CreateFileW` / `GetFileAttributesExW`
> hot patches store their original the same way.
>
> The original is known before patching (the function past its 2 byte
> prologue, `f + 2`). The patch below makes `hotpatch` take the static that
> holds it and store it, with a release fence, before the entry's 2 byte
> jump; the write order is in a small std-only module with two tests (the
> first fails with the old order). It is made against `4f42c6d`; on
> `master` `hotpatch` lives in `payload-common/src/cg.rs`, and the same
> change applies there.
>
> (attach `patches/wal/0006-ringedge-hotpatch-original-before-live.patch`)

## C3: windowsarcadeloader, close requests that end the game

Title: Initial D 8 ignores Alt+F4 / WM_CLOSE on Windows: a `WAL_WINDOW_CLOSE` option

> On Windows itself, Initial D Arcade Stage 8 Infinity
> (`InitialD8_GLW_RE_SBZZ_redumped_.exe`, sha256
> `ce8e3c35cf41b08c922e42400187ddd525d27c2f1aae6d634659f918c63d7fec`) can't be
> closed with Alt+F4: the player has to stop it from the launcher or the Task
> Manager.
>
> Two things. The game's window procedure (`+0x7996a0`) answers `WM_CLOSE`
> only by setting bit `0x2` of a flags word (`0x1438c18`) and returning 0;
> its message loop ends the game on other bits, never that one. And with the
> profile's `WAL_WINDOW_POPUP` the window has no `WS_SYSMENU`, so Alt+F4
> doesn't become a `WM_CLOSE` there at all. Read live on Windows 11 (the
> word sampled every 50 ms): Alt+F4 left bit `0x2` clear; a posted
> `WM_CLOSE` set it within 60 ms and the game kept running.
>
> The patch below adds `WAL_WINDOW_CLOSE=1` to `payload-common`'s
> `window.rs`: the payload puts a procedure in front of the game's top-level
> windows when they're created (the window's ANSI or Unicode kind kept), and
> Alt+F4 (`WM_SYSKEYDOWN` F4 with Alt held), `SC_CLOSE` or `WM_CLOSE` end the
> process, as stopping it from the launcher does. The message classification
> is in a std-only `close_request.rs` with tests. The ID8 profile turns it
> on; ID6 and ID7 probably share the window code but weren't checked.
>
> (attach `patches/wal/0007-window-close-request-ends-the-game.patch`, made
> against `4f42c6d` on top of this repository's other patches)

## C4: windowsarcadeloader, Initial D 8's singleton read too early

Title: Initial D 8 crashes now and then on Windows (texture class descriptor's global cleared): a `WAL_RINGEDGE_ADOPT_GLOBALS` option

> On Windows itself, Initial D Arcade Stage 8 Infinity
> (`InitialD8_GLW_RE_SBZZ_redumped_.exe`) crashes now and then, often
> several times in a row: an access violation reading address 0 at
> `+0x754856`, about 13 s after start or when Start is pressed on the card
> cleaning screen (19 of 22 of the game's own crash dumps on a Windows 11
> PC, and both failures of four starts with a later build).
>
> `[0x1463830]` holds the `yabukita` class descriptor of
> `_sSerial::_sTexture`: its `GetInstance` (`+0x754580`, no lock) creates
> and registers it, and its destructor (`+0x754b70`, vtable slot 10) sets
> the global to 0 whichever descriptor it destroys. The texture constructor
> (`+0x754790`), run from the descriptor's factories (`+0x7546d0` and
> `+0x754980`, slots 5 and 4) on a loader thread, reads the descriptor from
> the global (`mov ecx, [0x1463830]` at `+0x754846`). In the crash the
> factory runs on a live descriptor while the global is 0, and stays 0:
> waiting for it 15 s didn't help.
>
> The patch below adds `WAL_RINGEDGE_ADOPT_GLOBALS` to the RingEdge
> payload (`adopt_globals.rs`): each listed method's entry, checked to be
> `push ebp; mov ebp, esp; push imm8`, jumps to a thunk that, all registers
> and flags kept, sets a global at 0 to the method's `this`
> (compare-and-swap), then runs those 5 bytes and jumps back. It also adds
> `WAL_RINGEDGE_WAIT_GLOBALS` (`wait_globals.rs`): a listed
> `mov ecx, [global]` waits (at most 15 s) while the global is -1, which
> `GetInstance` stores while it builds. The ID8 profile lists both
> factories and `0x754846`.
>
> (attach `patches/wal/0008-ringedge-class-globals.patch`, made against
> `4f42c6d` on top of this repository's other patches)

## C5: windowsarcadeloader, a card chip saved in the middle of its write

Title: RingEdge card reader: Initial D's RFID card saved half-written when the game ends during its write

> With the RingEdge payload's card daemon (`WAL_RINGEDGE_CARD_DAEMON`),
> Initial D Arcade Stage 8 Infinity ended during its end-of-session card
> write (Alt+F4 with `WAL_WINDOW_CLOSE` on the distance screen after a race,
> on Windows) left `card.ic` with counter 0 at `FFE7` and counters 1 and 3
> at `FFE8`. As `rfid.rs` notes, picodaemon decrements counter 0 before the
> player data and counter 1 after, and the next start rejected the card and
> offered a new one. The daemon saved the chip after every `D1` sub-command
> that changed it, so the file held whatever part of the write had come in
> when the process ended; the launcher's stop or a crash cut it the same way.
>
> The patch below makes `Chip::save` write only a complete chip: the run of
> write sub-commands (`ED`, `8D`, `CD`, `6D`) is over (the next other
> sub-command or reader command) and counter 0 equals counter 1. Until then
> the file keeps the last complete card. It writes `<file>.tmp`, keeps the
> old file as `<file>.bak` and renames over it. With `WAL_WINDOW_CLOSE`, the
> daemon sets a named event while the chip has changes not in its file, and
> `payload-common`'s new `window::hold_close` makes a close request wait for
> them (the game keeps running, at most 30 s) before it ends the game.
> Tests in `rfid.rs` cut the write after each of its steps.
>
> (attach `patches/wal/0009-ringedge-card-complete-writes.patch`, made
> against `4f42c6d` on top of this repository's other patches; it needs
> 0007's `WAL_WINDOW_CLOSE`)

## C6: windowsarcadeloader, two address registers Mesa refuses

Title: nvasm: Initial D's two-bone outline programs declare two address registers, refused by Mesa

> On Mesa (any driver: llvmpipe here; the limit is Mesa's
> `MAX_VERTEX_PROGRAM_ADDRESS_REGS`, 1, in `src/mesa/main/config.h`), six
> translated vertex programs of Initial D Arcade Stage 6, 7 and 8 fail to
> load with "too many address registers declared": `vedge.asm_lbg`,
> `vedgeW2.asm_lbg` and `vedge{E,F,S,}W2_1b59_*.asm_gl` in `data/V5SHADER`.
> They load two bone indices (`ARL A0, R0; ARL A1, R1`) and nvasm keeps both
> `ADDRESS A0; ADDRESS A1;`. Checked at `516fa0d` by translating every
> program of the dumps and loading them with `glProgramStringARB` in a
> surfaceless EGL context (Mesa 26.3.1, llvmpipe): 379 of 385 load, these
> six don't.
>
> nvasm already loads each index again from a temporary saved at the `ARL`
> (`ARL A1.x, _wSA1.w`) before each use, so one register is enough: the
> patch below declares only the first, remembers each register's last `ARL`
> source, and before a statement that reads a register's index loads the
> kept register from that source when it holds another one. A statement that
> reads two registers, an `ARL` of another component, or a source written
> between its `ARL` and a read leave the program untranslated. With it all
> 385 load. Tests in `nvasm.rs`.
>
> (attach the `single_address` part of `patches/wal/0014-ringedge-nvasm-for-mesa.patch`;
> the patch is made against `4f42c6d`, where it also brings `516fa0d`'s
> nvasm to the RingEdge payload)

## C7: windowsarcadeloader, ALLS constant-force polarity on Sega 838-15069

Title: ALLS payload: `0x84` constant-force direction inverted and `84 00 00` pulls full left (Initial D Zero and THE ARCADE)

> On a Logitech G920, Initial D Arcade Stage Zero Ver. 2 and Initial D THE
> ARCADE Season 5 pull the wheel into the turn (self-steering toward full
> lock) instead of resisting it.
>
> Both games talk to Sega's `838-15069` motor drive board over RS422. In
> `crates/payload-ringedge/src/driveboard.rs`, command `0x84` (`[0x84, dir,
> strength]`, strength `0..=0x7f`) is decoded as:
>
> - `dir == 0x00`: right torque (`+mag` -> negative `ConstantForce` in HID /
>   SDL, resisting a left turn);
> - `dir != 0x00` (`0x01`): left torque (`-mag` -> positive `ConstantForce`,
>   resisting a right turn);
> - `strength == 0`: zero force.
>
> `crates/payload-alls/src/ffb.rs` instead matched `0x01` as positive `s`
> (`send(ConstantForce(-s))`, negative HID force) and treated `0x02` (`_`) as
> `(0x7f - s)` (`84 00 00` -> full `+32767` pull instead of `0`). That made
> constant force push with the steering input rather than opposing it.
>
> The patch below aligns `crates/payload-alls/src/ffb.rs` with
> `driveboard.rs` (`0x00 => s`, `_ => -s`, `0 => 0`) and adds a unit test
> covering zero rest and left/right polarity.
>
> (attach `patches/wal/0015-alls-ffb-constant-force-direction.patch`)

## C8: windowsarcadeloader, ALLS Unreal Engine 4 OS HTTP proxy isolation

Status: verified on Windows 10 with FlClash active, Windows System Proxy enabled, and persistent user `HTTP_PROXY` / `HTTPS_PROXY` environment variables (#48); unit-tested under headless Wine (`x86_64-pc-windows-gnu`).

Title: ALLS payload: isolate Unreal Engine 4 HTTP game-server requests from host Windows/env HTTP proxies (Initial D THE ARCADE ERROR 6503)

> On Windows 10 machines with an active system HTTP proxy (`ProxyEnable=1` in
> `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings`, such as
> Clash, v2rayN, Fiddler, or corporate proxies) or `HTTP_PROXY` / `ALL_PROXY`
> environment variables, Initial D THE ARCADE Season 3 and Season 5 boot to
> `"Currently, it is not possible to play in networked mode. Aime is not
> available."` and fail every card touch with `ERROR 6503`, even when Initial D
> Arcade Stage Zero Ver. 2 works on the same PC.
>
> `wal-alls.log` shows `allnet` (`PowerOn`, `WinHttpConnect("naominet.jp")`)
> and `aimedb` (raw TCP on router port `22345`) succeeding, while `idac`
> (`127.0.0.1:<WAL_PORT+104>`) receives zero HTTP requests. Unlike Zero's raw
> TCP title protocol (`192.168.149.1:10000`), THE ARCADE uses Unreal Engine 4's
> `FCurlHttpManager` (`libcurl`), whose
> `FWindowsPlatformHttp::GetOperatingSystemProxyAddress()` delay-loads
> `WINHTTP.dll` through `GetProcAddress`, queries
> `WinHttpGetIEProxyConfigForCurrentUser`, and passes `lpszProxy` to `libcurl`
> (`CURLOPT_PROXY`) without applying `lpszProxyBypass`. `libcurl` then calls
> `ws2_32!connect` toward `127.0.0.1:<proxy_port>` instead of
> `192.168.158.254:80`, bypassing `allnet.rs`'s router address redirect. In
> addition, because `GameProject-Win64-Shipping.exe`'s C runtime snapshots the
> Win32 environment block at process creation before `wal_alls.dll` runs
> `SetEnvironmentVariableW`, persistent user `HTTP_PROXY` / `HTTPS_PROXY` /
> `ALL_PROXY` variables must also be removed from the child `Command` before
> spawning the game session.
>
> The patch below clears inherited `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY`
> variables (`NO_PROXY=*`) at ALLS payload startup, intercepts
> `WinHttpGetIEProxyConfigForCurrentUser`,
> `WinHttpGetDefaultProxyConfiguration`, `WinHttpOpen`, and `InternetOpenA/W`
> across both static IAT imports and `GetProcAddress`, redirects game-process
> `WinHttpConnect` calls targeting the virtual router's port 80 to `gs::port()`,
> and logs up to 16 distinct unredirected game TCP targets for diagnostics;
> the launcher also strips `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` and sets
> `NO_PROXY=*` on child game session commands before process creation.
>
> (attach `patches/wal/0017-alls-bypass-os-proxy-and-subnet-binds.patch`)

