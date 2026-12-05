# AIOS Known Bugs & Workarounds

## NOTE (2026-12-05): aios-kernel-run hybrid-image check — fixed

- **Status:** fixed. `verify_hybrid_image` sized its header buffer at `0x9000`
  bytes but probed `head[0x9001..0x9006]`, so every fresh ISO build panicked
  right after `limine bios-install` (the ISO itself was already valid). The
  buffer is now `0xA000` bytes and the rebuilt image passes the
  `0x55AA`/`CD001` checks.
- **Workaround:** rebuild with the current tool. An old binary leaves a usable
  `aios-kernel-run/out/aios-kernel.iso` but skips the USB-image step because
  the panic happens before `create_usb_image`.

## NOTE (2026-12-03): native kernel desktop settings — CMOS persistence limits

- **Status:** no new defects; the Settings window applies changes live and the
  record is self-validating (bad magic/checksum falls back to defaults).
- **Limitation 1:** QEMU CMOS is process-volatile, so a settings change is lost
  when the QEMU run exits (same limitation as network settings). Real hardware
  retains the bytes in the RTC/CMOS user bank.
- **Limitation 2:** the kernel window offers seven fixed wallpaper gradients and
  seven accent presets; there is no custom colour picker or image wallpaper.
- **Limitation 3:** the task-bar clock reads the CMOS RTC (local time, no time
  zone), so it shows the firmware's clock and falls back to tick-based uptime
  only when the RTC never settles. The kernel cannot set the RTC or apply a
  time-zone offset; the Clock window shows both the wall time and the uptime.
- **Limitation 4:** the `24-часовой формат` toggle is display-only — the RTC
  keeps running in its firmware 12/24-hour mode and `rtc::read()` normalises it
  to a 24-hour `WallClock`; turning the toggle off only changes how the task-bar
  and Clock window render the time (`hh:MM:SS AM`/`PM`). There is no per-window
  override.
- **Fixed:** the Clock window previously clipped a combined
  `YYYY-MM-DD  HH:MM:SS` line in its 300 px frame; the date and time are now
  drawn on separate lines, so the full value is always visible.
- **Workaround:** a corrupt or unwanted record boots with defaults; clear CMOS
  (or overwrite `0x7B..=0x7E`) to reset. Out-of-range preset indices are
  rejected by `unpack`, never indexed. Set the clock in the firmware setup if
  the RTC time is wrong.

## NOTE (2026-12-03): desktop settings — no new defects, two known limitations

- **Status:** no new bugs introduced by the persisted Desktop Settings work.
- **Limitation 1:** the taskbar clock uses `chrono::Local`, so it follows the host
  time zone; there is no per-setting time-zone override.
- **Limitation 2:** "remember open windows" saves the window list, not the exact
  per-window geometry. Restored windows reopen at the default cascade positions.
- **Workaround:** disable "remember windows" in Desktop Settings if restored
  windows are unwanted; reset the whole file with `↺ Сбросить всё`, or delete
  `<AIOS_DATA_DIR>/desktop_settings.json` / `desktop_session.json`. Hand-edited
  out-of-range scales are clamped on load.

## FIXED (2026-12-01): voice settings language values mismatched between Studio and API

- Symptom: Studio Assistant settings sent `stt.language` / `generation.language`
  as `ru`/`en`, while `aios-voice::stt::Language` serialized as capitalized names
  and neither type accepted short codes, causing settings save/roundtrip failures
  or inconsistent values.
- Fix: `aios-voice::stt::Language` and `aios-voice::config::ResponseLanguage` now
  serialize as lowercase `auto`/`russian`/`english` and accept short codes and
  legacy capitalized names on input; Studio select values were updated to canonical
  `russian`/`english`.
- **Status:** fixed; covered by language serde alias unit tests.

## FIXED (2026-11-28): native browser media playback relied on engine defaults

- Symptom: the TUI Web tab and the embedded Boa browser are text-only, so it was
  unclear that the native WebView renders `<img>`, `<video>` and `<audio>`;
  background playback was left to the WebView defaults.
- Fix: `WebViewBuilder` now sets `with_autoplay(true)` and
  `with_background_throttling(BackgroundThrottlingPolicy::Disabled)`. The Browser
  tab exposes a media test page with an embedded image/audio clip and a sample
  video, so rendering and playback can be checked without an external dApp.
- **Known limitation:** the TUI text view and the embedded Boa browser still do
  not render media; use `F7` / the native WebView window for full media. The
  sample video needs network access, while the image and audio are embedded.
- **Status:** fixed in the host GUI; the bare-metal kernel desktop still has no
  WebView by design.

## FIXED (2026-11-28): the "full browser" Start entry could not open a browser

- Symptom: the Native Browser / `Браузер` Start entry described a browser, but the
  kernel desktop has no process launcher or WebView and the embedded Boa browser
  cannot render CSS/JS. The host `aios-gui` browser window had no Web3 provider,
  so `window.ethereum` was undefined on every page.
- Fix: `aios-webview` now creates a real WebView (WebView2/WebKitGTK/WKWebView)
  window with an injected EIP-1193 provider; `aios-web3` owns the wallet, RPC
  forwarding and per-origin approvals. The kernel Start entries report this
  status honestly and point to `cargo run --bin aios-gui`; the host GUI exposes
  `F7` (browser) and `F10` (wallet) with a shared `Web3Host`.
- **Known limitation**: the embedded Boa browser still only supports the
  read-only `__aiosWeb3Invoke()` bridge — `personal_sign`, account approval and
  chain switching are rejected with `32000`/`4902` and require the native WebView
  window. Local/private JSON-RPC endpoints additionally require
  `AIOS_BROWSER_ALLOW_PRIVATE=1`; all other RPC URLs pass through the SSRF policy
  from `BrowserConfig::for_untrusted()`. The wallet key is derived from
  `aios_core::secrets` and never leaves the host.
- **Status:** fixed in the host GUI; the kernel framebuffer desktop still has no
  WebView or host process launcher by design (see the OPEN ring-0 `#PF` entry
  below for the separate bare-metal kernel issue).

## FIXED (2026-11-28): lid heuristic compared EC RAM against an all-zero baseline

- `lid::init()` called `ec::probe()`, which only logged a 256-byte dump into a
  local buffer. `BASELINE` stayed zeroed, so the first statically nonzero EC
  byte was pinned as a "lid flip" even before the lid moved. `probe()` now
  writes the dump into the caller's snapshot (`lid::BASELINE`) and `poll()`
  scans only the bytes that actually answered (`EC_BYTES`); unread offsets can
  no longer create a false candidate.
- `LID_OPEN_LEVEL` now makes the raw EC bit-to-open mapping explicit for
  active-low boards, and the flip log prints `raw=` next to the decoded value.
- **Known limitation**: the EC RAM offset/bit are still board-specific; the
  MSI calibration task below stays open until a real lid transition is observed.

## FIXED (2026-11-28): Windows host sensors were a stub and were never polled

- `windows_sample()` returned all `None`, and `SysControlHub::refresh_status()`
  only republished a cached sample; no production caller ever invoked
  `PowerManager::poll()`. The status bar therefore showed 0 °C and never
  throttled. Windows now reads battery/AC via `GetSystemPowerStatus` and the
  hottest ACPI zone via a 5-second-cached WMI query; `poll_power()` is called
  from the TUI/GUI poll loops, the bridge status route and the console.
- **Known limitation**: WMI thermal zones are not exposed on every machine
  (QEMU/headless hosts legitimately report no temperature), and Windows has no
  portable lid-state API — host `lid_open()` stays `None`. The kernel EC
  detector remains the source of lid state on AIOS hardware.

## FIXED: name-only audio endpoints had zero vendor/device ids (2026-11-27)

- First-substring driver matching and generic Linux PCI record names left many
  `cpal` endpoints with `vendor_id = 0` and `device_id = 0`, so fingerprints
  were unstable and could not be correlated between runs. ALSA card aliases
  are now attached to the underlying PCI/USB record and the best-scoring
  record wins.
- When the OS truly exposes no ids, `stable_ids_for_name()` supplies
  deterministic ids; `AudioDevice::id_source` marks them as
  `"stablesynthetic"` so they are never presented as bus enumeration data.
- **Known limitation**: synthetic device ids are hashes, not real hardware
  ids. They are stable but must not be used for driver selection that requires
  exact PCI/USB matching.

## FIXED: voice confirmation diff and audit were not observable (2026-11-27)

- Privileged scripts were staged with a diff, but the field was dropped before
  confirmation and recomputed afterwards, so the approved script could differ
  from what the user saw. The pending diff is now carried through
  `confirm_pending` into the final result; it also appears on
  `/api/v1/voice/status`.
- Studio read `event.script` directly from the externally tagged WebSocket
  payload, so nested `ScriptReady`/`AwaitingConfirmation` data was invisible.
  The renderer now unwraps the phase-keyed object.
- Guarded host calls only lived in the WASM sandbox's transient `audit_log`.
  They are now mirrored to `FlightRecorder`, `TelemetryStore` and an append-only
  JSONL file with an authenticated inspection endpoint.
- **Known limitation**: the LCS diff is bounded to 512 lines per side and 240
  characters per line; longer scripts are marked `... truncated`.

## FIXED: audio hardware was invisible outside voice capture (2026-11-27)

- `HardwareProfile` had no audio field, AutoHAL ignored PCI class `0x04`, the
  builtin driver catalog had no audio entry and audio uevents were classified as
  `BusHint::Other`. Only `cpal::default_input_device()` was queried by the voice
  pipeline and GUI, so AIOS could not name microphones, speakers or drivers.
- `aios-hal::audio` now inventories endpoints and driver metadata; AutoHAL maps
  them to fingerprints with `BusType::Audio` and the `driver.audio.generic`
  builtin; hotplug watches `/sys/class/sound`; the bridge publishes the
  inventory behind bearer auth.
- **Known limitation**: driver metadata is best-effort. Headless hosts report
  an empty list, and a device whose OS record cannot be matched keeps an empty
  `driver` string. The bridge cache is refreshed by `POST /api/v1/audio/rescan`.

## FIXED (post-audit): hardcoded secrets, default-open bridge, SSRF and panic paths (2026-11-27)

- Seven predictable literals — `aios_master_secret_2026`, `aios-console-issuer-v1`,
  `aios-autohal-driver-issuer-v1`, `aios_gui_secret`, `aios_heartbeat_secret`,
  `default_aios_secret` and `format!("aios-bridge-{}", data_dir)` — were compiled
  into GUI/TUI/daemon/watchdog/console/autohal/orchestrator/bridge builds, so
  anyone who read a binary could forge capability tokens or heartbeats.
  `aios_core::secrets` now resolves `AIOS_<NAME>_SECRET` →
  `<data_dir>/secrets/<name>.key` → CSPRNG with no path-derived fallback; the
  GUI heartbeat producer shares the resolved key with its watchdog.
- Bridge passwords and sessions were weak: hashing is now PBKDF2-HMAC-SHA256
  (100 000 iterations) with constant-time checks, five failed logins lock an
  account for five minutes, `401`/`429` are returned instead of generic errors,
  and a corrupt `users.json` fails closed.
- `AuthStore::login` accepted arbitrarily long credentials, so an unauthenticated
  caller could force expensive PBKDF2 work, and `failed_logins` grew forever for
  unique usernames. Login now shares `validate_credentials()` with registration
  (3–64-byte username, 12–1024-byte password checked before hashing); expired
  entries are pruned and the map evicts the oldest entry at 10,000 tracks. Two
  regression tests cover rejection before hashing and the bound.
- `/ws/telemetry` was public when no user was registered, self-signup was on by
  default and CORS was fail-open. `require_auth` is now default-deny for
  `/api/*` and `/ws/*`, the WebSocket token is validated on every upgrade,
  registration requires an explicit opt-in and CORS accepts only a valid exact
  `AIOS_CORS_ORIGIN`.
- `wasm_path` in block load/hot-swap could read any file on disk.
  `block_binary_path()` canonicalizes the path and confines it to
  `AIOS_BLOCKS_DIR`, rejecting `..` traversal and symlinks outside the tree.
- `Sandbox::compile_any` called `unsafe Module::deserialize` on external bytes,
  which can be undefined behaviour on malformed input. The path is gone;
  external modules are only compiled from binary/WAT text.
- `HostBackend::from_handles` panicked when the WASM sandbox could not start,
  taking the console with it. The executor is now `Option`, and `exec` is
  default-denied unless the program is listed in `AIOS_CONSOLE_EXEC_ALLOWLIST`.
- 201 `lock().unwrap()` calls in 21 production files turned any poisoned mutex
  into a process-wide panic; they now recover the guard with logging.
- Intent, workflow, LLM and publish handlers accepted unbounded prompts,
  batches, token budgets and WASM uploads. DTO validators now enforce
  `MAX_PROMPT_CHARS`, `MAX_SYSTEM_PROMPT_CHARS`, `MAX_WORKFLOW_PROMPTS`,
  `MAX_TOKENS`, `MAX_WASM_BASE64_CHARS` and `MAX_WASM_BYTES`.
- `NetworkClient` accepted non-HTTP schemes, private/loopback addresses and
  automatic redirects without revalidation, and read unbounded response bodies.
  Every hop is now scheme- and DNS/IP-checked, redirects are explicit and
  response bodies are streamed under `max_response_bytes` (8 MiB default).
  Validation still left a rebinding/TOCTOU window because `reqwest` resolved the
  host a second time when connecting. Each hop now pins the client to the
  already validated addresses, so a changed DNS answer cannot reach a private
  host; a failed client build is reported instead of falling back to a default
  client with different policy.
- Direct `reqwest` clients outside `aios-browser` were reviewed for the same
  SSRF class: `aios-llm`, `aios-search`, `aios-store` and `aios-autohal` take
  endpoints from operator config/env or fixed defaults, and bridge requests
  cannot supply `api_url`/store URLs. No remotely controlled target was found.
- `/api/v1/browse` still used `BrowserConfig::default()`, whose headless fallback
  launches a native Chromium-class browser with the caller-supplied URL. That
  browser re-resolved DNS, followed its own redirects and executed scripts
  outside the validated path, so a page that looked like a JS shell could reach
  private targets despite the hardened `NetworkClient`. The bridge now uses
  `BrowserConfig::for_untrusted()` with native fallback and embedded scripts
  disabled; two config-boundary tests cover the change.
- Tests that registered bridge users reused the shared `aios_data/users.json`
  and short passwords, so they became order-dependent under the stricter auth
  policy. `BridgeContext::with_auth()` injects an isolated store, the E2E test
  uses a temporary directory and a compliant password, and its failure path now
  reports the HTTP status/body.
- **Status:** fixed and verified; `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` and `scripts/check_unsafe_safety.py HEAD` are green.

## FIXED (P2, 2026-11-27): residual local panic paths

- `Scheduler::with_aging_threshold` clamps zero to `1 ms` and `schedule_next()`
  also guards the divisor; `sched aging 0` can no longer panic the shared
  scheduler thread (`aios-console/src/host.rs:3197-3211`).
- `Scheduler::with_time_slice` clamps zero to `1 ms`, and the weighted slice uses
  `saturating_mul`, so `sched quantum <u64::MAX>` no longer panics in debug builds.
- JS-to-Rust conversion only treats a finite, non-negative `length` as an array
  and materializes at most 10,000 elements, so `eval_js` cannot hang/OOM the
  browser block task through a spoofed length.
- All shared locks in `aios-cluster/src/executor.rs` recover from poisoning,
  including mock state seeding and real spawn/kill/set_priority/status. A poisoned
  scheduler can no longer panic the next remote
  `Spawn`/`Kill`/`SetPriority`/`StatusRequest`.
- **Verdict:** no P0/P1/P2 remains from the URL/panic audit. Five regression tests
  cover the paths; `cargo test --workspace` reports 1,865 passed / 0 failed in
  100 suites.

## OPEN (v2.84.0, long uptime): ring-0 page fault `code=0x20000000`

- **Symptom:** after a long bare-metal GUI session the kernel halts with
  `FATAL [v2.84.0] code=0x20000000: PAGE FAULT`. This is vector 14 with
  `cs=0x08` (ring 0): `interrupts::page_fault` calls `fatal_with`, which halts
  with `cli`/`hlt`. Ring-3 `#PF` still routes to `fault::intercept` and the
  crash dialog, so this is a kernel access, not an application fault.
- **Diagnostics (post-v2.84.0):** no serial log was available, so the on-screen
  fatal report now carries
  `PAGE FAULT <class> addr=… ip=… err=… rsp=…` via `fatal_fmt`/`pf_kind`.
  `addr` (CR2) identifies the region — heap `0xffff_ff00_0000_0000..+4 MiB`,
  GUI backbuffer `0xffff_ff00_0040_0000..`, MMIO `0xffff_ff00_2000_0000..`,
  HHDM `0xffff_8000…`, or a user pointer; `ip` maps back to the release ELF;
  `err` bits are P (0x1), W/R (0x2), U/S (0x4), I/D (0x10).
- **Candidates (unconfirmed):** heap exhaustion/fragmentation in long GUI
  sessions (4 MiB heap), the bump frame allocator that never frees pages, a
  32 KiB idle/worker stack overflow without a guard page, long-run driver paths
  (xHCI ring wrap, DHCP renewal), or earlier memory corruption whose first
  visible symptom is the `#PF`.
- **Next step:** reproduce with the diagnostic build and read
  `addr/ip/err/rsp` off the screen; `0x20000000` alone cannot identify the cause.
  A ready-to-flash Legacy-BIOS image is
  `aios-kernel-run/out/aios-kernel-usb-limine-v284-pfdiag.img` (SHA-256
  `3DB811A1…43692E9`), and it now **is** on the physical stick: Disk 3 was
  reflashed with explicit approval and verified by full read-back
  (`boot/out/verify-pfdiag-disk3.log`).

## FIXED (v2.84.0 post-audit): kernel GUI glyphs overlapped and labels escaped surfaces

- `draw_text` advanced by `GLYPH_W` (16 px), so neighbouring glyph cells touched
  and dense Cyrillic/Latin strings looked like one blob. The shared
  `console::TEXT_ADVANCE = GLYPH_W + SCALE` now leaves a 2 px gap in the console,
  panic screen, TUI and GUI, and `text_width`/`menu_dropdown_w` use the same
  step, so centering and hit boxes stay aligned.
- `max_px` clipped only the right edge: a long label in a short window could
  paint over the next window or the task bar. `tui::set_text_clip` /
  `clear_text_clip` and `gui::set_surface_clip` now bound every `draw_text` call
  to the owning window, Start panel, task bar or dialog rectangle.
- Task bar titles could run into the tray globe, and Start subtitles, the query
  field and fixed button plates were sized for the old 16 px advance. Titles are
  now ellipsized before the tray, the query/Start labels fit their surfaces, and
  Task Manager, Network, crash dialog and Widget Lab plates were widened or
  shortened to fit their captions.
- The Network window's Wi-Fi fields and scan rows shared a crowded `420x356`
  grid, causing vertical overlap. It is now `420x400` with those rows on the
  same 16 px grid as the rest of the form.
- **Status:** bare-metal `cargo check`/clippy clean; `cargo test --workspace`
  1,824 passed / 0 failed. Five kernel `#[cfg(test)]` layout tests cover the new
  advance and label fitting; the freestanding kernel has no runnable host test
  harness, so a fresh QEMU visual check was performed instead. A release ELF
  (`1,046,336` bytes, SHA-256 `FD69FF2D…48A0CA87…B713EE17`) was patched into
  ISO LBA 32 of a copy of the known-good image, producing
  `aios-kernel-usb-limine-v284-gui.img` (`4,683,776` bytes, SHA-256
  `3B9DA3E1…FCA5FD87…DE6050525F`). Legacy BIOS QEMU reached `Limine handoff` and
  a `1280x800` GOP framebuffer, allocated the 4 MiB GUI backbuffer and completed
  DHCP `discover`/`request`/`bound`; with `F4`/`F5`/`F9` the App Store, Network
  and hardware windows were open. Screendump pixel analysis found no text row
  with a contiguous ink run wider than the 16 px glyph cell (longer runs were
  widget borders only). The patched copy remains Legacy-BIOS-only; it was later
  written to Disk 3 as described below.

## FIXED (v2.84.0 post-deploy): flash-usb.ps1 reported success without persisting the image

- **Symptom:** `scripts/flash-usb.ps1 -Force` printed `Wrote 4.5 MB` and flushed
  the handle, yet full read-back SHA-256 was still
  `C172387199711E544EF5CEE1F112170B49096C77C8284F07064EBD78B0D43929` (the old
  image), not the GUI image's `3B9DA3E1…DE6050525F`. All three
  `FSCTL_LOCK_VOLUME` / `FSCTL_DISMOUNT_VOLUME` attempts failed with access
  denied; the script logged warnings but continued.
- **Cause:** with the stick's volumes still mounted/locked by other owners, raw
  `FileStream` writes did not replace the on-disk image. The script did not
  abort on failed volume locks, so it reported the write before the read-back
  check caught the stale content.
- **Fix/workaround:** after explicit user approval for Disk 3, a checked raw
  path was used: `diskpart clean`, then P/Invoke `CreateFileW` + `WriteFile`
  verifying each byte count and calling `FlushFileBuffers`, then full read-back.
  Log: `boot/out/flash-gui-disk3.log`.
- **Status:** closed. `\\.\PhysicalDrive3` (Kingston DataTraveler 3.0, serial
  `EE05DB505AE9`) now reads back the GUI image with SHA-256
  `3B9DA3E1D0E890DF8FCA5FD87FB2C15738E550E28FCEA0F6E993D4DE6050525F`; LBA 32
  payload hash `FD69FF2D…B713EE17`, `AIOS_KER.;1` extent 32 / size `1,046,336`,
  MBR `55 AA`, menu `/AIOS Desktop v2.84 (native kernel)`. The script's final
  16-byte `ReadFile` probe printed `FLASH FAILED` after the full-image hash had
  already passed because reads from the raw handle must be sector-sized; an
  independent full read-back verifier confirmed every field with exit code 0.
  The stick stays Legacy-BIOS-only until a clean hybrid rebuild is flashed.

## FIXED (v2.84.0 post-audit): elevated flash verification crashed and duplicated errors

- `scripts/flash-usb.ps1` finalized the read-back hash with
  `TransformFinalBlock([byte[]]::Empty, 0, 0)`. Under Windows PowerShell 5.1
  `[byte[]]::Empty` resolves to `$null`, so finalization threw after the image
  had already been written and verification never finished. It now uses a real
  zero-length array from `New-Object byte[] 0`.
- `Start-Process -Verb RunAs` cannot be combined with
  `-RedirectStandardOutput` / `-RedirectStandardError` (AmbiguousParameterSet),
  and the first logging workaround wrote error lines to both logs while the
  parent printed both, duplicating every `[FAIL]` line. The elevated child now
  takes a single `-Log` parameter; all prefixed lines go there once, the parent
  replays the file once and propagates the child's exit code.
- **Status:** verified on Disk 3 (Kingston DataTraveler 3.0 USB) with
  `aios-kernel-usb-limine-v284.img`: 4,683,776 bytes written, source and disk
  SHA-256 both match, MBR signature `0x55AA`, no duplicate output. Volume
  lock/dismount warnings for the three letterless partitions are non-fatal.
  The stick is still Legacy-BIOS-only; a clean hybrid rebuild needs `xorriso`
  and Limine binaries.

## FIXED (v2.84.0 post-audit): version and config claims matched implementation

- `aios-kernel/src/version.rs` is now the only source of release strings:
  `SEMVER` / `KERNEL` come from `env!("CARGO_PKG_VERSION")`, and the boot
  banner/config line, panic/fatal reports, TUI status/About/`ver`, GUI
  About/window titles and Files preview all use them. `aios-kernel/Cargo.toml`
  (2.84.0) is the single source of truth; no stale hardcoded `v2.x.y` strings
  remain in `aios-kernel/src` except intentional identifiers.
- `aios-kernel/src/config.rs` assigns `KeyPolicy` to every shipped key: only
  `blocks.<name>.rights` / `blocks.<name>.fuel` are `Effective`; `system.*`,
  `boot.*`, `net.*` and unknown keys are `Informational` (parsed, validated and
  logged with their source, never applied). The log prints
  `[cfg] key = "value" (layer, effective|informational)` with summary counts,
  and `Summary.invalid_values` counts invalid `boot.debug` / `net.dhcp` booleans
  and non-positive `net.mtu` values. Timer/heap/version remain compile-time
  facts; the stock templates in `boot/assets/aios/config/*` and byte-identical
  `boot/out` copies were updated.
- Cross-reference: the older v2.79.0 entries below stay as history. The
  post-v2.84 audit centralized the version across all surfaces and extended the
  policy to every shipped key, not just the three keys mentioned there.

## FIXED (v2.84.0 post-audit): `int 0x80` accepted unchecked ring-3 pointers

- `memory.rs` adds `USER_SPACE_LIMIT` (`0x0000_8000_0000_0000`), `user_range()`,
  `translate_user(virt, len, write)` and `walk_user_leaf()` as the only buffer
  gate for `int 0x80`: null with `len > 0`, higher-half / non-canonical
  addresses, `virt + len` wrap, unmapped or supervisor-only pages and writes to
  read-only pages are all rejected. `PRESENT|USER` is checked at every level
  (huge pages included) and `WRITABLE` when writing.
- `syscalls.rs` makes `user_read`/`user_write` return `Option`,
  `write_user_string` overflow-safe, invalid socket buffers return `u64::MAX`,
  and validates the full range once. `SYS_GUI` CREATE requests, buffers and
  titles are validated, and `draw_client()` revalidates on every composite.
  `memory::translate` remains kernel/driver/DMA-only.

## FIXED (kernel GUI): idle desktop spun five ring-3 demos

The normal desktop build spawned all five ring-3 demo programs at boot. Their
A/B pair busy-spun through a 64-million-iteration delay, the GUI client presented
every 60 ms, and each `SYS_SLEEP`/IPC call printed a COM1 line, so an otherwise
idle desktop kept the scheduler busy and flooded the serial log. Since v2.82.0
the demos are dormant until `Пуск → Ring-3 демо` starts them once; A/B yield with
`SYS_SLEEP` + `SYS_PING`, the GUI client presents at 250 ms, `gui::render()` runs
at 60 Hz (TUI 30 Hz), and proof lines are sampled. QEMU now reaches `[sched] idle`.
A `ring3-demo` Cargo feature restores boot auto-start for headless proofs.

## KNOWN LIMITATION (QEMU harness): Win key injection cannot open Start reliably

QMP `input-send-event` and HMP `sendkey` deliver ordinary USB scancodes to the
kernel, but the meta/Win code (`0x5B`) and USB mouse/tablet devices were not
delivered reliably in the smoke harness, so the `Win → Start → Ring-3 демо`
gesture was not reproduced end-to-end in QEMU. The Start action itself was
verified by code review and by the `ring3-demo` feature proving the same
`user::start_demos()` path with all five tasks. On real hardware the Win key is
mapped in `xhci.rs` and Start navigation works with PS/2/USB arrows.

## FIXED (kernel GUI): the desktop needed a second host process

The old `W` hotkey in both host TUIs spawned `aios-gui` as a separate egui/eframe
process, so the framebuffer desktop and the "GUI" were two different interfaces.
`idle_loop()` now calls `gui::enter()` at boot and the window shell runs inside
`aios-kernel`; `W` only reports that one GUI is supported. EN/RU docs aligned.

## FIXED (kernel GUI): Cyrillic search and Start/modal input priority

`start_matches()` folded only ASCII bytes and `draw_field_text()` painted every
non-ASCII scalar as `?`, so Russian queries and values were wrong. Both paths
now use the shared Unicode `sort_key()` / `draw_char()` path. Extended scancodes
also bypassed the modal and crash gates: Win could open Start over a blocking
dialog. The order is now crash → modal → Start → Win. EN/RU docs aligned.

## FIXED (kernel GUI): extended keys and USB arrows did not reach apps

PS/2 `feed_key()` consumed the byte after `0xE0`/`0xE1`, and `idle_loop()` kept a
second extended-state latch, so Win/arrows worked only in narrow paths. USB HID
navigation usages were mapped to the wrong Set-1 codes. Extended make codes now
reach `gui::handle_scancode()` through the shared keyboard FIFO, xHCI maps
`0x49..=0x52` correctly, and QEMU proves App Store selection plus Calculator,
Files and Editor launches. EN/RU docs aligned.

## FIXED (kernel GUI): in-kernel programs replace most host-only notices

Calculator, Text Editor, Files viewer, Terminal, the Network alias and the App
Store launcher now run inside `aios-kernel` as `no_std` windows instead of
opening host-only notices. There is still no process launcher, WebView, audio
stack or LLM backend, so genuinely host-only entries (browser, AI Studio, voice
control) continue to explain their limits instead of faking a launch.
EN/RU docs aligned.

## FIXED (GUI): startup seeded demo processes and fake IPC traffic

`GuiRuntime::start()` spawned four real OS-thread processes (`ai_orchestrator`,
`io_handler`, `health_monitor`, `telemetry_agg`) whose `ipc_generator` body
pushed synthetic telemetry packets onto the shared `IpcBus`. The process table,
RAM graph and IPC counter therefore showed activity the user never requested.
Startup now starts only the scheduler tick and watchdog heartbeat; the process
table and IPC bus start empty, and packets/processes appear only from explicit
actions. EN/RU docs were aligned.

## FIXED (GUI): Refresh All / Suspend All were log-only stubs

The two Quick Actions buttons in the old sidebar wrote `Full refresh` /
`Suspend all processes` to the activity log without touching kernel state. They
are now real Start-menu entries: `Обновить всё` re-polls system info, processes,
blocks, hardware and network settings, and `Приостановить всё` suspends every
scheduler-tracked process. EN/RU docs were aligned.

## FIXED (GUI): stale tabbed-dashboard layout

The left tab sidebar, top bar and bottom status strip kept describing/rendering
the old dashboard even though the shell had moved on. `aios-gui` now renders a
dark desktop with a bottom taskbar (`☰ Пуск`, window buttons, system tray);
built-in functions open as separate windows and `F1`-`F9` open/focus them
instead of switching tabs. EN/RU docs were aligned.

## FIXED (tests): `aios-shell` `pwd` test raced with `cd` test

The new job-control test raised the unit-test count enough for the `cd` stateful
test to run in parallel with `bare_shell_static_adapters_match_legacy_text`.
`cd` changes the process-wide current directory, so the `pwd` assertion sometimes
compared the temporary directory with the original shell directory. Both tests
now take the shared `ENV_LOCK` used by the other environment-sensitive tests.
EN/RU docs were aligned.

## FIXED (unified console): recursive `source` panicked in `aios-shell`

The legacy dispatcher held a `RefCell<HashSet<String>>` borrow while it iterated
the lines of a sourced file. A file that sourced itself re-entered the same
branch and tried to borrow the set mutably again, panicking with
`already borrowed: BorrowMutError` before it could print
`source: <path>: recursion detected`. The adapter now marks the path, releases
the borrow and only then runs the sourced lines; a recursive call reports the
error on stderr and unwinds normally. A regression test exercises the recursive
file path. EN/RU docs were aligned.

## FIXED (unified console): `aios-shell` help banner lost its width

While migrating the bare `aios-shell` builtins to `aios-console` formatters,
the newly added `SHELL_HELP` and test-only legacy copy shortened the original
60-column ANSI box border to 16/18 columns. A byte-for-byte parity test caught
the mismatch; both literals were restored from the untouched legacy dispatcher
in `run_command_legacy`, so migrated `help`/`?` now prints exactly the original
banner. EN/RU docs were aligned.

## FIXED (unified console): kernel bare `clear` did not clear scrollback

The legacy kernel shell returned no lines for bare `clear` but never called
`shell_clear`, so the `> clear` echo stayed in the shell history; only
`console clear` cleared it. Bare `clear` now goes through
`aios-kernel/src/tui.rs::execute_kernel_adapter`, which calls `shell_clear` and
returns no lines, matching the canonical path. `run_command_legacy` keeps the old
behaviour only as a parity reference for the remaining deferred commands.

## FIXED (build): Cargo warning for binary-only `aios-shell` dependency

The root `aios-integration-tests` package declared binary-only `aios-shell` as a
dev-dependency. Cargo ignored it and printed `ignoring invalid dependency
aios-shell which is missing a lib target` on every workspace command. No
integration test imports the crate, so the unused dependency was removed.
`aios-shell` is now an explicit workspace member, so its own unit tests and
clippy remain part of workspace verification.

## FIXED (official store): duplicate manifests in local catalog scans

`collect_block_files` walked both the source root (descending into `blocks/`)
and `blocks/` itself, so the same binary under `blocks/` was emitted twice and
`store search` returned duplicate manifests for one installed block. The list is
now sorted and deduplicated by path, with a regression test for a flat
`blocks/<name>_<version>.wasm` layout.

## FIXED (unified console): `store sign` sidecar path sanitization

`HostBackend::safe_file_token` previously kept `..` from a name such as
`../evil`, so the signed sidecar was written as `.._evil_<version>.json` instead
of beside the input as `evil_<version>.json`. It now uses only the final path
component (for both `/` and `\`), rejects `.`/`..` and strips leading/trailing
dots. `store sign` and `store publish` are implemented in `aios-console` instead
of being deferred; both use the same Ed25519/bridge path as the legacy TUI, and
a loopback HTTP test pins the published JSON.

## FIXED (official store): catalog format and stateful block execution

The official store published an object `index.json` with a `blocks` array while
`aios-store::fetch_index` only accepted `Vec<ManifestInfo>`; `store search` and
`store install` therefore failed with a JSON error. The loader also expected
localized `description` objects, `wasm_hash` with a `sha256:` prefix and flat
`blocks/<name>_<version>.wasm` files, while the repository used string
descriptions, bare hashes and nested `blocks/<name>/block.wasm`. All three
mismatches are resolved by `parse_index`, `manifest_from_value` and the nested
URL/discovery paths, with legacy formats kept as fallbacks.

Interactive blocks could not be driven from the console: `wasm call` passed an
empty argument list and created a new `WasmBlock` per invocation, resetting
`ans`, variables and minesweeper boards. `block run` now stages a
`Payload::Custom` request through the shared `BlockExecutor`; repeated calls
reuse one instance, and the TUI injects the orchestrator's executor so state is
not duplicated across front-ends. No known issue remains in this path; the
older `wasm call` command is unchanged and is still stateless by design.

## OPEN (unified console): conflicting command semantics in legacy dispatchers

Found while designing `aios-console`; the new registry fixes them at the
language level, but the old front-ends are still in use until their backends are
switched over.

| Issue | Legacy location | New canonical behaviour |
|-------|-----------------|-------------------------|
| `spawn` has three meanings and argument orders | `aios-watchdog/src/safe_mode.rs:66-78`, `aios/src/tui/mod.rs:1234-1244`, `:1433-1450` | `process spawn`, `block load`, `cluster spawn` (deferred) |
| `load` creates a synthetic `block_{name}_{version}` in safe mode but loads real wasm in the host TUI | `safe_mode.rs:79-83`, `aios/src/tui/mod.rs:1118-1160` | `block mock` versus `block load` |
| `restart` means orchestrator restart, hardware refresh, or does not exist | `safe_mode.rs:200-222`, `aios/src/tui/mod.rs:1355-1359` | `wd reset`, `hw rescan`, `block rollback` |
| `status`/`info` mix runtime status, hardware inventory and kernel telemetry | `safe_mode.rs:91`, `aios-kernel/src/tui.rs:202-214` | `status`, `sys info`, `kernel info` |
| Kernel `clear` cleared output but left the `> clear` echo in scrollback (fixed on the bare path) | `aios-kernel/src/tui.rs` (`run_command_legacy`, parity only) | `OutputControl::Clear`; bare `clear` now calls `shell_clear` through the adapter |
| Whole command lines are lowercased, corrupting URLs, file names and keys | `aios-tui/src/main.rs:393`, `aios/src/tui/mod.rs:1173` | Parser lowercases only the command head |
| Invalid `kill` PID becomes `0` in one shell but a usage error in another | `safe_mode.rs:59-65`, `aios/src/tui/mod.rs:1223-1233` | `process kill <pid>` with a single usage error |
| `net reset` exists in the block but is unreachable from the host TUI | `aios-net-config/src/block.rs:63,79-82` | `net reset` is a registered subcommand |
| Global hotkeys `g`/`l` shadow AI-console actions | `aios/src/tui/mod.rs:1669-1672`, `:1633-1639` | Text console has no global hotkeys |
| Bare legacy kernel commands are case-sensitive (`HELP`, `Clear` fail); the `console` prefix is not | `aios-kernel/src/tui.rs:184-192`, `aios-console/src/frontend.rs` | Shared `console_prefix`; canonical registry lookup is case-insensitive |

A known limitation of the new backend: `HostBackend` implements only the
subcommands listed in `src/host.rs`. Earlier gaps such as `net validate`,
`store verify`, `vfs readat` and `wifi status` now have real adapters, as do
`block swap|rollback` and `update history|pending|recover` (the real
`PersistedLiveUpdateEngine` journal), the `wd`/`bridge`/`auth` commands and
`fm jobs|cancel` (host adapters injected through the `control.rs` seams).
`fm jobs|cancel` is real wherever `aios-tui` injects its live
`FileManagerControl`; a bare `HostBackend` without the seam still returns
`unavailable`. `jobs|fg|bg` are real wherever a live `JobControl` is injected:
`aios-shell` shares its `JobTable` with the bare builtins, so canonical console
commands list the same background processes and resume the requested id with a
real `SIGCONT`. `state extract|restore` is real over the shared WASM executor: it
uses the live linear memory of an executed block, so a snapshot only exists after
`block run <block>` and a restore only after an extract in the same session.
At that time the remaining valid registry entries `acl grant|revoke`, `ping`
and host `net recheck` still returned `ERR unavailable` because no real host
library API existed for them. `aios-console/src/unavailable.rs` reported a
concrete cause for each: no path-scoped ACL API, no ICMP/reachability API or
raw-socket privilege, and no host equivalent of the kernel-only `recheck()`.
The kernel side became real first (`KernelBackend` calls
`crate::net::recheck()`); v2.84.0 added the host side through
`NetManager::recheck()`. `acl` and `ping` are now real too, without aliasing:
`aios-vfs::security::PathAcl` enforces `vfs:read` / `vfs:write` after
canonicalization, and `aios-net::icmp` performs real ICMPv4 echo requests.
A path ACL with no rule for a right leaves that right open, so adding a rule
changes behaviour only for that right; a missing ICMP privilege is reported as
a backend error instead of a fake success. Only `jobs|fg|bg` and `fm` still
report `unavailable` when their control seams are not injected.

The dependency cycle for watchdog/bridge/auth/file-manager/job-control commands is
resolved: `aios-console` defines control traits; the `aios` binary injects
watchdog/bridge/auth implementations over its own handles, `aios-tui` injects a
live `FileManagerControl` over its file manager and `aios-shell` injects its
`JobTable` as `JobControl`. Commands still report `unavailable` when no adapter is
injected (for example in standalone tests). `bridge stop` sends a
graceful shutdown signal instead of dropping active connections. `block swap`
records a swap and a rollback entry but does not replace live block code: the
old state is recorded as empty because the registry does not expose live block
instances.

The `aios` shell now routes a first batch of bare commands through exact-output
adapters: `help`/`?`, `ps`, `blocks`, valid `kill`, `logs`, `status`, `restart`,
`store list`, the fixed usage lines for `kill`/`spawn`/`store`/`net` (including
missing `store search`/`store install` arguments) and the unknown-command
fallback are produced by `aios-console` formatters and `HostBackend` data
adapters, and `shell_execute` falls back to `shell_execute_legacy` for everything
else. Bare `clear`/`cls` go through `console_execute` and emit no lines with only
`OutputControl::Clear`, so the shell buffer is cleared exactly as before; the
inputs are also recorded in unified console history. Bare `restart` keeps its
hardware re-probe in the frontend and its fixed output/log lines in
`aios-console`; it is distinct from canonical `wd reset` and safe-mode `recover`.
Bare `cluster` commands now call the host-only
`aios_console::legacy_host::aios_cluster_text` adapter over the same
`DistributedScheduler` handle, so the formatter and all subcommands live in
`aios-console` without affecting its `no_std` kernel build. Bare `spawn <path>`
calls `HostBackend::aios_spawn_path` over the shared block registry and returns
the legacy log lines to the TUI log sink without printing shell output. Valid
`store search`/`store install` share `legacy.rs` start-line formatters with the
existing async `store_spawn` seam, and `net get`/`net set` share `AiosNetResult`
formatters with the frontend IPC router. All bare shell commands now go through
exact-output adapters; `shell_execute_legacy` is kept only as the parity
reference used by tests.
`aios-shell` exposes the new backend
through the `console <...>` prefix, while
`aios-tui` also routes bare `ps`/`processes`/`list`, `blocks`/`ls`,
`status`/`info`, `exit`/`quit`/`q`, `help`/`?`, `logs`/`log`, `kill`, `spawn`,
`load`, `unload`, `restart` and `recover` plus the unknown-command fallback
through exact-output adapters; the unknown line is produced by
`legacy::unknown_text` from the verbatim input, so no bare shell command executes
`SafeModeShell` any more. The `aios` shell's usage and empty `ps` lines still
differ from the canonical host wording. Bare `exit`/`quit`/`q` keep the legacy shutdown flag (they print but do
not close the TUI); only `console exit` breaks the event loop. Exact legacy
`SafeModeShell` output is pinned in `aios-watchdog/src/safe_mode.rs` for all
branches, and the migrated aliases match it byte-for-byte. The standalone TUI
shares its `Scheduler` and `BlockRegistry` as `Arc<Mutex<...>>` with
`HostBackend`, and the safe-mode event log is shared as `Arc<Mutex<Vec<String>>>`
between `SafeModeShell` and `HostBackend`, so `logs`/`log` sees the same events as
the legacy shell, including events appended by the mutation adapters. Bare
`restart`/`recover` share the bounded restart counter with canonical `wd reset`
through `HostBackend`, so status and health observe the same count; the adapter
records the legacy restart event on success and keeps the exact limit failure
without a `Failed:` prefix. `console ps`
and `console block list` observe the same runtime as safe-mode commands while
legacy output stays unchanged. `KernelBackend` has
the same limitation: only the commands backed by real kernel APIs are
implemented. The bare kernel shell command set is now adapter-backed too, and
bare `clear` clears the shell history; `run_command_legacy` keeps the old clear
behaviour only as a parity reference for deferred commands. `tabs`, `gui`, `tui`,
`udp`, `http` and `socktest` remain on the legacy path; canonical `console info`
remains ambiguous, although legacy `info` aliases are adapter-backed in
`aios-tui` and the kernel shell.

## FIXED (unified console): `wd reset` no longer fakes a restart

Previously `wd reset` incremented the session restart counter even with no
watchdog adapter, so `restart`/`recover` had no real effect behind the reported
success. `WatchdogControl` now has a `reset` operation; the `aios` adapter calls
`Watchdog::reset` on the shared watchdog and keeps an attached monitoring runner
alive, while `HostBackend` counts the restart only after that call succeeds.
Without an adapter `wd reset` now reports `ERR unavailable` instead of success.
EN/RU docs were aligned.

## FIXED (unified console): Windows paths lost backslashes in arguments

- Symptom: `source C:\Users\script.txt` and `block load C:\blocks\mod.wasm`
  resolved to paths without separators because the tokenizer treated every
  backslash as an escape character.
- Fix: `aios-console/src/parser.rs` now escapes only `"`, `'`, `\`, `#` and
  whitespace; other backslashes stay literal. A contract test covers quoted and
  unquoted Windows paths together with escaped quotes.

## FIXED (unified console): legacy bare names had no canonical target

- Symptom: `processes`, `ver`, `cls`, bare `log` and bare `wifi` came from the
  old shells but did not resolve in the registry; a plain prefix alias for
  `log`/`wifi` would also have captured `log clear` and `wifi scan`.
- Fix: the registry gained direct aliases for `processes`, `ver` and `cls` plus
  `AliasTarget::CanonicalBare`, which supplies a default subcommand only when
  no arguments were typed. Parity tests now cover all five legacy surfaces.
- A related fix: `allow_bare_args` is now honoured when a grouped command is
  typed without arguments. `faults` and bare `exec` resolve instead of returning
  `MissingSubcommand`.

## FIXED (v2.79.0, M5.2): `.auth` used the PE certificate type

- Symptom: `authenticated_variable` wrote `WIN_CERT_TYPE_PKCS_SIGNED_DATA`
  (0x0002) into `WIN_CERTIFICATE.wCertificateType`. That value is correct for
  PE/COFF Authenticode, but EDK2's `VerifyTimeBasedPayload` requires
  `WIN_CERT_TYPE_EFI_GUID` (0x0ef1) when `CertType` carries
  `EFI_CERT_TYPE_PKCS7_GUID`, and rejected PK enrollment with
  `EFI_SECURITY_VIOLATION`. KEK and db appeared to succeed only because OVMF was
  in Setup Mode and skipped signature verification for them.
- Fix: descriptor serialization moved into `authentication_descriptor`, which
  writes 0x0ef1; the regression test
  `auth_descriptor_uses_efi_guid_certificate_type` pins the layout.
- Verified: a temporary UEFI test app outside the repository passed the
  generated `PK.auth`/`KEK.auth`/`DB.auth` to a real OVMF `SetVariable`; all
  three returned `OK`. The resulting NVRAM holds PK/KEK/db (857/865/879 bytes,
  attr `0x27`), and the signed image boots to the kernel with that NVRAM while
  unsigned/tampered images are still rejected with `Access Denied`.

## FIXED (v2.79.0, M5.2): DER parser returned an absolute offset

- Symptom: `parse_der_at` in `aios-sbctl` returned the absolute `content_end`
  instead of the number of consumed bytes. A SEQUENCE with several children was
  therefore parsed from the wrong offset, which corrupted the Authenticode
  `SpcIndirectDataContent` construction.
- Fix: the helper now returns the consumed length, and the regression test
  `parses_sequence_with_multiple_children` pins the behaviour.

## FIXED (v2.79.0, M5.2): generated `.auth` payloads were not edk2-compatible

- Symptom: the first enrollment payloads had `dwLength = 8 + sig` (missing the
  16-byte PKCS#7 GUID), were signed over the descriptor plus data instead of
  edk2's `(VariableName, VendorGuid, Attributes, TimeStamp, Payload)`, had a
  14-byte `EFI_TIME`, and carried a bare DER certificate instead of an
  `EFI_SIGNATURE_LIST`. The installed OpenSSL also rejected `cms -detach`.
- Fix: `authenticated_variable` now emits a 16-byte GMT timestamp, a
  `WIN_CERTIFICATE` with `EFI_CERT_TYPE_PKCS7_GUID` and `dwLength = 24 + sig`,
  and a detached CMS signature over the exact edk2 serialization; the payload
  is wrapped in `EFI_SIGNATURE_LIST` with `EFI_CERT_X509_GUID`. Three unit tests
  cover the serialization, timestamp and signature-list layout; all three files
  pass an independent `openssl cms -verify` check.
- Note: `virt-fw-vars` cannot import `.auth` files as certificate input, so the
  initial QEMU NVRAM was enrolled from the DER certificates. After the
  `wCertificateType` fix (see the entry above) the files were additionally
  accepted through a real OVMF `SetVariable` call.

## KNOWN LIMITATION (v2.79.0, M5.2): no real-hardware Secure Boot acceptance

- Signed images are accepted by OVMF and unsigned/tampered ones are rejected,
  but the available laptop is a 2008 AMI Legacy-BIOS machine (Core 2 Duo T5750)
  with no UEFI/CSM/Secure Boot setup, and there is no USB↔COM adapter. The
  physical stick still holds the Legacy-BIOS-only v2.79.0 follow-up image and
  was not rewritten during M5.2.

## FIXED (v2.79.0): TUI showed v2.57.0 and .conf offered ignored knobs

- Symptom: the About tab, status bar, `ver` command and GUI About window reported
  `AIOS kernel v2.57.0` although the release was v2.79.0; `system.version =
  0.1.0` in `system.conf` even overrode the boot banner. `scheduler.tick_hz` and
  `memory.heap_min_kib` looked tunable but only logged a mismatch —
  `interrupts::TIMER_HZ` and `heap::HEAP_SIZE` are compile-time constants.
- Fix: `tui::VERSION` and the boot banner now use `env!("CARGO_PKG_VERSION")` from
  `aios-kernel/Cargo.toml` (bumped to 2.79.0). The three stale keys were removed
  from the stock config and the `aios-config` sample/tests; the serial log prints
  the effective timer/heap once as compile-time facts, and generic parsing stays
  for keys the kernel really honours (`blocks.<name>.fuel`, `net.dhcp`).
- Cross-reference: this v2.79 fix was historical. The post-v2.84.0 audit
  centralized every user-visible version string in `version.rs` and replaced
  generic parsing with `KeyPolicy` for every shipped key (see the post-audit
  FIXED entries at the top).
- Deployed: after a separate explicit confirmation the physical stick now boots
  the v2.79.0 follow-up image `aios-kernel-usb-limine-v279-followup.img`
  (`600E2D2B…F2756`); full read-back SHA-256 and the kernel at LBA 32 were
  verified on the disk.

## FIXED (v2.79.0): after 1000 Hz the pointer lagged even more

- Symptom: with the v2.78.2/v2.78.3 1000 Hz image on the stick the pointer felt
  worse than before, even though uptime was now correct.
- Root cause: the real-time render gates were left at GUI 100 Hz / TUI 20 Hz, so
  the tenfold tick increase only added interrupt work. Worse, the runaway gate
  tripped after 60 consecutive edge-pushing packets — ~60 ms at 1000 Hz instead
  of ~0.6 s at 100 Hz — suppressing valid pointer input almost immediately on
  the laptop with a known pointer-storm history.
- Fix: the gate now measures one second with ticks (`RUNAWAY_TICKS = TIMER_HZ`);
  GUI renders at 250 Hz and TUI at 100 Hz, sensors stay at 20 Hz, and mouse
  reports still repaint immediately. Verified by build/test/clippy/fmt, a
  Limine bare-metal build and two clean 20 s QEMU runs (no panics).
- Deployment caveat: the stick was first rewritten with
  `aios-kernel-usb-limine-1000hz-render.img` (`0B2A3E8F…0286`), which has since
  been superseded on the stick by the v2.79.0 follow-up image
  `aios-kernel-usb-limine-v279-followup.img` (`600E2D2B…F2756`). Full read-back
  SHA-256, MBR `EB 3C 90 LIMIT` / `55 AA`, ELF at LBA 32, the ISO directory
  record and the kernel SHA-256 were verified for the current image. As before,
  the patched hybrid image is Legacy-BIOS-only and the boot partition is patched
  at LBA 32.

## DIAGNOSED (v2.78.2): the old build felt faster because its timer ran too fast

- Symptom: after flashing the v2.78.0 kernel the pointer felt slower, as if the
  frame rate had dropped. Comparison of the preserved 06.10.2026 image with the
  new one in identical 20 s QEMU runs showed `bus_hz=73,922,492` /
  `init_count=739,224` for the old kernel versus `bus_hz≈1,005,733,407` /
  `init_count≈10,057,334` for the new one, and uptime `tick 105s` versus
  `tick 14s`.
- Root cause: the old image predates the v2.68.3 fix in `b995771` (PIT
  rate-generator reload, reload-aware `pit_elapsed`, corrected LAPIC
  calibration). Its timer overflowed the intended 100 Hz rate by ~5-7x, so the
  idle-loop `hlt` wake-up, the one-tick GUI gate, the 25-tick scheduler divider
  and the 20-tick demo sleeps all ran faster in wall time. No rendering code
  got slower; the artificial speed-up was removed.
- Mitigation: `TIMER_HZ` is 1000 and every cadence derives from it, so input is
  polled ~10x more often while uptime, switch period, watchdog and socket
  timers keep their real-time values. The render gates are now GUI 100 Hz,
  TUI 20 Hz, sensors 20 Hz; mouse reports render immediately. Verified in QEMU
  with `periodic 1000 Hz tick armed` and no panics.
- After explicit confirmation the physical USB stick was reflashed with the
  1000 Hz image (v2.78.3): full read-back SHA-256 matched, MBR is
  `EB 3C 90 LIMIT` / `55 AA` and the kernel ELF (`7F 45 4C 46`) sits at LBA 32.
  Note for the verification tooling: `ReadFile` on a raw physical disk requires
  a sector-aligned 512-byte buffer; a 16-byte read fails with error 87, which
  produced a false `kernel magic: 00 00 00 00` in the earlier flash log. The same
  constraint makes the flash helper's 4-byte ELF-magic read fail with error 87
  even after a good write: trust the full-image SHA-256 and verify the kernels
  with sector-aligned reads (see `boot/out/verify-flash-dual-optimized.log`).

## RETIRED (v2.77.0): Linux Live USB path removed

- The Linux initramfs/hybrid-ISO path (`live/` with `build.sh`, `init.rs`,
  `sfs-up.sh`, `aios-install`, `grub.cfg`, etc., and `scripts/build-live-iso.*`,
  `scripts/fix-wsl2.ps1`, `scripts/_*.ps1`) was intentionally removed. Older
  sections below that mention `live/build.sh`, `live/sfs-up.sh`,
  `live/aios-install` or `AIOS-LIVE` describe historical bugs of that retired
  path and are kept unchanged for the record.
- Current bare-metal deployment: the native UEFI-only GPT/ESP image built by
  `aios-image` and written with `aios-install`. No Linux ISO, GRUB or initramfs
  is involved. See the Native UEFI Boot Chain section in
  `docs/ARCHITECTURE.md`.

## FIXED (v2.81.0): the physical stick booted the old GUI

- **Symptom:** booting the Kingston stick still showed the pre-v2.81.0 kernel
  screen even though the new native desktop was in the sources and had passed a
  UEFI QEMU smoke test.
- **Cause:** the last physical flash was from 2026-11-23 15:04, before the
  desktop commits (`82c0296`, `524216b`, `3162afb`). A fresh kernel had never
  been written to the stick.
- **Fix:** built `aios-kernel --features limine`, patched the new ELF into ISO
  LBA 32 of the known-good hybrid image, updated the `AIOS_KER.;1` record and
  verified the result in Legacy BIOS QEMU. After explicit confirmation the
  stick was reflashed; full read-back SHA-256, MBR signature and ELF magic were
  checked. See CHANGELOG v2.81.0 "Physical deployment" and
  `boot/out/flash-native-desktop-disk3.log`.
- The physical image now carries both kernels: the new desktop at ISO sector 32
  and v2.79 at ISO sector 600, selected by a two-entry Limine menu with a 3 s
  timeout. Both entries were booted in QEMU Legacy BIOS and read back from the
  reflashed stick (`boot/out/verify-dual-disk3.log`).
- **Status:** closed. The remaining Legacy-BIOS-only limitation of the patched
  hybrid image is unchanged and documented below.

## LIMITS (v2.78.1): the reflashed stick is Legacy-BIOS-only

- The v2.78.1 stick carries the new kernel in the boot partition of the old
  hybrid image (ISO LBA 32), which overwrites `LIMINE_U.BIN` / `BOOTX64.EFI`.
  It boots on the target 2008 Legacy-BIOS laptop, but not on UEFI firmware.
- Appending the kernel past the ISO volume instead is not viable with the
  current `limine.conf`: `kernel_path: boot():/boot/aios-kernel` restricts the
  search to the partition holding the config file, so Limine cannot find a
  kernel outside that partition (confirmed in QEMU). Restoring the full
  hybrid image needs the external Limine binaries and `xorriso` either way.
- The dual-kernel image keeps this layout: the second ELF is placed at ISO
  sector 600 inside the old, already-overwritten `LIMINE_U.BIN` span, so UEFI
  boot stays unavailable. A clean hybrid rebuild is still required to restore
  both BIOS and UEFI booting with the two-entry menu. Since v2.84.0
  `aios-kernel-run` can emit that menu from source, but no fresh image was
  built here (`xorriso.exe` and Limine binaries are missing) and the stick is
  unchanged.

## FIXED (v2.84.0 post-audit): raw flashing no longer depends on a ready Windows USB device

- `scripts/flash-usb.ps1` now locks and dismounts volumes with
  `FSCTL_LOCK_VOLUME` / `FSCTL_DISMOUNT_VOLUME`, opens `\\.\PhysicalDriveN` with
  `FileMode.Open` + `FileShare.ReadWrite`, writes 512-byte sector-aligned padded
  blocks and calls `Flush($true)`.
- Recovery is bounded: `Update-Disk` and `pnputil /rescan-disks` respect
  `AIOS_FLASH_RECOVERY_TIMEOUT` (default 30 s), and readiness waits no longer
  hang on `ERROR_NOT_READY`. Full-image SHA-256 read-back and the MBR `55 AA`
  marker are verified; an elevated relaunch writes a single log replayed by the
  parent.
- **Status:** the host-side limitation is closed. The earlier
  `UnauthorizedAccessException` / `ERROR_NOT_READY` workaround via
  `Disable-PnpDevice` + `Enable-PnpDevice` on the active `USBSTOR` instance is
  historical (see the v2.84.0 deployment entries).
- **Still open (physical stick):** this fix does not reflash the current stick
  or restore UEFI boot. It remains Legacy-BIOS-only until a clean hybrid image
  (built with `xorriso` + Limine and a real fallback ELF) is written.

## FIXED (v2.78.0): the Limine/legacy BIOS kernel could not be rebuilt from source

- **Symptom:** the working Legacy image on the laptop was dated 2026-10-06,
  while a fresh `cargo run --release` in `aios-kernel-run` produced a kernel
  that no longer booted through Limine. Commit `6f03a1a` had converted
  `aios-kernel` to the UEFI-only `aios-boot` hand-off, so the Limine path
  existed only in the old binary, not in the source tree.
- **Cause:** the two boot paths were mutually exclusive: the crate had a single
  `_start(bootinfo: *const BootInfo)` entry point and no Limine requests or
  `.requests*` linker sections in the current sources.
- **Fix:** a Cargo feature `limine` (`default = []`) selects the Limine path.
  The `limine` build adds the request statics and a no-argument `_start`, keeps
  the `.requests*` sections in `linker.ld`, and translates Limine responses into
  `BootInfo` (HHDM, RSDP, first framebuffer with its address converted back to
  physical, usable memory regions). The default build keeps the `aios-boot`
  entry point; both paths share `kmain`. `aios-kernel-run` enables the feature.
- **Status:** closed in v2.78.0. Both feature configurations build and pass
  clippy with `-D warnings`; QEMU legacy BIOS on a patched image copy reaches
  the scheduler, IPC and socket ticks with a valid framebuffer and no panic.
  The full ISO/USB rebuild is still blocked by missing external tools
  (`iso/limine/limine-binary`, `xorriso.exe`; see CHANGELOG v2.78.0), and the
  physical stick still carries the old 2026-10-06 image. On the Limine path
  `modules` and `kernel_phys/virt/size` are zero — `config::init()` accepts
  zero modules, so configuration is empty but boot is unaffected.
- v2.84.0 cross-reference: `aios-kernel-run` now stages both ELFs, writes a
  clean two-entry Limine menu and checks ISO/USB markers, but `xorriso.exe` and
  Limine binaries are still absent here, so no fresh ISO/IMG was built and the
  stick's state is unchanged.

## FIXED (v2.76.1): `aios-install` could not write to a physical disk on Windows

- **Symptom:** an elevated `aios-install --device \\.\PhysicalDriveN --write
  --yes` failed before the first chunk with
  `\\.\PhysicalDriveN: Неверная функция. (os error 1)`, and `--list` showed no
  disks.
- **Cause:** two Windows-specific issues. `SeekFrom::End(0)` is invalid on raw
  block devices, so the target-size probe failed; and `std::fs::OpenOptions`
  opened the disk with a sharing mode Windows rejects for raw writes.
- **Fix:** the size now comes from `IOCTL_DISK_GET_LENGTH_INFO`; physical targets
  are opened with `CreateFileW(GENERIC_READ|GENERIC_WRITE,
  FILE_SHARE_READ|FILE_SHARE_WRITE, OPEN_EXISTING, 0)`, written through a
  sector-aligned buffer and not flushed. Error messages now include the step
  and byte offset.
- **Status:** closed in v2.76.1. Verified on a Kingston DataTraveler 3.0 USB
  (disk 3): 321 MiB written and read back with CRC32 `466BA1BB`; Windows reports
  one 320 MiB ESP partition at offset 1 MiB.

## LIMITS (v2.76.0): `flash-usb.ps1` is not a validator for the native UEFI image

- **Symptom:** `scripts/flash-usb.ps1` writes any image to a physical disk and
  only checks SHA-256 plus the `55 AA` MBR marker afterwards. A truncated or
  non-AIOS GPT image passes the marker check and leaves an unbootable disk.
- **Cause:** the script targets the hybrid Limine ISO rather than the native
  UEFI-only GPT/ESP layout: it does not parse GPT/ESP. Since v2.84.0 it does
  verify the full image with a SHA-256 read-back (and locks/dismounts volumes),
  but that still is not GPT/ESP validation.
- **Workaround:** use `boot/aios-install` for the native image. It validates the
  GPT/ESP layout before writing, reads every chunk back and re-verifies the
  target prefix. Writing is opt-in (`--write --yes`), and a target larger than
  the image is allowed.
- **Status:** open as a limitation of the legacy script; it is not used by the
  native boot chain. Unmount the target volumes first — `std` has no volume-lock
  API, so `aios-install` cannot do that for you. On virtualised hosts `--list`
  may show no physical disks; use a file-backed target there.

## FIXED (v2.75.0): a retired slot could not be used as a rollback target

- **Symptom:** after a successful `update`, corrupting the new active payload
  left the loader with no bootable slot, even though the manifest still named
  `previous_slot` and that slot's payload files were intact.
- **Cause:** `UpdatePlan::retired_header()` wrote `sequence - 1` for the old
  slot. `SlotHeader::matches` compares the header against the *selected*
  manifest (new sequence and CRC), so the retired header failed validation and
  the fallback path rejected the slot before reading its payloads.
- **Fix:** the retired header now carries the new manifest's sequence and CRC;
  the commit-protocol docs and two regression tests describe and cover the
  fallback after both `update` and `rollback`. QEMU/OVMF confirms a tampered
  slot-1 payload boots slot 0 at the new sequence.
- **Status:** closed in v2.75.0; there is no workaround needed for current
  images, but an image built by v2.74.0 should be regenerated so its retired
  header is verifiable.

## FIXED (v2.74.0): `aios-image` could not find `MANIFEST.A` in the store

- **Symptom:** `verify_store` failed with "the store has no manifest.a entry"
  even though the file had just been written by `write_store`.
- **Cause:** the FAT32 directory lookup compared only the 8.3 base name, so the
  expected name `MANIFEST.A` was reduced to `MANIFEST` and never matched the
  on-disk entry (base `MANIFEST`, extension `A`).
- **Fix:** `directory_entry` now rebuilds the full 8.3 name (`base.extension`,
  with the extension omitted when empty) and compares that against the expected
  name. Covered by the `aios-image` store verification run in QEMU/OVMF.

## LIMITS (v2.73.0): EasyLang Core is a small language with a boot-time runtime

- **Status:** by design for M3.3, not a defect.
- **Language scope:** no user-defined functions, arrays, pointers, structs or
  string values - `log` takes a literal only, and a program is a flat list of
  statements with at most 16 function-scoped variables (no shadowing; a name
  must be declared before it is used). Values are `i32` only (no
  `i64`/floats). Comparisons and the logical operators yield `0`/`1`;
  `and`/`or` evaluate both operands (no short-circuit); `/` and `%` trap on a
  zero divisor and `i32::MIN / -1` traps with `IntegerOverflow`, while `+`,
  `-` and `*` wrap.
- **Packaging:** every `*.easy` becomes `blocks/<stem>.wasm`, so two sources
  with the same stem in one directory collide and the later file wins. All
  strings of one program share one 64 KiB page and one data segment; a program
  whose logged text exceeds that is rejected at compile time.
- **Runtime:** blocks still run once at boot (see LIMITS v2.72.0), so an
  EasyLang program cannot be scheduled, suspended or restarted; the only time
  limit is its fuel budget. There is no `sleep`, no I/O other than `log`, and
  no access to configuration values.

## LIMITS (v2.72.0): blocks run once at boot, not as scheduled processes

- **Status:** by design for M3.2, not a defect. `blocks::init()` executes every
  `MODULE_BLOCK` once, as boot step 6 in `_start`, before the GDT/IDT and the
  scheduler come up.
- **Consequences:** a block cannot be preempted or suspended, so its only time
  limit is the fuel budget; it cannot block on I/O, wait for another block or be
  restarted later; its linear memory is a transient `Vec<u8>` freed when
  `blocks::init()` returns, so state does not survive between blocks; and the
  kernel heap must hold the largest block memory (up to 1 MiB) on top of its
  own allocations. A block that needs to run while the system is up waits for
  the scheduler integration.
- **Mitigation:** every block is validated before it runs and a trap, an
  out-of-fuel stop or a rejected rights check is logged and counted, never
  allowed to stop the kernel.

## LIMITS (v2.71.0): the `aios-wasmhost` subset is deliberately small

- **Status:** by design, not a defect. The kernel sandbox does not implement
  full WebAssembly.
- **Scope:** `i64`/`f32`/`f64` values, tables, globals, `call_indirect`, bulk
  memory, threads, reference types, WASI and JIT compilation are rejected at
  parse time; each block gets one `i32` linear memory of at most 16 pages
  (1 MiB), 16 imports, 64 functions, 16 exports, 16 data segments and 64 KiB of
  value/locals state; one run has a fuel budget (`DEFAULT_FUEL` = 100_000,
  configurable per block), 16 nested calls and a 96-slot value stack.
- **Consequence:** a block that needs more must be split, and a module built by
  a full `wasm32` toolchain usually has to be reduced to the subset (no
  `memory.copy`/`memory.fill`, no globals). EasyLang → WASM (M3.3) targets
  exactly this subset.
- **Validation is structural, not typed:** the value stack is not type-checked
  ahead of time, so a malformed body that passes validation can still stop with
  `Trap::Underflow`/`Trap::BadInstruction` instead of being rejected at load.

## RESOLVED (v2.69.0): `{:08x}` page fault - odd kernel stack top

- **Status:** RESOLVED in v2.69.0.
- **Symptom:** after the ring-3 tasks started, one `kprintln!` call
  (`[serial] [net] dhcp discover xid={:08x}`) ended in
  `PAGE FAULT: addr=0xffffffff80127000 ip=0xffffffff800445c5 err=0x0` and the
  kernel stopped. Everything printed with `{}` kept working.
- **Cause:** the idle task ran on `IDLE_STACK`, a `[u8; 32 KiB]` static at
  `0xffffffff800c2ae7`. A byte array has alignment 1, so its top
  (`base + 32 KiB`) was the odd address `0xffffffff800caae7`. `core::fmt`
  stores the `Arguments` array at `rsp + 0x10` and encodes
  `Arguments::from_str` in the low bit of that pointer (`args & 1`). With an
  odd array address `as_str()` returned `Some(str { ptr: template,
  len: args >> 1 })` - a ~2^62-byte string over the format template - so the
  serial writer read forward through `.rodata`/`.data` until the first
  unmapped page after the kernel image (`0xffffffff80127000`).
- **Fix:** every kernel stack top is rounded down to 16 bytes by
  `sched::stack_top()` (idle stack, worker stack, double-fault IST) and
  `spawn_kernel`/`spawn_user` assert `stack_top.is_multiple_of(16)`.

## OPEN (v2.68.7): Live ISO stalls on real hardware during PCIe hotplug init

- **Status:** OPEN - a workaround is shipped, the root cause is not confirmed on
  the affected machine yet.
- **Symptom:** booting the Live ISO on the physical machine stops right after
  `pcieport 0000:00:07.0: pciehp: Slot #0 AttnBtn- PwrCtrl- MRL- ... LLActRep-`
  (~0.61 s). Neither `Run /init as init process` nor any `AIOS:` line appears.
  The very same ISO boots to the desktop in QEMU.
- **Cause (suspected):** kernel 6.18.62-0-lts blocks while probing native PCIe
  hotplug on that firmware. Ruled out: image/flash corruption (initramfs
  gzip/cpio intact, `/init` and busybox are static ELF, `modprobe` loads
  `.ko.gz` modules, QEMU boot reaches the TUI/GUI).
- **Workaround:** boot the "AIOS Live (recommended)" entry (`pcie_ports=compat`,
  native `pciehp` disabled) or "safe" (`nomodeset pci=noacpi`).
- **Diagnostics:** "verbose, NO PCIe workaround" reproduces the stall;
  "diagnose: initcall_debug" makes the kernel print every initcall, so the last
  line before the stall names the function; "rescue shell" (`rdinit=/rescue.sh`)
  shows whether `/init` is reachable at all.

## RESOLVED (v2.68.7): blank console after a failed Xorg, late USB stick missed

- **Status:** RESOLVED in v2.68.7.
- **Symptom:** on machines where `Xorg` cannot start the console stayed on the
  empty VT7 instead of showing the TUI; on slow USB enumeration the stick was
  not found and the system fell back to TUI-only mode.
- **Fix:** `live/sfs-up.sh` switches back to VT1 when no X socket appears, polls
  block devices for 15 s and retries the squashfs scan five times.

## RESOLVED (v2.68.6): Live ISO CI build failed (missing ALSA headers, broken static/dynamic split)

- **Status:** RESOLVED in v2.68.6.
- **Symptom:** GitHub Actions workflow `Live ISO` (run 41573844056, `f341d08`)
  failed during the `aios-gui` build with `alsa-sys` pkg-config errors
  (`alsa.pc` not found). Earlier iterations also failed with
  `cp: can't stat '/tmp/target-dyn/release/aios'` / a missing
  `aios-static-bin` because the script rebuilt `aios` in a different target dir
  and never produced the initramfs-static binary.
- **Root cause:** `live/build.sh` did not install `alsa-lib-dev` (required by
  `cpal`/`alsa-sys`), piped `cargo build` through `tail` (hiding the real error
  and obscuring failure context), overwrote the dynamic `aios` with a static
  rebuild in `/tmp/target` without copying a separate `aios-static-bin`, and
  relied on a pinned Alpine minirootfs path that could resolve to an empty name.
- **Fix:** installed `alsa-lib-dev`, removed `| tail` masking, built dynamic
  `aios`/`aios-gui`/`aios-shell` in `/tmp/target-dyn` and a static `aios` in
  `/tmp/target` copied as `aios-static-bin`, and made the minirootfs lookup use
  `${ALPINE_BRANCH:-latest-stable}` with a hard failure on empty resolution.
  `scripts/build-live-iso.sh` now drops `-it` when no TTY is present.
- **Verification:** commit pushed to `main` triggers `.github/workflows/live-iso.yml`;
  the successful run uploads the `aios-live-iso` artifact.



- **Status:** RESOLVED in v2.68.4.
- **Symptom:** the TUI status bar and the GUI System window showed a CPU
  temperature that did not match the machine — on QEMU-like platforms a
  45..92 °C sawtooth labelled plainly as `temp`, and after a transient MSR
  failure the value could jump to `TjMax` (≈100 °C) or 0 °C.
- **Root cause:** the synthetic fallback carried no UI marker, and
  `real_temp()` mapped a failed `0x19C` read to `delta = 0` (so the reading
  became TjMax) without validating the status word. A missing or invalid
  `0x1A2` also threw away a working sensor.
- **Fix:** `thermal` tags synthetic values (`~` in the status bar, `sim=1`,
  `temp …c~ (simulated)`), assumes 100 °C TjMax when 0x1A2 is unusable,
  treats the invalid-readout bit (31) or an implausible delta as "no reading"
  (falling back to the labelled wave), keeps the synthetic wave at 45..60 °C
  so it never trips the 90 °C gate, and lets `critical()` honour real DTS
  readings only.
- **Verification:** kernel build + clippy clean. On a QEMU boot expect
  `[thermal] no usable dts, simulated temp 45..60 (90C gate applies to real
  readings only)` and `T=…c~` in the TUI; on real DTS hardware
  `[thermal] dts tjmax=100 temp=… (msr 0x1a2/0x19c)` with no `~`.

## RESOLVED (v2.68.3): uptime ran fast — square-wave PIT and reload-straddling deltas

- **Status:** RESOLVED in v2.68.3.
- **Symptom:** the GUI clock, the TUI `uptime` line and the `[tick] Ns` serial
  stream counted seconds faster than wall time (roughly 2–5x depending on the
  run), and `delay_ms`-based probes finished early.
- **Root cause:** two defects in the polled PIT countdown path:
  1. `init_pit` wrote `0x36` (mode 3, square wave), so the counter register
     decremented by two per 1.193182 MHz clock while the readers assumed one
     count per clock.
  2. `delay_ms`, `wait_for_irq32` and `lapic::calibrate` accumulated samples
     with `wrapping_sub`. Channel 0 reloads at the divisor (`11931` at 100 Hz —
     not a 16-bit wrap), and a sample pair crossing the reload reports ~65536
     extra clocks. `calibrate` therefore measured a window shorter than 10 ms,
     underestimated `bus_hz` and armed the LAPIC tick early (`TICKS` ran at
     ~200–500 Hz).
- **Fix:** channel 0 uses `0x34` (mode 2, rate generator) and every count
  delta goes through `interrupts::pit_elapsed`, which reduces the sample
  difference modulo the programmed divisor + 1. IRQ0 keeps 100 Hz and
  `delay_ms` waits real time again.
- **Verification:** kernel build + clippy clean. On a QEMU/real boot,
  `[lapic] calib: … pit_delta=…` should sit near 11931 (it used to read
  ~47k–62k) with `init_count` proportionally larger, and `[tick] 1s` should
  arrive one wall second after the previous line.

## RESOLVED (v2.68.1): `FC_PROTECTED = 0x0040` deviated from IEEE 802.11

- **Status:** RESOLVED in v2.68.1 (was OPEN through v2.68.0).
- **Symptom:** the sim radio tagged protected data frames with `0x0040` — the
  Probe Request subtype — instead of Frame Control bit 14 (`0x4000`), and
  `ccmp_aad` masked the same wrong bit. The station and the AP derived the AAD
  from the same constant, so CCMP stayed symmetric and every smoke passed, but
  the frame was malformed for any standards-aware peer.
- **Fix:** `FC_PROTECTED` is `0x4000`; `ccmp_aad` now masks the Protected,
  Retry, Pwr Mgmt, More Data and Order bits out per 802.11-2016 12.5.3.3.3, so
  the AAD bytes match the pre-fix trace exactly; a `const` assertion rejects
  any future alias with `FC_PROBE_REQ`.
- **Verification:** kernel build + clippy clean; no runtime change is expected
  by construction (AAD bytes identical). The C smoke needs QEMU — re-run it on
  a machine that has `qemu-system-x86_64` to confirm the WPA2 lines still
  match.

## RESOLVED (v2.68.0): USB keyboard ignored HID modifiers and the GUI had no clipboard

- **Status:** RESOLVED in v2.68.0.
- **Symptom:** on a board whose only keyboard is USB HID every letter typed
  lowercase, because `xhci::harvest_report` never decoded report byte 0 into
  `SHIFT_DOWN`/`SHIFTED`; with no `Ctrl` state at all, a `Ctrl+C` combo typed a
  literal `c`, and the kernel GUI's text fields offered no way to move text.
- **Fix:** `harvest_report` maps the HID modifier byte to
  `SHIFT_DOWN`/`SHIFTED`/`CTRL_DOWN`; `CTRL_DOWN` (new in `interrupts.rs`) also
  follows the PS/2 `0x1D`/`0x9D` make/break bytes, including the
  `0xE0`-prefixed extended forms filtered by `ps2::feed_key` and the FIFO
  drain in `main.rs`. `gui::widget_key` consumes `Ctrl+C`/`Ctrl+X`/`Ctrl+V`
  against a kernel-internal clipboard (`CLIP`, 128 bytes) and drops other Ctrl
  combos instead of typing the letter.
- **Residual:** text fields store UTF-8 scalars and render non-ASCII as `?`
  until the scalable-font backlog item lands; no current input path emits
  non-ASCII, so typing stays US-layout ASCII.

## RESOLVED (v2.58.0): WebAssembly disk blocks are routed over IPC (was OPEN v2.57.0)

- **Status:** RESOLVED in v2.58.0 (was OPEN through v2.57.0). The v2.57.0 entry
  "disk `.wasm` blocks are executed but not IPC-routed" is now closed.
- **Fix:** a disk block participates in IPC by exporting
  `handle_message(ptr: i32, len: i32) -> i64`; `BlockExecutor::dispatch_wasm_packet`
  stages a bincode `IpcPacket` in the block's linear memory, calls the export and
  decodes the packed `(resp_ptr << 32) | resp_len` reply (`len == 0` → no response).
  `load_disk_blocks` registers a `MessageRouter` handler for every executed block
  that exports `handle_message` (`DiskBlockInfo.routed`), so disk blocks are
  dispatched exactly like the compiled-in base blocks. See
  `docs/ARCHITECTURE.md` → "IPC Dispatch (`executor.rs`)" for the ABI.

## RESOLVED (v2.58.0): flaky `test_runner_reset` (watchdog runner)

- **Status:** RESOLVED in v2.58.0. Test-only flake, never a production issue.
- **Symptom:** `aios-watchdog::runner::tests::test_runner_reset` failed
  intermittently during the full-workspace run (`left: Warned, right: Monitoring`)
  but always passed in isolation.
- **Cause:** the test did `force_safe_mode()` + 20 ms sleep + `reset()` + 20 ms
  sleep, then asserted `Monitoring`. `reset()` is synchronous, but the background
  runner thread ticks `check_timeout()` every `heartbeat_interval_ms / 2`; with no
  heartbeat recorded, the next tick after `reset()` moves `Monitoring → Warned`.
  Under parallel test load that tick landed inside the 20 ms window.
- **Fix:** `test_runner_reset` now stops the runner before asserting (state is set
  synchronously); `test_runner_pop_actions` polls for the first action instead of
  racing a fixed sleep. No production change.

## OPEN (v2.57.0): base set is fixed at build time; `.bin` payloads are registered only

- **Status:** OPEN — remaining scope limits of the hybrid block loader, not a regression.
- **Limits / risks:**
  1. `.bin` / placeholder payloads that do not start with the WebAssembly magic
     (`\0asm`) are registered only (`registered_only`) and never executed.
  2. The compiled-in base set was fixed at build time (`aios/src/blocks.rs`).
     Base blocks are now selectable via `base-*` Cargo features (default-on:
     `base-hal`, `base-browser`, `base-net-settings`; use `base-all` for builds
     that omit default features). Subsets remain possible per profile.
- **Workaround:** ship native blocks as `.wasm` to have them executed and
  IPC-routed, or accept `.bin` placeholders as topology-only entries; base-set
  feature flags are tracked in TODO "Block loader follow-ups".

## OPEN (v2.48.0): new wired NIC drivers lack runtime verification (no QEMU model / host)

- **Status:** OPEN — the v2.48.0 NIC expansion (`e1000e`, `virtio-net legacy`,
  `rtl8169`/8168, AMD PCnet) compiles and lints clean, but the drivers were only
  verified to build; they were not exercised on real hardware and only partially
  in QEMU (no `qemu-system-x86_64`/`xorriso` on the development host).
- **Limits / risks:**
  1. **rtl8169** has **no QEMU device model** at all, so its descriptor ring,
     `Cfg9346` lock sequence and `TPPoll.NPQ` kick are unverified at runtime.
  2. **AMD PCnet** uses the `SSIZE32` init block confirmed against the QEMU
     source (`BCR20 = 0x0102` → `SWSTYLE = 2`, ring-size exponents in the
     `rlen`/`tlen` high nibbles); the format is correct on paper but was not run.
  3. **virtio-net modern** (memory BAR, no `0x1AF4` legacy I/O port) is
     **deliberately rejected** with a clear log — only the legacy I/O interface
     is driven.
  4. The exact device-id tables may still miss specific OEM parts; unrecognised
     vendor:device pairs log `nic unsupported <vid>:<did> (<reason>)` instead of
     silently binding the wrong driver.
- **Workaround:** the log is the source of truth at boot (`nic <kind>
  <vid>:<did> mac=…` vs `nic unsupported …`); verify a new card by booting the
  kernel and reading the serial log. Runtime QEMU smoke is pending a host with
  `qemu-system-x86_64` + `xorriso` installed.

## RESOLVED (v2.49.0): kernel gained a UDP/TCP socket layer (was OPEN v2.48.0)

- **Status:** RESOLVED in v2.49.0 (was OPEN through v2.48.0). The v2.48.0 entry
  "internet stack is IPv4-only, no TCP/UDP sockets" is now closed by the new
  `aios-kernel/src/sock.rs` socket layer + `SYS_SOCK_*` syscalls.
- **Fix:** a UDP endpoint (connectionless, 3-slot datagram ring) and a minimal
  TCP active-open socket now expose `open`/`bind`/`connect`/`send`/`recv`/`close`
  to ring-3, so TCP-based traffic (HTTP, …) is reachable from the kernel client.
- **Residual (see the next OPEN entry):** the TCP side is intentionally minimal
  and has runtime-verification gaps — tracked separately.

## OPEN (v2.50.0): socket layer is minimal and partially manually-verified

- **Status:** OPEN — by design scope + verification gap; not a regression.
- **Limits:**
  1. **TCP is intentionally thin**: stop-and-wait (no fast retransmit, no
     SACK), a fixed `TCP_WINDOW = 64240` shifted by our offered window-scale
     option (the peer's shift is parsed into `peer_wscale` for inspection but
     never applied to a send), and a static Reno-style `cwnd`/`ssthresh`
     policy (v2.54.0/v2.57.0) that `sock::cc_info` exports to ring 3 through
     the `SYS_SOCK_STATUS` 10-byte scratch extension since v2.57.0 (an older
     revision of this entry wrongly said it was not exposed). The backlog is
     bounded by `MAX_SOCKS` (raised 8 → 16 in v2.55.0; each SYN allocates a
     child slot until `accept`). Server (`listen`/`accept`) and client (active
     open) sides both exist since v2.50.0; the in-kernel `socktest` shells
     exercise them over loopback.

  2. **UDP** has no per-packet error reporting; broadcast (`255.255.255.255`)
     and multicast (class D) fan-out work since v2.56.0 but only over loopback /
     the destination port's member sockets — there is no external routing of
     multicast groups.
  3. **No kernel unit tests** (the bare `x86_64-unknown-none` target has no `test`
     harness), so the layer is run via the `socktest` shell self-test (loopback
     UDP round trip + TCP connect/accept/echo/close) and — since v2.51.0 — the
     ring-3 demo task's loopback UDP ping-pong, extended in v2.52.0 with a
     TCP listen/connect/accept/echo round (`sock-e ok` / `sock-t ok`): all
     automated and NIC-free. The external path is exercised manually with
     `udp`/`http` over a QEMU NIC.
  4. The external-HTTP path still inherits the v2.48.0 NIC verification gap (only
     the NIC models QEMU provides; no `rtl8169` model; loopback needs no NIC).
- **Workaround:** run `socktest` from the Shell tab for a no-NIC check (UDP +
  TCP over loopback), watch the ring-3 demo task's `sock-e ok` / `sock-t ok`
  for the userspace path, or exercise the external path with `udp`/`http`
  over a QEMU NIC and read the serial log (`[serial] [sock] …`).

## RESOLVED (v2.46.0): hang watchdog now tracks real progress (syscalls) + cooperative heartbeat

- **Status:** RESOLVED in v2.46.0 (was OPEN through v2.45.3).
- **Was:** the v2.45.3 detector declared a ring-3 task hung purely on `rip`
  stability for `HANG_WATCHDOG_TICKS` (10 s), so a task looping on a single
  instruction could false-positive.
- **Fix:** the watchdog now treats fresh **syscall activity** as progress. The
  scheduler keeps a per-slot `LAST_ACTIVITY` tick bumped by every `int 0x80`
  (`sched::note_activity`, called at the top of the syscall dispatcher), and the
  detector fires only when a ring-3 task has **both** an unchanged `rip` and no
  syscall since the stall anchor. A task looping on one `int 0x80` site is thus
  never flagged. Long **compute** loops that make no syscall at all can opt out
  explicitly with the new `SYS_PING` heartbeat.
- **Residual (by design):** a pure compute-bound loop that neither changes `rip`
  nor issues any syscall (including `SYS_PING`) is still indistinguishable from a
  hang — unfixable without program cooperation — and is caught after 10 s. The
  detection stays non-destructive (operator dialog + 3-fault cap), so a false
  positive is a recoverable prompt, not a fault.

## OPEN (v2.45.0): fault recovery is metadata-only and cannot rescue ring-0 faults

- **Status:** OPEN — known limits of the v2.45.0 fault-tolerance system, by
  design; not a regression.
- **Limits:**
  1. A host `TaskSnapshot` carries metadata only (pid, name, priority, RAM
     quota, block id, crash count) — **no memory image**; `Rollback` resumes the
     task's lifecycle, it does not rewind heap/stack state. The **kernel**
     `TaskSnapshot` was upgraded in v2.46.0 to the full CPU frame — all 16
     general-purpose registers plus `rip`/`cs`/`rsp`/`rflags`/`ss` — and Rollback
     restores every register, so the kernel resumes the exact captured CPU state;
     it still carries no memory image, though.
  2. **Ring-0 faults still halt the kernel.** A `#PF`/`#GP`/`#UD`/`#DE` with
     `cs == KERNEL_CS` (kernel thread or idle context) has no resumable user
     boundary and takes the existing `fatal` path — only ring-3 tasks are
     rescued. A double fault (`#DF`, vector 8) always halts.
  3. The kernel crash dialog is **one task at a time**: it shows the front of
     the system fault queue. Since v2.45.4 the queue is bounded but multi-slot
     (`FAULT_QUEUE_LEN`), so several faults/hangs can wait and the dialog
     advances to the next on each resolution; a full queue drops new records
     with `[fault] queue full`.
- **Workaround / notes:** on the host runtime use `restart` semantics for
  memory-sensitive tasks instead of `Rollback`; the recursion-safe `run_isolated`
  quiet panic hook keeps the log clean. Kernel smoke tests remain limited to
  build + clippy because neither `qemu-system-x86_64` nor `xorriso` is present
  on the development host.

## RESOLVED (v2.43.0): native browser panicked with "GTK has not been initialized" (second step after v2.42.0)

- **Status:** RESOLVED in v2.43.0.
- **Root cause:** v2.42.0 fixed the winit any-thread event loop, so
  execution finally reached WebKitGTK. wry documents that `gtk::init()`
  must be called on the webview thread before creating any webkit2gtk
  object (`ApplicationInfo::new` asserts `assert_initialized_main_thread!`),
  and gtk-rs records the initializing thread process-wide — a later
  `WebBrowser::open` from a new thread would panic with "Attempted to
  initialize GTK from two different threads".
- **Symptom:** serial log shows `thread 'aios-webview' panicked at
  webkit2gtk-2.0.2/src/auto/application_info.rs:21:5: GTK has not been
  initialized. Call gtk::init first.` `WebKitNetworkProcess` appeared but
  no window ever did.
- **Fix:** call `gtk::init()` on the engine thread; make the engine
  thread a process-wide singleton (later opens reuse the window, `close`
  hides it); drain `gtk::main_iteration_do(false)` from winit's
  `about_to_wait` on a 16 ms `WaitUntil` poll; seed writable
  `HOME`/`XDG_*` defaults for the read-only live root.
- **Risk:** GTK/WebKit are driven from a background thread with a 60 Hz
  pump instead of the GTK main loop — acceptable for the single-window
  browser. GTK state is process-global: if the engine thread ever exits
  on Linux, the native browser is unavailable until AIOS restarts (it is
  reported as a clean error, not a panic).

## RESOLVED (v2.42.0): native browser panics on live boot — winit EventLoop on a background thread

- **Status:** RESOLVED in v2.42.0.
- **Root cause:** `WebBrowser::open` builds the winit `EventLoop` on the
  `aios-webview` worker thread; winit 0.30.13 treats that as a
  cross-platform hazard and panics at
  `platform_impl/linux/mod.rs:725` ("Initializing the event loop outside
  of the main thread …"). Because the panic killed only the webview
  thread, the TUI kept running and the failure showed up silently (no
  WebKit process ever appeared). A second, compounding issue: on the
  headless live boot the environment has no `DISPLAY`/`XDG_RUNTIME_DIR`,
  so even a permitted loop could not map a window.
- **Symptom:** after pressing `B` on the Web tab nothing opens; the serial
  log shows the `thread 'aios-webview' … panicked` message and no
  WebKit/GTK processes.
- **Fix:** enable `EventLoopBuilderExtX11::with_any_thread(true)` on
  Linux and default `DISPLAY=:0`, `XDG_RUNTIME_DIR=/run`,
  `AIOS_DATA_DIR=/tmp/aios-webview` (writable tmpfs) before the loop
  connects.
- **Risk:** running the winit loop off the main thread can affect window
  focus/raising edge cases on X11; acceptable for a single-window browser
  driven from the TUI. Revisit if multi-window GUI work is added.

## RESOLVED (v2.41.0): live ISO booted to black screen / kernel panic — dynamic /init in a loader-less initramfs

- **Status:** RESOLVED in v2.41.0.
- **Root cause:** `aios-init` (PID 1) and `aios-core.static` were linked
  dynamically: `readelf` showed `PT_INTERP /lib/ld-musl-x86_64.so.1`. The
  initramfs intentionally ships only static binaries (busybox.static) and
  no ld-musl loader, so `execve("/init")` failed with ENOENT and the
  kernel panicked before any TUI rendered (the QEMU run showed a stable
  dark screen; the serial log ended at GRUB). Every live artifact up to
  then was unbootable.
- **Fix:** `live/build.sh` builds `aios-init` and the static fallback with
  `-C target-feature=+crt-static` and aborts the build if the interpreter
  path `ld-musl` is found in either binary.
- **Workaround (legacy):** booting with `init=/bin/sh` still works from
  the initramfs because busybox is fully static.
- **Risk:** none known remaining; the FATAL check doubles as a regression
  gate for the "static PID 1 + loader-less initramfs" invariant.
# AIOS Known Bugs & Workarounds

## RESOLVED (v2.60.0): kernel TUI block restart replaced the real WASM binary with a stub

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** pressing `r` on the Blocks tab of the kernel TUI (`aios`) re-registered the
  selected block with the literal payload `b"block"` and version `1.0.0`, so a real disk
  block lost its binary and its version after every restart.
- **Cause:** `block_restart()` in `aios/src/tui/mod.rs` called
  `registry.register_block(&name, "1.0.0", b"block".to_vec())` instead of reusing the
  manifest of the unloaded block.
- **Fix:** the manifest version and the original binary are read from the registry entry
  before the unload, the block is re-registered with them and the **new** `BlockId` is
  activated (the stale id is never re-activated). The unload path additionally calls the
  new `MessageRouter::unregister_handler(block_id)` so the router stops routing packets to
  a block that is no longer registered.

## RESOLVED (v2.60.0): kernel TUI `Space` pause was cosmetic and `k` unloaded the block

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** `Space` set the `log_paused` flag, but the event log kept scrolling; on the
  Blocks tab `k` unloaded the selected block instead of moving the selection up, so the
  documented `j`/`k` navigation was impossible and an accidental `k` destroyed a block.
- **Cause:** `update_logs()` in `aios/src/tui/app_state.rs` never checked `log_paused`, and
  `handle_blocks_key()` mapped `k` to `block_kill()` while `Up` alone moved the selection.
- **Fix:** `update_logs()` returns early while the log is paused; `k`/`Up` move the selection
  up, `j`/`Down` move it down, `K` unloads the block and `l`/`L` load a block from disk.

## RESOLVED (v2.60.0): standalone TUI Files tab was a dead end

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** on the Files tab of `aios-tui` the documented `q`, `F1`, `?` and `1`-`8` keys
  did nothing, so the user could not quit or switch tabs without first visiting another tab;
  the documented `j`/`k`/`o`/`s` keys were not mapped at all.
- **Cause:** the key handler of the Files tab delegated every key to the file manager
  (`aios-fm`) and never fell back to the global handler; `aios-fm::ui_tui::key_to_action`
  only knew the arrow keys and the F-keys.
- **Fix:** `key_to_action` now also maps `j`/`k` (move), `o` (open) and `s` (toggle sort);
  `q` quits the TUI on the Files tab, `F10` and `Alt`+`q` quit from **any** tab, and
  `Alt`+`1`-`8` switch tabs from every tab (including Shell and Files).

## RESOLVED (v2.60.0): standalone TUI had no `:` command mode and a stale block counter

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** the documented `:` command mode did not exist in `aios-tui`, and the block
  counter in the status bar kept the value captured at start-up.
- **Cause:** `ShellState` had no command-mode flag, and `update_from_scheduler()` refreshed
  the process and block tables but never `blocks_count`.
- **Fix:** `ShellState` gained a `command_mode` flag with `enter_command_mode()` /
  `exit_command_mode()`; `:` switches the prompt to `AIOS:cmd>`, typing any printable key
  does the same, `Esc` clears the line and leaves command mode. `update_from_scheduler()`
  now refreshes `blocks_count` on every tick.

## RESOLVED (v2.60.0): bridge answered auth failures with HTTP 200 and exposed `sys/status`

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** a request without a bearer token was answered with HTTP 200 and a JSON body,
  so clients could not detect the failure; `/api/v1/sys/status` was in the public
  allowlist and exposed the Wi-Fi SSID, signal strength and device temperature to
  anonymous callers.
- **Cause:** `require_auth()` in `aios-bridge/src/server.rs` returned a bare JSON error
  body (default status 200) and the middleware explicitly skipped `/api/v1/sys/status`.
- **Fix:** all authentication failures now return `401 Unauthorized` with a
  `WWW-Authenticate: Bearer` header; `/api/v1/sys/status` is protected like the rest of
  the `/api/v1/*` surface (the public allowlist is `auth/register`, `auth/login`,
  `health` and the WebSocket telemetry route, which validates its own token).

## RESOLVED (v2.60.0): the bridge block had no capability token (destructive intents → 403)

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** every state-changing REST intent (`kill`, `spawn`, `load block`,
  `unload block`, `compact memory`) was rejected with `403 Forbidden`, because the
  in-process bridge service never owned a capability token.
- **Cause:** `AccessControlLayer::issue_token()` was only called for user sessions, never
  for the bridge service itself.
- **Fix:** `aios/src/orchestrator.rs` issues a token for `BRIDGE_BLOCK_ID` (42) with
  `ProcessKill`, `ProcessSpawn`, `SchedModify`, `BlockLoad`, `BlockUnload` and
  `MemAlloc` before the bridge server starts.

## RESOLVED (v2.60.0): GUI network settings were never persisted and the system panel was a stub

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** in `aios-gui` the "Save" button on the Network tab only serialised the
  config into memory, so the settings were lost on restart; the RAM chart never filled,
  the uptime counter advanced per rendered frame instead of per second, and the dependency
  view of the Blocks tab was always empty.
- **Cause:** `AiosApp::net_save()` had no store behind it, `ram_history` was only
  initialised, `uptime_secs` was derived from a frame counter and the dependency graph was
  never read from the block manager.
- **Fix:** `net_save()`/`net_reset()` write through `NetworkConfigStore` and
  `net_load_persisted()` restores the config on start-up; `sync_runtime_snapshot()` pushes
  the current RAM usage into a 60-entry history and the uptime is measured with
  `Instant::elapsed()`; `sync_dependency_view()` fills the block/edge/load-order view from
  the block manager graph.

## RESOLVED (v2.60.0): `AIOS_SAFE_MODE`, `AIOS_BRIDGE_PORT` and `AIOS_MODEL_PATH` were ignored

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** `AIOS_SAFE_MODE=1` (used by `docker-compose.yml`) had no effect — disk
  blocks were still discovered; the bridge port was hard-coded to 8080, while the docs
  advertised 9876; a local GGUF model could not be preloaded, because `AIOS_MODEL_PATH`
  was only mentioned in an error message.
- **Cause:** the runtime configuration was built from `AppConfig::default()` only, and the
  local LLM engine never read the environment.
- **Fix:** `AppConfig::from_env()` reads `AIOS_BRIDGE_PORT` and `AIOS_SAFE_MODE` (the CLI
  flag `--safe-mode` is OR-ed with the variable) and the resolved port is propagated to the
  TUI; `aiosd` honours `AIOS_SAFE_MODE` and skips disk block discovery;
  `aios_llm::factory::config_from_env()` selects the local backend via
  `AIOS_LLM_BACKEND` and preloads the model from `AIOS_MODEL_PATH`.

## RESOLVED (v2.60.0): the Docker image shipped no Studio SPA and published no port

- **Status:** RESOLVED in v2.60.0.
- **Symptom:** the container image did not contain the `aios-studio` SPA, so the bridge
  served an empty fallback; `docker-compose.yml` exposed no ports, so the API was
  unreachable from the host; only the `aios` binary was built, so the documented `aiosd`
  entrypoint was missing.
- **Cause:** the `Dockerfile` copied only the `aios` binary and the compose file declared
  no `ports:` mapping.
- **Fix:** the image now copies `aios-studio` to `/app/aios-studio` (the directory the
  bridge serves with `ServeDir`), builds and installs `aiosd` as well, declares
  `EXPOSE 8080` and sets `AIOS_BRIDGE_PORT`; `docker-compose.yml` publishes
  `8080:8080` and the safe-mode service now starts with `--safe-mode`.

## RESOLVED (v2.61.0): store and web shell commands froze the TUI

- **Status:** RESOLVED in v2.61.0.
- **Symptom:** in the standalone TUI `store search`, `store install` and `store update`
  froze the terminal until the catalog request or the download finished; `fetch` and
  `search` froze it for the duration of the HTTP request. The kernel TUI froze the same
  way for `store search` and `store install`.
- **Cause:** all of these commands performed their network I/O synchronously on the UI
  thread — `StoreManager::block_on` and `reqwest::blocking::get` were called inline in
  the command handler.
- **Fix:** the commands run as background tasks. The standalone TUI prints their result
  through `DashboardState::check_task_outbox()`, the kernel TUI through
  `store_poll()`; the standalone `fetch` hands the downloaded bytes to the main loop via
  `DashboardState::take_fetched_block()`, which loads them into the registry. Only one
  background task runs at a time (`Task already running: <label>`), and a generation
  counter discards the result of a superseded task.

## RESOLVED (v2.61.0): the kernel TUI `restart` command was mislabelled

- **Status:** RESOLVED in v2.61.0.
- **Symptom:** the kernel TUI shell printed `subsystems re-initialized (hardware
  re-probed)` and `docs/INTERFACE.md` described `restart` as "re-probe hardware and
  re-initialize subsystems", but the command only re-probed the hardware profile and
  rescanned the hardware engine — no subsystem was re-initialized.
- **Cause:** `TuiApp::refresh_hw()` calls `hw_probe::probe()` and `HwEngine::rescan()`;
  the message and the documentation claimed more than the implementation does.
- **Fix:** the shell now prints `hardware re-probed (hardware engine rescanned)`, and
  `docs/INTERFACE.md` / `docs/INTERFACE.ru.md` describe the real behaviour: the hardware
  profile is re-probed and the hardware engine is rescanned (devices re-detected, the
  driver/block list refreshed). The orchestrator process is not restarted.

## RESOLVED (v2.61.0): mojibake em dashes in source comments and messages

- **Status:** RESOLVED in v2.61.0.
- **Symptom:** 54 em dashes in comments, doc comments and user-facing messages appeared
  as the byte sequence `as the CP1251 mojibake of an em dash (the UTF-8 bytes `E2 80 94` read as CP1251)` (UTF-8 text decoded as CP1251) — most visibly in the
  kernel GUI block tables, the interrupt handlers, the init shell and the GUI Blocks tab.
- **Cause:** the files were edited through a console that re-encoded UTF-8 output as
  CP1251 before writing it back.
- **Fix:** all 54 occurrences were replaced with the real `—` character; the affected
  files are `aios-kernel/src/gui.rs` (37), `aios/src/tui/mod.rs` (5),
  `aios-init/src/main.rs` (4), `aios-kernel/src/interrupts.rs` (4),
  `aios-gui/src/tabs/blocks.rs` (2), plus two `mism=0` quotes in `docs/BUGS.md` /
  `docs/BUGS.ru.md`.


## OPEN (v2.44.0): embedded JS engine has no input-event loop / document.write / auto error dispatch (documented scope limits)

- **Status:** OPEN (known limits, surfaced to the user — each limit is
  reported as a `console` note at runtime; not regressions, deliberate
  scope cuts). v2.44.0 closed the ES-module and network-from-JS parts of
  the previous entry (see RESOLVED below).
- **Symptom:** `document.write` remains a no-op, and there is still no
  real event loop: user-input events (click, keydown, ...) are never
  dispatched because the text browser produces no input events, and
  `error` events registered via listeners are stored but only fired if
  page code calls `dispatchEvent` itself. Synthetic
  `DOMContentLoaded`/`load` and manual `dispatchEvent` DO fire (v2.40.0).
- **Design rationale:** the engine runs each page in a fresh, single-shot
  `boa_engine::Context` (JSON-in / `JSON.stringify`-out bridge, zero host
  functions), flushes timers exactly once after `DOMContentLoaded` and
  fires `load` once before readback — deterministic post-load state for
  the text renderer beats a half-implemented event loop. Rust keeps the
  network (`reqwest`, through `NetworkClient`) so `fetch` cannot bypass
  the block's config/timeouts.
- **Workaround:** pages needing those features can be opened with `B`/`n`
  (full native WebView window), or the headless Chromium fallback renders
  JS-heavy shells when it is available.
- **Next:** (if ever needed) timer-driven event dispatch for input,
  `document.write` streaming, and automatic `error`-event dispatch.

## RESOLVED (v2.44.0): ES modules and fetch/XMLHttpRequest from page scripts

- **Status:** RESOLVED in v2.44.0.
- **Symptom (v2.40.0):** `<script type="module">` elements were skipped
  with a `[js] skipped module script` note; `fetch()` always rejected and
  `XMLHttpRequest` never produced a response, so pages loaded no data from
  JavaScript.
- **Fix:**
  1. `ScriptEngine::run_module` parses the source with boa's `Module::parse`
     and evaluates it via `load_link_evaluate`, so `export`/`import`
     syntax is accepted and module top-level code runs; static and dynamic
     `type="module"` scripts take this path.
  2. A cooperative two-phase network bridge: the prelude parks each
     `fetch`/`XMLHttpRequest` in a JS queue (`globalThis.__net`), the engine
     drains it via `pending_requests()`, performs the request through
     `NetworkClient::request` (GET/POST/PUT/DELETE/HEAD) and resolves the
     promise/callback with `resolve_request(id, FetchResponse)`. Bounded by
     `MAX_FETCH_ROUNDS = 8` / `MAX_FETCHES = 32`; `fetch` resolves to a
     `Response` (`ok`/`status`/`headers`/`text()`/`json()`) and XHR fires
     `readystatechange`/`load`/`loadend` (transport failures fire `error`).
  3. The prelude gained `URL`/`URLSearchParams` shims so relative request
     URLs resolve against the page URL.
- **Verification:** 4 new tests (106 in-crate total, workspace green):
  module evaluation with `export`, fetch queue + resolve round-trip,
  transport-error rejection, and XHR `onload` delivery.

## RESOLVED (v2.40.0): lifecycle events, dynamic <script> and navigation never fired/ran/followed

- **Status:** RESOLVED in v2.40.0.
- **Symptom (v2.39.0):** `addEventListener` handlers were stored but
  never fired (`DOMContentLoaded`/`load` never came, `readyState` was
  stuck at `"complete"`), `<script>` elements created by page code were
  silently skipped, and `location.href = ...` / `<meta
  http-equiv="refresh">` printed `[js] navigation ... requested (not
  followed)` instead of loading the target.
- **Fix:**
  1. A shared dispatch core (`fireAt` + `__aiosFire`) in the prelude
     fires `readystatechange`/`DOMContentLoaded` on the document and
     `readystatechange`/`load` on window+document at the right points of
     the page pipeline; `on<type>` properties participate as handlers;
     `Event`/`CustomEvent` + `dispatchEvent` now work on every node.
  2. `__aiosMarkScripts` pre-marks parser-inserted scripts;
     `__aiosCollectScripts` discovery rounds (8 rounds / 20 scripts,
     shared across lifecycle phases) execute page-created inline and
     `src` scripts (`src` fetched through `NetworkClient`).
  3. `build_page` follows script navigation and zero-delay meta refresh
     through a hop-capped loop (`MAX_NAV_HOPS = 5`) with `[nav]` console
     traces and guards (same-URL, non-http scheme, fetch failure);
     `Page::url` is the chain's final URL.
- **Verification:** 23 new tests (102 in-crate total, workspace green),
  including end-to-end chains against a local HTTP test server;
  `document.readyState` walks `loading → interactive → complete` with
  console evidence.

## RESOLVED (v2.38.40): USB HID usage table dropped F-keys/keypad and mistranslated punctuation (scenario K red on every ISO)

- **Status:** RESOLVED in v2.38.40 — `usage_to_scancode` extended and
  corrected, unmapped usages logged under `DEBUG_MODE`; harness `kp_plus`
  → `kp_add`.
- **Symptom:** scenario K (keyboard-routing probe with usb-kbd attached)
  failed its three checks on every ISO since the probe existed —
  `key scancode 0x41`, `usb key scancode`, `key scancode 0x4e`, always
  "identically on baseline". The same table gap corrupted live typing: the
  Network IP field received `10,0,2,15` for J's `10.0.2.15` (every `.`
  became `,`).
- **Root causes:**
  1. With usb-kbd attached, QEMU's HMP `sendkey` reaches the guest only over
     USB HID — the PS/2 i8042 receives nothing (confirmed by detaching USB:
     `key scancode 0x41` appears immediately). Every key must therefore
     survive `usage_to_scancode`, but the table covered only
     letters/digits/basic punctuation: F1–F12 (`0x3A..=0x45`), the lock
     keys and the keypad block (`0x54..=0x63`) returned `None` and the press
     was dropped without a log line.
  2. The punctuation tail was shifted one HID slot from `0x30` (slot `0x2F`
     missing): `0x30..0x39` mapped one slot late — `.` → `,`, `/` → `.`,
     CapsLock → `/`, …
  3. `scancode_to_char` (PS/2 side) lacked set-1 `0x29` (grave) and mapped
     `0x2B` to grave/tilde instead of `\`/`|`.
  4. The harness sent `sendkey kp_plus`; QEMU's key name is `kp_add` (the
     monitor accepts `kp_plus` silently and delivers nothing).
- **Fix:** corrected and extended `usage_to_scancode` (F1–F12,
  Caps/Scroll/Num, keypad ops/digits/dot via the new `KP_SCANS` table;
  E0-extended keys stay unmapped to match PS/2's `0xE0` drop), fixed
  `scancode_to_char` `0x29`/`0x2B`, `harvest_report` now logs
  `[xhci] usb key usage 0xNN unmapped` behind F8 `DEBUG_MODE` instead of
  dropping silently; harness uses `kp_add`.
- **Verification:** K 3/3 PASS (first green run ever) with serial evidence
  `usb key scancode 0x41` ×3 + `usb key scancode 0x4e`; J's type lines show
  `type '.'` (real dots); 11/12 smokes green on the release ISO.

## OPEN (v2.38.40): mouse deltas lost during title drag — scenario G's post-drag coordinates drift (scan-widget checks red)

- **Status:** OPEN
- **Symptom:** after G5–G7 (drag down / drag further / drag back) the Network
  window sits ~15 px above the position G's hardcoded widget rows assume
  (title bar measured at y=578 instead of the expected 593), and the final
  `[gui] widget Network/Scan click` / `scan done (3 networks)` checks fail.
  G passed once (v2.38.39 batch) and now fails on BOTH the current ISO and
  the bit-identical v2.38.39 release ISO downloaded from GitHub — not a
  v2.38.40 regression.
- **Analysis:** the harness tracks cursor belief by summing sent deltas; a
  partial delta loss (~14 px in G6, the whole G7 drag became a no-op)
  diverges belief from the actual cursor, the window ends up low, and the
  next grab misses the title band. Horizontal deltas stayed exact in every
  run. Re-basing widget rows from a screendump title probe does not help by
  itself (window shift ≠ cursor drift), so the fix belongs in the input path.
- **Next:** isolate where deltas are dropped (i8042 overflow drop vs GUI
  title-drag band vs packet timing around `mouse_button 0`), or make G
  measure the window position per run.
- **Mitigation (v2.68.2):** the xHCI input band settles its parked step-clamp
  remainder before dispatching a press edge (the PS/2 band has done this since
  v2.38.35), so a USB pointer can no longer begin a click or a title drag from
  a partial position. Scenario G drives the PS/2 mouse, so this does not close
  the item by itself — the drift analysis above still stands.

## RESOLVED (v2.38.35): pointer jump — cursor teleports across the desktop onto the task bar (overflow packets + unbounded backlog)
- **Status:** RESOLVED in v2.38.35 — whole-packet drop of 8042 overflow
  packets in `ps2::decode_packet`, a `MOUSE_MAX_STEP = 256` px per-axis
  clamp with accumulator carry-over in both mouse drivers, and
  every-iteration draining in both idle-loop input bands.
- **Symptom:** after a heavy GUI operation (the window-select click on
  the task bar, a tab switch) the pointer jumped hundreds of pixels in a
  single report — typically landing on the task bar, where the next
  press hit a window button instead of the intended widget; on a PS/2
  touchpad it also showed up as a sudden corner pin (the v2.38.33
  runaway gate suppressed the *stream* but never the single jump).
- **Root causes:**
  1. `ps2::decode_packet` did not check the 8042 packet status bits:
     `b0 & 0xC0 != 0` means the controller already dropped that
     movement — the wrapped sign-extended dx/dy decoded as a real
     multi-hundred-pixel step, and the packet still bumped `MOUSE_SEQ`
     and published its button nibble.
  2. The accumulate-and-drain readers (`ps2::mouse_dx`/`mouse_dy`,
     `xhci::take_mouse_delta`) swapped the whole accumulator out only
     on a fresh sequence change and nothing limited the magnitude: a
     backlog built during a full-repaint stall was delivered as one
     delta on the next report.
- **Fix:** drop overflow packets whole (no seq/button side effects);
  clamp one application to 256 px per axis with the remainder parked in
  the accumulator (`ps2::drain_axis`, the clamp closure in
  `xhci::take_mouse_delta`); drain both bands every idle-loop iteration
  so the carry-over applies without waiting for new input; the sequence
  counter is now only the button-change edge
  (`btn_changed = seq_changed && buttons != last`).
- **Verification:** scenario D on the release ISO — globe-click proof
  line plus the window-body pixel probe, PS/2 lines bounded
  (`[serial] ps2 mouse id=0x00 … dx=116 dy=0`, clean press/release
  pairs); A ×2, B, C and the new E all green on the same ISO, PANIC 0.

## RESOLVED (v2.38.37): ~37 s stall before the first USB keystroke (diagnostic EP0 probe inside `xhci::poll`)
- **Status:** RESOLVED in v2.38.37 — the whole `probe_hid_state` path
  (`PROBE_EVERY`, `PROBE_POLLS`, the fn) removed from `xhci::poll`.
- **Symptom:** scenario M `Cmd-Latency`/`Type-Keys` reported 37 s (then
  3.3 s on the second hit) before the first pattern landed; the new
  `stage_check` instrumentation printed `[serial] [stall] stage xhci took
  23941 ticks` and the probe line `[xhci] probe ep0 GET_REPORT dt=23941
  ticks ok=false` — the same wall-clock window.
- **Root cause:** every 40th `xhci::poll` issued a HID `GET_REPORT` EP0
  control transfer purely for diagnostics. QEMU never completed it, so
  `ep0_wait` spun the full `SPIN_LIMIT` (200 M iterations ≈ 38 wall
  seconds) *inside the main loop*, twice per run — first at controller
  bring-up, again after the probe counter wrapped. Everything else
  (render, PS/2, tick) queued behind it.
- **Fix/verification:** probe deleted; M latency 37 s → 0.2 s, no
  `[stall]` lines; H (37/37), I (8/8), J (9/9) green on the same ISO.
  `stage_check` stays as a permanent watchdog (2 × TIMER_HZ threshold).

## RESOLVED (v2.38.37): USB keyboard/mouse died after exactly 31 events (link TRB written with the *new* lap cycle)
- **Status:** RESOLVED in v2.38.37 — `set_link_cycle` moved *before* the
  `cycle = !cycle` flip in all four ring wraps (`arm_ep1`, `arm_ep1_m`,
  `push_ep0`, `cmd_run`).
- **Symptom:** J2 (`Type-Keys` after `Send-Bs`) died reproducibly after 2
  keys: exactly 31 `[xhci] kbd ev` lines then silence, retries identical
  (Send-Bs 2/12, Type-Keys 0/9). Mouse kept working on its own ring
  (never reached a wrap inside the run).
- **Root cause:** `TRBS = 32`, link TRB at index 31. On wrap the old code
  wrote the link, then flipped `cycle`, then called `set_link_cycle` with
  the **new** cycle — but the controller validates the link TRB's toggle
  against the **old** lap's cycle when it walks off the end. Mismatch ⇒
  the ring stalls permanently at its first wrap, i.e. at the 31st armed
  EP1 transfer. The same wrong-order bug sat in `push_ep0` (stalls EP0
  after 31 control transfers) and `cmd_run` (after 31 commands).
- **Fix/verification:** link written with the old cycle before the flip
  (no-op on lap 0, correct afterwards). J now reports `[kbd ev]` = 70,
  `FAIL` = 0; M (0.5 s), H (37/37), I (8/8) green on the same ISO.

## RESOLVED (v2.38.36): flaky keyboard loss during GUI entry / field typing (single-slot scancode buffer)
- **Status:** RESOLVED in v2.38.36 — keyboard FIFO (256-slot ring,
  `key_push`/`key_pop`) drained by the idle loop before the mouse bands,
  plus a click-side backlog flush and per-character serial ground truth.
- **Symptom:** the 2026-10-02 v2.38.35 smoke day flakes — run 1 entered
  the GUI but the Network field typing landed wrong (`Apply` never
  produced `[serial] [net] config applied dhcp=0 ip=10.0.2.15`), run 2
  never left the TUI (`gui` entry attempts had no effect). On the
  v2.38.36 day the same class showed up as `ssid len 5` after typing
  `SecureNet` (C) and a truncated static config (A): QEMU TCG stalls the
  guest main loop for 1–2 s, and while it was stalled each new IRQ made
  the vector-33 handler overwrite the *single* `LAST_SCANCODE` slot, so
  every break code / following make code silently replaced a not-yet-
  consumed byte — burst input lost in proportion to the stall length.
- **Root cause:** the keyboard path had no queue: one make/break byte was
  stored per IRQ and the idle loop read it at its own pace (the same
  single-slot design the mouse side had already replaced in v2.38.30).
  Worse, a later field/Connect click could be processed while earlier
  keystrokes were still in flight, preempting them into the wrong field —
  the guest logs proved it (`type 'r' focus=5` then the pass-field click
  then `type 'e' focus=6`).
- **Fix:**
  1. `interrupts::key_push`/`key_pop` — a lock-free 256-slot ring fed by
     vector 33 and `ps2::feed_key`; `main.rs` drains it with `while let
     Some(sc) = key_pop()` before both mouse bands, filtering
     extended/shift codes exactly like before.
  2. On a PS/2 button edge the idle loop flushes all pending
     `mouse_dx`/`mouse_dy` before `gui::on_mouse`, so a press cannot be
     dispatched at a pointer position the backlog had not reached yet
     (the missed Test-button clicks in smoke B).
  3. Serial ground truth: `[serial] [shell] > <line>` echo, `[gui] type
     '<c>' focus=… ssid_len=… pass_len=…`, `[gui] backspace focus=… len=…`
     — keystroke loss is now provable per character.
  4. Harness: `Type-Keys -Gui` / `Send-Bs -Gui` wait for the per-character
     proof before the next click (A/C field sequences).
- **Verification:** QEMU smokes A 7/7, B 14/14, C 14/14 (typing land
  byte-exact on the first try), D pass, E 13/13, F 11/11, PANIC 0 —
  consecutive green runs, no reruns needed.

## RESOLVED (v2.38.36): test radio was on by default — Wi-Fi pretended to work on machines with no radio
- **Status:** RESOLVED in v2.38.36 — real mode is the default; the
  simulated radio arms only via the `wifi sim` shell command.
- **Symptom:** every boot logged `radio: test-radio (sim)` and the
  Network window's `Scan`/`Connect` always succeeded against the three
  built-in APs — even on hardware with no 802.11 controller (the QEMU
  host here has none: `[wifi] card: none`), so the UI silently lied about
  capability.
- **Fix:** `wifi::init` detects a PCI network controller with class
  `02`/subclass `80` (`pci::is_wifi`, reported as `[wifi] card: <bdf>` /
  `card: none` and `wifi card:` / `card: none` in the GUI status line);
  default radio is `real` (`[wifi] radio: real (test radio off, shell:
  wifi sim)`); a real scan without a card is refused (`[wifi] scan: no
  wifi card`, GUI status `no card`) and an empty result renders the new
  `no networks found` hint. `wifi sim` / `wifi real` / `wifi` shell
  commands toggle/inspect the radio (`[wifi] test radio enabled (sim, 3
  APs)` / `test radio disabled`); B/C smokes arm it explicitly with
  `-SimRadio`, F proves it stays off by default.
- **Verification:** F 11/11 (honest refusal + hint + sim-off), B 14/14
  and C 14/14 over the explicitly-armed sim radio, PANIC 0.

## RESOLVED (v2.38.34): Wi-Fi stack bring-up — scan found nothing, association timed out, M1 panicked, DHCP never bound
- **Status:** RESOLVED in v2.38.34 — five independent faults in `src/wifi.rs`
  (plus one crypto and one driver bug), each isolated with a temporary
  serial diagnostic and verified by the C smoke (12/12).
- **Symptoms, in the order they surfaced:** `scan done (0 networks)` (the
  three APs were invisible); `connect <ssid>` → `connect timeout` with no
  `ap assoc …` line (the AP never answered association);
  `KERNEL PANIC: range end index 80 out of range for slice of length 64`
  as soon as EAPOL M1 was processed; after fixing that, handshake
  completed but `dhcp discover` retried to `dhcp timeout (link-local
  only)` forever with no `ap dhcp` reply.
- **Root causes:**
  1. `sta_rx_scan` started IE parsing at frame offset 38 while
     `fill_ap_body` writes IEs at 36 — every beacon/probe response failed
     the parse and was dropped.
  2. `ap_rx_probe` rejected an empty-SSID (wildcard) probe request against
     the AP's SSID length, so nothing answered a scan until a named probe
     arrived.
  3. `ap_rx_assoc` parsed the SSID IE at offset 32 (mid-IE — assoc fixed
     params are 4 bytes after the 24-byte header, so IEs start at 28);
     `parse_ssid_ie` returned `None` and the function returned silently.
  4. `prf512` wrote 4 × 20-byte HMAC-SHA1 blocks into the 64-byte PTK
     buffer (the last write is `out[60..80]`); the fix truncates the last
     block to the remaining bytes — standard PRF-512 behaviour.
  5. `ap_lan_dhcp` gated the received message type on OFFER(2)/ACK(5) —
     the types the AP *sends* — while stations send DISCOVER(1)/
     REQUEST(3), so every request was dropped before any log; it now maps
     DISCOVER→OFFER, REQUEST→ACK.
  6. (crypto, found on the way) `aes128_dec` had InvShiftRows reversed /
     wrong round order and `aes_key_wrap` deviated from RFC 3394 — both
    rewritten and pinned by the boot self-test vectors.
  7. (driver, found on the way) the e1000 RA MAC copy wrote 4 bytes into a
     2-byte slice — panic on the first received frame.
- **Verification:** scenario C on the release ISO — `scan done (3
  networks)`, `connect SecureNet (wpa2)` → `ap auth ok` → `auth ok,
  associating` → `assoc ok, waiting handshake` → `eapol M1/M2/M3` →
  `handshake complete, assoc SecureNet` → `bound ip=10.0.9.15` →
  `internet ok` → `state internet`; then disconnect and an open-network
  connect, 12/12 PASS, PANIC 0.

## RESOLVED (v2.38.34): every capital letter typed lowercase (shift state lost in the polled PS/2 path)
- **Status:** RESOLVED in v2.38.34 — shift snapshot (`interrupts::SHIFTED`)
  stored with the queued scancode.
- **Symptom:** GUI typing produced `secu…` instead of `SecureNet` (ssid
  length correct — 9 — but `wifi: no such network`, i.e. the bytes never
  matched); digits were unaffected, so it looked like a Wi-Fi bug.
- **Root cause:** on the polled path `ps2::feed_key` sets and clears
  `SHIFT_DOWN` at *drain* time, but `scancode_to_char` reads it at
  *dispatch* time — QEMU's `sendkey shift-s` delivers make, letter, break
  within one drain, so by the time the letter was dispatched `SHIFT_DOWN`
  was already false. The legacy `LAST_SCANCODE` path avoided this only
  because it handles shift and letter as separate loop events.
- **Fix:** `feed_key` stores the current `SHIFT_DOWN` into
  `interrupts::SHIFTED` whenever it queues a make code, and
  `scancode_to_char` reads the snapshot; the legacy IRQ path mirrors its
  shift events into the same snapshot for symmetry.
- **Verification:** scenario C — `connect SecureNet (wpa2)` is accepted
  (ssid bytes `53 65 63 75…`), `connect AIOS-Test (open)` likewise, both
  on the release ISO.

## RESOLVED (v2.38.34): wired probes framed wrongly / ICMP+DNS never answered
- **Status:** RESOLVED in v2.38.34 — `send_echo`/`send_dns` in `src/net.rs`
  pass the *payload* length to `start_frame` (they passed the total frame
  length, doubling the +20-byte L3 header accounting).
- **Symptom:** with a wired NIC attached, ICMP/DNS probes were malformed
  and the internet probe could not pass (`internet ok` was unreachable on
  the wired path; the globe stayed wrong until the fix).
- **Verification:** scenario B on the release ISO — `nic rtl8139`,
  `dhcp bound`, `state internet`, `manual check requested`, 10/10 PASS.

## OPEN (v2.38.36): no real Wi-Fi driver yet — `wifi real` is honest, not functional
- **Symptom:** `wifi::init` now detects a controller (`pci::is_wifi`, class
  `02`/sub `80`) and the default radio is real, but there is no 802.11
  controller driver behind `wifi.rs`. In real mode `start_scan`/`connect`
  refuse honestly: `[wifi] scan: no wifi card` / `connect` → `no wifi card`
  when the bus has no card, `[wifi] scan: no driver yet` / `connect` →
  `no driver` when one is present — both paths still count as a finished
  attempt with zero results, so the Network window shows `no networks
  found` instead of ever pretending connectivity.
- **Status:** honest reporting (no fake connectivity) was the v2.38.36
  goal; the driver itself is future work — the QEMU environment has no
  Wi-Fi device, so it cannot be developed or verified here yet.
- **Workaround:** shell `wifi sim` arms the test radio (explicit, logged)
  for development and smoke testing; all B/C smokes run against it.

## RESOLVED (v2.38.38): intermittent loss of PS/2 button events (coalesced press+release in one drain)
- **Status:** RESOLVED in v2.38.38 — button edge latching (`MOUSE_BTN_EDGE`)
  in `ps2::decode_packet`/`xhci::harvest_mouse` plus state replay in the new
  `main.rs::deliver_pointer`.
- **Symptom:** during QEMU smokes an occasional click (press/release pair)
  did not register — the expected `[gui] … click` line never appeared even
  though the pointer moved over the right widget (seen across scenarios
  before the dwell/verify hardening; reproducible only occasionally, and it
  never left a serial trace of a missing byte — because nothing was missing).
- **Root Cause:** QEMU (TCG stalls under `-display none`) delivers the press
  and its release inside one `ps2::drain()`, so `MOUSE_BUTTONS` ends where
  it started and `btn_changed = seq_changed && buttons != last` stays false —
  the main loop never delivered a press state. `gui.rs` dispatches clicks on
  the press edge (`if down != (prev & 0x01)`), so the click was silently
  lost while the pointer/globe position stayed correct.
- **Fix:** `decode_packet`/`harvest_mouse` latch `prev & !cur & 0x07` into a
  `MOUSE_BTN_EDGE` atomic consumed by the main loop; when an edge is pending
  `deliver_pointer` replays up to three states (stale release → press
  carrying dx/dy → final release). Dead xHCI constants
  (`REQ_HID_GET_REPORT`, `IFACE_DIR_IN`, `USBSTS_HCE`) removed with the
  v2.38.37 probe.
- **Verification:** deterministic zero-dwell repro (both `mouse_button`
  lines in one HMP write, globe at 1266,786): old ISO **0/10 clicks, zero
  `btns=` lines**, v2.38.38 **10/10** — each click logs `btns=0x1` →
  `[gui] tray globe click` → `btns=0x0`; smokes A,B,C,D,E,F,H,I,J,M green,
  no panics in 14 serials. The harness `Click-Vfy` dwell stays as a
  QEMU-timing cushion, no longer a correctness workaround.

## OPEN (v2.38.34): QEMU CMOS is process-volatile — persistence proof must stay inside one QEMU run
- **Symptom:** net settings saved to CMOS are lost when QEMU exits; a
  second QEMU process starts with `config defaults (no valid cmos)` again.
  On real hardware the RTC/CMOS retains them.
- **Workaround/proof:** the A2 smoke saves a static config, then issues a
  warm HMP `system_reset` *within the same QEMU process* and greps for
  `config loaded from cmos` plus the second `static ip` line (count = 2).

## RESOLVED (v2.38.37): `real_file_io::test_recovery_log_entries` failed on every run (raw bincode records split on `0x0A`)
- **Status:** RESOLVED in v2.38.37 — records now framed as
  `ENTRY:<lowercase-hex>\n` (`encode_hex`/`decode_hex` in
  `aios-persistence/src/recovery.rs`); legacy raw lines still parse
  through the existing bincode fallback.
- **Symptom:** `assertion left == right failed (left: 0, right: 1)` at
  `tests/real_file_io.rs:105` — `get_pending_entries()` returned nothing
  even in isolation (3/3 red), not only under parallel load as earlier
  believed.
- **Root cause:** `log_entry` appended the raw bincode bytes plus `\n`,
  and the reader split lines on `\n` — but bincode output routinely
  contains `0x0A` (the current Unix-ms timestamp `1791172498541` has one
  in byte 3), so the record was split mid-entry, deserialization failed
  and every pending entry silently vanished. Time-dependent: it was
  green whenever no serialized byte happened to be `0x0A`, red otherwise.
- **Verification:** `cargo test -p aios-integration-tests --test
  real_file_io` 12/12, `cargo test -p aios-persistence` green, full
  `cargo test --workspace` green.

## RESOLVED (v2.38.36): flaky keyboard loss during GUI entry / field typing (single-slot scancode buffer)

## RESOLVED (v2.38.37): `aios-live-update::cow_live_update::tests::test_recover_from_crash` failed under parallel `cargo test --workspace` (same framing bug as the recovery log)
- **Status:** RESOLVED in v2.38.37 — the `ENTRY:<hex>` framing fix in
  `aios-persistence/src/recovery.rs` covers this test too; the fix itself
  shipped with the v2.38.37 commit while this BUGS entry stayed open (the
  sibling `real_file_io` entry was closed at release time, this one was
  missed). Added the regression test
  `test_entry_framing_survives_newline_bytes`, which reproduces the old
  failure deterministically and proves the new framing prevents it.
- **Symptom:** occasionally `assertion left == right failed (left: [],
  right: [42])` at `aios-live-update/src/cow_live_update.rs:231`; the test
  and its whole crate passed in isolation (v2.38.34 gate run: 1 failure,
  then `cargo test -p aios-live-update` green 3/3).
- **Root cause:** not a load race — the same time-dependent corruption as
  `real_file_io`: `recover_from_crash()` reads records through
  `get_pending_entries()`, and `log_entry("hotswap_start", "block_42")`
  wrote a raw bincode record delimited by `\n`. The serialized record
  contained `0x0A` (a byte of the Unix-ms timestamp — exactly the
  `real_file_io` mechanism), the line split mid-record, deserialization
  failed, the pending list came back empty → `recovered = []` instead of
  `[42]`. The failure depended only on the current time, not on load —
  the "parallel workspace" correlation in the earlier entry was spurious.
- **Verification:** `cargo test -p aios-live-update` 23/23,
  `cargo test -p aios-persistence` 13/13 (including the new regression
  test), clippy 0 warnings.

## RESOLVED (v2.38.33): real-hardware pointer runaway — cursor pinned bottom-left, task-bar flicker, input log storm
- **Status:** RESOLVED in v2.38.33 — runaway gate (`gui::input_allowed` /
  `tui::input_allowed`) + aggregated movement logging.
- **Symptom (laptop booted from the USB stick, GUI mode, PS/2 touchpad and a
  USB mouse attached):** the mouse arrow constantly drifts into the
  bottom-left corner and stays there; the `ring3 client` task-bar button in
  that corner blinks (phantom clicks/hover from the stuck stream); over time
  the machine drags and eventually raises `KERNEL PANIC`.
- **Root cause:** a pointer stream that keeps pushing the already-clamped
  cursor further into the same edge (desynced PS/2 touchpad packets and/or a
  misbehaving device behind real xHCI silicon) is indistinguishable from real
  motion, and every packet cost three things: a `[serial] … mouse dx=… dy=…`
  line (on hardware with no serial reader each line busy-waits the UART dry —
  dozens of lines per second add up to seconds of pure spin per second), a
  formatted TUI log line in the TUI band, and a full GUI repaint. Garbage
  button bits produced real clicks on the task bar under the pinned cursor —
  that is the blinking `ring3` button.
- **Fix:** the idle loop asks the active screen owner `input_allowed(dx, dy)`
  *before* any logging or rendering: 60 consecutive packets that push an
  already-clamped cursor further into an edge switch the pointer input off —
  `[gui] pointer runaway: input suppressed (60 packets pushing into the edge)`
  — and it re-arms only when a moving packet pushes away from the edge —
  `[gui] pointer runaway released` (button-only reports stay swallowed while
  suppressed, so the phantom stream cannot click the task bar). Movement
  logging is aggregated to at most one line per band per second
  (`[serial] ps2 mouse id=0x00 +N pkts dx=… dy=…`,
  `[serial] usb mouse +N pkts dx=… dy=…`); button changes keep the original
  per-report format. `leave()` clears the gate state.
- **Verification:** dedicated QEMU gate run (monitor port 45634): cursor
  parked at the left edge + 70 one-pixel leftward packets → exactly
  `pointer runaway: input suppressed (60 packets pushing into the edge)`,
  then one rightward packet → `pointer runaway released`, PANIC 0. Full
  v2.38.33 smoke unchanged: 12/12 `[gui]` lines, 9/9 pixel probes, clean
  aggregates (no zero-delta entries).

## RESOLVED (v2.38.33): long-run heap OOM — freelist coalesced only with the list head
- **Status:** RESOLVED in v2.38.33 — address-sorted freelist with full
  two-sided coalescing, heap grown 2 → 4 MiB, boot-time fragmentation
  self-test.
- **Symptom:** long real-hardware sessions eventually raise
  `KERNEL PANIC: memory allocation of N bytes failed` with no code change to
  explain it — the reported "over time the logs seem to overflow and it
  panics".
- **Root cause:** `FreeListAllocator::dealloc` merged a freed block only with
  the *head* of the free list. Interleaved lifetimes (a held buffer freed
  while another block sits at the head — e.g. transient `format!` labels
  churning across GUI renders) accumulated adjacent-but-unmerged fragments
  until a medium allocation returned null even though most of the 2 MiB heap
  was free; Rust's alloc-error path then panics.
- **Fix:** the free list is kept sorted by address — `dealloc` inserts in
  order and coalesces with *both* neighbours when they are adjacent, `alloc`
  leaves split remainders at their original address so the order survives.
  `HEAP_SIZE` 2 → 4 MiB (the GUI backbuffer at `HEAP_START + 4 MiB` is
  abutting but page-disjoint). New `heap::fragmentation_selftest()` at boot:
  carves 24 × 96 KiB blocks, frees them in allocation order — the exact
  pattern that used to fragment the old allocator — then re-acquires 1.5 MiB
  contiguously through `try_reserve_exact` (no panic on regression) and logs
  `[serial] heap: fragmentation self-test ok` (smoke-grepped) or `FAILED`.
- **Verification:** v2.38.33 QEMU smoke — `fragmentation self-test ok` in
  serial, no `FAILED`, PANIC 0; kernel+workspace clippy/fmt/tests green.

## RESOLVED (v2.38.30): mouse deltas lost when several reports arrive between two input polls
- **Status:** RESOLVED in v2.38.30 — both input bands accumulate instead of
  overwrite: `ps2::decode_packet` and the xHCI `harvest_mouse` handler
  `fetch_add` into accumulators, and the idle-loop poll drains them with
  `swap(0)` (`ps2::mouse_dx/mouse_dy`, `xhci::take_mouse_delta`). The xHCI
  latest-report atomics stay as-is for the HID diagnostics tab.
- **Symptom:** large/fast mouse moves landed short or on the wrong axis. The
  first v2.38.30 smoke run issued `mouse_move -136 -84` and the GUI click
  logged at (631,400) instead of the expected (504,316) — exactly one
  127-pixel chunk missing on X (−136 → −9) and the whole delta missing on Y
  (−84 → 0); the next move (200,122) showed the same pattern (200 → 73,
  122 → 0). Small deltas (≤127 per axis, one packet) were always correct.
- **Root cause:** both bands published *the newest* report into plain
  atomics (`MOUSE_DX.store`) and the idle loop read them once per sequence
  change. The PS/2 controller splits a movement larger than one packet into
  consecutive packets; when more than one landed between two polls, the
  earlier packet's contribution was overwritten before anyone read it — a
  silent, timing-dependent loss.
- **Verification:** on v2.38.30 the same `mouse_move -136 -84` followed by
  `(96,-36)` lands the click at exactly (600,280) in the serial log (the
  cumulative sum of both deltas); the rest of the QEMU smoke is unchanged
  (PANIC 0, 6 resumed cycles).

## RESOLVED in v2.38.18: real-hardware (MSI) boot page fault in the xHCI step
- **Status:** RESOLVED in v2.38.18 (map the whole BAR aperture + bounds checks)
- **Symptom:** MSI boots crash at the xHCI step on fresh images too:
  `PAGE FAULT: addr=0xffffff00200ed028 ip=0xffffffff8000e81c err=0x2` (write to
  a not-present supervisor page). The same virtual address faulted on v2.38.16
  (ip=0xffffffff8000c75f), so this is a deterministic bug, not a stale stick.
- **Root cause:** disassembly of the release ELF at the crash IP pins the
  faulting instruction `movl $0x1, 0x28(%r12,%rax)` — the
  `mmio32w(candidate + ERSTSZ, 1)` probe during the runtime-register search.
  With `%r12` = mapped xHCI window base and `%rax` = the controller's RTSOFF
  register (base+0x18, masked), the write lands at window+0xED028. The MSI xHCI
  reports **RTSOFF = 0xED000**, far beyond the previous fixed `map_mmio(bar,
  0x8000)` window. QEMU's `qemu-xhci` reports RTSOFF = 0x1000, so the mapping
  size had only ever been validated against emulation. (The earlier v2.38.16
  "IP one byte inside a movzbl" observation was a linear-disassembly artifact;
  the older ELF reaches the same ERSTSZ write through a different relative IP.)
- **Fix:** `pci_bar_size()` probes the BAR aperture from PCI config (write-
  all-ones mask, 32/64-bit aware); `map_mmio` now maps the aperture clamped to
  `[0x8000, 1 MiB]`; the runtime-candidate loop and the doorbell offset are
  bounds-checked against the real mapped range before any MMIO write.
- **Verification:** serial on v2.38.18+ prints `[xhci] dbg bar=... size=...`
  with `map=N/N/N`; revalidate on the MSI (expected), QEMU smoke unchanged.

## RESOLVED (v2.38.19): USB mouse cursor could be partially erased by the TUI dashboard redraw
- **Status:** RESOLVED in v2.38.19 — the interactive TUI composites the cursor
  last: every panel repaint (`tui::render()`) finishes by redrawing the 8x8
  arrow on top, so a cursor parked over the panel, the status bar or the bottom
  strip survives all refreshes and only moves on a real mouse delta.
- **Symptom:** the 8x8 arrow cursor is drawn directly on the framebuffer
  overlay. The on-screen panel and the bottom glyph strip repaint every second
  (a `PANEL_BG`/background fill covers the whole row), so a cursor parked under
  them disappeared until the next mouse delta redrew it.
- **Workaround (pre-fix):** move the mouse; the cursor reappears. The
  serial/input path was unaffected.

## RESOLVED (v2.38.23): GUI flickers on a real panel + Windows-key (extended scan code) kernel panic

- **Status:** RESOLVED in v2.38.23.
- **Symptom (real hardware, MSI):** the v2.38.22 windowed GUI flickered on the
  laptop panel, and pressing an "extra" key (most notably the Windows key) hard
  crashed the kernel.
- **Root cause / fix:**
  - Flicker — `gui::render()` redrew the entire framebuffer at ~20 Hz (every
    cadence tick) plus after every mouse report. Now rendering is damage-based:
    every mutation marks a dirty rectangle (`Rect`/`DIRTY`,
    `dirty_all`/`dirty_rect`/`dirty_window`), the renderer repaints only regions
    intersecting the damage, and continuous paths (cursor, drag, live
    System/Uptime telemetry) mark only their own rectangles via
    `mark_live_dirty()`. An idle frame no longer touches the whole framebuffer.
    The ~100 Hz IRQ `interrupts::draw_timer_bar()` was a second flicker source
    on top of the GUI and is now skipped while `gui::active()`.
  - Win-key panic — extended scan codes (0xE0/0xE1 prefixes, e.g. Win = 0x5B)
    used to fall through to the GUI/TUI ASCII tables and index out of bounds.
    They are now consumed at the source on both input paths: `ps2::feed_key`
    keeps a one-key `EXT` latch (the extended byte plus its payload are
    dropped), and the `LAST_SCANCODE` (IRQ) band in `idle_loop` has a matching
    `last_sc_ext` filter. `ps2::KEY_SCANCODE`/`KEY_SEQ` only ever carry plain
    set-1 codes.
  - Invisible crashes — since the MSI board has no serial and the framebuffer
    console print is gated while the GUI owns the screen, a panic looked like a
    frozen desktop. `console::panic_report`/`panic_screen` now paint
    `KERNEL PANIC: …`/`FATAL …` straight to the framebuffer (lock-free,
    allocation-free, bypassing the GUI gate), wired into `#[panic_handler]` and
    `interrupts::fatal`/`fatal_with`.
  - Bonus fix found along the way: `gui::text_line` drew every window's body
    text at absolute column x=8; it now draws inside its own window at
    `win.x + 8`.
- **Verification:** QEMU monitor smoke (UEFI/OVMF): after entering the GUI,
  screendumps 1 s apart are byte-identical in the static desktop area and the
  gated timer-bar corner while the live System window pixels change (repaints
  confined to the dirty region); `sendkey meta_l` + `meta_r` produced zero
  `KERNEL PANIC`/`FATAL` lines and `[serial] tick` kept advancing (496 s).

## RESOLVED (v2.38.25): ring-3 client window hidden under the built-in stack

- **Status:** RESOLVED in v2.38.25 (`raise_clients()` at `gui::enter()`).
- **Symptom:** the first QEMU run of the new `SYS_GUI` demo logged
  `[serial] [gui] ring3 pid 5 registered client window 0 (96x64)`, but the
  screendump showed only the top 16 rows of the 96×64 body — pixel diff vs the
  telemetry boxes was 96×16 instead of 96×64.
- **Root cause:** client windows register while the console still owns the
  screen (long before `gui` is ever run), so their `WINS` slot sits below every
  built-in window; `enter()` then spawned Welcome/System/Clock *on top* of them
  (z-order is slot order, last drawn = front), and `present_client` only marks
  damage — it never re-raises a window that still exists.
- **Fix:** `enter()` now raises all registered client windows to the z-front
  via `raise_clients()` (descending slot order so the `bring_to_front` shifts
  cannot invalidate an index not yet moved) before the first render.
- **Verification:** QEMU monitor smoke (UEFI/OVMF): the client body sits at
  exactly (592,284)–(687,347) = 96×64 = 6144 px of a single colour that
  changes across screendumps (rotating fill); two frames 1 s apart differ only
  inside the client + live-telemetry boxes (bbox (592,284)–(725,389)); zero
  `KERNEL PANIC` lines and `[serial] tick` advanced to 499 s.

## RESOLVED (v2.38.24): residual tearing / partial frames on the panel

- **Status:** RESOLVED in v2.38.24 (true double buffering + dirty-rect publish).
- **Symptom:** with damage-based repaint (v2.38.23) the panel was still written
  straight to VRAM in several passes per frame, so a panel refresh that scanned
  mid-render could still catch half-painted rows (tearing), and the fixed ~20 Hz
  cadence made live telemetry visibly stepped.
- **Root cause / fix:** rendering is now two-stage. All painting runs into a RAM
  backbuffer (`Framebuffer::from_ram`, dense same-format surface) that holds the
  complete desktop; only after the frame is fully painted is the damage rectangle
  published to VRAM by `Framebuffer::blit_region` — exactly one
  `copy_nonoverlapping` per scanline. The panel therefore only ever scans a
  complete previous frame or a complete new one: no flicker, no torn rows.
  `idle_loop` drives the GUI on its own every-tick (≈100 FPS) gate instead of the
  shared 20 Hz gate.
- **Known tradeoff:** the backbuffer pins screen-size RAM for the whole uptime
  (4 MiB at 1280×800; ~8 MiB at 1920×1080; allocated from the frame allocator,
  never freed — consistent with the bump allocator). On tiny-memory systems the
  map may fail: `ensure_backbuffer` then sets `BACKBUF_FAIL` and the GUI degrades
  to the v2.38.23 direct-VRAM renderer with the same damage logic (logged
  `[serial] gui backbuffer …` only on success).
- **Verification:** QEMU monitor smoke (UEFI/OVMF) logs
  `[serial] gui backbuffer 4000 KiB at 0xffffff0000400000`; two screendumps 1 s
  apart differ in only 832 of 1,024,000 pixels, all inside the live-telemetry
  box (606,326)–(727,389) — 99.92% byte-identical, i.e. no full-frame redraw and
  no partial rows; `sendkey meta_l/meta_l/meta_r` produced zero panic lines and
  `[serial] tick` advanced to 470 s.

## OPEN (v2.38.22): kernel GUI is a demo desktop — no WM task, no multi-instance windows

The windowed GUI (`gui` command) is functionally complete for a demo but is
explicitly a first step:

- **Windows are kernel-internal only** — *partially resolved in v2.38.25*:
  ring-3 tasks can now create/present their own windows through the `SYS_GUI`
  CREATE/PRESENT gate (the kernel composites their buffers, see RESOLVED
  v2.38.25). Still open: an IPC-bus variant so host `aios-process-mgr` tasks
  can do the same without `int 0x80`, and a WM task owning focus/z-order policy.
- **Resize/minimize/maximize** — *resolved in v2.38.27 (resize) and v2.38.28
  (minimize/maximize)*: drag-resize on every window, the full title-bar cluster
  (minimize/maximize/close), minimized windows hidden from render/input with dim
  task-bar buttons restored by click, and a stable task-bar layout
  (`taskbar_slots()`/`kind_rank`) so buttons cannot move under the pointer after
  a focus shuffle.
- **One instance per window kind** — `MAX_WINS = 8` static slots, z-order
  shuffles slots; multi-instance apps (two Welcome windows) are not supported,
  and window policy still lives in the kernel rather than in a WM task.
- The widget set now covers buttons and, since v2.47.0, text fields, lists,
  scrollbars and dropdown menus, plus checkboxes (v2.63.0), radios (v2.64.0) and
  a slider (v2.67.0), all on a per-window form store (v2.65.0) with
  host-generic key routing (v2.66.0) and a kernel clipboard (v2.68.0); still no
  scalable font.

Watch: text is drawn through the PSF 8x8 glyph path, so UTF-8 text fields
substitute `?` for non-ASCII scalars until a scalable font lands; keyboard
typing stays ASCII because the scan-code tables are US-layout ASCII.

## OPEN (v2.38.20): lid heuristic must be calibrated from the MSI EC RAM dump
- **Status:** OPEN — board-specific constants pending real-hardware boot
- **Symptom:** `lid.rs` pins the lid switch by scanning the ACPI EC RAM for the
  first bit flip, but both the EC RAM offset *and* the open/closed polarity are
  board-specific. On the MSI the serial `[ec]` 256-byte dump must be inspected to
  pin the real offset/bit and flip `LID_OPEN` polarity if needed (`lid_detail()`
  already prints `1@0x..b` for calibration). Until then the TUI `lid=` value may
  be wrong or stuck.
- **Workaround/fix direction:** boot v2.38.20 on the MSI, read `[ec] dump_full`
  rows, locate the byte that flips with the lid, set the offset/bit (and
  polarity) constants, then verify `lid=0/1` on the laptop.

## OPEN (v2.38.20): touchpads on SMBus/I2C only (no PS/2 aux) fall back to keyboard-only
- **Status:** OPEN
- **Symptom:** some modern laptops expose the touchpad over the system
  management bus (e.g. Elan/HID-I2C) and leave the PS/2 aux port empty. `ps2.rs`
  then logs at most `i8042 ready (kbd+mouse …)` with no aux device and the
  touchpad stays dead until a USB-legacy mouse or a future SMBus/I2C driver
  exists.
- **Workaround/fix direction:** confirmed via `[ps2] aux/mouse up` — pairing a
  `ps2mouse=id0x..` read is the hardware confirmation. A later milestone adds an
  HID-over-I2C/SMBus probe.

## RESOLVED (v2.38.20): ACPI RSDP dereference raised #GP(0) — Limine RSDP is already HHDM-offset
- **Status:** RESOLVED in v2.38.20
- **Symptom:** on QEMU the kernel crashed right after the first LAPIC tick with
  `GENERAL PROTECTION FAULT rip=… err=0x0` before any `[acpi]` line, and after
  the first fix the XSDT walk page-faulted (`PAGE FAULT: addr=0x1f77d0ec`,
  physical address of the XSDT length slot).
- **Root cause:** Limine hands the RSDP pointer already carrying the HHDM offset
  (`rsdp = 0xffff80001f77e014`), so the old `physical_to_virtual(rsdp)` applied
  the offset twice → non-canonical `0xffff0000_1f77e014` → #GP(0). The follow-up
  XSDT length read faulted because `find_entry` dereferenced the *physical* root
  address without the HHDM offset at all.
- **Fix:** `acpi.rs::virt_addr()` accepts either form (raw physical or already
  offset), and `find_entry` maps the root table through
  `memory::physical_to_virtual` before reading its header/entry slots; FADT
  fields already went through the mapping. Boot now logs `[acpi] rev=2 XSDT@…`
  and `fadt rev=1` on QEMU.
- **Verification:** QEMU smoke (v2.38.20) reaches the idle loop with all four
  platform modules logged; revalidate on the MSI.

## OPEN (v2.38.16): QEMU `-display none` screendumps repeat console rows vertically
- **Status:** OPEN — environment/test-harness quirk, kernel is unaffected
- **Symptom:** in QEMU under `-display none`, `screendump` renders the GOP
  console region (y < text_height) with a 16-pixel-period vertical repeat: one
  short console line appears duplicated down the whole console area, so a
  one-shot overlay such as the 8x8 mouse arrow is not visible in screenshots.
- **Evidence it is a render-path quirk, not a kernel defect:** the mouse smoke
  (v2.38.16) proved both ends independently — serial shows
  `usb mouse btns=0x0 dx=40 dy=25` after a monitor `mouse_move 40 25`, and a
  kernel framebuffer readback of the painted 8x8 tile reproduces the arrow
  bitmap 1:1. The TUI dashboard (redrawn every second) does render live in the
  same screendumps — only the console region is repeated.
- **Workaround/fix direction:** accept serial + readback as the QEMU proof and
  validate the cursor visually on real hardware (MSI); optionally re-check with
  a real display backend (e.g. `-display gtk`) when a window is available.

## RESOLVED: "black screen" when the kernel graphics/TUI start (investigation, no defect found)
- **Status:** RESOLVED in v2.38.13 (hardening + boot-time verification)
- **Symptom (hypothesis):** a blank/black GOP framebuffer under the TUI and
  console. **Not reproducible** — rendering was verified good in QEMU smoke runs
  and on the MSI (v2.38.11 dashboard), so the concern was treated as a
  prophylactic hardening task.
- **Findings (fake-fix guard):** Limine hands the kernel a framebuffer whose
  `address` **already carries the HHDM offset** — the protocol states "all
  non-NULL pointers point to the object with the Higher Half Direct Map offset
  already added", and `limine` actually sets
  `fb.address = fb_phys + direct_map_offset`. AIOS writes through that pointer
  as-is (`Framebuffer::new` → `base_addr()`), so adding `physical_memory_offset`
  *again* would double-shift the pointer and fault. Limine maps the HHDM
  (incl. the framebuffer region) as `-rwx`; `NO_EXECUTE` is therefore not
  present on VRAM pages by design — a "must be PRESENT|WRITABLE|NX" transplant
  from another codebase is not applicable here.
- **Actions taken in v2.38.13:** `memory::verify_region()` walks the live page
  tables over the whole `pitch * height` VRAM range and the boot log now shows
  `framebuffer address`, `framebuffer pages: N present, M writable, K total`;
  the direct colour test became `framebuffer::direct_test()` writing strictly
  through `core::ptr::write_volatile` with pixel addressing by the physical
  stride (`pitch / bytes_per_pixel`) plus a `sfence`+readback of pixel (0, 0);
  `psf.rs` adds `no_std` PSF1/PSF2 parsing and a boot round-trip check.
- **Regression guard:** boot must log `framebuffer pages: <present==total>
  present, <writable==total> writable`, `direct colour test OK (readback …)`
  and `[psf] PSF2 w=8 h=8 glyphs=128 'A'=match`.

## RESOLVED: `#GP err=0x28` at `iretq` on the first hardware timer tick — Limine CS/SS never reloaded
- **Status:** RESOLVED in v2.38.12
- **Symptom (QEMU after `sti`, and real hardware):** the first timer IRQ
  (`vector 0x90`, LAPIC timer; previously `vector 32`, PIT) entered the handler
  fine, `fatal()` reported `GENERAL PROTECTION FAULT` with the fault at the
  `iretq` in the irq stub. The frame looked sane: `vector=0x90 error=0`
  `rip` inside the (\`sti\`-guarded) boot probe, `cs=0x28`, `ss=0x30`,
  `rflags=0x10246`. The saved frame had Limine's selectors, not AIOS's.
- **Root cause:** Limine hands off the boot CPU with `CS=0x28/SS=0x30`
  (selectors into Limine's own GDT, valid kernel code/data descriptors). AIOS
  installs its own GDT (`lgdt`) but — until this fix — never reloaded CS/SS,
  so the CPU kept running on Limine's *cached* descriptors (legal in long
  mode). The first interrupt then pushed the *saved* selector values
  `cs=0x28/ss=0x30` into the interrupt frame, and `iretq` re-validated
  `CS=0x28` against AIOS's GDT where slots 5/6 hold the **TSS descriptor** →
  `#GP err=0x28`. Boot proceeded only because long mode never re-reads the
  segment descriptors until a load/far-return/`iretq` forces it.
- **Fix:** `aios_reload_segments` (`gdt.rs`) runs after `lgdt` and now
  reloads `ss=0x10` plus a far return into `CS=0x08` through AIOS's own GDT.
  Interrupt frames now save `cs=0x8/ss=0x10`; `iretq` validates them fine.
  Verified in QEMU: `[lapic] tick cs=0x8 ss=0x10` on the first firing, then
  thousands of ticks with no fault.
- **Also explained:** the v2.38.0 "PIT IDT gate corruption" GP#13 on real
  hardware and the QEMU LAPIC-timer GP in this session were both this same
  defect — the "corrupt byte" and "24 vs 40-byte frame" theories were
  symptoms. The v2.38.5 top-right PIT bar staying invisible on the MSI is also
  explained: the first PIT tick #GP'd inside `iretq` before `draw_timer_bar`
  could ever run.
- **Regression guard:** boot must log `boot selectors cs=0x28 ss=0x30
  ds=0x30` then `[lapic] tick cs=0x8 ss=0x10`; HW ticks must accumulate with
  no fatal.

## RESOLVED: demo IPC ping-pong silently misrouted (no `[ipc]` lines ever logged)
- **Status:** RESOLVED in v2.38.11
- **Symptom (QEMU and MSI, v2.38.9-10):** the ring-3 send/receive demo runs
  (`u1`/`u2`/`*` echo every round, all sleep/wake cycles) but the `[ipc]
  send/recv` proof lines never appear, no matter how long the OS runs; the IPC
  row of the v2.38.11 dashboard stayed flat at sent=0/recv=0.
- **Root cause:** the `SYS_SEND` destination baked into the demo machines was
  a `PID_*` constant (1/2), but at runtime `current_pid()` returns the task's
  **scheduler slot** (2/3/4 — the kernel worker owns slot 1). `user::init()`
  spawned the programs in the order **A, C, B**, so A landed on slot 2, B on
  slot 4. A's send targeted `pid 2` = its own slot → `src == dst`, dropped
  silently by `send()`; B's send targeted `pid 1` = the kernel worker's
  mailbox, which nothing drains. Mailbox depth is 16, so the ping-pong could
  never complete a single delivery — the counter that triggers the `val % 8`
  sampling never moved.
- **Fix:** `user::init()` now spawns strictly A → B → C (slots 2/3/4) and the
  demo machines send to the explicit peer-slot constants `SLOT_A = 2` /
  `SLOT_B = 3` instead of `PID_*`. The doc comment on `init()` warns that
  changing the spawn order silently breaks IPC.
- **Regression guard:** a smoke run must show `[ipc] send …` + `[ipc] recv …`
  at `val=8` (QEMU ~10 s); the dashboard IPC row must show increasing
  sent/recv totals.

## RESOLVED: ring-3 demo pid3 parked in a busy spin and froze the OS on PIC-less boards
- **Status:** RESOLVED in v2.38.10
- **Symptom (MSI, v2.38.9):** after ~8 demo rounds the log stops at
  `[ktask] alive #8` … `[sched] pid3 woke`; the 2 Hz heartbeat square
  freezes; green okay-square copies are visible strung up the screen.
- **Root cause (two bugs):**
  1. `build_pid3` ended in `jmp $` (infinite spin). On boards without the
     8259 PIC the scheduler cannot preempt a running task, so a busy-spinning
     ring-3 task never yields → `idle_loop` (the software-tick source and
     the heartbeat) never runs → `TICKS` stalls, sleeping pid1/pid2 never
     wake and the whole kernel looks frozen. In QEMU the hardware PIT
     preempts, which is why this was never caught: **no preemptive
     timeslicing exists on PIC-less hardware** — the kernel is cooperative
     there.
  2. `scroll_up` memmoved the entire framebuffer, dragging copies of the
     bottom-right heartbeat overlay (and the top-right PIT bar) up with every
     console scroll — the "moving green squares".
- **Fix:** pid3 now loops back to its sleep cycle instead of parking
  (`jmp_self` removed), so it keeps yielding and the tick economy stays
  alive forever. The console reserves the bottom `GLYPH_H` row for the
  heartbeat overlay and `scroll_up` is bounded to the console region, so
  overlay pixels are never scrolled/ghosted.
- **Regression guard:** no demo task may end in a busy loop; keep every
  ring-3 program yielding (`SYS_SLEEP`) at some cadence.

## RESOLVED: PIT IRQ0 never arrives on the MSI laptop — 8259 PIC dead in UEFI APIC mode
- **Status:** RESOLVED in v2.38.12 by the LAPIC timer (was CONFIRMED in
  v2.38.6-7, mitigated by the software-tick fallback)
- **Symptom:** boot completes (all 14 steps; three ring-3 tasks run,
  `getpid`/`write` work, each sleeps 20 ticks), then text stops at
  `[sched] idle`. `[tick]`, `[sched] pid N woke` and the 2 Hz heartbeat
  never appear. The v2.38.5 top-right PIT bar stays height-0 (invisible)
  on the MSI.
- **Confirmation:** with the v2.38.6 software-tick fallback the MSI boot no
  longer freezes — `[ktask] alive` advances, all three ring-3 tasks wake,
  run and sleep in a cycle, proving the scheduler was healthy all along and
  only the hardware timer IRQ was missing. `[sched] idle` was rate-limited
  to 1/s in v2.38.7 (the fallback printed ~100 idle lines/s).
- **Root cause:** the legacy 8259 PIC does not deliver IRQ0 to the CPU on
  this UEFI laptop (the line is routed via the unprogrammed IO-APIC),
  so `TICKS` never changes. All follow-on symptoms cascade from a frozen
  tick counter.
- **Resolution (v2.38.12):** the Local APIC timer (`lapic.rs`) now delivers
  real hardware ticks at 100 Hz on vector `0x90`, completely independent of
  the 8259 PIC — no IO-APIC programming needed, every x86/x86-64 CPU has a
  Local APIC. The PIT countdown stays as the calibration source and as the
  software-tick fallback `IRQ32_SEEN` still guards against.
- **Proof path added in v2.38.6:** boot now prints on-screen
  `[probe] irq32_seen=.. ticks=..->.. (delta N)` after a ~120 ms PIT
  countdown; `ticks delta 0` + `irq32_seen false` confirms the dead PIC.
- **Mitigation (still shipped as fallback):** `idle_loop` software-tick
  fallback — when no timer IRQ has ever been seen, idle polls the
  always-running PIT countdown for one tick period (~10 ms) and increments
  `TICKS` itself, driving sleeps, `[tick]` and the heartbeat on any board.
- **Regression guard:** `IRQ32_SEEN` distinguishes a working PIC
  (`hlt` path, hardware ticks) from a dead one (poll path); no double
  counting. `tui.rs` shows `HW-LAPIC`/`HW-IRQ`/`SOFT` so the active tick
  source is visible on the dashboard.

## DIAGNOSTIC: v2.38.5 indicators — frozen CPU vs wedged console (superseded)
- **Symptom:** boot completes on the MSI laptop (all 14 steps; three ring-3
  tasks run, `getpid`/`write` work, each sleeps 20 ticks), then text output
  stops at `[sched] idle`. No `[sched] pid N woke`, no `[tick] 1s`, and the
  heartbeat square appears steady. Because all text goes through the
  console/serial lock, a frozen screen is ambiguous.
- **Diagnosis added in v2.38.5** (bypasses the console lock):
  - A cycling PIT tick bar (top-right, grows/shrinks every IRQ) proves the
    timer ISR keeps firing when the console is wedged.
  - The heartbeat now blinks at 2 Hz instead of ~100 Hz (per-iteration toggles
    integrated into a steady-looking fill).
- **Interpretation:** PIT bar cycles = CPU alive, console lock wedged (focus
  on `CONSOLE_LOCK` holders). Heartbeat visibly blinks = idle alive, ticks
  advancing. Both static green = machine actually hung (PIT stopped), e.g.
  `cli` left set or the idle switch corrupted RFLAGS.
- **Open question:** who, if anyone, holds `CONSOLE_LOCK` indefinitely after
  the last task sleeps? Idle is ring-0 and the ISR guard
  (`sched.rs:258`) forbids switching ring-0 tasks mid-print, so the classic
  preempt-while-holding path should be closed; the RFLAGS/IF state after the
  `aios_restore_ring0` switch into the fabricated idle frame is unverified.

## RESOLVED: v2.38.4 kernel never compiled after ring-3 restore commits
- **Status:** FIXED in v2.38.4
- **Symptom:** all `cargo build --workspace` invocations passed but the
  bare-metal kernel did NOT compile (`aios-kernel` is not a workspace
  member); every USB re-flash silently shipped the stale 2026-09-24 ISO.
  The on-screen behaviour never changed regardless of source edits, and
  diagnostic work blamed the hardware for too long. The framebuffer
  self-check (green square, bottom-right) was visible because it predates
  the breakage.
- **Root cause (3 corruption spots from a bad merge):**
  1. `aios-kernel/build.rs` — second raw asm string was unterminated
    (`"#,` missing) and its `asm.push_str(` closing `);` was lost;
    `aios_handler_table` also re-declared inside the string.
  2. `aios-kernel/src/sched.rs` — `*frame = incoming;` + an extra `}`
    located after the end of `schedule()`.
  3. `aios-kernel/src/interrupts.rs` — `fatal`/`halt`/`read_cr2`
    duplicated (E0428); `main.rs` had `mod interrupts;` + a redundant
    `use crate::interrupts;` (E0255).
- **Fix:** properly terminated the asm raw string, deleted the dead code
  and duplicates, removed the redundant `use`, ran `cargo fmt` on the
  crate, and rebuilt the ISO from the current source.
- **Regression guard:** the kernel must be built with `cargo build
  --manifest-path aios-kernel/Cargo.toml --target x86_64-unknown-none`
  (NOT just `cargo build --workspace`, which excludes it). The ISO is
  produced by `aios-kernel-run` with `AIOS_SKIP_QEMU=1`.

## DIAGNOSTIC: v2.38.3 boot progress strip + blinking heartbeat (real hardware, no serial)
- **What was observed:** on the MSI laptop the framebuffer self-check probe
  (green 8x8 square, bottom-right) stays lit and static. It is written once
  in `main.rs` at (width-8, height-8). Because it remains visible, GOP
  writes ARE reaching the screen and the kernel passed the self-check —
  but the idle-loop heartbeat (top-left, colour-cycling) never appeared,
  so execution stops somewhere between the self-check and `idle_loop`.
- **Fix (instrumentation):** boot status is now visible without F8/serial:
  `print_step()` always draws an orange square on the bottom-left strip and
  prints `STEP n/14`; step 14 was added for the ring-3 handoff;
  the heartbeat now BLINKS the bottom-right square (OK/BG toggle), so a
  blinking lower-right square means `idle_loop` is actually running.
- **How to read it:** on the next boot count the orange squares (1..14).
  The first missing square after the last visible one pinpoints the hung
  init stage (2=PCI, 8=AHCI, 9=NVMe, 10=xHCI, 11-12=sched/user init,
  14=ring-3 handoff). No blinking heartbeat = stuck before idle_loop.

## RESOLVED: v2.38.0 PIT IDT gate corruption causes GP#13 on real hardware
- **Status:** FIXED in v2.38.1 (mask IRQ 0)
- **Symptom:** on a real laptop with the AIOS USB stick plugged in, the
  kernel reaches `scheduler online` but immediately halts. The serial
  console shows `[serial] scheduler online, IPC + user syscalls armed.`
  followed by no further output. The system appears to stop.
- **Root cause:** the PIT IDT gate for vector 32 has a corrupted
  `offset_mid` field. After `sti` enables interrupts, the PIT fires
  immediately and the CPU looks up the corrupted IDT entry, triggering
  GP#13 (General Protection Fault). `fatal()` halts the system.
- **Fix:** mask IRQ 0 in the PIC OCW1 mask (`0xFC` → `0xFD`) in
  `init_pic()`. This disables the PIT interrupt. The kernel boots to
  `scheduler online` without crashing. Cooperative scheduling via
  `yield_kernel()` (`int 0xfa`) still works correctly. TICKS does not
  increment because the PIT ISR never fires (no preemption occurs).
  The `IdtEntry` struct is marked `#[repr(C, packed)]` to ensure the
  IDT gate descriptor layout exactly matches the x86 specification
  (16 bytes, no padding), which is required for the `lidt` instruction
  to load correct gate bases on real hardware. The PIT IDT gate
  corruption (`offset_mid` field) is hardware-specific and does not
  reproduce in QEMU.
- **Note:** keyboard input is now available via xHCI multi-port enumeration (BUG-044 fixed in v2.38.1).

## DIAGNOSTIC: v2.38.2 F8 debug mode + HALT_REASON and boot-step logging
- **Purpose:** determine exactly where the kernel stops on real hardware.
- **F8 debug mode:** press **F8** immediately after the BIOS/UEFI boot screen appears and before the kernel starts printing. The i8042 keyboard controller is polled for F8 make code (`0x38`). If detected, `DEBUG_MODE: AtomicBool` is set and a debug banner is printed at the **top-left** corner of the framebuffer showing all 14 `STEP` markers. Without F8, the kernel boots quietly (TUI only, no console markers).
- **Mechanism:** when debug mode is active, `print_step()` prints `STEP X/14: message` lines only to the framebuffer at the top-left area. `HALT_REASON: AtomicU32` stores a 0x80000000+ code on fatal error, debug port `0x80` receives the low byte, and both `vprintln!` and `kprintln!` emit the code and detail string before halting.
- **Usage:** on a real laptop, if the system halts at `STEP 7/14` for example, the last printed step identifies the failure region. The debug port `0x80` value can be read with a hardware probe or an external logic analyzer.
- **Error codes:** `0x10000000 + vector` for interrupt faults, `0x20000000` for page fault, `0x30000001` for paging selftest failure.
- **Files:** `aios-kernel/src/interrupts.rs`, `aios-kernel/src/console.rs`, `aios-kernel/src/main.rs`.

## RESOLVED: v2.35.0 `crt.rs` `memset` hung the boot (circular PLT)
- **Status:** FIXED in v2.36.0 (module deleted)
- **Symptom:** the kernel hung mid-boot right after `[serial] heap online.` — `interrupts online.` never appeared and no fault was printed.
- **Root cause:** the strong `memset` in `aios-kernel/src/crt.rs` was emitted with a PLT stub. The `memset` GOT slot received an `R_X86_64_RELATIVE` relocation pointing at the `memset` PLT stub (`0xffffffff80009ae0`) itself, so the first out-of-line `memset` call (from the `[MemRegion; 64]` array init) jumped into its own stub forever.
- **Fix:** deleted `aios-kernel/src/crt.rs` and its `mod crt;`; the kernel now uses `compiler_builtins`' weak `memcpy`/`memmove`/`memset`/`memcmp`. Verified by booting past the hang to the scheduler. Note: this module was shipped in **v2.35.0**, so that tag is affected.

## RESOLVED: Limine HHDM does not map MMIO (PCI BAR access page-faults)
- **Status:** FIXED in v2.36.0
- **Symptom:** reading the AHCI ABAR through the HHDM alias faulted with `PAGE FAULT: addr=0xffff800081060004 ip=0xffffffff80007420 err=0x0`; earlier the same access triple-faulted because it ran before `sti`.
- **Root cause:** the Limine HHDM maps only usable RAM, not device MMIO regions, so `hhdm_offset + phys` is unmapped for BARs.
- **Fix:** added `memory::map_mmio(phys, size)` (maps page-rounded device pages into a dedicated window at `0xffffff00_2000_0000`, PML4 slot 510) and moved driver init **after** `sti` so faults are handled by the kernel.

## RESOLVED: v2.37.0 NVMe bring-up — `CSTS.CFS` on enable and admin-command timeouts
- **Status:** FIXED in v2.37.0 (driver added)
- **Symptom:** the NVMe driver set `CSTS.CFS` immediately after writing `CC.EN=1` (`nvme: controller fatal status`) and, once that was fixed, the first admin command timed out.
- **Root cause:** (1) `AQA` packs `ASQS` in bits 11:0 but `ACQS` in bits **27:16** — the initial `<< 12` left `ACQS = 0`, so QEMU rejected the start (`pci_nvme_err_startfail_acqent_sz_zero`); (2) the completion-entry phase tag is bit 0 of the 16-bit status field (dword bit 16), not the dword's bit 31, so the poll never matched a completion.
- **Fix:** `AQA = (depth-1) | ((depth-1) << 16)` and the phase test uses `(status >> 16) & 1` (the status field is read as `(status >> 17) & 0x7FFF`). Diagnosed with QEMU `-trace enable=pci_nvme_*`.

## RESOLVED: `font8x8` dependency broke the no_std kernel build
- **Status:** FIXED in v2.34.0
- **Symptom:** `cargo build --target x86_64-unknown-none --release` for `aios-kernel` failed inside the dependency source with `error: cannot find macro \`print\` in this scope` / `\`println\`` (e.g. `font8x8-0.3.1/src/block.rs`, `src/box.rs`).
- **Root cause:** `font8x8` 0.3.1 is a `std`-only crate — its `Display`/`Debug` impls call `print!`/`println!`, so it cannot compile for a freestanding target.
- **Fix:** dropped the dependency and vendored the public-domain 8x8 bitmap table as `aios-kernel/src/font8x8.rs` (`BASIC: [[u8; 8]; 128]`, Basic Latin); `console.rs` indexes it directly.

## RESOLVED: xHCI probes only the first USB device when booting from a stick (BUG-044)
- **Status:** FIXED in v2.38.1 (enumerate all root ports)
- **Symptom:** `xhci.rs` called `reset_port()` which returned the first root port with a connected device. When the USB flash stick occupied that port, `find_hid_ep` failed with `xhci init failed: xhci: no HID interrupt IN endpoint in configuration` and the kernel reached `scheduler online` with the **keyboard not armed**.
- **Root cause:** `reset_port()` iterated ports and returned the first one with `PORT_CCS` set, without checking the device's USB class.
- **Fix:** replaced `reset_port()` with `find_hid_port()` which iterates **all** root ports, resets each one, calls `enable_slot`/`address_device`/`get_descriptor`/`find_hid_ep` for each, and returns the first port that has a HID keyboard. On QEMU this correctly skips ports 1-4 (mass storage) and selects port 5 (usb-kbd device).
- **Verification:** QEMU UEFI shows `port 1-4 portsc=0x000202a0` (no CCS → skipped) and `port 5 portsc=0x00020ee1` (CCS set → HID keyboard armed) → `usb hid boot keyboard armed.` → `scheduler online, IPC + user syscalls armed.`

## KNOWN (v2.34.0): bare-metal kernel gaps after the Limine + GOP migration
- **Status:** INTRODUCED LIMITATION — Phase 1 (boot + graphics) is functional and v2.35.0 added PCI discovery; the following are not yet implemented:
  - PCI enumeration exists (`pci.rs`), and native AHCI (SATA) and NVMe storage drivers are online (v2.36.0/v2.37.0), but input is still PS/2 only (no USB-HID/xHCI, no PS/2-less fallback);
  - the Limine HHDM maps physical memory with huge pages, so kernel virtual mappings must stay outside the HHDM window — the kernel's scratch/heap addresses live in PML4 slot 510 (`0xffff_ff00_…`) and the image in slot 511.
- **Workaround / notes:** none needed for Phase 1; the next bare-metal phase adds the AHCI/NVMe storage driver and USB-HID input.

## RESOLVED: Live/Installer media showed a black screen after the boot menu on a real laptop
- **Status:** FIXED in v2.33.3 (user report: «при выборе Live или Installer загружается vmlinuz, потом initramfs — и на этом всё стоит, чёрный экран»)
- **Symptom:** the Limine boot menu rendered on the laptop screen; choosing either entry loaded `vmlinuz` + `initramfs`; then the screen went black and stayed black — while the machine kept booting invisibly. The same media passed our QEMU tests because the harness captures the serial console.
- **Root cause (v2.33.2 analysis, incomplete):** the v2.33.2 serial-only→`tty0` console fix was verified via QEMU screendump but the laptop stayed black. The real cause: the initramfs ships **no VGA console driver** (`vgacon`/`vesafb`/`efifb` are absent, `simpledrm` is built-in but has no frame buffer until fbcon registers one), so a `tty0` console had nothing to render — and the GPU DRM modules were loaded only *after* userspace (and the shipped `aios-init` never ran its `bring_userspace()`/`sfs-up.sh` GPU bring-up at all). `console=tty0` alone was therefore not enough.
- **Fix (v2.33.3):** the initramfs `/init` entry is now a pre-init `aios-loader` script (runs before any userspace) that `modprobe`s all five x86 GPU DRM drivers (`radeon`, `nouveau`, `gma500_gfx`, `i915`, `amdgpu`) — giving fbcon a frame buffer early — then `dd`-extracts the embedded original `aios-init` ELF (baked fixed-width `BINOFF`/`BINSZ`) and `exec`s it to preserve the PID 1 chain. Both Limine entries also got `loglevel=7` so the kernel backlog is visible once fbcon registers. Kernel-initramfs constraint: only **in-place content replacement** of the `/init` entry works — appended entries are ignored by the kernel unpacker and deleting/renaming `/init` makes it reject the whole archive.
- **Workaround / notes:** none needed post-fix. Related known limitation: the hybrid ISO is legacy-MBR (Limine BIOS stage) — pure-UEFI firmware without CSM, and Secure Boot, will not boot it; tracked in `docs/TODO.md` (real-hardware acceptance).

## KNOWN (v2.32.0): the native browser (TUI `B`/`n`, GUI Browser tab) is not available in the Live ISO
- **Status:** INTRODUCED LIMITATION — the live image ships `aios`/`aios-gui` built with `--no-default-features` (no wry/WebKitGTK) to keep the Alpine rootfs small and avoid a WebKitGTK system-dependency.
- **Symptom:** on the live USB the `B`/`n` browser hotkeys in the kernel TUI have no effect and the `aios-gui` dashboard has no "Native Browser" (F7) tab. `W` (launch GUI) and every other tab still work.
- **Root cause:** building/embedding WebKitGTK for the musl live image is heavy and fragile; the browser engine was made an optional `webview` feature and is simply not enabled in the live build.
- **Workaround / notes:** planned as a follow-up phase (WebKitGTK in the rootfs + `webview` enabled in the live build), currently tracked in `docs/TODO.md`.

## RESOLVED: Shell / AI Console output lines were clipped at the right edge of the window (no wrapping)
- **Status:** FIXED in v2.31.5 (reported by the user: «в окне отображения ответов нет переноса в shell»)
- **Symptom:** long response and command output lines in the Shell tab (7) and the AI Console (3) were silently truncated at the terminal width — no line wrap, the tail of each line was unreachable.
- **Root cause:** `draw_shell_tab`/`draw_ai_output` render the output as a ratatui `List` (which truncates, never wraps), and the shared `wrap_line` split by **character count** instead of display width — fine for ASCII, wrong for multi-byte text (Cyrillic letters were already 1 cell, CJK 2).
- **Fix:** `wrap_line` in `aios/src/tui/ui.rs` now splits by display width via `unicode-width` (combining marks stay attached to their base char, `width == 0` yields no items), and both the Shell and AI Console output lists wrap each logical line into the available panel width before rendering.
- **Workaround / notes:** none needed post-fix; covered by `wrap_line_wraps_at_display_width` (ASCII / Cyrillic / CJK / combining / width-0 edge cases).

## RESOLVED: `F10` re-probe was promised by the UI/docs but unbound (F-key bar lied: `10Quit`)
- **Status:** FIXED in v2.31.1
- **Symptom:** the System & HW inspector printed "Press F10 to re-probe" and `docs/INTERFACE.md` claimed `F10` triggers a manual full re-probe, yet pressing `F10` did nothing — the F-key bar label read `10Quit`, but quitting is already `q` (or `Ctrl+C`).
- **Root cause:** the kernel TUI only ever bound `KeyCode::F(1)`; `F10` fell through to the per-tab handlers and was ignored. The `10Quit` label and the `F10 re-probe` hint contradicted each other.
- **Fix:** `KeyCode::F(10)` now calls `refresh_hw()` (full `HardwareProfile::detect()` + engine rescan) from any tab; the F-key bar label became `10Rescan` and the render smoke test asserts it (`all_tabs_render_without_panic_and_with_chrome`).
- **Workaround / notes:** none needed post-fix.

## RESOLVED: F1 "Help" in the kernel TUI did nothing (the overlay was never rendered)
- **Status:** FIXED in v2.31.1 (reported by the user: «сделай на ф1 держишь справка показывается реализуй как положеное»)
- **Symptom:** pressing/holding `F1` (or `?`) in the `aios` TUI showed nothing, even though the F-key bar labels key 1 as `Help` and INTERFACE/ARCHITECTURE already documented an "F1 Help Overlay".
- **Root cause:** `F1`/`?` toggled `app.show_help`, and the key handler react to `Esc`/`h`, but **no draw path ever rendered that flag** — `draw()` only consumed `ai_show_help` (AI Console help). The global help state was dead code.
- **Fix:** `draw()` now renders a full-screen opaque `AIOS Help` block (`draw_help`, gated on `show_help`) that replaces the whole dashboard background before drawing, so no text blends. `F1`/`?`/`Esc`/`h` dismiss it. Holding `F1` keeps it open (key repeats are filtered out).
- **Workaround / notes:** covered by `help_overlay_renders_on_all_sizes` (40×12…120×30 asserts the `AIOS Help` title and F-key lines at every size).

## RESOLVED: phantom `USB 0000:0000 (unknown)` re-provisioned in a loop — "a new line appears every time I open tab 1"
- **Status:** FIXED in v2.31.1 (reported by the user after the pile-up fix: «уже лучше но все равно когда переключаю первую вкладку появляется инфо которое смещает каждое открытие появляется новая строка»)
- **Symptom:** on the System & HW tab the Events toast strip and the right-side log panel kept gaining lines: `HAL: NVIDIA GPU detected …` / `HAL: Detected 16 cores…` every few seconds and a recurring `[Hardware] USB 0000:0000 (unknown) -> driver not found… -> Generic Fallback` provisioning toast. Each visit showed more content. The machine's PnP tree contains a USB entry without any vendor/product identity (`USB 0000:0000 (unknown)`) that keeps flapping.
- **Root cause:** (1) `HardwareProfile::detect_usb` kept such `0000:0000` entries as devices, so every flap surfaced as an `Added` fingerprint difference and re-triggered provisioning; (2) `HotplugMonitor` ran a full `HardwareProfile::detect()` on every native push event (WM_DEVICECHANGE), one scan per event; (3) `detect()`/`detect_gpu_nvidia` logged the `INFO` hardware summary on every scan, flooding the log panel.
- **Fix:** (1) `detect_usb` now drops entries where VID==0 && PID==0 via new pure helper `is_identifiable_usb` (unit-tested) — enumeration artifacts can't be fingerprinted or provisioned; (2) native pushes are coalesced in `HotplugMonitor` to at most one full scan per `poll_ms`; (3) the `HAL: Detected …` / `HAL: NVIDIA GPU detected` lines are logged once per process.
- **Workaround / notes:** covered by `test_is_identifiable_usb` + `test_pnp_extract_unknown_usb_is_zero_zero`. Debounce + phantom filter apply on Linux too (a `lsusb` line without a parsed ID is skipped).

## RESOLVED: kernel TUI painted the RAM gauge over the status bar on short windows ("everything piles up" when switching tabs)
- **Status:** FIXED in v2.31.1 (reported by the user: «при использовании переключая между вкладками распадается интерфейс и потом все в кучу становится»)
- **Symptom:** on small terminal heights the System & HW tab (tab 1) looked like a pile of widgets — the ` RAM Usage ` gauge row sat on top of the status bar row (`AIOS v…` invisible), the CPU/OS blocks collapsed and the Hardware Inspector + events sprawled. Reproduced deterministically at 50×14 and root-caused with a `TestBackend` render harness + row dumps.
- **Root cause:** `draw_system_tab` positioned the RAM gauge as `Rect::new(x+2, chunk.y + chunk.height - 3, w-4, 3)`. ratatui treats `Length` constraints as hard equalities and shrinks them proportionally when the sum (9+8+10=27) exceeds the panel height; at panel height ≤ 9 the CPU chunk gets `height == 0`, so the gauge's `y` became `chunk.y + 0 - 3`, and for `chunk.y == 3` that is row `0` — the status bar zone. `Flex::Start` cannot help: flex only affects spacers.
- **Fix:** gauge rect clamped with `saturating_sub` on both height and width; the gauge is drawn only when `width > 10 && height > 0`, so it can never leave the left panel. Remaining overlap sources eliminated by a render smoke test looping all sizes.
- **Workaround / notes:** none needed post-fix; covered by `all_tabs_render_without_panic_and_with_chrome`.

## RESOLVED: status bar title truncated mid-word at narrow widths
- **Status:** FIXED in v2.31.1
- **Symptom:** `Network & Stor`, `Blocks & Sv`, `Studio Bridg` instead of full tab titles; the `AIOS v…` prefix disappeared at very small widths.
- **Root cause:** the new status bar used a fixed 8-column segment layout; when the segment width < span width, ratatui's solver shrank the segment (and the title was chopped by the block side borders), regardless of `Flex::Start`.
- **Fix:** status bar rendered as a single `Paragraph` from a `Line` of styled `Span`s — like Far/MC it clips only at the terminal's right edge; the title and version are never chopped. The F-key bar intentionally still clips at the right margin (same as `mc`).

## RESOLVED: crashed bridge worker could kill the TUI and leave the terminal in raw mode
- **Status:** FIXED in v2.31.1
- **Symptom:** a panic in the bridge's background worker that held `registry`/`scheduler` poisoned those mutexes; the next frame's `.lock().unwrap()` in `draw_blocks_tab`/`draw_bridge_tab` panicked, `run_tui` unwound without restoring the terminal, and the console was left in raw-mode garbage (one more way the screen "piles up").
- **Root cause:** `run_tui` had no `catch_unwind`; every draw-path `Mutex::lock().unwrap()` was panic-on-poison.
- **Fix:** added poison-tolerant `locked()` in `app_state.rs` (`unwrap_or_else(|p| p.into_inner())`); converted all draw-path and handler locks in `ui.rs`/`mod.rs` to it; wrapped `run()` in `std::panic::catch_unwind(AssertUnwindSafe(..))` that unconditionally restores the terminal and returns `Err("AIOS TUI crashed: …")`. `logs` locks are intentionally left as `unwrap` (cannot be poisoned — only the TUI touches them, via `if let`).
- **Workaround / notes:** covered by `poisoned_locks_do_not_break_rendering`.

## RESOLVED: `test_e2e_bridge_http_endpoints` failed after the v2.30.0 web-auth lockdown
- **Status:** FIXED in v2.31.1 (caught by `cargo test --workspace` during the v2.31.1 verification run)
- **Symptom:** `/api/v1/system/status` returned `{"error":"Authentication required","success":false}` (assert on `status == "running"` got `Null`); the same awaited `/api/v1/workflow`, `/api/v1/metrics`, `/api/v1/intent`.
- **Root cause:** the test predates authentication — `require_auth` protects every `/api/*` route except the allowlist (`/api/v1/auth/*`, `/api/v1/health`, `/api/v1/sys/status`, `/ws/telemetry`, non-`/api/` paths); `/api/v1/system/status` is not on it, and the test sent no credentials.
- **Fix:** the test now registers user `e2e` (or logs in when the user already persists on disk) and sends a `Bearer` token on all protected calls.
- **Workaround / notes:** DECIDED — `/api/v1/system/status` stays protected (it exposes processes/blocks/watchdog/RAM); `/api/v1/sys/status` remains the public lightweight status probe. Verified by 3 consecutive isolated runs + the full workspace suite.

## RESOLVED: AIOS Studio web auth and CORS lockdown — full workspace verification
- **Status:** RESOLVED in v2.31.1 (previously OPEN in v2.30.0)
- **Note:** the v2.30.0 entry below was marked "UNVERIFIED (no linker)". The MSVC linker became available; `cargo test --workspace` now compiles and runs `aios-bridge` (auth.rs, DTOs, `require_auth`, CORS) green, so the code is verified.
- **Related:** `/ws/telemetry` remains intentionally unauthenticated (WebSocket auth is a follow-up); it only exposes RAM/CPU telemetry.

## RESOLVED: `test_runner_recovery_after_heartbeat` flaked under load (heartbeat raced the watchdog tick phase)
- **Status:** FIXED in v2.29.1 (found during a full verification run on Windows x64; the workspace test suite and a parallel kernel BIOS build were loading the machine)
- **Symptom:** `aios-watchdog\src\runner.rs:228` failed with `assertion left == right failed: left: Recovering, right: Monitoring` — the final state check after the recovery heartbeat saw `Recovering` instead of `Monitoring`. The failure was intermittent (passed on isolated runs).
- **Root cause:** test race against the background thread's tick phase. `WatchdogRunner` polls `check_timeout()` every `interval/2 = 100 ms`; under load a tick can be delayed so that at the moment the test sends hb2 (t≈500 ms) the state is still `Suspended`. By design (`watchdog.rs:88`) a heartbeat restores `Monitoring` only from `Recovering/SafeMode/Warned` — from `Suspended` it does nothing until the next tick advances `Suspended → Recovering`. With no further heartbeats sent, the state stayed `Recovering` at assert time.
- **Fix:** the test now polls for `Monitoring` for up to 2 s, sending an increasing-sequence heartbeat every 50 ms per iteration — whichever tick phase the background thread is in, the first heartbeat after `Suspended → Recovering` completes the recovery. Semantics under test are unchanged.
- **Workaround / notes:** none needed post-fix; verified by 5 consecutive green runs of `cargo test -p aios-watchdog --lib` plus a full workspace run (1417 tests green). Same flake class as the v2.28.1 RT stress threshold fix.

## RESOLVED: `test_stress_rt_scheduler_500` flaked on a loaded machine (hard 2 s wall-clock threshold)
- **Status:** FIXED in v2.28.1 (found during the v2.28.1 full workspace audit, Windows x64)
- **Symptom:** `cargo test --workspace` failed once with `RT scheduling took 2.0974127s (>2s)` in `tests/stress_test.rs:113`. The functional assertion (500 RT processes scheduled) passed; only the wall-clock budget tripped.
- **Root cause:** the speed limit was hard-coded to `2000 ms` regardless of build profile, violating the AGENTS.md rule that all speed tests carry **dual debug/release thresholds**. A debug-build scheduler loop on a machine running parallel test binaries can legitimately exceed 2 s.
- **Fix:** dual threshold — `5000 ms` under `cfg!(debug_assertions)`, `2000 ms` in release. Re-run of the suite is green (11/11).
- **Workaround / notes:** none needed post-fix; if CI flakes recur on other wall-clock stress tests, consider percentile budgets or CPU pinning.

## RESOLVED: aios-kernel heap returned corrupt data after `Vec` growth (stale block size on alloc)
- **Status:** FIXED in v2.28.0 (found during milestone 2 heap testing under QEMU)
- **Symptom:** the milestone 2 heap test printed `heap: Vec<u64> 1000 elems, sum=18446198715943183352` instead of `999000`; later allocations were inconsistent.
- **Root cause:** the free-list allocator took a free block, split it, but never recorded the *allocated* size in the block header — the header still held the pre-split (full) block size. `dealloc` then used that stale size for the coalescing adjacency check, adding a wrong size to the merged block and corrupting the free list.
- **Fix:** `heap.rs` writes the exact allocated size (`needed`) into `(*block).size` immediately after the split decision, before returning the payload.
- **Workaround / notes:** none needed post-fix; verified by the milestone 2 QEMU run (`sum=999000`, stress `len_sum=5100`, `final Vec sum=1498500`).

## RESOLVED: aios-kernel milestone 1 triple-faulted during GDT/IDT setup (packed descriptor layout)
- **Status:** FIXED in v2.27.0 (found during milestone 1 interrupt bring-up under QEMU)
- **Symptom:** the kernel booted to milestone 0, then died inside `gdt::init` with no panic message. QEMU `-d int` showed a single `v=0d` (#GP) at `aios_reload_segments` / `ltr`, then `v=08` (double fault) and a triple fault; the register dump at the fault showed `GDT= d960000000000000 0000003f` and `IDT= d9f0000000000000 00000fff` — the GDTR/IDTR bases were truncated (low 16 bits of the real base).
- **Root cause:** `struct Descriptor { limit: u16, base: u64 }` was `#[repr(C)]`; alignment of `u64` pushed `base` to offset 8 and left 6 padding bytes at 2..8. The CPU reads an `lgdt`/`lidt` operand as a contiguous 10-byte descriptor — limit at offset 0, base at offset 2. So the loaded base became `padding + first two base bytes` (e.g. `0xd960` instead of `0x1000001d960`), pointing GDT/IDT at garbage. Every descriptor load through the new GDT then faulted: `retfq`/`mov ds, 0x10` → `#GP`, exception delivery via the broken IDT → `#DF` → triple fault.
- **Fix:** mark both descriptors `#[repr(C, packed)]` (base now starts at offset 2, matching the CPU's view) and access the `descriptor` field through `addr_of_mut!` (packed fields are unaligned). `gdt.rs` and `idt.rs`.
- **Workaround / notes:** none needed post-fix; verified by the milestone 1 QEMU run (`[serial] Milestone 1: interrupts online.`, `tick 1s/2s/...`, `key 'h' (0x23)` via QEMU monitor).

## RESOLVED: aios-kernel `aios_reload_segments` code landed in a data section (`.section` leak across `global_asm!`)
- **Status:** FIXED in v2.27.0 (found during milestone 1 interrupt bring-up)
- **Symptom:** `aios_reload_segments` was linked into `.data.rel.ro` (a data section) instead of `.text`; `nm` reported it as `D aios_reload_segments` inside the `.data.rel.ro` range.
- **Root cause:** Rust concatenates all `global_asm!` blocks into one assembly stream. The generated `irq_stubs.S` emits `.section .data.rel.ro` for `aios_handler_table`, and the assembler keeps that section as current; the next `global_asm!` (the `gdt` module) has no explicit section, so its code landed in `.data.rel.ro`.
- **Fix:** explicit `.text` at the top of the `gdt` module's `global_asm!`. Also removed the unnecessary far-return CS reload (`retfq`); the bootloader already runs the kernel with CS=`0x08`/SS=`0x10`, which resolve to the kernel's own descriptors after `lgdt`, so `reload_segments` only reloads DS/ES/FS/GS.
- **Workaround / notes:** none needed post-fix.

## RESOLVED: aios-kernel milestone 0 triple-faulted on first boot (VGA write to unmapped 0xB8000)
- **Status:** FIXED in v2.26.0 (found during first boot verification under QEMU)
- **Symptom:** QEMU booted the bootloader, the kernel entry point was reached, then the CPU triple-faulted. The serial log ended with `Jumping to kernel entry point at VirtAddr(0x100000028a0)`; QEMU `-d int` showed `old: 0xe new 0xe` then `v=08` (double fault), with `RAX=0xB8000`, `IP=0x10000001a40` (`movw $0x720,(%rax)`) and `CR2=0xE0`.
- **Root cause:** The bootloader's default `Mappings` sets `physical_memory: Option::None` — only the kernel segments, boot info, stack and framebuffer are mapped, low physical memory is not. The VGA clear loop wrote to the text buffer at physical `0xB8000`, which had no mapping → page fault. Because the kernel has not installed an IDT yet, the faulting IDT-descriptor fetch at base 0 (vector 0xE → linear `0xE0`, hence `CR2=0xE0`) itself faulted → double fault → triple fault.
- **Fix:** `aios-kernel` now builds a `BootloaderConfig` with `config.mappings.physical_memory = Some(Mapping::Dynamic)` and passes it to `entry_point!(kernel_main, config = &BOOTLOADER_CONFIG)`. `kernel_main` forwards `physical_memory_offset` to `vga::vga_init`, which re-points `VgaWriter::buffer_addr` to `0xB8000 + offset`, so the VGA buffer is reached through the physical-memory map.
- **Workaround / notes:** none needed post-fix; verified by the milestone 0 QEMU smoke run (`[serial] Milestone 0 OK.`).

## Current: No known defects (Clean Build)


### KNOWN LIMITATION: kernel frame-copy scheduler is single-core; demo tasks never exit
The Milestone 3/4 scheduler switches contexts by copying trap frames inside the timer ISR: no SMP/IPI support, no task teardown (the two ring-3 programs and the kernel worker loop forever), and IPC mailboxes drop-oldest when full (`MAILBOX_DEPTH=16`). Fine for milestone scope; revisit before running real workloads on the bare-metal track.

### KNOWN LIMITATION: QEMU smoke test skips when qemu-system-x86_64 is absent
`scripts/qemu-smoke.ps1` builds the BIOS image, then exits with code 2 and a clear message instead of failing CI on hosts without QEMU. Install QEMU (or run on a host that has it) to execute the runtime assertions over COM1.

### KNOWN LIMITATION: GUI sys segments poll via current-thread Runtime `block_on`
`aios-gui` refreshes the top-bar system-control segments every 2 s by `block_on` on a current-thread tokio Runtime created at startup. Acceptable for a periodic top-bar refresh; switch to an async channel if the polling surface grows.

As of v2.13.0, all tests pass, clippy reports zero warnings, and the 18 bugs found in the v2.7.0 bug-fix pass (BUG-021…BUG-038) are fixed and covered by regression tests. The v2.8.0 restructure of the kernel TUI to 7 tabs, the `--safe-mode` boot flag and the GUI AI Studio / Network Settings tabs, the v2.9.0 / v2.9.1 AI chat persistence, `/preset` templates and streaming work, the v2.9.2 button-contrast fix, the v2.9.5 Live USB image, the v2.10.0 `aios-vfs`/`aios-fm` file manager, the v2.11.0 `aios-cluster`, the v2.12.0 `aios-init` initramfs init, the v2.13.0 `/system/aios-core` kernel-TUI handover, the v2.20.0 stateful process migration (executor state snapshots + `GetState`/`GetStateReply` + state-carried `migrate`), the v2.21.0 checkpoint replication (heartbeat broadcast + TTL pruning + automatic failover restore), the v2.22.0 `aios-autohal` hardware auto-provisioning and the v2.25.0 native push-based hot-plug notifications added no new known defects. See the Historical Issues section and `docs/CHANGELOG.md`.

### RESOLVED: VRAM shown as 4.0 GB for GPUs above 4 GiB in the kernel TUI
- **Status:** FIXED in v2.25.2 (found during live verification)
- **Symptom:** `aios` (kernel TUI) detected the GPU model correctly but always reported 4.0 GB VRAM (an RTX 3060 12 GB showed "4.0 GB VRAM"), while the GUI/HAL correctly showed 12288 MB.
- **Root cause:** `hw_probe::probe_gpu` read VRAM from the WMI field `win32_VideoController.AdapterRAM`, which is 32-bit. NVIDIA drivers return wrapped/truncated values for GPUs above 4 GiB — the RTX 3060 reports 4293918720 (0xFFF00000), i.e. 4.0 GiB minus 1 MiB. The existing `0xFFFFFFFF` guard only covered the "unknown" sentinel, not the wrap.
- **Fix:** `probe_gpu` now prefers `aios_hal::hardware::HardwareProfile::detect()`, which reads the real VRAM via `nvidia-smi --query-gpu=memory.total` (MiB). The WMI path remains only as a last-resort name source; a `gpu_from_hal` converter plus regression tests were added.
- **Workaround / notes:** none needed post-fix; covered by regression tests in `aios/src/hw_probe.rs`.

### RESOLVED: `Cannot start a runtime from within a runtime` at TUI startup
- **Status:** FIXED in v2.25.1 (found during live verification)
- **Symptom:** `aios` (kernel TUI) panicked on `thread 'main'` right after HAL detection (`HAL: NVIDIA GPU detected … Detected 16 cores, …`) with `Cannot start a runtime from within a runtime` from `tokio-1.53.1/src/runtime/scheduler/multi_thread/mod.rs:91`.
- **Root cause:** `main` is `#[tokio::main]`, so the main thread already lives inside a tokio runtime. The startup provisioning pass (`AutohalEngine::rescan` → `provision_blocking`) and other synchronous wrappers (`DriverFetcher::sync_get`/`find_driver_sync`, `StoreManager::block_on`) each built a *fresh* tokio runtime and called `block_on` from inside the running runtime, which tokio forbids.
- **Fix:** new `aios_core::runtime::block_on_future` helper — outside a runtime it builds a fresh runtime; inside a multi-thread runtime it parks the worker with `block_in_place` and blocks on the existing handle (non-`Send` futures included); all synchronous wrappers route through it.
- **Workaround / notes:** none needed post-fix; covered by the regression test `provision_blocking_is_safe_inside_tokio_runtime`.

### RESOLVED: `Kernel panic: No working init found` on initramfs boot
- **Status:** FIXED in v2.12.0 (design-level)
- **Symptom:** When the initramfs did not contain a working `/sbin/init` (or the busybox init script was missing/not executable), the kernel aborted with `Kernel panic: No working init found. Try passing init= option to kernel.`
- **Root cause:** The previous initramfs `/init` was a shell script (`live/init.rs`) that depended on busybox being present and executable; any packaging error left the kernel with nothing valid to run.
- **Fix:** New `aios-init` crate is a statically linked (`x86_64-unknown-linux-musl`) Rust `/init` binary (see `docs/ARCHITECTURE.md` Layer 8). It never panics: if `/system/aios-core` or `/installer` is missing it drops to a rescue shell (`/bin/sh` → `/bin/busybox sh` → `/bin/ash`), and if no shell exists it parks in an idle `waitpid` reap loop instead of exiting (an exiting PID 1 is what triggers the kernel panic).
- **Workaround / notes:** pass `init=/init console=tty0` on the kernel command line (GRUB/Syslinux) so the binary is used explicitly; run `./build_initramfs.sh` (optionally `BUSYBOX_PATH=...` for the rescue shell). Since v2.13.0 the script also builds and stages the real `aios` kernel binary as `/system/aios-core`, so the boot lands in the full kernel TUI; the rescue shell is only the fallback.

### KNOWN LIMITATION: `aios` static-musl build needs native TLS libraries on the build host
- **Status:** BY DESIGN
- **Symptom:** `build_initramfs.sh` (and `live/build.sh` in the default aios-init mode) build `aios` for `x86_64-unknown-linux-musl`; `reqwest` 0.12 without an explicit `rustls` feature links native-tls/OpenSSL, so the musl cross-build requires system OpenSSL dev/static libraries (the Alpine live container installs `openssl-dev`).
- **Workaround:** Build on a host that provides OpenSSL for musl (Alpine or an equivalent container); alternatively use `./build_initramfs.sh --no-aios-core` / `SKIP_AIOS_CORE=1` to produce a rescue-shell-only initramfs.
- **Note:** If the aios build fails or is skipped, the script warns and continues — boot still works via the rescue shell.


### KNOWN LIMITATION: `HOST://` access requires capability tokens
- **Status:** BY DESIGN
- **Symptom:** The file manager starts both panels on `AIOS://` (sandboxed); navigating to `HOST://` shows an empty listing, and host operations fail with `denied: missing capability`
- **Workaround:** Grant `vfs:host:read` (`g`) and `vfs:host:write` (`w`) tokens in the Files tab; tokens live in `AclContext` for the current process only and are not persisted
- **Note:** `HostVfs` still refuses paths outside the host root even with tokens (path-containment via `canonicalize_inside`)

### KNOWN LIMITATION: GUI file manager needs a writable sandbox dir
- **Status:** BY DESIGN
- **Symptom:** If `AIOS_DATA_DIR` points to a read-only location, the GUI Files tab shows "FM runtime failed / VFS root init"
- **Workaround:** Point `AIOS_DATA_DIR` at a writable folder before launching `aios-gui` (default sandbox: `AIOS_DATA_DIR/vfs_sandbox`)

### KNOWN LIMITATION: `aios-autohal` Bluetooth/ACPI fingerprints are lookup-ready but not yet sourced
- **Status:** BY DESIGN
- **Symptom:** `HardwareFingerprint`/`BusType` include Bluetooth and ACPI, but `aios-hal::HardwareProfile` does not yet surface such devices, so `extract_fingerprints` currently returns only USB/PCI/NVMe entries.
- **Workaround:** None needed — the variants exist so the inspector tree and driver lookup keys (`bt.*`, `acpi.*`) already cover them; a future `aios-hal` update plugs them in without changes to `aios-autohal`.

### FIXED: Linux GPU probe did not compile (`hw_probe.rs`)
- **Status:** FIXED in v2.9.5
- **Symptom:** `cargo build` for `target_os = "linux"` failed with `E0308` in `aios/src/hw_probe.rs`: `String::from_utf8(Command::new("lspci").arg("-v").output())` — `output()` returns `Result<Output, io::Error>`, the code expected `Vec<u8>` (missing `.ok()?.stdout`)
- **Root cause:** The Linux GPU-probe branch was never compiled (only Windows/macOS were); two call sites forgot the stdout extraction present in the Windows branch
- **Fix:** Added `.ok()?.stdout` to the `nvidia-smi` and `lspci` Linux sites and the equivalent macOS `system_profiler` site
- **Regression coverage:** Linux static-musl release build now compiles (see `live/build.sh`); no CI covers non-Windows targets yet

### FIXED: GUI TextEdit fields invisible on light system theme
- **Status:** FIXED in v2.9.3
- **Symptom:** Input fields on the GUI Network Settings tab (and other `TextEdit` inputs) showed light text on a white background — effectively unreadable
- **Root cause:** eframe 0.31 seeds `Visuals` from the OS system theme; on a Windows machine in light mode `extreme_bg_color` (the TextEdit background) stayed `#FFFFFF` because `AiosTheme::apply` only overrode `dark_mode` and part of the widget palette
- **Fix:** `apply` now sets every `Visuals` surface field explicitly (see `docs/CHANGELOG.md` v2.9.3); verified by pixel analysis on the running GUI (`#1E1E2A` field, `#D4D4DF` text)
- **Regression coverage:** manual pixel-level verification only; no automated GUI test exists yet

### KNOWN LIMITATION: signed-manifest enforcement is opt-in via env
- **Status:** BY DESIGN
- **Symptom:** `store install` / `store update` reject unsigned or un-trusted blocks when `AIOS_TRUSTED_PUBLIC_KEYS` (or a source's `trusted_public_keys`) is set, while the same install succeeds without it
- **Workaround:** Only set `AIOS_TRUSTED_PUBLIC_KEYS` on systems that require verified-only installs; leave it unset (default) to allow unsigned blocks while still verifying signatures against the embedded key
- **Note:** The bridge `store publish` path uses `BlockInstaller::from_env` (honours `AIOS_TRUSTED_PUBLIC_KEYS`), so a *signed* publish is gated by the local trust policy while *unsigned* publishes stay allowed unless trusted keys are configured (see `docs/ARCHITECTURE.md`, Phase 42)

### KNOWN LIMITATION: `store publish` needs a running update service
- **Status:** BY DESIGN
- **Symptom:** `store publish <file.wasm>` fails with a connection error when no bridge server is listening on `AIOS_BRIDGE_PORT` (default `8080`)
- **Workaround:** Run the kernel (`cargo run --bin aios`) so the bridge serves `POST /api/v1/store/publish`, or point `AIOS_BRIDGE_PORT` at the running update service
- **Note:** The wasm payload is base64-encoded and verified against the computed SHA-256 server-side before install

### KNOWN LIMITATION: Store remote sources require network
- **Status:** BY DESIGN
- **Symptom:** `store search` / `store install` / `store update` against a GitHub or HTTP source fail with a download error when offline or the remote is unreachable
- **Workaround:** Use a local source (`store add-source local:<path>`) for offline installs, or run the built-in update service (`aios-bridge` on `AIOS_BLOCKS_DIR`) and point `store add-source http://host:port` at it
- **Note:** Block binaries are verified against the manifest SHA-256 on install; a tampered payload is rejected with a checksum error

### KNOWN LIMITATION: TUI Web tab renders text only
- **Status:** BY DESIGN
- **Symptom:** The terminal Web tab cannot render CSS/JS/images — pages are shown as structured text (headings `#`, lists `•`/`1.`, tables `|`, `hr`, images as `[alt]`)
- **Note:** This is an inherent terminal limitation, not a regression. For full-fidelity browsing use the native browser: press `W` in any TUI or open the GUI **Browser** tab (F7)
- **Note (v2.17.0):** For JS-heavy sites the text view falls back to a headless Chromium-class render (`--dump-dom`) when the plain fetch yields no readable text. This requires a Chromium-class browser (`msedge`/`chromium`/`google-chrome`) installed and reachable; override the binary with `AIOS_HEADLESS_BROWSER`, add `--no-sandbox` (containers) with `AIOS_HEADLESS_NO_SANDBOX=1`. Without a browser the page is shown as fetched.

### KNOWN LIMITATION: AI Console chat log is a single JSONL file, unbounded
- **Status:** BY DESIGN
- **Symptom:** `AIOS_DATA_DIR/chat.jsonl` grows without rotation; every message (user + assistant, full text) is appended on each reply and the whole transcript is re-written on quit. The TUI AI Console and the GUI AI Studio share the same default file, so the most recent writer wins on boot
- **Workaround:** Delete or archive `aios_data/chat.jsonl` when it grows too large; `/clear` clears the on-screen transcript but does not delete the file
- **Note:** The file is parsed line-by-line so a corrupt trailing line does not break startup

### KNOWN LIMITATION: `/preset` templates are session-scoped (TUI vs GUI files)
- **Status:** RESOLVED in v2.9.1 — presets persist to `AIOS_DATA_DIR/presets.json` in both the TUI and the GUI; custom templates survive restarts
- **Symptom (resolved):** Presets defined with `/preset <name> <text>` were lost on exit before persistence was wired up
- **Note:** TUI and GUI share the same `AIOS_DATA_DIR/presets.json` default path, so the most recent writer wins on boot

## Historical Issues (Fixed)

### BUG-001: Speed test failures in debug mode
- **Status:** FIXED
- **Symptom:** `test_serialize_speed` and `test_deserialize_speed` panic with threshold exceeded in debug builds
- **Root Cause:** Debug builds are 10-20x slower than release due to lack of optimizations. Original thresholds assumed release-mode performance.
- **Fix:** Added `cfg!(debug_assertions)` dual thresholds: 50us for debug, 1us for release
- **Affected files:** `aios-core/src/ipc_protocol.rs:210,234`, `tests/integration_test.rs:95`

### BUG-002: Windows PATH not inherited by cargo
- **Status:** WORKAROUND IN PLACE
- **Symptom:** `cargo` command not found when running from opencode CLI
- **Root Cause:** Windows environment variable propagation between processes
- **Workaround:** Prepend PATH with `$env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")` before every cargo invocation
- **Affected:** All cargo commands

### BUG-003: Clippy `skip_while_next` lint on intent engine
- **Status:** FIXED
- **Symptom:** `skip_while().next()` triggers clippy warning
- **Fix:** Replaced with `position().nth()` iterator pattern
- **Affected file:** `aios-tui/src/intent_engine.rs:128-131`

### BUG-004: Clippy `needless_borrow` in block loader
- **Status:** FIXED
- **Symptom:** `hex::encode(&actual)` triggers needless borrow warning
- **Fix:** Changed to `hex::encode(actual)`
- **Affected file:** `aios-block-mgr/src/loader.rs:17`

### BUG-005: Unused imports in integration tests
- **Status:** FIXED
- **Symptom:** 8 clippy warnings for unused imports and mutable variable
- **Fix:** Removed unused imports (`BlockState`, `AIOSException`, `ProcessState`, `HealthCheckFn`, `StateTransferManager`, `Arc`, `Mutex`, `thread`) and `mut` keyword
- **Affected file:** `tests/integration_test.rs:1-17,323`

### BUG-006: Private `now_ms()` function shared across modules
- **Status:** FIXED
- **Symptom:** `E0603: function now_ms is private` in aios-security when access_control.rs and sandbox.rs tried to call `capability::now_ms()`
- **Fix:** Changed `fn now_ms()` to `pub fn now_ms()` in capability.rs
- **Affected files:** `aios-security/src/capability.rs:141`, `access_control.rs:74`, `sandbox.rs:61,72`

### BUG-007: Watchdog tests failed without sleep between checks
- **Status:** FIXED
- **Symptom:** `test_missed_heartbeats_trigger_suspend` and related tests panic because heartbeat age was 0ms (freshly created), never exceeding the 100ms interval
- **Fix:** Added `thread::sleep(Duration::from_millis(120))` between check_timeout calls; adjusted loop count from 3 to 2 (since 3 overdue checks triggers suspend)
- **Affected file:** `aios-watchdog/src/watchdog.rs:207-259`

### BUG-008: Sandbox memory limit test arithmetic error
- **Status:** FIXED
- **Symptom:** `assertion failed: !sb.allocate_memory(1)` because 500+499+1=1000 which is NOT > 1000
- **Fix:** Changed to 500+500+1 so 1000+1 > 1000 triggers the limit
- **Affected file:** `aios-security/src/sandbox.rs:164`

### BUG-009: Context store missing type imports
- **Status:** FIXED
- **Symptom:** `E0425: cannot find type TelemetryStore/WorkflowStore/StabilityStore` in store.rs
- **Fix:** Added `use crate::telemetry::TelemetryStore` etc. imports
- **Affected file:** `aios-context/src/store.rs:1-3`

### BUG-010: schedule_next early-break prevents correct aging behavior
- **Status:** FIXED (v0.4.0)
- **Symptom:** `test_scheduler_aging_starvation_prevention` fails — low-priority process with aging boost not selected over high-priority process
- **Root Cause:** Inner loop in `schedule_next()` had `break` after finding the first Ready process in each priority queue. With aging, a later process in the queue could have a higher effective priority than an earlier one, but the `break` prevented evaluating all of them.
- **Fix:** Removed `break` so all Ready processes in a queue are evaluated. Candidate selection picks the one with highest effective priority.
- **Affected file:** `aios-process-mgr/src/scheduler.rs:320`

### BUG-011: Flaky dependency graph tests due to non-deterministic topological sort
- **Status:** FIXED (v0.4.0)
- **Symptom:** `test_unload_order_reversed` and `test_block_dependency_graph_ordering` intermittently fail
- **Root Cause:** Kahn's algorithm processes nodes via `VecDeque` seeded from `HashMap` iteration, which is non-deterministic. Independent nodes (no dependency between them) can appear in any order. Tests assumed fixed ordering.
- **Fix:** Changed tests to verify only dependency constraints (if X depends on Y, then Y appears before X in load order), not absolute positions of independent nodes.
- **Affected files:** `aios-block-mgr/src/dependency.rs:225-236`, `tests/integration_test.rs`

## Potential Future Issues

### RISK-001: AtomicU64 packet_id wrapping
- **Description:** `PACKET_COUNTER` in ipc_protocol.rs is an `AtomicU64` that will wrap around after 2^64 packets
- **Impact:** Extremely unlikely in practice (would take years at high throughput)
- **Mitigation:** Not currently addressed; could add wrapping_add or reset logic

### RISK-002: Non-recursive `find_by_name` search
- **Description:** `BlockRegistry::find_by_name` does linear scan of all entries
- **Impact:** O(n) per lookup; negligible at current scale but could matter with thousands of blocks
- **Mitigation:** Could add secondary name -> id HashMap index

### RISK-003: No block unloading during active hot-swap
- **Description:** `BlockLoader::unload_block` logs a warning but does not prevent unloading an active block
- **Impact:** Could cause in-flight IPC messages to target a removed block
- **Mitigation:** Active blocks should be frozen before unload in production use

### RISK-004: Watchdog not integrated with orchestrator thread
- **Status:** FIXED (v0.3.0)
- **Description:** Watchdog crate was implemented but not wired to the AI Orchestrator thread in main.rs
- **Fix:** Watchdog heartbeat thread now runs in background during TUI session; dashboard header shows live watchdog state
- **Affected files:** `aios-tui/src/main.rs`, `aios-tui/src/dashboard.rs`

### RISK-005: WebView runs on a background thread — macOS incompatible
- **Description:** `WebBrowser` in `aios-webview` runs the winit event loop on a background thread; on macOS winit/wry require the event loop on the main thread
- **Impact:** Browser window will not open on macOS builds
- **Mitigation:** Documented; not addressed. On macOS spawn the webview from the app's main thread or use `build_as_child` inside the egui window (see TODO Phase 34)

### RISK-006: GUI Browser is a companion window, not embedded
- **Description:** The GUI Browser tab opens the webview in a separate OS window next to the egui dashboard rather than as a child viewport of the tab
- **Impact:** Cosmetic UX gap — window focus/navigation differs from an embedded browser
- **Mitigation:** Future work: `build_as_child` on Windows/macOS/X11 to render inside the egui tab (see TODO Phase 34)

### BUG-012: Recovery log get_pending_entries ignores completed IDs
- **Status:** FIXED (v1.0.0)
- **Symptom:** `test_recovery_log_pending` fails — `get_pending_entries()` returns completed entries instead of filtering them out
- **Root Cause:** The function skipped `COMPLETED:` marker lines but never collected the IDs from those markers to exclude matching entries. All entries with `status == "pending"` were returned regardless of whether they had been marked complete.
- **Fix:** Collect completed IDs from `COMPLETED:` lines first, then filter entries by excluding those whose ID is in the completed set.
- **Affected file:** `aios-persistence/src/recovery.rs:108-140`

### BUG-013: Kernel (`aios`) booted with an empty block registry — no browser
- **Status:** FIXED (v2.2.0)
- **Symptom:** On a fresh machine the kernel started with zero registered blocks; `aios-browser` was a plain library (no `StatefulBlock` impl), so no browser was available at boot and there was no auto-launch of the OS browser.
- **Root Cause:** `aios/src/orchestrator.rs:73` created an empty `BlockRegistry`; the 3-block boot sequence existed only in `aios-tui`/`aiosd`; `BrowserEngine` never implemented `handle_message`.
- **Fix:** Added `BrowserBlock` (`StatefulBlock`) in `aios-browser/src/block.rs`; kernel now registers hal/ipc_bus/scheduler/browser at boot, boot-discovers `AIOS_BLOCKS_DIR`, wires the browser handler into the `MessageRouter`, and the TUI `b` hotkey opens URLs in the OS default browser via the block.
- **Affected files:** `aios-browser/src/block.rs`, `aios/src/orchestrator.rs`, `aios/src/tui/mod.rs`, `aios/src/tui/ui.rs`, `aios/src/tui/app_state.rs`, `aios-tui/src/main.rs`, `aios-daemon/src/main.rs`

### BUG-014: DuckDuckGo search dropped first letter of result URLs
- **Status:** FIXED (v2.2.0)
- **Symptom:** `test_duckduckgo_parse_results` failed — every result URL lost its leading `h` (e.g. `ttps://example.com`)
- **Root Cause:** `DuckDuckGoBackend::parse_html_response` advanced past `href="` (6 chars) by 7
- **Fix:** Offset corrected from `+7` to `+6`
- **Affected file:** `aios-search/src/backends.rs:68`

### BUG-015: HtmlParser::extract_text included <head>/<title> text
- **Status:** FIXED (v2.2.0)
- **Symptom:** `test_html_parser_extract_text` failed — page text was `"Test Hello world"` instead of `"Hello world"`
- **Root Cause:** `extract_text` stripped only `<script>`/`<style>` and tags, leaving `<head>`/`<title>` text in the body text
- **Fix:** `extract_text` now strips `<head>...</head>` before tag removal; added `test_extract_text_strips_head`
- **Affected file:** `aios-browser/src/html_parser.rs:22-36`

### BUG-016: Chaos rapid-fire test asserted plaintext of redacted report
- **Status:** FIXED (v2.2.0)
- **Symptom:** `test_chaos_reporter_rapid_fire` failed — `json.contains("event #0")` was false
- **Root Cause:** Events with even indices used `zero_knowledge=true`, so `event #0` was SHA-256 hashed and never appeared in the JSON output
- **Fix:** Assertions now check redaction semantics: `event #0` absent, `event #1`/`event #99` present, `"redacted":true` present
- **Affected file:** `tests/chaos_test.rs:341-344`

### BUG-017: WorkflowCompiler emitted init/start with a return value
- **Status:** FIXED (v2.2.0)
- **Symptom:** `test_e2e_easylang_wasm_pipeline` failed — `result.functions_called` never contained `init`/`start`
- **Root Cause:** `WorkflowCompiler::generate_wat` exported `init`/`start` with `(result i32)`, but `BlockExecutor::execute_block` invokes them with an empty results buffer; the calls errored (logged as warnings) and the functions were not recorded
- **Fix:** `init`/`start` now export without a result, matching the executor contract and its unit fixtures
- **Affected file:** `aios-builder/src/compiler.rs:60-62`

### BUG-018: Bridge /api/v1/metrics never populated
- **Status:** FIXED (v2.2.0)
- **Symptom:** `test_e2e_bridge_http_endpoints` failed — Prometheus text contained no `HELP`
- **Root Cause:** `BridgeContext::metric_collector` was constructed but no handler recorded metrics, so `to_prometheus()` always returned an empty string
- **Fix:** Added axum request middleware `record_metrics` that records `http_requests_total` (counter), `http_last_latency_ms` (gauge) and `http_request_latency_ms` (histogram) for every request
- **Affected file:** `aios-bridge/src/server.rs`

### BUG-019: Fault-tolerance test asserted mid-quantum preemption
- **Status:** FIXED (v2.2.0)
- **Symptom:** `test_fault_tolerance_scheduler_survives_crash` failed — "Replacement (high priority) should be next"
- **Root Cause:** The scheduler continues the current process until its time-slice quota expires (time-slicing, no preemption), but the test scheduled once, then expected the newly spawned High process to run immediately while the current quantum was still active
- **Fix:** The test now spawns the replacement before the final `schedule_next()`, matching the scheduler contract verified by `test_priority_scheduling`
- **Affected file:** `tests/stress_fault_tolerance.rs:266-275`

### BUG-020: Safe-Mode Shell commands always returned "Unknown command"
- **Status:** FIXED (v2.2.2)
- **Symptom:** On the `aios-tui` Shell tab every SafeModeShell command (`ps`, `kill`, `spawn`, `status`, `logs`, `restart`, `help`, `blocks`, `load`, `unload`) printed `Error: Unknown command`; only `fetch`/`search`/`open`/`clear` worked
- **Root Cause:** `execute_shell_cmd` in `aios-tui/src/main.rs:160` mapped every unrecognized command to `ShellCommand::Unknown(cmd.to_string())`, bypassing `SafeModeShell::parse_command` — only the TUI's own four commands reached the SafeModeShell, so the entire safe-mode command set was unreachable
- **Fix:** Commands now route through `SafeModeShell::parse_command`; `help`/`?` additionally list the TUI-specific commands; `blocks` output now prints the block state cleanly (`Active`, not `Some(Active)`) via `registry.topology_with_state()`
- **Affected files:** `aios-tui/src/main.rs:160-177`, `aios-watchdog/src/safe_mode.rs`

### BUG-021: extract_text returned empty text for pages with `<!DOCTYPE html>`
- **Status:** FIXED (v2.7.0)
- **Symptom:** `HtmlParser::extract_text` returned an empty string for any page whose root is `<!DOCTYPE html><html>…`; all browsed pages appeared blank in the TUI Web tab
- **Root Cause:** `extract_text` iterated the body's own text instead of walking the element children of the document root, so a doctype-first document produced no text
- **Fix:** `extract_text` now iterates the element children of the document root; added regression test `test_extract_text_with_doctype`
- **Affected file:** `aios-browser/src/html_parser.rs`

### BUG-022: IpcBus `DropOldest` evicted the most critical packet
- **Status:** FIXED (v2.7.0)
- **Symptom:** with `BoundedBusPolicy::DropOldest`, overflow discarded the highest-priority queued packet and kept the least important one
- **Root Cause:** `DropOldest` popped from the front, but the queue is ordered highest-priority-first (send time order for equal priorities)
- **Fix:** `DropOldest` now pops from the back (lowest priority); added `test_drop_oldest_keeps_highest_priority`
- **Affected file:** `aios-ipc/src/bus.rs`

### BUG-023: Bridge status handler never listed the newest process
- **Status:** FIXED (v2.7.0)
- **Symptom:** `GET /api/v1/status` and the `status` intent showed every process except the newest one
- **Root Cause:** the handler probed PIDs `0..process_count`, but process IDs start at 1, so the last (newest) process was always skipped
- **Fix:** the handler now iterates `scheduler.all_processes()`; the TUI processes tab uses the same source
- **Affected files:** `aios-bridge/src/server.rs`, `aios/src/tui/ui.rs`

### BUG-024: Bridge `MetricType::All` hardcoded process_count to 0
- **Status:** FIXED (v2.7.0)
- **Symptom:** metrics for the `All` metric type always reported `process_count = 0`
- **Root Cause:** the count was read after `scheduler` was dropped (moved into the report), so it always evaluated to 0
- **Fix:** `process_count` is captured before the scheduler is dropped
- **Affected file:** `aios-bridge/src/server.rs`

### BUG-025: TUI Web back-navigation ping-ponged forever
- **Status:** FIXED (v2.7.0)
- **Symptom:** pressing `b` to go back to page A, then `b` again, returned to B instead of staying on A — A↔B infinite loop
- **Root Cause:** `load_url` always pushed the URL onto the history stack, including when called for back-navigation, re-adding the page that was just popped
- **Fix:** `load_url` gained `push_history: bool`; back navigation pops without re-pushing; all call sites updated
- **Affected file:** `aios-tui/src/main.rs`

### BUG-026: Rapid `B` presses spawned multiple native browser windows
- **Status:** FIXED (v2.7.0)
- **Symptom:** pressing `B` repeatedly in the TUI Web tab started several native browser instances
- **Root Cause:** no guard between the keypress and the spawn; each press launched the OS browser
- **Fix:** a `WEB_BROWSER_SPAWNING` atomic guard allows one spawn in flight until the child is reported
- **Affected file:** `aios-tui/src/main.rs`

### BUG-027: GUI browser open blocked the egui UI up to 45 s
- **Status:** FIXED (v2.7.0)
- **Symptom:** opening the WebView from the GUI Browser tab froze the dashboard for up to 45 s (window init timeout)
- **Root Cause:** `WebBrowser::open` ran synchronously on the egui thread
- **Fix:** the open runs on a background thread (`pending_browser`/`pending_browser_error` slots, `browser_opening` guard); `poll_browser_open` picks up the result each frame; repeated opens during startup are ignored
- **Affected file:** `aios-gui/src/app.rs`

### BUG-028: DuckDuckGo `uddg` redirect URL not decoded
- **Status:** FIXED (v2.7.0)
- **Symptom:** result URLs pointed at `https://duckduckgo.com/l/?uddg=%2F...` instead of the real target
- **Root Cause:** `DuckDuckGoBackend` returned the redirect URL as-is
- **Fix:** `resolve_duckduckgo_url` unwraps the `uddg` parameter, skipping non-http/s values; `aios-search` adds the `url` dependency; 4 tests
- **Affected files:** `aios-search/src/backends.rs`, `aios-search/Cargo.toml`

### BUG-029: `save_telemetry` clobbered earlier batches
- **Status:** FIXED (v2.7.0)
- **Symptom:** saving telemetry twice left only the latest batch in the store
- **Root Cause:** every batch was written under the same key
- **Fix:** keys are assigned from a monotonic `TELEMETRY_NEXT_KEY` counter persisted in `META_TABLE`; added `test_save_telemetry_does_not_clobber_previous_batches`
- **Affected file:** `aios-context/src/persistence.rs`

### BUG-030: compressed-telemetry chunk keys collided each round
- **Status:** FIXED (v2.7.0)
- **Symptom:** each compression round overwrote the previous chunk, so only the last compression survived
- **Root Cause:** chunk keys were derived from a timestamp/metric key that was identical across rounds
- **Fix:** chunks use a monotonic `next_chunk_id`; removed `chrono_block_name`; added `test_multiple_compression_rounds_do_not_collide`
- **Affected file:** `aios-context/src/compressed_telemetry.rs`

### BUG-031: `response_err` discarded the error message
- **Status:** FIXED (v2.7.0)
- **Symptom:** IPC error responses carried an empty payload, so callers saw a generic failure with no message
- **Root Cause:** `response_err` built the response with `Payload::Empty`
- **Fix:** the message is carried as `Payload::Text(msg)`; added `test_response_err_carries_message`
- **Affected file:** `aios-core/src/ipc_protocol.rs`

### BUG-032: capability `remaining_ms` was inverted
- **Status:** FIXED (v2.7.0)
- **Symptom:** long-lived capabilities reported ~0 ms remaining; `remaining_ms` grew as expiry approached
- **Root Cause:** `remaining_ms` computed `now − expires`
- **Fix:** now `expires_at_ms.saturating_sub(now_ms())`; added a test for a future expiry
- **Affected file:** `aios-security/src/capability.rs`

### BUG-033: priority-inheritance counter never incremented
- **Status:** FIXED (v2.7.0)
- **Symptom:** `total_inheritances` always reported 0 even when priority boosts happened
- **Root Cause:** the field was declared but never incremented
- **Fix:** the counter increments in both the `acquire_lock` and `request_resource` boost paths and is surfaced via `state()`; tests added
- **Affected file:** `aios-process-mgr/src/priority_inheritance.rs`

### BUG-034: `restore_linear_memory` silently truncated oversized data
- **Status:** FIXED (v2.7.0)
- **Symptom:** restoring a larger state snapshot into linear memory silently dropped the trailing bytes
- **Root Cause:** the copy length was `min(data, memory)`
- **Fix:** restore now fails explicitly when data exceeds the linear memory; `aios-live-update` logs a warning; added `test_restore_linear_memory_rejects_oversized_data`
- **Affected files:** `aios-wasm/src/sandbox.rs`, `aios-live-update/src/wasm_engine.rs`

### BUG-035: CPU affinity applied to the scheduler thread
- **Status:** FIXED (v2.7.0)
- **Symptom:** `set_cpu_affinity` pinned the scheduler thread (OS affinity targets the calling thread) instead of the spawned process thread
- **Root Cause:** the OS call was invoked from the scheduler context
- **Fix:** the mask is stored per-thread (`Arc<Mutex<Vec<usize>>>`) and applied by the spawned thread itself before running the payload; `validate_cores` pre-validates the mask; `set_cpu_affinity` no longer touches the calling thread
- **Affected files:** `aios-process-mgr/src/cpu_affinity.rs`, `aios-process-mgr/src/scheduler.rs`

### BUG-036: TUI/bridge lock-order inversion
- **Status:** FIXED (v2.7.0)
- **Symptom:** deadlock risk — the TUI blocks tab locked `scheduler → registry` while the bridge used `registry → scheduler`
- **Fix:** both sides now lock `scheduler → registry`
- **Affected file:** `aios/src/tui/ui.rs`

### BUG-037: WMIC `AdapterRAM` 32-bit overflow
- **Status:** FIXED (v2.7.0)
- **Symptom:** GPUs with more than 4 GB VRAM reported a bogus ~4 GB; `0xFFFFFFFF` overflow
- **Fix:** `0xFFFFFFFF` (`AdapterRAM` > 4 GB) is treated as unknown (0)
- **Affected file:** `aios/src/hw_probe.rs`

### BUG-038: wasm `timeout_ms` never enforced — epoch deadline never reached
- **Status:** FIXED (v2.7.0)
- **Symptom:** no host-side ticker ever incremented the engine epoch, so `timeout_ms` was not enforced as wall-clock time; only the fuel limit bounded runaway wasm (an infinite loop ran until fuel ran out)
- **Root Cause:** `set_epoch_deadline(1)` armed the store, but nothing called `Engine::increment_epoch()`, so the deadline was unreachable (engine epoch stayed 0)
- **Fix:** a per-engine background ticker (`EpochTicker`) calls `Engine::increment_epoch()` every `timeout_ms / 4`; every store is armed with `EPOCH_TICKS_PER_TIMEOUT = 4` ticks, and `call_func`/`instantiate` (plus the executor's `init`/`start`) re-arm the deadline before each wasm call so long-lived stores keep working while every call is bounded by `timeout_ms`
- **Tests:** `test_epoch_timeout_interrupts_runaway_wasm` (infinite loop interrupted in ~150 ms with fuel that alone would take ~10 s) and `test_epoch_deadline_rearmed_between_calls`
- **Affected files:** `aios-wasm/src/sandbox.rs`, `aios-wasm/src/executor.rs`

### BUG-039: GUI/TUI crash on hardware detect — `wmic` CSV rows indexed past bounds
- **Status:** FIXED (v2.9.1)
- **Symptom:** `aios-gui` (and any binary running `HardwareProfile::detect`) panicked at startup with `index out of bounds: the len is 2 but the index is 2` in `aios-hal/src/hardware.rs` — the GUI window never opened
- **Root Cause:** `detect_memory` parsed `wmic memorychip get Capacity,Speed,DimmLocator /format:csv` by indexing `parts[2]` after only checking `parts.len() >= 2`; on machines where wmic emits short rows (e.g. a blank Speed column collapsing to a 2-field line) the indexing panicked
- **Fix:** extraction into a pure helper `HardwareProfile::parse_wmic_memory_csv` that requires `parts.len() >= 3` (Node + Capacity + Speed) before touching any index; malformed/short rows are skipped instead of crashing
- **Tests:** `test_parse_wmic_memory_csv_full_rows` (two DIMMs summed, speed read) and `test_parse_wmic_memory_csv_short_rows_no_panic` (short 2-field row skipped, valid row still parsed)
- **Affected files:** `aios-hal/src/hardware.rs`

### BUG-040: `grub-install` failed with exit 127 in the live installer environment
- **Status:** FIXED (v2.33.0)
- **Symptom:** the installer copied the rootfs to the target, then died at
  `grub-install` with `exitcode=0x00000100`/`0x7f`; kernel panic "Attempted to kill init".
- **Root Cause:** the Alpine `grub-install` binary links `liblzma.so.5` and
  `libdevmapper.so.1.02` (in packages `xz-libs` and `device-mapper-libs`); with
  only the `xz`/`lvm2` binaries in the image, the dynamic linker refused to start
  the binary (exit 127). The kernel later loads the `dm` module on demand.
- **Fix:** ship `xz-libs` and `device-mapper-libs` in the initramfs; grub-install
  for i386-pc and x86_64-efi now exits 0. Diagnostics were added via a
  `ldd`-based check in the build-time debug path (`AIOS_DBG=1`), and stderr of
  grub-install is captured to `/mnt/target/grub-err.txt`.
- **Affected files:** build tooling (initramfs package list), `live/aios-install`

### BUG-041: `sfdisk` rejects GPT type names with spaces (`type=BIOS boot`)
- **Status:** FIXED (v2.33.0)
- **Symptom:** heredoc line `size=1M, type=BIOS boot` aborted partitioning with
  `>>> line 2: unsupported command`.
- **Root Cause:** sfdisk parses comma-separated fields; a type name containing a
  space is not accepted as a bare token.
- **Fix:** use the raw GUID for the BIOS boot partition type:
  `type=21686148-6449-6E6F-744E-656564454649`.
- **Affected files:** `live/aios-install`

### BUG-042: quoted heredoc left `${DEV}` literal in grub.cfg → `root=3`
- **Status:** FIXED (v2.33.0)
- **Symptom:** the installed system failed to boot: kernel panic
  `VFS: Unable to mount root fs on "3" or unknown-block(0,3)`.
- **Root Cause:** grub.cfg was generated with a quoted heredoc (`cat <<'GRUB'`),
  so `${DEV}` stayed literal in the file; GRUB then substituted its own (empty)
  `${DEV}` variable, turning `root=${DEV}3` into `root=3`.
- **Fix:** generate the heredoc unquoted (`<<GRUB`) so the shell expands `${DEV}`
  before GRUB reads the file.
- **Affected files:** `live/aios-install`

### BUG-043: GRUB cannot embed BIOS core.img on GPT without a BIOS Boot partition
- **Status:** KNOWN LIMITATION, handled (v2.33.0)
- **Symptom:** `grub-install --target=i386-pc` warned `this GPT partition label
  contains no BIOS Boot Partition; embedding won't be possible` and exited 1.
- **Root Cause:** on GPT disks GRUB BIOS has nowhere to embed `core.img` (the
  post-MBR gap is not usable for GPT layout without a dedicated partition).
- **Workaround:** the installer creates a dedicated 1 MiB BIOS boot partition
  (GUID `21686148-...`) as the first partition, so BIOS embedding works. UEFI
  boots are unaffected (EFI system partition is used).

### BUG-044: RAW-discriminator — real-hardware GP#13 proves corrupt IDT gate for vector-32 (PIT IRQ0)
- **Status:** CONFIRMED on real hardware via byte-truth (v0.5.1)
- **Symptom:** on real USB-flashed hardware the boot reached the discriminator
  probe, printed RAW IDT gate dumps, then a planned `int 0x20` soft-int fired
  a #GP (General Protection Fault, vector-13) at non-canonical `ip=0xffffffff000aa2`.
- **Byte-truth evidence:**
  - fresh ISO written to USB as raw bytes, read-back verified `mism=0`, contained
    the markers IDT-RAW-32 and IDT-RAW-50 (RAW=True on the booted image);
  - vector-50 (the soft-int used by the scheduler probe) is intact;
  - vector-32 gate descriptor offset is corrupt:  x000aa2 + upper=0xffffffff
    instead of kernel link address  xffffffff8000xxxx — the mid-16 bits of the
    handler offset are zeroed, so a soft-int to vector 32 lands at a non-canonical
    address and #GP/#GP13 fires.
- **Root Cause (hypothesis, awaiting fix):** the IDT gate descriptor for vector-32
  is corrupted when it is installed — offset_mid (bits 16..31 of the handler
  address) is zero despite a correct offset_high=0xffffffff. Vector-50 is built
  by a separate path and is intact menus; this discriminator proved the corruption
  is in the raw gate bytes, not in the ISO/limine/bootloader.
- **Fix direction:** harden/hard-patch vector-32 gate installation in
  ios-kernel/src/interrupts/idt.rs (set_handler/set_gate) so offset_mid is
  always derived from the full 64-bit handler (bits 16..31), not truncated; then
  re-verify via RAW discriminator probe.
- **Affected files:** ios-kernel/src/interrupts/idt.rs (gate install),
  ios-kernel-run/src/main.rs (probe).

## FIXED (network config/DHCP): nested updates and DHCP transaction matching

`NetworkConfig::apply_updates` mishandled nested `dns` values and whole
`interfaces` arrays, so partial `net set` updates could be rejected or lose
fields. It now accepts `dns` objects, address strings, search-domain arrays and
`null`, validates `InterfaceConfig` arrays and keeps `version >= 2`.
The DHCP client wrote/read the xid at `p[3..7]`, changed it between DISCOVER
and REQUEST, and accepted replies from any transaction. The xid is now stable,
correctly located at `p[4..8]`, and OFFER/ACK replies with a foreign xid are
discarded.

## FIXED (host network): `net recheck` was a cached-status stub

Host `console net recheck` used to report `unavailable` because no host-side
fresh link probe existed. `aios-sys-control::host_net` now parses `netsh` and
`ip addr` output into `AdapterState`, `NetManager` provides `recheck()`,
`adapters()` and `lease()`, and `HostBackend` exposes
`net recheck|apply|adapters|lease`. `net apply` persists first and then
rechecks; lease persistence preserves unrelated config fields.
`net lease` reports `no DHCP lease acquired in this session` only before a
lease exists, not after one is bound.

## KNOWN LIMITATION (NIC provisioning): no new real-hardware proof

AutoHAL now classifies PCI Ethernet/Wi-Fi hardware, offers exact and
class-wide NIC builtins, retains signed capability tokens for live drivers,
and `driver nics` reports their state. The kernel exposes a shared NIC
inventory and real `net` text commands. These changes are covered by unit,
integration and no_std build checks; no new RTL8169/PCnet/virtio-net
real-hardware bring-up or QEMU runtime proof is claimed by this change.
## Voice pipeline notes (2026-11-27)

- Fixed: `EasyLangParser::parse_line` and `ScriptGenerator` validation treated the colon in `https://...` as a label separator. URLs in EasyLang commands now parse correctly; the `label: command` form is still validated.
- Fixed: `SystemCommand::from_prompt` now accepts `notify: text` as well as `notify text` by trimming the label colon.
- Known limitation: live microphone transcription requires either Whisper model files (`AIOS_WHISPER_MODEL` or `models/whisper`) or a configured Whisper-compatible HTTP endpoint (`AIOS_STT_URL`). Without either, the pipeline fails closed with `UnavailableSttEngine`; tests use `MockAudioSource` and `MockSttEngine`.
- Known limitation: the guarded `aios` host calls are audit-only. They enforce capabilities and log requests but intentionally do not spawn real processes or perform network fetches.
