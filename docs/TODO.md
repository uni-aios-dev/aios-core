# AIOS Development Roadmap

## Completed

- [x] Full browser with Web3 provider and wallet (2026-11-28) — real WebView
      (`aios-webview`) with JS/CSS/cookies, shared EIP-1193 `window.ethereum`
      (`aios-browser/src/provider.js`), `aios-web3` local secp256k1 wallet,
      EIP-191 signing, per-origin permissions, built-in EVM chains, SSRF-safe
      JSON-RPC, host GUI windows `F7` / `F10` and honest kernel Start status
- [x] Post-audit security hardening (2026-11-27) — centralized secret resolver
      (`aios_core::secrets`), PBKDF2 bridge auth with lockout/default-deny,
      bounded DTOs, SSRF-safe browser fetches, confined block paths, poisoned-lock
      recovery, bounded auth-failure tracking, a direct-client URL-boundary audit,
      an untrusted browser profile for bridge URLs, scheduler zero/overflow and
      JS-length hardening with poison-safe cluster executors, and a CI gate for
      documented `unsafe` blocks
- [x] In-kernel desktop apps (v2.83.0) — App Store (`F4`), Calculator, Files
      viewer, Text Editor plus Terminal/Network launchers run on bare metal;
      `STORE_IDS` catalog, mouse/keyboard controls, serial proofs, and PS/2/xHCI
      arrow fixes
- [x] Low-overhead ring-3 demos (v2.82.0) — five demo tasks dormant by default,
      started once from `Пуск → Ring-3 демо` or by the `ring3-demo` feature;
      A/B sleep+pacing instead of busy-spin, 250 ms GUI client, 60/30 Hz render,
      sampled proof lines, `AIOS_KERNEL_FEATURES` override
- [x] Native kernel desktop (`aios-kernel/src/gui.rs`) — the single user-facing
      GUI entered from `idle_loop()` at boot: dark desktop, bottom taskbar with
      `☰ Пуск`, sorted/searchable Start, taskbar buttons for open windows,
      `F1`-`F9` functions and `F10`-`F12` window controls; kernel TUI is a fallback
- [x] Native kernel desktop settings (v2.84.0) — `WinKind::Settings` window with
      seven wallpaper and seven accent presets plus taskbar-clock / network-globe
      / cascade / 24-hour-format toggles; live wallpaper, title-bar and taskbar
      colours; mouse and keyboard (`←/→`, `↑/↓`, `C`/`G`/`W`/`T`) control;
      self-validating CMOS record (`gui_settings.rs`, bytes `0x7B..=0x7E`) that
      survives a reboot on real hardware
- [x] Native kernel wall clock (v2.84.0) — read-only CMOS RTC driver
      (`rtc.rs`) with BCD/binary, 12/24-hour and update-in-progress handling;
      the task-bar clock shows real `HH:MM:SS` (uptime fallback) and the Clock
      window shows the weekday, full date, wall time, uptime and tick count
- [x] Cyrillic framebuffer glyphs and Unicode-aware text helpers — Russian Start,
      taskbar, titles and text fields; ↑/↓/Enter/Esc/Win navigation of Start
- [x] One-GUI policy — host TUIs no longer spawn `aios-gui`; the legacy
      `aios-webview` launcher is documented as compatibility-only
- [x] Working official store catalogs — object/array `index.json`, nested
      `blocks/<name>/block.wasm`, localized descriptions, capability aliases and
      hash/size enrichment
- [x] Stateful console blocks — `block run <name> <text...>` over a shared
      `BlockExecutor`, with calculator and minesweeper shipped in
      `aios-official-store`
- [x] Phase 1: Workspace scaffold + IPC binary protocol
- [x] Phase 2: Hardware Abstraction Layer with detection and tier classification
- [x] Phase 3: Block Manager (registry, loader, message router)
- [x] Phase 4: Process Manager (scheduler, crash resilience, IPC control)
- [x] Phase 5: Live-Update Engine (hot-swap, rollback, state transfer)
- [x] Phase 6: AI Orchestrator (intent engine) + TUI dashboard
- [x] Phase 7: Integration tests (10 full-lifecycle tests)
- [x] Documentation: Architecture, changelog, bugs, TODO, agent rules
- [x] Phase 8: AI Watchdog & Emergency Recovery Engine (heartbeat, safe mode shell)
- [x] Phase 9: Capability-Based Security & Sandboxing (tokens, access control, sandbox)
- [x] Phase 10: Persistent System Context Store (telemetry, workflows, stability)
- [x] Phase 11: System Integration (watchdog↔TUI, context↔scheduler, aging, priority queue)
- [x] Phase 12: Docker + CI/CD infrastructure
- [x] Phase 13: Persistent DB (redb), CLI Shell, storage detection, RT scheduler, stress tests
- [x] Phase 14: Multi-Binary Compatibility (`aios-exec-compat`) — POSIX/Win32 translation, dependency healing, sandbox compat
- [x] GUI Desktop Shell (`aios-gui`) — egui/eframe native window, Start menu, function windows, taskbar, dark theme, keyboard navigation
- [x] GUI Start menu & shared program catalog — `src/desktop.rs` (`DesktopApp`, `StartAction`, `StartEntry`, `DesktopState`/`DesktopWindow`) and `src/voice.rs` (`Program`, `ProgramAction`, `PROGRAMS`, `programs()`, `run_program()`); sorted, searchable entries, real `Обновить всё` / `Приостановить всё` actions, 41 passing tests
- [x] Persisted desktop settings (`aios-gui`) — `src/desktop_settings.rs` (`DesktopSettings`, `Wallpaper`, JSON load/save/session), `src/tabs/settings.rs` Settings window (`F11`, taskbar `⚙`, Start `Настройки`); live wallpaper/accent/zoom/tray/icon/window controls, explicit + exit autosave at `<AIOS_DATA_DIR>/desktop_settings.json`
- [x] Interface Documentation (`docs/INTERFACE.md`) — full GUI/TUI usage guide, bilingual
- [x] Scheduler Real OS Threads — `RealThread`, `TerminateFlag`, `SuspendFlag`, cooperative kill/suspend
- [x] BlockExecutor — WASM block execution bridge between `BlockRegistry` + `WasmSandbox`
- [x] WatchdogRunner — real background thread with `AtomicBool` stop, timeout detection, action collection
- [x] RealTcpBlock — real `std::net::TcpListener`/`TcpStream` sockets with non-blocking accept
- [x] WasmLiveUpdateEngine — real WASM module deploy/swap/rollback during live update
- [x] RealUdpBlock — real `std::net::UdpSocket` with broadcast, plus `port()` accessor
- [x] Integration Tests: Real I/O — 55 tests across 6 files (file, network, WASM, threads, hot-swap, lifecycle)
- [x] Scheduler CPU Affinity — `SetThreadAffinityMask` (Win) / `sched_setaffinity` (Linux) per-core pinning
- [x] Phase 15: Zero-Copy IPC Ring Buffers — lock-free ring buffer with producer/consumer indices
- [x] Phase 16: Hardware-Enforced Memory Protection (MPK / PKS) — Intel MPK, ARM Memory Domains, 27 tests
- [x] Phase 17: AI KV-Cache & State Compression — FP8/INT4 quantization, ZSTD compression, LRU cache
- [x] Phase 18: Atomic Copy-on-Write (CoW) Persistence — SnapshotManager, RecoveryLog, atomic commit
- [x] Phase 19: IOMMU Support for DMA Isolation — DMA management, page tables, IOMMU domains, 25 tests
- [x] Phase 20: TEE (Trusted Execution Environment) Integration — SGX/TrustZone/SEV, sealing, attestation, enclaves, 28 tests
- [x] Docker: Multi-stage production build — builder + runtime (debian:bookworm-slim), entrypoint aios-tui
- [x] Phase 21: aios-bridge — HTTP/WS API gateway + Intent engine (RU/EN) + Capability enforcement
- [x] Phase 44: 7-tab kernel TUI + `--safe-mode` + GUI AI Studio/Network Settings (v2.8.0)
- [x] Phase 45: AI Console chat persistence + `/preset` templates + streaming (v2.9.0)
- [x] Phase 46: Live USB bootable image — hybrid BIOS+UEFI ISO with Linux kernel, AIOS auto-start TUI, `aios-install` installer, reproducible `live/build.sh` (v2.9.5)
- [x] Phase 47: Virtual File System (`aios-vfs`) + two-panel File Manager (`aios-fm`) with Files tab in TUI and GUI — AIOS:// and HOST:// schemes, capability-gated host access, cancellable async copy/move/delete with progress, AI file preview (v2.10.0)
- [x] Phase 48: Multi-node distributed cluster (`aios-cluster`) — TCP/in-memory transports, discovery via heartbeats, load-aware/round-robin/tier placement, remote spawn/kill/priority, failover respawn, config from env/JSON (v2.11.0)
- [x] Phase 49: `aios-init` — static-musl PID 1 init for the initramfs: core VFS mounts, `/dev/console`, block supervisor with restarts + zombie reaping, rescue-shell fallback, `build_initramfs.sh` cpio/gzip packaging, GRUB/Syslinux `init=/init console=tty0` wiring (v2.12.0)
- [x] Phase 50: `aios-init` hands over to the real kernel TUI — `build_initramfs.sh` builds/stages the static-musl `aios` as `/system/aios-core` (boot straight into the kernel TUI, rescue shell as fallback), adds `--keep-rootfs` + rootfs cleanup guard; `live/build.sh` gains the optional `USE_AIOS_INIT=1` mode with a dedicated GRUB menu (v2.13.0)
- [x] Phase 51: `aios-init` is the default initramfs `/init` in the Live ISO — `live/build.sh` step [4] packs the aios-init initramfs by default (`aios-init` as `/init`, `aios` as `/system/aios-core`, busybox only as rescue shell), step [5] writes the `init=/init console=tty0` GRUB menu; the legacy busybox `switch_root` path is preserved behind `USE_BUSYBOX_INIT=1`, the `USE_AIOS_INIT=1` switch is removed (v2.14.0)
- [x] Phase 52: Cluster management in the kernel TUI Shell — `cluster status/nodes/spawn/kill/migrate` commands drive `DistributedScheduler` on real `SchedulerProcessExecutor` threads; `OrchestratorState` keeps the scheduler handle alive; process migration between nodes (spawn-then-kill) (v2.18.0–v2.19.0)
- [x] Phase 53: Stateful process migration — `ProcessExecutor::extract_state`/`restore_state`, `Spawn` carries the state snapshot on the wire (`GetState`/`GetStateReply`), `migrate` restores it on the destination before killing the source (v2.20.0)
- [x] Phase 54: Checkpoint replication — workers broadcast a per-process state snapshot to all peers each heartbeat; `tick()` restores the newest replicated checkpoint when a hosting node is lost and prunes stale snapshots by `checkpoint_ttl` (builder + `AIOS_CLUSTER_CHECKPOINT_TTL_MS`, default 15 s) (v2.21.0)
- [x] Full project audit + program scheme & function map — build/clippy/fmt/test sweep (1338 tests green), flaky RT stress threshold fixed (dual debug/release), new `docs/AUDIT.md` + `docs/SCHEME.md` with per-crate function maps, bilingual (v2.28.1)
- [x] Phase 55: `aios-sys-control` - system control plane: `NetManager` (simulated/host Wi-Fi via netsh, DHCP craft/parse, lease persistence), `LayoutManager` (EN/RU input hotkeys with per-window overrides), `PowerManager` + thermal governor 80/70 C driving cloud LLM offload, `KeyringVault` (AES-256-GCM redb, TEE-bound sealing); TUI sys status line + `l` hotkey, GUI top-bar segments, bridge REST `/api/v1/sys/{status,wifi/scan,wifi/connect,layout}`; 47 unit + 32 integration tests (v2.29.0)
- [x] Web authentication for `aios-studio` + CORS lockdown — local accounts (`AIOS_DATA_DIR/users.json`), salted + key-stretched (SHA-256 × 10 000) passwords, self-signed HMAC-SHA256 session tokens (12 h TTL), `require_auth` middleware gating `/api/v1/*`, sign-in / create-account UI, `apiFetch` + `localStorage` token, sidebar user badge / sign-out (v2.30.0; Rust build NOT yet verified on this host)
- [x] `scripts/build-live-iso.sh` — Linux/macOS Docker/podman ISO build wrapper (v2.31.4); `live/build.sh` offline toggle via `CARGO_NET_OFFLINE`
- [x] Phase 56: Bare-metal Phase 1 — Limine + GOP boot (`limine` 0.6.5). `aios-kernel` is now a Limine-protocol ELF booted from a hybrid BIOS+UEFI ISO; a native framebuffer console (`framebuffer.rs`/`console.rs`, vendored 8x8 font) replaces the deleted VGA text driver; the memory map + HHDM come from Limine; `aios-kernel-run` builds the ISO (`xorriso` + `limine bios-install`) and boots it in QEMU under OVMF/GOP or legacy BIOS (v2.34.0)
- [x] **Bare-metal kernel boots from a USB flash drive (v2.38.0)**: the isohybrid ISO is byte-copied to `aios-kernel-usb.img`; the same image boots on legacy BIOS (Limine MBR → `limine-bios.sys`) and UEFI (ESP → `BOOTX64.EFI`). `aios-kernel-run` produces the USB image and supports `AIOS_QEMU_USB=1` for a full boot-from-USB smoke test. `scripts/flash-usb.ps1` writes the image to a physical stick with SHA-256 + MBR-signature verification.
- [ ] **Bare-metal USB verification on real hardware (v2.38.2+)**: after flashing Kingston with the latest kernel, verify the TUI renders and keyboard input works on the MSI laptop. **If F8 is pressed at boot, debug markers appear in the top-left corner** showing all 14 STEP markers. If the system halts without F8, the quiet boot hides the failure — press F8 to see where it stopped. Use `STEP` markers + `HALT_REASON` + debug port `0x80` to identify the failure point. Fix the root cause (likely PIT IDT gate corruption on real hardware).
- [x] **Windowed kernel GUI (`gui` command, v2.38.22)**: shell command `gui` switches the whole screen to a full-screen windowed desktop (`src/gui.rs`) — icon column (System/Uptime/About), bottom task bar, z-ordered windows with title bar + close button + drag, `Tab` focus cycle, `Esc` close/leave, live System/Uptime/Welcome windows reusing the TUI PSF text path; `tui`/`Esc` returns to the console+TUI. Verified in QEMU via monitor `sendkey` (switch to Shell, run `gui`), pixel scan of the screendump and `[serial] tick` liveness.
- [x] **GUI stability on real hardware (v2.38.23)**: field feedback on the first GUI build — the desktop flickered on the panel and the Windows key (an extended 0xE0/0x5B scan code) crashed the kernel. Fixed: `gui::render()` switched to damage-based partial repaint (`Rect`/`DIRTY`, `dirty_all`/`dirty_rect`/`dirty_window`, `mark_live_dirty`) so idle frames only refresh the live System/Uptime windows instead of the whole framebuffer; the ~100 Hz IRQ timer bar is gated while the GUI owns the screen; extended keys are dropped at the source (`ps2::feed_key` `EXT` latch and a `last_sc_ext` filter on the `LAST_SCANCODE` IRQ band); panics/fatal are now painted directly onto the framebuffer (`console::panic_report`/`panic_screen`) so a crash is visible without serial. Verified in QEMU: static desktop byte-identical across frames 1 s apart, `sendkey meta_l` + `meta_r` produce no panic, tick liveness 496 s.
- [x] **Smooth GUI pipeline (v2.38.24)**: full double buffering + 60 FPS cadence. `render()` now paints the whole frame into a RAM backbuffer mapped once from the frame allocator (`ensure_backbuffer`, `Framebuffer::from_ram`, `BACKBUF_BASE = 0xFFFF_FF00_0040_0000`, never freed; 4 MiB @ 1280×800) and publishes only the dirty rectangle to VRAM via `Framebuffer::blit_region` (one `copy_nonoverlapping` per scanline), so the panel always sees a complete frame — no tearing, no flicker, no mouse trail; a failed map degrades to the direct-VRAM path (`BACKBUF_FAIL`, no panic). `idle_loop` drives `gui::render()` on its own every-tick gate (≈100 FPS) while the TUI and the lid/thermal probes keep their ~20 Hz / 5-tick gates. Verified in QEMU (UEFI): `[serial] gui backbuffer 4000 KiB at 0xffffff0000400000`; two screendumps 1 s apart differ in 832 of 1,024,000 pixels, all inside the live-telemetry box (606,326)–(727,389); `meta_l/meta_r` produce no panic; ticks to 470 s.
- [x] **Ring-3 client windows (v2.38.25)**: the window system is open to user space. `SYS_GUI` (gate id 6) dispatches CREATE (`rdi = 0`, `rsi` → 16-byte `CreateReq { w, h, buf, title }` of user VAs; every pointer checked through `memory::translate_user` (requests, buffers and titles revalidated on every composite), sizes capped 8..=512 px / 512×512×4 bytes, title copied ≤ 24 bytes) and PRESENT (re-damages the client window, re-spawning it if closed). The `CLIENTS` registry (`MAX_CLIENTS = 4`) holds pid/buffer/size/title; `WinKind::Client(id)` windows composite the client's dense buffer through the new `Framebuffer::blit_at` below the title bar, titled via `win_live_title` in the title bar and task bar; `enter()` raises registered clients above the built-ins (`raise_clients()` — they register while the console still owns the screen). Fourth ring-3 task added (`MAX_TASKS`/`MAX_PID` 5 → 6): a raw-asm 96×64 painter with a colour rotating every 6 ticks. Verified in QEMU (UEFI): `ring3 pid 5 registered client window 0 (96x64)`; client body exactly (592,284)–(687,347) = 6144 px of one colour that changes across screendumps; diff bbox limited to client + telemetry boxes; no panics; ticks to 499 s.
- [x] **Input events to ring-3 clients (v2.38.26)**: client windows are now interactive. `client_syscall` dispatches `rdi` 0 CREATE / 1 PRESENT / 2 GET_EVENT (else `u64::MAX`); GET_EVENT drains the client's single pending event word — `EV_NONE = 0`, `EV_KEY = 1 | ascii << 8`, `EV_CLICK = 2 | rel_x << 8 | rel_y << 24` (body-relative), keep-first, unknown pid → `u64::MAX`. `handle_scancode` hands printable keys to the focused client (instead of the kernel typed-text note) and `dispatch_click` posts body clicks before the z-order shuffle (addressed by client id, immune to `bring_to_front` slot shifts); `raise_clients()` focuses the frontmost client on GUI entry. Demo D polls GET_EVENT each cycle: key → red fill + `write 6: ui key`, click → green fill + `write 8: ui click` (new raw-asm ops: `test rax,rax`, `mov ecx,eax`, `and ecx,0xFF`, `cmp ecx,imm8`, forward `jz`/`je`/`jmp` with `patch_rel8`). Verified in QEMU (UEFI, port 45617): `[gui] client 0 click (48, 36)` + `[sysc] pid 5 write 8: ui click`, `[gui] client 0 key 'r'`; screendump colour math (XRGB, top byte dropped): f1 = base + 226 steps, f2 = click colour + 5 steps, f3 = key colour + 5 steps; no panics; ticks to 473 s.
- [x] **Networking in the bare-metal kernel (v2.38.34)**: the GUI Network window (tray globe / `Net` icon → DHCP+Static mode buttons, five address fields with Apply/Test, and the Wi-Fi group ssid/pass + Scan/Connect/Disc), the e1000 + rtl8139 NIC drivers on the shared DHCP/ARP/ICMP/DNS/`state` machine (uplink switches to a Wi-Fi association when no wired NIC is present), a full Wi-Fi station+AP soft stack over a clearly-marked test radio — probe scan, open and WPA2-PSK association with the real 4-way handshake (PBKDF2-SHA1 PMK, PRF-512 PTK, RFC 3394 GTK wrap, EAPOL MIC, AES-CCM data) and an AP-side LAN `10.0.9.0/24` answering DHCP/ARP/ICMP/DNS so `state internet` is a real probe — plus CMOS persistence of the net config (`config loaded from cmos`). Fixed en route (all in BUGS v2.38.34): the e1000 RA slice panic, AES decrypt/RFC 3394 key wrap, doubled ICMP/DNS headers, the beacon IE off-by-2 scan miss, the wildcard-probe drop, the association IE offset (`connect timeout`), the PRF-512 buffer panic on M1, the inverted DHCP reply gate (server only accepted OFFER/ACK), and the polled-PS/2 shift race that typed every capital lowercase. Verified on the release ISO: QEMU smokes A 7/7, B 10/10, C 12/12; kernel+workspace gates green (94 suites).
- [x] **Task Manager window + pointer-jump fix (v2.38.35)**: the desktop gained a Windows-style Task Manager — `Tasks` icon → `WinKind::Tasks` (440×248) with a `Task`/`Status` header, one row per open window in task-bar rank order (`Running`/`Background`/`Minimized`), row-click selection (`[gui] tasks select <label>`, keyed by `WinKind` in `TASK_SEL` so it survives slot shifts), `End Task` through `close_window` (the modal note gate applies) and `Switch To`/`Enter` through `focus_window`, both with `no selection`/`<label> gone` proofs for stale selections; `spawn()` now logs `[gui] open <label>` for every window. Fixed en route (BUGS v2.38.35): the cursor teleport onto the task bar — `ps2::decode_packet` now drops whole 8042 overflow packets (`b0 & 0xC0 != 0`) and both mouse drivers clamp one application to `MOUSE_MAX_STEP = 256` px per axis with the remainder parked in the accumulator (`ps2::drain_axis`, the `xhci::take_mouse_delta` closure), while both idle-loop bands drain every iteration (carry-over no longer waits for a fresh report) and the sequence counter is only the button-change edge. Verified on the release ISO: QEMU smokes A 7/7 ×2, B 10/10, C 12/12, D pass, new E 12/12, PANIC 0; kernel+workspace gates green (the documented `cow_live_update` flake passes in isolation).
- [x] **Honest Wi-Fi + keyboard FIFO + missed-click fix (v2.38.36)**: the kernel now tells the truth about the radio — `wifi::init(&pci_devices)` detects a controller via `pci::is_wifi` (PCI class `02`/sub `80`) and logs `[wifi] card: <bdf>` / `card: none`; the default radio is **real** (`radio: real (test radio off, shell: wifi sim)`), a real scan without a card is refused (`[wifi] scan: no wifi card`, window status `no card`), an empty result renders the `no networks found` hint, and the simulated 3-AP test radio arms only through the new shell commands `wifi` / `wifi sim` / `wifi real` (logged `test radio enabled (sim, 3 APs)` / `test radio disabled`); wired uplinks also skip the 02:80 class so `has_nic` cannot mask the card. Input hardening: keyboard bytes now queue in a 256-slot lock-free FIFO (`interrupts::key_push`/`key_pop`, IRQ1 vector 33 + `ps2::feed_key`) drained before the mouse band — a 1–2 s idle-loop stall no longer overwrites un-consumed scancodes — and on a PS/2 button edge the loop flushes up to 64 pending `drain_axis` steps before `on_mouse`, so a press dispatches at the settled cursor instead of mid-backlog (the B-smoke missed-click root cause). Harness gained `Type-Keys -Gui` / `Send-Bs -Gui` with per-character serial confirmation (`[gui] type '<c>' focus=N …`, `[gui] backspace focus=N len=N`) so clicks can no longer outrun unprocessed keystrokes; the shell echoes `[serial] [shell] > <line>`. Verified on the release ISO: QEMU smokes A 7/7, B 14/14, C 14/14, D pass, E 13/13, new F 11/11, PANIC 0; kernel gates green (fmt/clippy/build).
- [x] **Fault tolerance & recovery — per-task isolation + interactive crash dialog (v2.45.0)**: instead of a global halt, a faulting task is frozen, snapshotted (metadata-only) and surfaced to the user as a `Rollback / Terminate / Resume` decision. Host side: `aios-core::fault` (`FaultKind`/`RecoveryAction`/`FaultInfo`) + IPC `FaultReport`/`RecoveryDecision` payloads; `aios-process-mgr` wraps real-thread tasks in `run_isolated` (`catch_unwind` + quiet panic hook) and adds the `Scheduler` fault queue, `task_snapshot` and `resolve_fault`; `aios-gui` gains the `CrashDialogState` modal. Kernel side: `aios-kernel/src/fault.rs` intercepts user `#DE`/`#UD`/`#GP`/`#PF`, freezes the task (`sched::freeze_task`, `sleep_until = u64::MAX`) and paints a `Task Error` overlay in the desktop GUI (`gui::poll_crash`). Ring-0 faults still halt (see BUGS OPEN v2.45.0). `aios-core` 34 / `aios-process-mgr` 86 / `aios-gui` 22 tests green; kernel build+clippy clean.

- [x] **Kernel fault recovery hardening (v2.45.1)**: `TaskSnapshot` gained the spec-mandated `state_hash` (FNV-1a of the register bundle, re-verified by Rollback → `state verified|mismatch` serial line); a per-task fault budget (`MAX_FAULTS_PER_TASK = 3`) locks the crash dialog to Terminate-only once exceeded (dimmed Rollback/Resume plates, blocked `R`/`S`/`Enter`, `counters()[pid]` reset on terminate) so a defective task cannot loop the dialog; every resolution lands in a bounded `FAULT_HISTORY_LEN = 8` ring with `fault_total()` / `resolution_count()` aggregates printed as `[fault] totals faults=N resume=N terminate=N rollback=N`. Dialog now shows `(crash #N/3)` and the state hash. Kernel build+clippy clean; new `#[cfg(test)]` cases cover hash stability/sensitivity, budget-forced terminate, history wrap, resolution counters.

- [x] **`faults` shell command (v2.45.2)**: `/init` kernel shell gained `faults` — prints the recovery aggregate (`total`/`resume`/`terminate`/`rollback`) followed by one line per record of the bounded history ring (`pid N <kind> (crash #k) rip=… hash=…`, oldest first) via the new public `fault::history_records()`, plus a `(dialog pending …)` marker while a task awaits a decision. `HISTORY_ITEMS` (capped at `FAULT_HISTORY_LEN`) tracks filled slots so the walk skips `None` gaps; the ring test now also asserts oldest-first ordering.

- [x] **Kernel hang watchdog (v2.45.3)**: the spec's "hang detection" item. `schedule()`'s outgoing-context refresh tracks per-slot `STALL_SINCE`/`STALL_RIP`; a ring-3 task whose saved `rip` is unchanged for `HANG_WATCHDOG_TICKS` (10 s) with no pending decision is handed to the new `fault::record_hang`, which publishes `FaultCode::Hang` and freezes it — the crash dialog titles it `Task Hung` (`pid N hung: hang (crash #k/3)`), the record joins the history ring (`faults` lists it) and charges the same fault budget. Bookkeeping resets on spawn/remove/rollback/resume. `intercept`/`record_hang` share a `publish` helper. Kernel build+clippy clean; new `hang_record_publishes_and_resolves` test + `Hang` name test. Known heuristic limitation recorded in BUGS (v2.45.3).

- [x] **System fault queue (v2.45.4)**: the spec's "fault queue / system queue" item, and the fix for BUGS OPEN v2.45.0 #3 (single-slot). `Option<FaultRecord>` became a bounded FIFO (`FAULT_QUEUE_LEN = MAX_TASKS`, `QUEUE_HEAD`/`QUEUE_LEN`); `publish` enqueues, `peek()` returns the front, `resolve()` pops it and the next record becomes current without closing the dialog (GUI handlers `dirty_all()`; serial `[fault] queue: pid N <kind> next (K queued)`). New `queued()`/`pending_records()`; the `faults` command reports `queued=N` + `queued:` lines and the dialog appends `(+N more queued)`. The hang watchdog now enqueues behind an existing fault instead of being suppressed. Kernel build+clippy clean; new `queue_preserves_order_and_drains` test; existing tests retargeted to the queue.

- [x] **Full-CPU-frame recovery (v2.46.0)**: closes the two remaining fault-tolerance gaps. `TaskSnapshot` now stores the **entire saved CPU frame** (16 GPRs + `rip`/`cs`/`rsp`/`rflags`/`ss`) via `TaskSnapshot::capture`, sealed by FNV-1a `hash_of()`/`verify()`; `sched::restore_task` writes every register back, so **Rollback** resumes the exact fault-time CPU state. **Resume** is gated by `sched::task_snapshot(pid)` — a live frame whose sealed hash no longer matches the queued snapshot is force-Terminated instead of resumed. The **hang watchdog** is now progress-aware: it fires only when a ring-3 task neither changes `rip` **nor** makes a syscall for 10 s (`sched::LAST_ACTIVITY`, bumped by every `int 0x80` through `note_activity`), closing the v2.45.3 OPEN bug; the new `SYS_PING` (7) syscall is a cooperative heartbeat for long compute loops. A bounded **kernel fault event ring** (`FAULT_EVENT_LEN = 16`) is drained by `SYS_FAULT_POLL` (8) — the freestanding twin of the host `FaultReport` IPC — and the `faults` shell command reports `events=N`. Kernel build+clippy clean; new tests `capture_seals_frame`, `fault_events_are_drained_oldest_first`, reworked `state_hash_is_stable_and_sensitive`. Remaining limits recorded in BUGS OPEN v2.45.0 (no memory image; ring-0 faults still halt).

- [x] **Hybrid block loading — base factory + installer-selected disk blocks (v2.57.0)**: `aios-block-mgr::factory` (`BlockFactory`/`BlockFactoryRegistry`, duplicate-name rejection) + `aios/src/blocks.rs` (`base_factories`, `register_base_blocks`, `load_disk_blocks`, `looks_like_wasm`). Boot wires the compiled-in base set (hal, browser, net_settings via real `StatefulBlock`s) through the factory into the `MessageRouter` and executes disk `.wasm` blocks block-by-block through `BlockExecutor` (`init`/`start`); non-wasm `.bin` payloads are registered only. `OrchestratorState` keeps `base_blocks`, `disk_blocks` and `executor` (kept alive so disk blocks stay resident). Installer block selection: `live/blocks.conf` (default set), `live/blocks/` catalog, `aios-install` copies the chosen subset into the target `/blocks` + records `/etc/aios/blocks.conf`, `live/build.sh` ships the catalog to `/usr/share/aios/blocks`. TUI Blocks tab prints a `base/disk/failed/live` loader summary. (aios-block-mgr 82 tests incl. +5 factory; aios 19 tests incl. +5 loader.)

- [x] **WASM block IPC routing — `handle_message` ABI (v2.58.0)**: `BlockExecutor::dispatch_wasm_packet` / `dispatch_wasm` deliver a bincode `IpcPacket` to an executed disk block and decode the packed `(resp_ptr << 32) | resp_len` reply (`len == 0` → no response). `WasmBlock` gained `has_func`/`memory_size`/`grow_memory`/`write_linear_memory`/`read_linear_memory`, and requests are staged through the optional `aios_alloc` export or host-grown `StoreState::ipc_scratch` that never overlaps the block's data. `load_disk_blocks` registers a `MessageRouter` handler for every block exporting `handle_message` (`DiskBlockInfo.routed`); `OrchestratorState.executor` is now `Arc<Mutex<BlockExecutor>>`. Closes BUGS OPEN v2.57.0 #1. (aios-wasm +4 tests, aios +1.)
- [x] **GUI Blocks tab loader report parity (v2.59.0)**: `GuiRuntime::loader_report()` captures base/disk/failed at boot; Blocks tab renders `base [...] | disk [...] | failed N | live M` matching TUI.
- [x] **Base block feature flags (v2.59.1)**: `base-*` features (`base-hal/browser/net-settings/all`, default `base-all`); base factories gated by features; build scripts add `--features base-all` for `--no-default-features` builds.
- [x] **Formalize `.bin` payload handling (v2.59.1)**: non-WASM `.bin`/placeholder payloads are registered-only (never executed); `DiskBlockReport::registered_only_count()` added; logs clarified.

## Unified text console (`aios-console`) — IN PROGRESS

- [x] `aios-console` core crate: registry, parser, capability gating, output
  contract, backend trait, generated help, deferred-command sketch, 18 contract
  tests. Conflicting names are resolved into distinct canonical commands.
- [x] Host backend: `HostBackend` in `aios-console/src/host.rs` delegates
  process/block/net/store/VFS commands to the real library crates, shares
  scheduler and block registry handles with the orchestrator, tracks session
  history/log/restarts, and reports unimplemented subcommands as `unavailable`.
  14 integration tests cover the lifecycle and error codes.
- [x] Wire `HostBackend` into the `aios` shell: `console <command> [args]` is
  dispatched through `TuiApp.console`, built from `BridgeContext` handles;
  `BridgeContext.registry` is now `Arc<Mutex<BlockRegistry>>`. Legacy commands
  remain the default while parity is verified.
- [x] Kernel backend: `aios-kernel/src/console_backend.rs` adapts `run_command`,
  `cmd_udp`, `cmd_http`, `cmd_socktest`, Wi-Fi and fault APIs as a `no_std`
  dependency; available as `console <...>` in the kernel shell through the shared
  case-insensitive prefix helper. `tabs`/`gui`/`tui` stay deferred and bare
  `info` stays ambiguous. Verified for `x86_64-unknown-none` (release, limine).
  Remaining kernel commands report `unavailable` until real adapters exist.
- [x] Share the `console_prefix` frontend seam in
  `aios-console/src/frontend.rs` across all four text frontends; three core unit
  tests and one `aios` test pin case-insensitive matching, argument preservation
  and bare/whitespace-only help.
- [x] `source <file>` adapter in `HostBackend`: runs a UTF-8 script through the
  shared dispatcher with comment skipping, first-failure reporting, control
  propagation and an 8-level recursion guard (5 integration tests). The
  tokenizer now escapes only tokenization-significant characters, preserving
  Windows path separators in arguments.
- [x] `metrics` and `health` adapters in `HostBackend`: a single real-state
  snapshot feeds plain, `--json` and `--prometheus` metrics output plus a
  `HEALTHY`/`DEGRADED`/`UNHEALTHY` health status with per-issue findings
  (6 integration tests).
- [x] `telemetry` adapter in `HostBackend` built on the real `aios-context`
  `TelemetryStore`: `record` with optional RAM/block/process metadata plus
  `query`, `latest`, `avg`, `peak` and `clear` (6 integration tests).
- [x] `ipc` adapter in `HostBackend` over the shared bridge `IpcBus`: `stats`,
  `send`, `peek`, `reroute`, `flush`, `freeze` and `unfreeze`; `BridgeContext`
  now exposes `ipc_bus` as `Arc<Mutex<IpcBus>>` (6 integration tests).
- [x] `sys`/`hw` adapters in `HostBackend` on real `aios-hal` profiles: `sys info`,
  `sys tier`, `hw detect`, `hw rescan` and `hw profile [name]`; an injected
  profile keeps tests hardware-independent (6 integration tests).
- [x] `hw fingerprints` adapter in `HostBackend` over
  `aios_autohal::extract_fingerprints`, printing USB/PCI/NVMe keys and driver
  ids from the active profile (1 integration test).
- [x] Add parity tests before replacing the legacy dispatchers:
  `aios-console/tests/legacy_parity.rs` pins the vocabulary and canonical,
  ambiguous or deferred results for `aios-tui`, `aios`, kernel TUI,
  `SafeModeShell` and `aios-shell`; pure seams are compared in `aios-watchdog`,
  `aios-tui` and `aios-shell` unit tests. Added `processes`, `ver`, `cls` and
  argument-free `log`/`wifi` aliases so old spellings resolve without capturing
  real subcommands.
- [x] Pin exact output-level parity targets for the final `SafeModeShell`
  dispatcher in `aios-watchdog/src/safe_mode.rs`: every branch's `success` flag
  and `output` string is asserted verbatim, including failure wording and
  legacy column layout. The standalone TUI now shares its runtime handles with
  the console, and bare `ps`/`processes`/`list`, `blocks`/`ls`, `status`/`info`,
  `exit`/`quit`/`q`, `help`/`?`, `logs`/`log`, `kill`, `spawn`, `load`, `unload`,
  `restart` and `recover` use host-side adapters (`aios-console/src/legacy.rs`)
  with byte-for-byte equality to `SafeModeShell`; the unknown-command fallback
  is now adapter-backed too, so no bare shell command executes `SafeModeShell`.
  Canonical `console info` remains ambiguous.
- [x] Add the first exact-output adapter (`aios-console/src/legacy.rs` and
  `HostBackend::process_list_legacy_text`) and route bare
  `ps`/`processes`/`list` in `aios-tui` through it. Core unit tests pin the
  canonical-to-legacy shape, and two binary tests compare the rendered lines
  with `SafeModeShell` for populated and empty process lists. EN/RU docs were
  aligned.
- [x] Add the block-list exact-output adapter (`HostBackend::block_list_legacy_text`
  and `legacy::block_list_text`) and route bare `blocks`/`ls` in `aios-tui`
  through it. Core unit tests pin the canonical-to-legacy layout, and two binary
  tests compare populated and empty block lists with `SafeModeShell`. EN/RU docs
  were aligned.
- [x] Add the status exact-output adapter (`HostBackend::status_legacy_text` and
  `legacy::status_text`) and route bare `status`/`info` in `aios-tui` through it.
  The crash-log count is read from the shared scheduler because canonical status
  omits it; core unit tests and two binary tests match `SafeModeShell` for empty
  and populated systems. EN/RU docs were aligned.
- [x] Add the exit exact-output adapter (`HostBackend::exit_legacy_text` and
  `legacy::exit_text`) and route bare `exit`/`quit`/`q` in `aios-tui` through it.
  It maps canonical `OutputControl::Exit` to the legacy line while preserving the
  bare-command shutdown flag, so only `console exit` breaks the event loop. Core
  unit tests and a binary test compare all three spellings with `SafeModeShell`.
  EN/RU docs were aligned.
- [x] Add the help exact-output adapter (`HostBackend::legacy_help_text` and
  `legacy::help_text`) and route bare `help`/`?` in `aios-tui` through it. The
  adapter maps the generated all-commands help to the legacy wording and keeps
  `TUI_HELP_EXTRAS` as a separate frontend block; a non-matching help topic falls
  back to the legacy dispatcher. Core unit tests and a binary test compare both
  spellings byte-for-byte with `SafeModeShell`. EN/RU docs were aligned.
- [x] Add the log exact-output adapter (`HostBackend::legacy_log_text` and
  `legacy::log_text`) and route bare `logs`/`log` in `aios-tui` through it.
  `SafeModeShell::with_event_log` and `HostBackend::set_event_log` share the
  `Arc<Mutex<Vec<String>>>` event log so both paths see the same safe-mode events
  without a console→watchdog dependency. Core unit tests and a binary test compare
  both spellings with `SafeModeShell` for empty and populated logs. EN/RU docs were
  aligned.
- [x] Add exact-output mutation adapters (`HostBackend::legacy_kill`, `legacy_spawn`,
  `legacy_load`, `legacy_unload` and `legacy.rs::LegacyMutation`) and route bare
  `kill`, `spawn`, `load` and `unload` in `aios-tui` through them. Each adapter parses
  the command exactly like `SafeModeShell`, performs the real scheduler/registry
  operation through the shared handles, preserves exact legacy success text and
  `Failed: <error>` wording, and appends the legacy event to the shared event log on
  success. Core unit tests and a binary test compare all four commands byte-for-byte
  with `SafeModeShell`, including side effects and shared log entries, for success
  and failure. EN/RU docs were aligned.
- [x] Add the restart exact-output adapter (`HostBackend::legacy_restart` and
  `legacy.rs::restart_success` / `restart_limit_reached`) and route bare
  `restart`/`recover` in `aios-tui` through it. It uses `HostBackend::restarts`
  and `config.max_restarts` instead of `WatchdogControl::reset`, records the
  legacy event on success and keeps the exact limit failure without a `Failed:`
  prefix. Core unit tests and a binary test compare four sequential calls
  (including mixed case and the limit) byte-for-byte with `SafeModeShell::new(3)`.
  EN/RU docs were aligned.
- [x] Replace the final `SafeModeShell` unknown-command fallback in `aios-tui`
  with `legacy.rs::unknown_text`. It formats the exact legacy unknown line from
  the verbatim input, including case and whitespace, so bare unknown commands
  no longer execute the legacy shell. Core unit tests and a binary test pin
  byte-for-byte equality with `SafeModeShell`. EN/RU docs were aligned.
- [x] Second host adapter batch in `HostBackend` delegating to real library
  crates: `sleep`, `alias`/`unalias`, `fault resolve`,
  `sched mode|quantum|aging|rt-deadline|rt-clear`,
  `net validate|config|status|apply|lease`, `store trust|verify`, `vfs readat`,
  `caps list|issue|revoke|check`, `sandbox start|stop|log|mem`,
  `hw-protect status|mpk|tee|iommu|clear`, `wasm compile|call|mem|grow`,
  `wasi policy`, `exec detect|caps|<program>`, `deps scan|heal`,
  `compat list|kill`, `context stats|export|compact|persist`,
  `workflow list|priority`, `stability list|best|worst`, `trace list`,
  `crash report`, `driver list|failures|remove|rollback|install|provision`,
  `hotplug start|events|drain`, `wifi status|scan|connect|disconnect|sim|real`
  and `hub status|scan|wifi|layout`. Added `execute_line()` for alias expansion
  plus `TraceContext` spans and `HostBackendConfig.context_db_path` for redb
  persistence (9 integration tests on temp paths and injected mock profiles).
- [x] Implement `block swap|rollback` and `update history|pending|recover` on the
  real `PersistedLiveUpdateEngine` journal, rollback entries and crash recovery
  (the output records a swap plus a rollback entry, not live code replacement).
- [x] Resolve the cycle-blocked adapters outside `aios-console` with the
  `control.rs` injection seams and real `aios` adapters: `wd start|stop|
  force-safe-mode|escalate`, `bridge status|start|stop`,
  `auth register|login|me`. `bridge stop` uses `start_server_with_shutdown`.
- [x] Document the exact blocker for the host-unavailable `ERR unavailable`
  commands in `aios-console/src/unavailable.rs` and the EN/RU docs. Investigation
  confirmed they are NOT missing adapters: `jobs|fg|bg` need a host-owned job
  table with OS process groups, signals and TTY foreground; `acl` needed a path-scoped ACL API (existing
  `AclContext` grants are global and `caps` tokens are block-keyed); `ping` needed
  ICMP with raw-socket privileges; `state` needs live `StatefulBlock` handles in
  `BlockRegistry`; `fm` needs a live host `FileManager`. None can be faked.
  `net recheck` is no longer unavailable: the kernel calls `crate::net::recheck()`
  and the host calls `NetManager::recheck()` for fresh link I/O. `fm` is real via
  an injected `FileManagerControl` seam, `jobs|fg|bg` is real via an injected
  `JobControl` seam in `aios-shell`, `state` is real over the live WASM
  executor's linear memory, and `acl`/`ping` are now real over `PathAcl` and
  `aios-net::icmp` (see below).
- [x] Add a `console <command> [args]` escape hatch to the standalone
  `aios-shell`: `main` owns one `HostBackend`, `console_prefix` detects the
  prefix case-insensitively before alias expansion, and bare `console` prints
  generated help. `OutputControl::Clear` clears the terminal and `Exit(code)`
  exits the process. All other lines keep the POSIX shell path; two unit tests
  cover prefix detection and backend routing.
- [x] Add the same `console <command> [args]` escape hatch to the standalone
  `aios-tui` binary: one `HostBackend` in `main`, case-insensitive prefix before
  TUI extras and the `SafeModeShell` fallback, `Clear` clears the shell buffer
  and `Exit` breaks the event loop cleanly. Three unit tests cover prefix
  parsing, backend routing and control actions.
- [x] Share the standalone `aios-tui` `Scheduler` and `BlockRegistry` with
  `HostBackend::from_handles` as `Arc<Mutex<...>>`; `console ps` and
  `console block list` now observe the same runtime as `SafeModeShell` and the
  dashboard. One binary unit test seeds shared processes/blocks and verifies
  both console views plus the legacy process list; bare-command output is
  unchanged.
- [x] Add a real `WatchdogControl::reset` seam over the shared `Watchdog`;
  `wd reset` now calls it before incrementing the bounded restart counter and
  reports `unavailable` without an adapter. Tests cover reset with and without a
  runner, seam invocation and the restart limit.
- [x] Migrate the first bare commands in the `aios` shell: bare `clear`/`cls`
  now route through `console_execute`/`HostBackend`, emitting no lines and only
  `OutputControl::Clear`. Six new `aios` tests pin legacy output for `help`/`?`,
  unknown commands, usage lines and empty `ps`, while extended integration
  assertions in `aios-console/tests/host_backend.rs` pin canonical `help`,
  `clear` and usage output. Other bare commands keep the legacy dispatcher
  until output parity is proven.
- [x] Extend the `aios` shell migration with exact-output adapters for `help`/`?`,
  `ps`, `blocks`, valid `kill`, `logs`, `status`, the `kill`/`spawn`/`store`/`net`
  usage lines and the unknown-command fallback. Eight binary parity tests compare
  the adapter path with `shell_execute_legacy` byte-for-byte; `aios`-specific text
  formatters live in `legacy.rs` and the data adapters in `HostBackend`.
- [x] Extend the `aios` shell adapters with bare `restart`, `store list` and the
  missing-argument usage lines for `store search`/`store install`. `legacy.rs`
  gained `aios_restart_text`/`aios_restart_log`; `HostBackend` gained
  `aios_store_list_text` over the same installed blocks as canonical `store list`.
  Eleven binary parity tests plus one restart-log test pass.
- [x] Migrate bare `cluster` commands in the `aios` shell to the host-only
  `legacy_host.rs::aios_cluster_text` adapter over the shared `DistributedScheduler`.
  Two binary parity tests cover clustering disabled and a live scheduler; the
  `std`-gated `aios-cluster` dependency keeps the kernel `no_std` build intact.
- [x] Migrate bare `spawn <path>` in the `aios` shell to
  `HostBackend::aios_spawn_path`, keeping the shared block registry and the exact
  legacy log lines with no shell output. One binary parity test compares both.
- [x] Move the final bare `aios` paths (`store search`/`store install` with
  arguments and `net get`/`net set`) to console formatters; keep the frontend
  async/router seams. Sixteen binary parity tests cover the whole bare shell.
- [x] Migrate the bare kernel TUI shell commands (`help`, `ver`, `info`, `faults`,
  `wifi` with `sim`/`real`, `echo`, `clear` and the unknown-command fallback) to
  `no_std` formatters in `aios-console/src/legacy.rs` plus
  `aios-kernel/src/tui.rs::execute_kernel_adapter`. Parity tests compare both
  paths byte-for-byte with `run_command_legacy`; `KernelFaultStats` groups the
  fault counters without suppressing clippy. `tabs`, `gui`, `tui`, `udp`, `http`
  and `socktest` stay on the legacy path. EN/RU docs were aligned.
- [x] Port `store sign` and `store publish` into the unified `aios-console`:
  real Ed25519 signing, SHA-256/base64 publish payload, sanitized sidecar paths
  and the bridge `POST /api/v1/store/publish` call. They are registered
  subcommands again, with loopback HTTP and contract tests; EN/RU docs aligned.
- [x] Wire the real kernel-only `net::recheck()` into `KernelBackend` as
  `console net recheck`: it clears the cached reachability verdict and restarts
  the ARP -> ICMP -> DNS chain when an address is bound, then prints
  `network recheck requested` from a new `no_std` formatter. The host command
  remains honestly `unavailable` because `NetManager` is cached-only. EN/RU docs
  were aligned.
- [x] Enable `console fm jobs`/`console fm cancel <id>` on the host through a new
  `FileManagerControl` injection seam in `aios-console/src/control.rs`.
  `aios-fm/src/console_control.rs` adapts a live `FileManager`, mapping its real
  job snapshot to console text and calling `Progress::cancel()` on a real job;
  `aios-tui` injects the control after starting its `FileManager`. A bare
  `HostBackend` without the seam stays honestly `unavailable`. Contract tests use
  a mock control (jobs, cancel, unknown id, usage, no seam), and aios-fm tests
  exercise the live adapter. EN/RU docs were aligned.
- [x] Enable `console state extract|restore <block>` on the host over the shared
  `BlockExecutor`: `extract_state`/`restore_state` use the live linear memory of
  an executed WASM block (the same migration primitive as
  `WasmLiveUpdateEngine`), with a session-scoped snapshot in `HostBackend`.
  Restore needs a prior extract and a live instance; missing blocks, missing
  snapshots and blocks without exported memory return backend errors. Two
  `aios-wasm` tests cover the round trip and the failure modes; a host contract
  test covers usage, missing block/snapshot and extract/restore text. The
  `unavailable` reason table and EN/RU docs were updated.
- [x] Implement the remaining host-side APIs instead of aliasing them to `caps`,
  TCP connect or cached network status:
  - [x] `acl grant|revoke <cap> <path>` now uses `aios-vfs::security::PathAcl`
    (normalized `PathScope`, right, grant/revoke/check/rules) with an enforcement
    hook in `AiosVfs` after `canonicalize_inside`. `HostBackend` shares one policy
    with `vfs` via `set_path_acl()`. `AclContext` and `AccessControlLayer` are not
    reused because they have no path dimension / are keyed by block ID.
  - [x] `ping <host>` now uses `aios-net::icmp::ping`: IPv4 resolution, echo
    request with RFC 1071 checksum, identifier/sequence correlation, 1..16
    requests, 1 ms..60 s timeout, `Instant`-based RTT and a structured report.
    Windows uses `IcmpSendEcho`, Unix an ICMP datagram/raw socket; no TCP connect
    or delegated OS `ping` binary.
  - [x] host `net recheck` is now backed by `NetManager::recheck()`, which
    performs fresh link I/O, refreshes the cached link/lease verdict and reports
    the probe result. `net apply` persists the config before rechecking, and
    `net adapters` reports OS adapter rows parsed by `host_net`.
- [x] Migrate the static bare `aios-shell` builtins (`help`/`?`, `clear`/`cls`,
  `pwd`, `echo`, `history`, `alias`, `unalias`) to exact text formatters in
  `aios-console/src/legacy.rs` plus the `ShellOutcome` adapter in
  `aios-shell/src/main.rs`. The frontend still owns history/alias files,
  `$VAR` expansion and screen I/O. Four parity tests compare both paths
  byte-for-byte, including the original 60-column ANSI help banner. EN/RU
  docs were aligned.
- [x] Finish the `aios-shell` POSIX builtins: `cd`, `env`, `export`, `unset` and
  `source`/`.` now go through `execute_shell_adapter` with real environment and
  filesystem side effects kept in the frontend. `cd` preserves `OLDPWD` and
  reports errors through `ShellOutcome::Stderr`; `source` keeps recursion
  detection without the legacy `RefCell` double-borrow panic. Three more tests
  cover env/export/unset text, `cd` side effects, and `source` missing-file,
  execution and recursion paths. EN/RU docs were aligned.
- [x] Migrate bare `jobs`/`fg`/`bg` in `aios-shell` to `execute_shell_adapter`
  with exact formatters. Real PID pruning, job listing and `SIGCONT` delivery stay
  in the frontend. Canonical `console jobs`/`fg`/`bg` were initially `unavailable`
  on `HostBackend`, which has no shell job table; they are now real through the
  `JobControl` seam below. EN/RU docs were aligned.
- [x] Enable canonical `console jobs`/`fg <id>`/`bg <id>` through a new `JobControl`
  seam. `aios-shell` owns one `JobTable` shared by the bare builtins and
  `HostBackend`; `fg`/`bg` resolve the requested id and send a real `SIGCONT` on
  Unix, while a bare backend without the seam keeps the exact `unavailable` reason.
  Contract tests cover the seam, usage, unknown ids and no-seam behaviour;
  `aios-shell` verifies that the console sees the shared table. EN/RU docs were
  updated.
- [ ] The remaining legacy branches are intentional, not unfinished migrations:
  external programs, GUI/TUI launchers, `logs`, `hw`, `services`,
  `type`/`exec`/`which` and `exit` are frontend-side operations with no pure text
  equivalent. Kernel TUI `tabs`, `gui` and `tui` stay deferred; `udp`, `http` and
  `socktest` already have real canonical `console ...` backends while their bare
  spellings stay on the legacy path. `shell_execute_legacy`, `SafeModeShell` and
  both `run_command_legacy` functions remain as parity references.
- [ ] Phase 2 syntax (pipes, redirection, background) and any GUI/LLM/cluster
  surface stay in `deferred.rs` until a real text backend exists.

## GUI Roadmap (full-fledged desktop, backlog)

Since v2.81.0 the native `aios-kernel` window shell is the one user-facing GUI;
the host `aios-gui` tree is legacy reference code. The v2.38.22 milestone was
the first step of that shell; the remaining windowing-system work is:

- [x] **Damage-based partial repaint (v2.38.23)** — `gui::render()` now redraws only dirty rectangles (per-window/per-cursor `Rect` damage unioned on every mutation, `mark_live_dirty` keeps live windows refreshing).
- [x] **Double buffering / backframebuffer (v2.38.24)** — the whole frame is painted into a RAM backbuffer and only the dirty rectangle is published to the scanout buffer via `blit_region`, so the panel never sees a half-drawn frame; this removes the residual tearing risk on a real panel. (Full vsync-flip swap is future work; the current dirty-rect blit is strictly better than a full-frame copy at 1280×800.)
- [x] **Ring-3 client windows via a window syscall + IPC** — done on the kernel gate in v2.38.25: `SYS_GUI` CREATE/PRESENT, `CLIENTS` registry, `WinKind::Client` composited via `blit_at`, auto re-open on present, fourth ring-3 demo task (96×64 rotating colour) proving the path end-to-end. Still open: the IPC-bus variant so host `aios-process-mgr` tasks can create/present windows without `int 0x80`.
- [x] **Routed input for ring-3 clients (v2.38.26)** — keystrokes and clicks of the focused client window are queued into its one-slot event buffer (`SYS_GUI` GET_EVENT) and consumed by the application: the demo reacts with a colour change + `SYS_WRITE` echo. Still open for kernel-owned windows: per-window text routing beyond the single focused typed-text note; UTF-8 input and clipboard.
- [x] **Edge/corner resize (v2.38.27)** — drag within 5 px of any window edge/corner resizes it live (min 96 × title+64, clamped to the desktop above the task bar); `Drag` is keyed by `WinKind` so the focus shuffle at drag start cannot retarget it; ring-3 client buffers stay native and are scaled nearest-neighbour (`Framebuffer::blit_scaled`); release logs `[gui] resize … -> WxH`.
- [x] **Minimize/maximize (v2.38.28)** — the title bar gained the full 48 px `TitleBtn` cluster (minimize `[w-48,w-32)`, maximize/restore `[w-32,w-16)`, close `[w-16,w)`); `Window` carries `minimized`/`maximized` flags + a saved `restore` rectangle, render/hit-testing/`cycle_focus` skip minimized windows, `minimize_window` hands focus to the topmost visible window, `toggle_maximize` snaps to the desktop minus the task bar, and `focus_window` un-minimizes (the single restore path for task-bar/icon clicks). Task-bar buttons now follow `taskbar_slots()`/`kind_rank` — a stable order that a focus shuffle cannot change — and minimized ones dim to `BAR_MIN`. Logs: `[gui] minimize …`, `[gui] maximize|restore … -> WxH`, `[gui] restore … -> WxH`.
- [x] **Keyboard hotkeys (v2.38.29)** — window management from the keyboard on plain F-key make codes (no modifier tracking: `idle_loop` already drops break/E0 bytes): F2 maximize/restore, F4 close (shared `close_window` path with Esc/X), F5 minimize, F9 focus cycle — all dispatch through `focused_kind()`/the existing actions and return `true` so nothing reaches the typed note. New serial proof lines: `[gui] close <label>` (close_window was the last silent transition) and `[gui] focus <label>` (captured before `focus_window`, since `bring_to_front` re-slots the window).
- [x] **Modal dialog + focus-steal prevention (v2.38.30)** — closing a window that still holds a typed-text note (Esc / `X` / `F4`) opens a centered 464×140 `Confirm` dialog (`Close <label>?`, hint lines, centered `OK`/`Cancel` plates) instead of dropping the text; while it is up the window manager is fully gated: Enter/Esc (or the plates) resolve it, every other make-code logs `[gui] modal blocks scancode 0xNN`, clicks outside the plates log `[gui] modal blocks click (x,y)`, and `focus_window`/`spawn`/`cycle_focus` refuse outright — no window and no ring-3 client can steal focus. Resolutions log `[gui] modal close <label> confirmed|canceled`; confirm tears down through `close_window_raw` (the note gate cannot re-open what it is resolving). Fixed en route: the mouse-delta burst-loss race in *both* input bands (accumulate-and-drain, see BUGS v2.38.30).
- [x] **Widget set + routed input (v2.47.0)** — `Widget` grows past `Button` into `TextField` / `List` / `Scrollbar` / `Menu` variants, all hit-tested and painted uniformly (`widget_rect`, `draw_widgets`); a new `WinKind::Widgets` *Widget Lab* window demonstrates them (two fields, a ten-row scrollable list with a bound scrollbar, an `Edit` dropdown, a close button). Input is now routed into the focused host before the global shortcuts: `widget_key` cycles field focus on `Tab`, edits on `Backspace`, activates on `Enter`, types printable keys (or moves the list with `n`/`p`) and dismisses an open dropdown on `Escape`; `lab_dropdown_click` sends menu-item clicks to their command before ordinary hit-testing. Still open: UTF-8 text input, clipboard, and a fully per-window form store (v2.47.0 keys the demo off a single global like `NET_DRAFT`).
- [x] **Checkbox widget (v2.63.0)** — a sixth `Widget` variant, `Widget::Checkbox` (box + caption + a form-store `id`), joins the set: `draw_checkbox` paints it and `widget_click` toggles the bit (`lab_check_toggle`, proof `[gui] widget Widget Lab/check <label> = on|off`). Two demo checkboxes (`Auto-connect` / `Persist config`) host in the Widget Lab; the checked bits live in `LAB_FORM.checks`. Still open from v2.47.0: per-window form store, radio groups and a generic (non-Lab) checkbox action.
- [x] **Radio button widget (v2.64.0)** ? a seventh `Widget` variant, `Widget::Radio` (round box + caption + `group`/`value` into the form store), joins the set: `draw_radio` paints the circle and its dot, and `widget_click` selects the value (`lab_radio_select` clears the group siblings, proof `[gui] widget Widget Lab/radio <label> = <value>`). Two demo radios (`DHCP` / `Static`) host in the Widget Lab; the selections live in `LAB_FORM.radios`. Still open from v2.47.0: per-window form store, UTF-8 text input and clipboard.
- [x] **Per-window widget forms (v2.65.0)** — `WidgetForm` replaces the Widget Lab-only `LabForm` and lives in `FORMS: [WidgetForm; FORM_SLOTS]`, one slot per built-in `WinKind` (`form_slot`), so widget state never aliases across windows. `form_load`/`form_msg` are generic (`lab_form_load`/`lab_msg` remain compat shims); `form_check_toggle`/`form_checked`/`form_radio`/`form_radio_select` route clicks and drawing for any host. The Network window gains a generic `Remember settings` checkbox (y=208) with proof `[gui] widget Network/check Remember settings = on|off`.
- [x] **Generic widget keyboard routing (v2.66.0)** — `widget_key` is host-generic: any focused window with a widget table (except Network, which keeps `net_key`) routes Tab/Backspace/Enter/printable keys into its own form through the new `form_focus_cycle`/`form_backspace`/`form_type_char`/`form_enter`/`form_menu`/`form_menu_set`/`form_focus` helpers. Text-field drawing and widget clicks use the generic `form(host)` store.
- [x] **Slider widget (v2.67.0)** — an eighth `Widget` variant, `Widget::Slider` (track + thumb + `id` into the form store over `min..=max`): `draw_slider` paints the caption, a sunken track with the filled portion in `BAR_ON`, a `TEXT` thumb and the numeric value; `slider_value_at` maps a track click's x to a value, `form_slider_set` stores it, and `widget_click` logs `[gui] widget <host>/slider <label> = <value>`. Values live in `WidgetForm.sliders: [u8; FORM_SLIDER_N]`. A `Volume` 0–100 slider joins the Widget Lab (window grows to 460×332). Still open from v2.47.0: UTF-8 text input and clipboard.
- [x] **Clipboard, UTF-8 text fields and USB modifiers (v2.68.0)** — `Ctrl+C`/`Ctrl+X`/`Ctrl+V` copy/cut/paste the focused text field through a 128-byte kernel-internal `CLIP` buffer (`form_clip_copy`/`form_clip_cut`/`form_clip_paste`, proof `[gui] clipboard copy|cut|paste <n> bytes`); fields store whole UTF-8 scalars with scalar-wise Backspace, caret and rendering (non-ASCII still draws `?` until a scalable font). Input state gained `CTRL_DOWN`, tracked from PS/2 `0x1D`/`0x9D` (including the `0xE0`-prefixed forms) and from the USB HID modifier byte, which also restores Shift on USB keyboards. Still open from v2.47.0: scalable font for non-ASCII glyphs and a WM task.
- [x] **Wired NIC expansion + stable-internet hardening (v2.48.0)** — `nic::driver_kind()` replaces vendor-only dispatch with an exact PCI vendor/device-id table over a six-variant `Kind`, and `Nic::init`/`net::init` bring up the first **supported** wired NIC (logging `nic <kind> <vid>:<did> mac=…` or `nic unsupported …`). New backends: `e1000e`/`igb` (shared e1000 core), **virtio-net legacy** (split virtqueues, used ring at the next 4 KiB boundary, `VIRTIO_NET_F_MAC`), **rtl8169**/8168 (MMIO 16-byte descriptors, `Cfg9346` lock, `TPPoll.NPQ` kick), **AMD PCnet** (16-bit I/O, `SSIZE32` init block `BCR20=0x0102`, `TDMD` kick). The IPv4 client is hardened: DHCP NAK handling, renew at T1 and rebind at T2 (broadcast REQUEST) with a **static fallback**, **link-change recovery** (`net::poll` edge detect restarts acquisition), **ageing ARP cache** (`ARP_TTL` = 5 min) and an exponential reachability-recheck backoff (cap 60 s). Still open: no rtl8169 QEMU model for runtime verification and a real 802.11 Wi-Fi driver (unchanged).
- [x] **Kernel IPv4 socket layer (v2.49.0)** — a fixed table of `MAX_SOCKS = 8` descriptors (`aios-kernel/src/sock.rs`), each a connectionless **UDP** endpoint (3-slot datagram ring, MTU 1024) or a minimal **TCP** active-open socket (`Closed`→`SynSent`→`Established`→`CloseWait`/`FinWait1`/`FinWait2`/`LastAck`→`TimeWait`; stop-and-wait, 2048-byte RX ring, one `TCP_MSS` TX buffer, 4 retransmits, fixed `TCP_WINDOW = 64240`). `net` gained the routing helpers (`now_ticks`, `bound_ip`, `next_hop`, `arp_resolve`, `emit_ipv4`, `l4_checksum`, `PROTO_TCP`) and dispatches inbound TCP/UDP to `sock`; ring-3 reaches it through `SYS_SOCK_*` (ids 9–15) with user copies gated by `memory::translate_user` and per-op ownership checks, and the shell gained `udp`/`http`. TCP port-base state addition and server verification landed in v2.50.0 (next item).
- [x] **TCP server side + loopback self-test (v2.50.0)** — `listen`/`accept` complete the socket layer's server direction: an inbound SYN allocates a `parent`-linked child in `SynRecv`, answers with a retransmitting SYN-ACK and promotes to `Established` on the client's final ACK; closing a listener frees its un-`accept`ed children and `SYS_SOCK_LISTEN`/`SYS_SOCK_ACCEPT` (ids 16–17) expose it to ring-3. `emit_ipv4` now routes bound-IP / `127.0.0.1` frames into a `16 × 1472` loopback ring drained by `net::poll` — so the new `socktest` shell self-test verifies UDP round trip and TCP connect/accept/echo/close on one machine with **no NIC**, closing part of the v2.49.0 manual-verification gap. Still open: TCP options/window scaling/congestion control, a larger backlog than `MAX_SOCKS = 8`, UDP broadcast/multicast, and external-NIC verification keeps depending on QEMU NIC models.
- [x] **Ring-3 sockets over loopback (v2.51.0)** — the socket layer is now a
  first-class userspace citizen: the `SYS_SOCK_ADDR` syscall (id 18) hands
  ring-3 its bound IPv4 (big-endian, `0` until a link address exists), `MAX_PID`
  and `MAX_TASKS` grow 6 → 7, and the fifth ring-3 demo task (program E, slot 6,
  `aios-kernel/src/user.rs`) opens two UDP sockets on fixed ports 40110/40111,
  learns its own IP, and runs a loopback ping-pong over the raw `int 0x80` gate
  (`"ring3"` send + length-gated recv, reverse `"ack!"` leg, `sock-e ok`
  verdict; retries after a short sleep on failed handshake steps). This closes
  the userspace half of the manual-verification gap — fds in r8d/r9d and the IP
  snapshot in ebx survive the kernel gate, and the `[sock]` serial lines prove
  the vertical slice ring-3 → gate → kernel socket table → loopback → kernel
  socket → gate → ring-3. Still open: TCP options/window scaling/congestion
  control, a larger backlog than `MAX_SOCKS = 8`, UDP broadcast/multicast, and
  external-NIC verification keeps depending on QEMU NIC models.
- [x] **Ring-3 TCP over loopback (v2.52.0)** — the socket demo's
  second leg proves the *stream* side from userspace: program E
  opens two TCP sockets (fixed local ports 40112/40113), listens
  on the server side (`SYS_SOCK_LISTEN`), connects the client
  (`SYS_SOCK_CONNECT` to the `SYS_SOCK_ADDR` snapshot), waits for
  `SYS_SOCK_ACCEPT` to hand out the handshake-promoted child (fds
  persist in r12d/r13d/r14d across the gate), echoes `tcp` (3
  bytes) client→child and `ok` (2 bytes) child→client with
  length-gated `SYS_SOCK_RECV` waits, prints `sock-t ok`, and
  reclaims the child with a **double** `SYS_SOCK_CLOSE` (the
  first only sends a FIN and parks the slot in `FinWait2`; the
  second reclaims it immediately) so the `MAX_SOCKS = 8` table
  never leaks a slot across rounds. The layer is now exercised
  from ring-3 in both directions — datagram and stream —
  complementing the ring-0 `socktest`. Still open: TCP
  options/window scaling/congestion control, a larger backlog than
  `MAX_SOCKS = 8`, UDP broadcast/multicast, and external-NIC
  verification keeps depending on QEMU NIC models.
- [x] **TCP segmentation (v2.53.0)** — sends larger
  than one segment no longer fail: a per-socket
  8 KiB transmit queue (`tx_q_head`/`tx_q_len` ring)
  accepts a whole payload, and the new `kick` hands
  it to the wire as `TCP_MSS`-sized segments with one
  segment in flight — `send` kicks the first, every
  ACK completing the in-flight segment (compared
  against `tx_seq + tx_len`, not `snd_nxt`, which now
  runs ahead of the wire) kicks the next. The RX ring
  grew 2048 → 8192 so a full queue reassembles. The
  `socktest` self-test gained a bulk phase: a 3000-byte
  patterned transfer (3 segments) with reassembly
  verification plus a short echo, two new PASS/FAIL
  lines. Known limit: `close` discards un-sent queued
  bytes (the stream truncates at the last transmitted
  segment). Still open: a larger backlog than
  `MAX_SOCKS = 8`, UDP broadcast/multicast, and
  external-NIC verification keeps depending on QEMU NIC
  models.
- [x] **TCP congestion control: cwnd/ssthresh accounting (v2.54.0)** — the
  `Socket` fields `cwnd`/`ssthresh` track Reno-style additive increase /
  multiplicative decrease: `kick` grows `cwnd` per transmitted segment,
  `tick` halves it after the retransmit limit is exceeded. Accounting only:
  sends never gate on `cwnd` (stop-and-wait dominates), so the fields do not
  change TCP behavior. Window scaling is **not** implemented (no `wscale`,
  no TCP options, fixed `TCP_WINDOW = 64240`). Still open: real window
  scaling, gating sends on `cwnd`, and exposing congestion state through
  `SYS_SOCK_STATUS`.
- [x] **MAX_SOCKS raised 8 → 16 (v2.55.0)** — the static socket table
  `SOCKS` now holds 16 entries instead of 8, allowing more concurrent
  TCP/UDP sockets. All socket‑table look‑ups (`open`/`bind`/`connect`/`accept`
  `/recv`/`send`/`close`/`status`/`owner`) were updated to use the new
  constant; no code path broke because the index check `fd >= MAX_SOCKS`
  now permits indices 8‑15. Still open: UDP broadcast/multicast, and
  external-NIC verification keeps depending on QEMU NIC models.
- [x] **UDP broadcast & multicast fan‑out (v2.56.0)** — connecting a UDP socket
  to `255.255.255.255` arms it as a broadcast member (`broadcast` flag) and
  connecting to a class‑D address (224.0.0.0/4) joins that multicast group;
  `deliver_udp` now receives the frame destination and fans broadcast/group
  datagrams out to **every** member socket on the destination port, while
  unicast delivery still matches one peer. `emit_ipv4` loops `255.255.255.255`,
  subnet‑directed and class‑D destinations back through the loopback ring
  (`LOOP_DST`), so the new `socktest` broadcast/multicast phases (`udp bc` /
  `udp mc`) verify NIC‑free that one datagram reaches all receivers. Still open:
  external-NIC verification keeps depending on QEMU NIC models.
- [x] **Restore of closed z-order (v2.38.31)** — a closing window records its logical z-rank (0 = bottom, counted over open windows below its slot) in the new `CLOSED_Z` table and the proof line grows a compatible suffix, `[gui] close <label> (z <rank>)`; both open paths (`spawn` and `spawn_client`, incl. the `present_client` re-spawn) place the window through `place_window` — at the remembered rank when the kind was closed before (logging `[gui] reopen <label> at z <rank>`), on top otherwise (the old behaviour), compacting slot holes into a dense bottom→top sequence on the way. `leave()` clears the table. Also closed the last focus-steal hole: `spawn_client` now honours the v2.38.30 modal gate, so a ring-3 client presenting during a dialog cannot spawn focused underneath it. Verified in QEMU (port 45631): close Uptime via its `X` while it is *not* focused (`(z 1)`), reopen from the desktop icon (`reopen … at z 1`), and the f9 walk proves the restored middle position both serially (`client` → `Welcome` → `Uptime`, old order would be `Welcome` → `client` → `Uptime`) and pixel-wise (client still paints over Uptime's title at (640,340) in f3).
- [x] **Widget layer: buttons (v2.38.32)** — first increment of the widget set: `Widget::Button` plates with window-local coordinates (so they follow their host through move/resize/maximize) declared in per-kind tables (`widgets_for`, `WELCOME_WIDGETS`: System/Uptime/About/Close on Welcome), painted over the body by `draw_widgets` (`BTN_BG`, lifted to `BAR_ON` while hovered), with hover tracked per cursor move in `WIDGET_HOVER` (topmost-first, frozen under a modal, cleared by `leave()`). `dispatch_click` hit-tests plates before any client event and logs `[gui] widget <host>/<label> click`; `Open` skips the host focus (it would mirror the restored v2.38.31 z-rank) and `CloseHost` funnels through `close_window`, so a typed note still raises the v2.38.30 modal. Verified in QEMU (port 45632): hover pixels (`BAR_ON` vs idle `BTN_BG`), all four click logs in order, `reopen Uptime at z 1` cross-proof, and the Close plate opening/confirming the modal.
- [ ] **Scalable fonts / layout** — today only the 8x8 PSF ASCII glyphs; add a scalable font with a rendered glyph cache, text wrapping, and window layout theming.
- [ ] **Event loop + timers** — today the GUI renders on the idle-loop timer and after mouse reports; applications need a real event loop (paint/mouse/key/timer events) with coalesced repaints.
- [ ] **GPU-accelerated blitting** — currently pure software `fill_rect`; a real desktop at high resolution wants a blitter (VGA/linear-framebuffer only today).
- [ ] **SMBus/I2C touchpad driver (existing OPEN bug)** — the PS/2 touchpad path handles laptops with a legacy i8042 pointer; SMBus-only touchpads stay `--`.

## Completable from the microkernel alone (next milestones)

Double-buffer + damage, window syscall + compositor, widget set — these turn the demo GUI into a real windowing system usable by ring-3 applications.

## Backlog

- [x] Wire `aios-init` + `build_initramfs.sh` into `live/build.sh` step [4] as the initramfs `/init` by default (done in v2.14.0; legacy busybox path kept behind `USE_BUSYBOX_INIT=1`)
- [x] Add a `rootfs` cleanup guard / `--keep-rootfs` flag to `build_initramfs.sh` — done (v2.13.0)
- [x] Bootable two-entry ISO (Limine **AIOS Live** + **AIOS Installer**) with a fully automated installer — done (v2.33.0): `rdinit=/installer`, interactive or `aios.target=<dev>` / `aios.yes` boot, GPT (1 MiB BIOS boot + 512 MiB EFI + ext4 root), GRUB BIOS+UEFI, verified end-to-end in QEMU and written to a physical USB stick. Real-hardware black screen after the boot menu fully fixed in v2.33.3: serial-only console replaced by `console=ttyS0 console=tty0` (v2.33.2), then pre-init GPU module loader injected into initramfs `/init` to bring up fbcon early, plus `loglevel=7`. **Pending: user re-test of Live/Installer on the legacy-BIOS laptop, then an unattended install acceptance pass on real hardware.**
- [x] Repair `scripts/flash-usb.ps1` host compatibility (v2.84.0 post-audit): the script locks/dismounts volumes (`FSCTL_LOCK_VOLUME` / `FSCTL_DISMOUNT_VOLUME`), opens `\\.\PhysicalDriveN` with `FileMode.Open` + `FileShare.ReadWrite`, writes 512-byte sector-aligned padded blocks, calls `Flush($true)`, bounds `Update-Disk` / `pnputil /rescan-disks` with `AIOS_FLASH_RECOVERY_TIMEOUT` (default 30 s), waits for readiness without an `ERROR_NOT_READY` hang, verifies full-image SHA-256 read-back plus MBR `55 AA`, and replays a single log from an elevated relaunch. Caveat: a clean ISO/IMG still needs `xorriso.exe` + Limine binaries (absent here), and clean clones must supply a real fallback ELF via `AIOS_FALLBACK_KERNEL`.
- [x] Dual-kernel clean ISO/IMG builder tooling (v2.84.0 post-audit): `aios-kernel-run` parses `[package] version` from `aios-kernel/Cargo.toml`, derives the current menu label `v<major>.<minor>+` (`v2.84+`), stages current + fallback ELFs, writes a two-entry Limine menu, deletes stale ISOs and checks MBR `55 AA` + ISO9660 `CD001` on the ISO and USB IMG; fallback defaults to `out/aios-kernel-v279.elf` and `AIOS_FALLBACK_VERSION` to `v2.79`. No fresh hybrid rebuild ran here (missing `xorriso.exe` / Limine).
- [ ] Reflash the physical stick with a clean dual-kernel image and accept both BIOS and UEFI in real hardware (v2.84.0 post-audit): the GUI-fix image is now on Disk 3, but the stick is still Legacy-BIOS-only until a clean hybrid image is written. Harden `scripts/flash-usb.ps1` so failed volume lock/dismount aborts the write instead of reporting success over stale data.
- [ ] Root-cause the long-uptime bare-metal `fatal … code=0x20000000: PAGE FAULT`: a diagnostic build now prints `addr/ip/err/rsp` on screen (no serial needed) and is verified on Disk 3 (Legacy BIOS only). Reproduce, read those fields off the screen, then fix the underlying heap / frame-allocator / stack / driver issue. UEFI parity still needs a clean hybrid rebuild.

## Planned follow-ups (from v2.30.0 review)

- [x] WebSocket auth: authenticate `/ws/telemetry` with the session token — done (v2.31.2): bridge validates `?token=<session>` inside the handler.
- [x] Dangerous-action confirmations in `aios-studio` (kill process, unload block, compact memory) — second-chance dialog before destructive ops. Done (v2.31.3): `#confirm-overlay` modal gates the command palette, the blocks-table Stop action, the dashboard Compact Memory quick action, and workflows containing `kill` / `unload_block` / `compact` steps.
- [x] GUI (`aios-gui`) parity: real live data + working actions — done (v2.31.2): `GuiRuntime` (real scheduler/registry/watchdog/ipc/live-update/marketplace) powers processes/blocks/RAM/IPC/watchdog views and kill/suspend/resume/load/unload/install/uninstall/update/hot-swap.
- [x] Re-verify the v2.30.0 Rust build on a machine with an MSVC linker (`cargo test --workspace` + `cargo clippy --workspace`) — verified for all touched crates (process-mgr, block-mgr, bridge, gui) on this host; `cargo clippy --workspace` is clean at 0 warnings (v2.31.2).
- [ ] Installer robustness follow-ups: `verbose` toggle, on-target install journal, reinstall guard and full-size root record — **done (v2.33.1)** (`aios.verbose`, `/aios-install.log` with `AIOS INSTALL COMPLETE`, `Type YES to FORCE reinstall`, root size logged; unattended QEMU acceptance re-verified). Remaining: LUKS/LVM/software-RAID targets, retry/resume after an interrupted copy (currently re-copy), and an unattended `--auto` acceptance pass on real (legacy BIOS) hardware.

## Readiness Assessment (2026-07-29, updated)

**Overall: ~100% ready for real (non-mock) testing.** (up from 90%)

| Component | Status | What's Real |
|-----------|--------|-------------|
| HAL detection | **REAL** | Real OS queries (nvidia-smi, wmic, /proc/cpuinfo) |
| IPC Bus/Channel | **REAL*** | Real mpsc + Arc<Mutex<VecDeque>>, in-process only |
| WASM Sandbox | **REAL** | Real wasmtime compile + execute |
| FileSystem | **REAL** | Real std::fs read/write |
| Scheduler | **REAL** | Real OS thread spawning, cooperative terminate/suspend, CPU affinity pinning |
| BlockRegistry | **REAL** | `load_from_path()` scans .wasm/.bin from disk at boot |
| BlockLoader | **REAL** | `load_from_path_and_execute()` compiles + instantiates WASM |
| Watchdog | **REAL** | Background thread + graduated recovery (kill/dump/shell) |
| TCP Network | **REAL** | Real std::net::TcpListener/TcpStream sockets |
| UDP Network | **REAL** | Real std::net::UdpSocket with broadcast |
| Live Update | **REAL** | WasmLiveUpdateEngine — deploy, swap WASM modules, rollback, memory migration, IPC reroute |
| BlockExecutor | **REAL** | Bridges BlockRegistry + WasmSandbox for full block execution |
| Web Browser | **REAL** | Real HTTP fetch via reqwest, HTML parse, text render, link extraction |
| Web Search | **REAL** | Real HTTP requests to DuckDuckGo/SearXNG/Brave, JSON/HTML parsing, AI summarization via aios-llm |
| Integration Tests | **REAL** | 61 tests with real file I/O, real network loopback, real WASM execution, real OS threads, hot-swap with state |

### All milestone targets achieved ✅

## Priority 0: Advanced Optimization & Hardware Resilience (IMPLEMENTED)

### 0.1 Zero-Copy IPC Ring Buffers ✅
- [x] Replace standard socket/channel IPC for heavy data payloads with shared memory ring buffers
- [x] Implement `shm` + `io_uring` pattern for kernel-bypass data passing
- [x] Ensure O(1) data pass efficiency between AI Orchestrator, Storage Blocks, and Execution Subsystems
- [x] Eliminate kernel-space payload copying for large IPC messages
- [x] Design lock-free ring buffer data structure with producer/consumer indices
- [x] Integration with existing `IpcBus` and `IpcChannel` transports
- [x] Benchmarks: measure latency reduction vs current VecDeque-based bus

### 0.2 Hardware-Enforced Memory Protection (MPK / PKS) ✅ IMPLEMENTED
- [x] Utilize Intel MPK (Memory Protection Keys) / ARM Memory Domains for isolation
- [x] Assign hardware access keys to isolated system blocks
- [x] Prevent cross-block memory reads directly at MMU (Memory Management Unit) hardware level
- [x] Implement runtime capability checking with CPU instruction overhead < 1%
- [x] Per-block access control via PKEY register modifications (x86-64) or DACR (ARM)
- [x] Fallback soft-isolation for unsupported architectures
- [x] Integration with `aios-security` capability tokens
- [x] 27 unit tests covering Intel MPK, ARM domains, and security bridge
- [x] Hardware security bridge: unified MPK/TEE/IOMMU interface

### 0.3 AI KV-Cache & State RAM Compression ✅
- [x] Implement runtime memory quantization (FP8/INT4) for idle AI Orchestrator context buffers
- [x] Compress inactive system state tables in RAM using ZSTD codec
- [x] Minimize memory footprint on low-spec hardware (Tier 3 devices)
- [x] Automatic compression thresholds based on memory pressure detection
- [x] Lazy decompression on access with LRU decompression cache
- [x] Benchmark: measure compression ratio and CPU cost on various state types
- [x] Integration with `aios-context` telemetry store (compressed telemetry)

### 0.4 Atomic Copy-on-Write (CoW) State Persistence ✅
- [x] All block disk operations and live-updates write to Copy-on-Write storage structures
- [x] Ensure instant 1-millisecond atomic rollback snapshots if hardware power lost during live update
- [x] Implement CoW page tables for block state snapshots (via `mmap` + page fault handlers)
- [x] Atomic commit protocol: write to shadow region → flush fsync → atomic rename
- [x] Recovery log for crash resilience during state transfer
- [x] Integration with `aios-live-update` hot-swap engine (CowLiveUpdateEngine)
- [x] Benchmarks: snapshot creation time, rollback latency, disk overhead

### 0.5 Runtime Optimization Engine ✅
- [x] Performance profiler with rolling averages, histograms, percentiles
- [x] Hot-path detection with hit counts and flamegraph output
- [x] Memory layout optimizer for cache-line alignment
- [x] Auto-tuner with grid/random/binary search strategies
- [x] 29 unit tests covering all optimization modules

## Priority 1: Supplementary Specifications (Critical Safety)

### 1.1 AI Watchdog & Emergency Recovery Engine
- [x] Implement `Watchdog` struct with heartbeat tracking
- [x] Add cryptographic heartbeat packets (HMAC-SHA256) from AI Orchestrator to kernel
- [x] Configurable heartbeat interval (N ms) and miss threshold (X consecutive)
- [x] Safe Mode fallback: deterministic CLI Kernel Shell when AI hangs
- [x] State execution log dump on watchdog trigger
- [x] Watchdog integrated into TUI main loop with heartbeat thread
- [x] Unit tests: heartbeat miss, recovery, state dump integrity

### 1.2 Capability-Based Security & Sandboxing (Zero-Trust)
- [x] Implement `CapabilityToken` enum with specific capabilities:
  - `CAP_NET_BIND`, `CAP_NET_CONNECT`
  - `CAP_FS_READ`, `CAP_FS_WRITE`
  - `CAP_HW_ACCESS`, `CAP_MEM_ALLOC`
  - `CAP_SCHED_MODIFY`
- [x] `AccessControlLayer` for token issuance and validation
- [x] Runtime capability checking on every system call
- [x] WebAssembly sandboxing via `wasmtime` for block execution
- [x] Direct memory pointer prohibition enforcement (via IPC-only data exchange)
- [x] Violation intercept: terminate block + notify AI Orchestrator
- [x] Integration with BlockManager: tokens stored per BlockEntry
- [x] Unit tests: capability grant/revoke, violation detection, sandbox isolation
- [x] Multi-Binary Compatibility: POSIX/Win32 translation, dependency healing, sandbox compat (89 tests)

### 1.3 Persistent System Context & Vector Memory Store
- [x] Integrate embedded database (`heed` / `redb` / `sled`)
- [x] `EmbeddedContextStore` struct with typed collections:
  - [x] Telemetry history (CPU/RAM metrics per block config)
  - [x] User workflow patterns (learned priority profiles)
  - [x] Update logs (historical stability scores per block binary)
- [x] Zero-cloud requirement: all persistence local
- [x] Auto-compact on startup if DB exceeds threshold
- [x] Query API: `get_telemetry_range()`, `get_workflow_profile()`, `get_stability_score()`
- [x] Integration with Scheduler for priority auto-tuning based on learned patterns
- [x] Unit tests: write/read/query, compaction, crash recovery

## Priority 2: System Hardening

### 2.1 IPC Bus Improvements
- [x] Bounded queue with backpressure (DropOldest + Reject policies)
- [x] Priority-based queue ordering (send_priority for priority dequeue)
- [x] Message deduplication via packet_id tracking (HashSet-based)
- [x] Bus metrics: sent/received/dropped/deduplicated/peak queue depth/avg latency

### 2.2 Scheduler Enhancements
- [x] Fair scheduling within priority level (weighted round-robin)
- [x] Process aging: prevent starvation of low-priority processes
- [x] Memory pressure notification to AI Orchestrator (callback system)
- [x] Process groups and session management
- [x] Real-time scheduling class for latency-critical blocks

### 2.3 Block Manager Enhancements
- [x] Block dependency graph (topological load/unload order, cycle detection)
- [x] Block versioning with semantic version comparison (parse, ord, compat, bump)
- [x] Hot-reload from file system (watch for new .bin files)
- [x] Block marketplace/repository support

## Priority 3: Hardware & Runtime

### 3.1 Hardware Detection Expansion
- [x] NVIDIA GPU detection via nvidia-smi
- [x] AMD GPU detection via ROCm/SMI
- [x] NPU detection for Intel Meteor Lake, Qualcomm X Elite
- [x] USB/Thunderbolt device enumeration
- [x] Storage device detection (NVMe, SATA)

### 3.2 WebAssembly Runtime Integration
- [x] Wasmtime embedding for block sandboxing
- [x] WASI interface for system call filtering
- [x] Memory limits per WASM block instance
- [x] Shared-nothing isolation between blocks

### 3.3 Real-Time Capabilities
- [x] Deterministic scheduler mode for RT blocks
- [x] Latency measurement infrastructure
- [x] Jitter tracking and reporting
- [x] Priority inheritance protocol

### 3.4 Network Stack
- [x] TCP block (client/server, connection management, send/receive)
- [x] UDP block (bind, send, broadcast, receive)
- [x] Connection tracking and statistics

### 3.5 Core Abstractions
- [x] Filesystem abstraction (Virtual, Local, Overlay)
- [x] File permissions model

## Priority 4: User Interface

### 4.1 TUI Enhancements
- [x] Real-time process tree visualization (table with PID, name, priority, state, RAM, CPU, crashes)
- [x] Block dependency graph visualization
- [x] System metrics charts (RAM gauge, priority distribution, RAM history)
- [x] Interactive block management (load/unload/hot-swap from UI)
- [x] Keyboard-driven process management (j/k navigate, K to kill, 1-4 tabs)

### 4.2 CLI Kernel Shell (Safe Mode)
- [x] Deterministic shell for system recovery
- [x] Basic commands: ps, kill, load, unload, status, logs
- [x] No AI dependency — runs independently
- [x] Accessible when AI Orchestrator is suspended

## Priority 5: Testing & Quality

### 5.1 Expanded Test Coverage
- [x] Property-based testing for IPC protocol (proptest)
- [x] Fuzzing for serialization/deserialization
- [x] Stress tests: 1000+ concurrent blocks (708 total tests)
- [x] Chaos testing: random crashes, memory pressure
- [x] Benchmarks: IPC throughput, scheduler latency

### 5.2 CI/CD
- [x] GitHub Actions pipeline
- [x] Cross-compilation targets (Linux ARM64, Windows x64)
- [x] Clippy + fmt check in CI
- [x] Coverage reporting (cargo-tarpaulin)
- [x] Release automation

## Deferred

- [ ] GUI interface
- [x] Multi-node distributed scheduling — cluster built (v2.11.0) and manageable from the kernel TUI Shell (v2.19.0)
- [ ] Formal verification of safety properties

## Runtime Transition Checklist (Mock → Real)

**Goal:** Transform all mock/simulated subsystems into real OS-level execution. Target: 90%+ readiness.

### 1. Process Manager & Scheduler — Real Thread Spawning
- [x] `RealThread` struct: `Thread` + `JoinHandle` + `TerminateFlag` + `SuspendFlag`
- [x] `spawn_real_process<F>()`: real OS thread with cooperative termination
- [x] `kill_process()`: set terminate flag, unpark, join handle
- [x] `suspend_process()` / `resume_process()`: park/unpark real threads
- [x] `check_real_threads()`: detect finished threads via `is_finished()`
- [x] Map `ProcessId` → `JoinHandle` in a persistent registry
- [x] CPU affinity: `SetThreadAffinityMask` (Win) / `sched_setaffinity` (Linux) per `aios-hal` tier
- [x] Thread-local storage per process for per-process metrics

### 2. BlockRegistry & BlockLoader — Real File I/O & Execution
- [x] `BlockExecutor`: bridges `BlockRegistry` + `WasmSandbox`, compiles/instantiates/calls
- [x] `deploy_block()`: auto-calls `init`/`start` on WASM blocks
- [x] `BlockRegistry::load_from_path(path)`: scan directory for `.wasm` and `.bin` files, parse manifests, register
- [x] `BlockExecutor::load_from_path_and_execute()`: load + compile WASM from disk in one step
- [x] `BlockLoader::load_from_directory()`: now handles `.wasm` files alongside `.bin`
- [x] Auto-discovery: walk `blocks/` directory on boot, register all valid `.wasm` files
- [x] Manifest parsing from sidecar `.json` files (name, version, capabilities, TTL)

### 3. Active AI Watchdog — Background Supervisor
- [x] `WatchdogRunner`: real background thread with `AtomicBool` stop
- [x] `start()` / `stop()` / `receive_heartbeat()` / `pop_actions()`
- [x] Timeout detection → `WatchdogAction::EnterSafeMode`
- [x] Active recovery: `WatchdogAction::KillProcess(pid)` — severity 4
- [x] Active recovery: `WatchdogAction::DumpState(path)` — severity 5, timestamped
- [x] Active recovery: `WatchdogAction::SafeModeShell` — severity 7
- [x] `escalate()` on runner — triggers context-appropriate recovery actions
- [x] Severity ordering and `is_terminal()` on `WatchdogAction`
- [x] Threshold escalation: warn → suspend → kill → safe mode (graduated response in check_timeout)

### 4. TCP/UDP Network Stack — Real OS Sockets
- [x] `RealTcpBlock`: real `std::net::TcpListener`/`TcpStream` with non-blocking accept
- [x] `start_listening()`, `accept_pending()`, `connect()`, `send()`, `receive()`, `close_connection()`
- [x] `RealUdpBlock`: real `std::net::UdpSocket` with `bind()`, `send_to()`, non-blocking `receive_from()`
- [x] `broadcast()` for UDP broadcast (via `SO_BROADCAST`)
- [x] Socket options: `SO_REUSEADDR`, `SO_KEEPALIVE`, `TCP_NODELAY`
- [x] Bind capability tokens: `CAP_NET_BIND` → `socket.bind()`, `CAP_NET_CONNECT` → `socket.connect()`

### 5. Hot Live-Update Engine — Real WASM Replacement
- [x] `WasmLiveUpdateEngine`: deploy/swap/rollback via `LiveUpdateEngine` + `WasmSandbox`
- [x] `swap_block()`: atomic swap + compile + instantiate new WASM module
- [x] `rollback_block()`: remove active instance + restore from `HotSwapEntry`
- [x] State migration: extract WASM linear memory state before swap, restore to new instance
- [x] IPC channel reroute: atomically redirect pending messages to new block handle
- [x] Zero-downtime swap: ensure in-flight IPC messages are not dropped during transition

### 6. Integration Tests — Real I/O
- [x] `tests/real_file_io.rs`: real file read/write via `aios-core::filesystem`
- [x] `tests/real_network.rs`: TCP loopback send/receive, UDP broadcast
- [x] `tests/real_wasm.rs`: compile + execute WASM blocks end-to-end
- [x] `tests/real_threads.rs`: spawn processes, verify real thread handles
- [x] `tests/real_hot_swap.rs`: deploy block v1, swap to v2, verify function change
- [x] `tests/full_lifecycle.rs`: boot → load blocks → schedule → execute → watchdog → shutdown

- [x] Phase 22: aios-studio Web UI — SPA dashboard with Command Palette, telemetry WebSocket chart, Security Center, capability consent center, auto-reconnect, served from aios-bridge via ServeDir fallback

## Planned

- [x] **GUI Blocks tab loader report (v2.59.0)**: `GuiRuntime::loader_report()` + `AiosApp::block_load_summary()` render `base [...] | disk [...] | failed N | live M` in the GUI Blocks tab — parity with the TUI summary line.
- [x] **Block loader follow-ups (v2.59.1)**: the compiled-in base set is selected with the `base-hal` / `base-browser` / `base-net-settings` feature flags (`base-all` enables all of them).
- [x] **Per-profile base sets (v2.62.0)**: `base_factories_for(total_ram_mb)` / `register_base_blocks(..., total_ram_mb)` trim the compiled-in set to the detected hardware; the `base-*` features stay the upper bound. Today the only policy is RAM (below `BROWSER_MIN_RAM_MB` = 4096 MiB the `browser` block is skipped and logged). Still open: policies based on GPU/NPU capabilities, and per-profile build scripts that trim the binary itself.
- [x] **Non-blocking shell network commands (v2.61.0)**: `store search` / `store install` / `store update` (both TUIs), plus `fetch` and `search` in the standalone TUI, run as background tasks — the UI never freezes on network I/O.
- [x] **Standalone `intent` shell command (v2.61.0)**: the built-in `IntentEngine` is reachable from the standalone TUI shell; it translates a natural-language request into the IPC intent, the plan and the target block (translation only — the kernel AI Console executes intents).
- [x] **Phase 24 sub-item: Backend workflow execution endpoint** — `POST /api/v1/workflow` batch intent executor in `aios-bridge`
- [x] **Phase 23: Multi-Mode AI Engine (`aios-llm`) & Hybrid Intent Router — COMPLETE**
  - [x] `aios-llm` crate with unified trait/enum design: LlmConfig, BackendKind, CloudProvider, LlmRequest/Response
  - [x] Cloud-First mode: HTTP/JSON backend for Groq, OpenRouter, Google AI Studio via `reqwest`
  - [x] Micro-Local mode: Qwen2.5-0.5B-Instruct-GGUF via candle 0.11 (`quantized_qwen2::ModelWeights`, `LogitsProcessor`)
  - [x] Full-Local mode: Qwen2.5-7B-Instruct-GGUF quantized (INT4), same inference pipeline
  - [x] `hf-hub` 1.0 integration: `HFClientSync` for model download from Hugging Face Hub (blocking)
  - [x] Integration with aios-bridge: `POST /api/v1/llm/query` endpoint + `parse_with_llm_fallback()` in intent router
- [x] **Phase 24: EasyLang Engine & No-Code App Builder (`aios-builder`) — COMPLETE**
  - [x] `aios-builder` crate created: Workflow type, AutoManifestGenerator (WASM binary + intent analysis), WorkflowCompiler (WAT gen)
  - [x] In-Memory EasyLang Compiler: declarative text → `.wasm` in milliseconds (WAT→WASM pipeline done)
  - [x] EasyLangParser: line-oriented DSL (`spawn`, `timer`, `load`, `unload`, `kill`, `query`, `compact`, `status`) with optional label prefix, comment support, auto-label generation
  - [x] Auto-Manifest Generator: WASM binary analysis + workflow intent keyword matching
  - [x] Visual Workflow Step Editor in `aios-studio` — palette, add/remove/reorder steps, per-step inline prompt editing, sequential run
  - [x] Workflow persistence — named save/load/delete via localStorage with dropdown selector
- [x] **Phase 25: Secure Web Surfing & Search (`aios-browser` & `aios-search`) — COMPLETE**
  - [x] WASM-based vector HTML/CSS renderer with sandboxed network (HtmlParser, Renderer, BrowserEngine)
  - [x] Anonymous web search via DuckDuckGo / SearXNG / Brave Search APIs (SearchEngine, 3 backends)
  - [x] Local AI TL;DR synthesis via aios-llm (SearchSummarizer)
  - [x] `POST /api/v1/browse` and `POST /api/v1/search` REST endpoints in aios-bridge
- [x] **Phase 26: Atomic Updates & App Store (`aios-updater` & `aios-store`) — COMPLETE**
  - [x] Atomic Dual-Boot (Slot A / Slot B) with 1-second auto-rollback
  - [x] Hot-swapping drivers and apps without reboot (HotSwapEngine)
  - [x] Decentralized WASM registry with Ed25519 signatures (ManifestValidator + StoreRegistry)
  - [x] `GET /api/v1/store/index` and `POST /api/v1/store/register` REST endpoints
- [x] **Phase 27: Debug System & Black Box (`aios-telemetry` & `aios-debug`) — COMPLETE**
  - [x] End-to-end `TraceID` structured tracing (TraceContext)
  - [x] Flight Recorder — ring buffer with kind-based filtering and dump (FlightRecorder)
  - [x] Zero-Knowledge anonymized crash reports (CrashReporter + PanicHandler)
  - [x] Prometheus-compatible `/api/v1/metrics` endpoint
  - [x] `GET /api/v1/traces` and `POST /api/v1/crash-report` REST endpoints

- [x] **Phase 33: Browser Block Out of the Box — COMPLETE**
  - [x] `BrowserBlock` implementing `StatefulBlock` in `aios-browser` (IPC: `browse`, `open_native`, `browser_status`, `HealthCheck`)
  - [x] Kernel (`aios`) registers hal/ipc_bus/scheduler/browser at boot + boot-discovers `AIOS_BLOCKS_DIR` + wires browser handler into `MessageRouter`
  - [x] Kernel TUI `b` hotkey — open any URL in the OS default browser via the browser block
  - [x] Browser works out of the box on a fresh machine (no config, no installed browser, no network needed)

- [x] **Phase 34: Full-Featured Native Browser (`aios-webview`) — COMPLETE**
  - [x] New `aios-webview` crate: native WebView window (wry 0.56 + winit 0.30) with cookies, JavaScript and history out of the box
  - [x] `WebBrowser::open/navigate/back/forward/close` — non-blocking commands via `EventLoopProxy`; browser runs on a background thread
  - [x] Persistent profile via `WebContext` (`AIOS_DATA_DIR`/`aios/webview`) so cookies/storage survive restarts
  - [x] `resolve_target()` omnibox rule shared with the TUI (URL / bare host / DuckDuckGo query)
  - [x] `launcher` module — locate and spawn the `aios-gui` binary (sibling of exe, then PATH)
  - [x] Native Browser window (F7) in `aios-gui` — omnibox, Back/Forward, Open/Close, status line
  - [x] Media rendering: native WebView shows images/video/audio; autoplay and background playback are set explicitly
  - [x] `Open media test` button in the Browser tab with an embedded image/audio clip and a network video sample
  - [x] TUI hotkey `W` (both `aios-tui` and kernel `aios`) launches the GUI desktop shell
  - [ ] Future: embed the webview as an in-window child of the egui desktop window via `build_as_child` (Windows/macOS/X11), replacing the companion window
  - [ ] Future: native browser in the Live ISO — add WebKitGTK to the Alpine rootfs and build `aios`/`aios-gui` with the `webview` feature enabled so the `B`/`n` keys and the Native Browser window work on the live USB too (v2.32.0 ships the image without it)

- [x] **Phase 35: WHATWG HTML Rendering & Web Tab Navigation in TUI — COMPLETE**
  - [x] `HtmlParser` rebuilt on `scraper`/html5ever — structured text (headings `#`, lists `•`/`1.`, tables `|`, `pre`, `hr`, images `[alt]`), WHATWG-compliant
  - [x] Link resolution against the page base URL + dedupe + non-web scheme filtering + root URL canonicalization (no trailing slash)
  - [x] `Renderer` adapted to the real DOM tree from html5ever
  - [x] `WebState.history` — back navigation in the Web tab (`b`)
  - [x] Page text scroll keys `u`/`d` (±1 line) and `PageUp`/`PageDown` (±20 lines) with a scroll indicator `X–Y`
  - [x] Page pane renders through the visible height with wrapping (no overflow)

- [x] **Phase 36: Responsive Web Tab — Background Fetch, Page Cache, Link Scrolling — COMPLETE**
  - [x] Web fetches moved to background threads (never block the TUI) with a fetch-generation counter that drops stale results
  - [x] Bounded page cache (`WebState.cache`, 20 pages, oldest evicted) — instant `b` back-navigation and revisits
  - [x] Links window scrolls with the selection (6 visible rows, visible range in the title)
  - [x] Page text color-codes structure: headings bold cyan, blank lines dark gray

- [x] **Phase 37: Word-Wrapped Page Text — COMPLETE**
  - [x] `wrap_text()` word-wrap helper: word-boundary split, hard split of over-long words, preserves blank lines and indentation
  - [x] Scroll units equal visual lines — `u`/`d`/`PageUp`/`PageDown` move exactly one/20 visible rows and the bottom of a wrapped page is reachable
  - [x] `WebState.wrap_width` tracked from `crossterm::terminal::size()` and refreshed on `Event::Resize`

- [x] **Phase 38: Web Tab Navigation Sidebar — COMPLETE**
  - [x] Fixed-width history sidebar (`SIDEBAR_WIDTH = 26`) left of the page pane: current page first (marked `▸`), history newest-first, deduplicated
  - [x] Compact URL labels (`compact_url_label`) truncated to the pane width
  - [x] Sidebar focus via `\`: `j`/`k`/`Up`/`Down` move the selection, `Enter`/`o` open it, `Esc` back to links; selection wraps around
  - [x] `web_page_width()` — page wrap width derived from terminal width minus sidebar/borders/prefix; applied at startup and on resize (proportional pane rendering completed)
- [x] Future: bookmarks with persistence in the Web tab — `a` add (name prefilled from page title), `m` open panel, `j`/`k`/`o`/`d`/`Esc` manage, persisted to `AIOS_DATA_DIR/web_bookmarks.json` (v2.14.1)
- [x] Future: tabs (multiple open pages) in the Web tab — `t` new tab, `x` close active, `[`/`]` switch; per-tab page/scroll/selection/history/error state, background fetches routed to their origin tab (v2.15.0)

- [x] **Phase 39: Full Native Browser from the Web Tab — COMPLETE**
  - [x] `B` opens the current page in the full native browser (`aios-webview` WebView2 — JS/CSS/images); the window is reused and auto-recreated, opened on a background thread
  - [x] `n` opens the currently selected link in the native browser
  - [x] Browser handle in a module-level `OnceLock<Mutex<Option<WebBrowser>>>` — kernel untouched
  - [x] `http_client()`: desktop User-Agent + `Accept: text/html` + 15s timeout for text fetches (fewer bot-blocks, no hangs)
  - [ ] Future: embed the webview as an in-window child of the Native Browser window via `build_as_child` (Windows/macOS/X11), replacing the companion window
  - [x] Future: headless render-to-text fallback for JS-heavy sites — `aios-browser::headless` dumps the DOM in a headless Chromium-class browser (`msedge`/`chromium`/`google-chrome`, override via `AIOS_HEADLESS_BROWSER`, `--no-sandbox` via `AIOS_HEADLESS_NO_SANDBOX`) when the plain fetch yields no readable text; adopted only when the rendered text is substantially richer (v2.17.0)

- [x] **Phase 25c: Embedded JS Engine & Stateful Browser Session — COMPLETE (v2.39.0)**
  - [x] Execute page `<script>` on load via embedded boa 0.22 (fresh context per page; JSON-in/JSON-out DOM bridge, zero host functions; `script_prelude.js` hydrates DOM/console/location/storage/timers, `__aiosFlushTimers` once after all scripts)
  - [x] DOM → HTML serializer (`src/serialize.rs`, VOID/RAW_TEXT-aware) so mutations re-enter the parse pipeline
  - [x] `BrowserSession`: per-tab back/forward stacks, `reload`, tabs (`new_tab`/`close_tab`/`select_tab`), bookmarks (JSON persistence), `normalize_url`, `eval_js` (replays stored post-script HTML), `SessionSnapshot` for live-update state (legacy `(config, state)` blobs still restore)
  - [x] IPC commands on `BrowserBlock`: `back`, `forward`, `reload`, `new_tab`, `close_tab`, `select_tab`, `session_status`, `add_bookmark`, `list_bookmarks`, `remove_bookmark`, `eval_js`, `add_user_script`; `browser_status` reports `execute_scripts` + tabs + nav flags
  - [x] Userscripts: pattern-matched (`url_matches`) injection after page scripts; `BrowserConfig.execute_scripts = false` disables the pipeline; `Page` carries `console`/`scripts_executed`/`script_errors`
  - [x] UI: TUI `aios` `J` JS-console sidebar (script count, errors, console lines), footer hint, post-load stats log, `web_navigate` uses `normalize_url`; `aios-tui::fetch_url` runs the full `BrowserEngine`
  - [ ] Known limits (documented, BUGS OPEN v2.44.0): `document.write` no-op, no input-event loop, `error` events stored not auto-dispatched

- [x] **Phase 25d: Engine Iteration 2 — Lifecycle Events, Dynamic Scripts, Navigation — COMPLETE (v2.40.0)**
  - [x] Synthetic `DOMContentLoaded`/`load`: real dispatch core (`fireAt`) for document/window/nodes, `on<type>` property handlers, `readystatechange` chain, `document.readyState` walks `loading → interactive → complete`, handler exceptions caught into the console
  - [x] Event surface: `Event`/`CustomEvent` constructors, working `dispatchEvent`, `window.addEventListener/removeEventListener`, reflective `src`/`href` attributes
  - [x] Dynamic `<script>` execution: `__aiosMarkScripts`/`__aiosCollectScripts` discovery rounds across all lifecycle phases (8 rounds / 20 scripts shared caps), inline runs in place, `src` fetched via `NetworkClient`, module/non-JS skip notes kept
  - [x] Navigation loop: `location.href`/`assign`/`replace` and zero-delay `<meta http-equiv="refresh">` (`HtmlParser::extract_meta_refresh`) followed with `MAX_NAV_HOPS = 5`, `[nav]` console traces, guards (same-URL loop, non-http scheme, fetch failure), `Page::url` = final URL
  - [x] `unsafe impl Send for ScriptEngine` (documented): engine legitimately spans async fetches while `block_on` needs `Send` futures
  - [x] Tests: +23 (lifecycle order/readyState, thrown-handler isolation, dynamic inline/chain/external/failure, round-cap termination, end-to-end nav against a local HTTP test server, meta refresh immediate/delayed/same-URL, hop limit, scheme refusal); 102 in-crate total
  - [x] ES modules via boa's module loader (`Module::parse` + `load_link_evaluate`); host-backed `fetch`/XHR through `NetworkClient` — cooperative two-phase queue (`globalThis.__net`), `MAX_FETCH_ROUNDS = 8` / `MAX_FETCHES = 32`, `URL`/`URLSearchParams` shims (v2.44.0)
  - [ ] Future: input-event loop, `document.write`, automatic `error`-event dispatch

- [x] **Phase 40: Block Store — Sources, Catalog, Installer, Update Service — COMPLETE**
  - [x] `aios-store::source`: `StoreSource`/`SourceKind` — GitHub (`github:owner/repo`), local (`local:path`), HTTP update service (`http://host:port`)
  - [x] `aios-store::catalog`: `fetch_index`/`download_block` (async HTTP + local scan of `*.wasm`/`*.bin` + sidecar JSON), `parse_name_version`
  - [x] `aios-store::installer`: `BlockInstaller` — `{name}_{version}.wasm` + sidecar, SHA-256 verification, `list_installed`/`find_installed`/`uninstall`, `backup`/`rollback` (`.bak`), `check_updates`, semantic `cmp_version`
  - [x] `aios-store::manager`: `StoreManager` facade — `search`/`install`/`update` (auto-rollback)/`check_updates`/`parse_source_spec`/`block_on`
  - [x] `aios-net-config` crate: `NetworkConfig`+partial `apply_updates`, `NetworkConfigStore` (atomic JSON), `NetSettingsBlock` (`net_get`/`net_set`/`net_reset`/`net_persist`, StatefulBlock + state roundtrip)
  - [x] Update service in `aios-bridge`: `GET /index.json`, `GET /blocks/{name}.wasm`, `GET /store/index.json`, `GET /store/blocks/{name}.wasm`, `POST /api/v1/store/publish`
  - [x] TUI shell commands: `store list|sources|add-source|search|install|update|uninstall|rollback` and `net get|set|reset`
  - [x] Tests: 32 (`aios-net-config`) + 42 (`aios-store`) unit tests, 2 new integration tests (update flow + net block roundtrip)

- [x] **Phase 41: Net settings block in kernel + store publish — COMPLETE**
  - [x] `net_settings` block registered in the kernel registry at boot (`aios/src/orchestrator.rs`), wired into the `MessageRouter`, id exposed as `OrchestratorState::net_block_id`
  - [x] Kernel TUI hotkey `n`: input mode for `key=value` network-config updates dispatched over IPC (`net_set`) with the result shown in the Events pane
  - [x] `store publish <file.wasm> [name] [version]` in the `aios-tui` shell — SHA-256 + base64 → `POST /api/v1/store/publish` (port from `AIOS_BRIDGE_PORT`)
  - [x] Kernel router tests (4): registry registration + `net_get`/`net_set`/`net_reset` IPC routing

- [x] **Phase 42: Ed25519-signed block manifests with trust enforcement — COMPLETE**
  - [x] Real Ed25519 signing/verification in `aios-store::manifest`: `canonical_bytes()` + `sign_manifest()` + real `verify_strict` in `verify_signature` + `verify_signature_with_keys` (11 tests)
  - [x] Enforcement in `BlockInstaller`: `trusted_keys`, `with_trusted_keys`/`from_env`, `Default` reads `AIOS_TRUSTED_PUBLIC_KEYS`; sidecar persists the full manifest incl. signature (16 tests)
  - [x] Per-source trust policy: `StoreSource.trusted_public_keys`, `StoreManager::verify_source_manifest` in `install()`/`update()`, official GitHub key via `AIOS_OFFICIAL_PUBLIC_KEY` (2 manager tests)
  - [x] TUI shell `store sign <file.wasm> [name] [version] [--key <hex>]` + `store verify <name>`
  - [x] Future: signed `store publish` (manifest signed before the bridge installs it) — `store publish --key` signs the manifest Ed25519 and the bridge verifies it (plus its local trust policy) before installing — and `store trust <source> [--key <public_hex>] [--clear]` to set a source's trusted keys from the shell, persisted via the source config (implemented, documented in v2.16.0; also available through `aios-console`)

- [x] **Phase 43: AI Console — slash commands, help panel, runtime reconfiguration — COMPLETE (v2.6.0)**
  - [x] Kernel TUI AI Console (tab 3): slash commands `/help /status /clear /history /system /model /backend /key /temp /tokens`
  - [x] Runtime backend/model/key reconfiguration applied to the shared engine (HTTP `/api/v1/llm/query` stays in sync)
  - [x] Built-in help panel (справка) toggled with `h` or `/help`; prompt history (last 50) via `Up`/`Down`
  - [x] Status footer + `/status` report incl. local GGUF model detection; word-wrapped output with prompt/error coloring
  - [x] `aios-llm` config introspection: `LlmEngine::config()`, `provider_name()`, `backend_label()`; 1 new unit test
  - [x] Phase 45 follow-up: chat persistence to disk + `/preset` prompt templates + streaming responses (v2.9.0)

- [x] **Phase 45: AI Console — chat persistence, `/preset` templates, streaming — COMPLETE (v2.9.0)**
  - [x] `aios-llm::LlmEngine::query_stream` streaming API (OpenAI + Google AI Studio SSE deltas, per-token local generation); `extract_stream_delta` + 4 tests
  - [x] AI Console streams responses live (yellow partial line while in flight)
  - [x] Chat persisted as JSON Lines to `AIOS_DATA_DIR/chat.jsonl`; auto-save after each reply + on quit; restored at boot; manual `/save` `/load`
  - [x] `/preset` command family with built-in templates (`assistant`, `code`, `translator`, `explainer`): apply / define / list / delete

- [x] **Phase 45b: GUI AI Studio parity — streaming, persistence, `/preset` — COMPLETE (v2.9.1)**
  - [x] GUI AI Studio streams responses live (yellow partial line) via the same `query_stream` channel; requests deduplicated into one worker slot
  - [x] GUI chat persisted to the shared `AIOS_DATA_DIR/chat.jsonl`; auto-save after each reply + on window close; restored at boot; manual `/save` `/load`
  - [x] GUI `/preset` templates persisted to `AIOS_DATA_DIR/presets.json`; built-in seeds overlaid by saved presets at boot
  - [x] New GUI commands: `/system <text>`, `/history`, `/preset`, `/save`, `/load` + updated help panel and hints

- [x] **Phase 44: 7-tab kernel TUI, safe mode, GUI AI Studio + Network Settings — COMPLETE (v2.8.0)**
  - [x] Kernel TUI (`aios`) restructured to the 7-tab spec: System & HW / Blocks & Svc / AI Console / Studio Bridge / Network & Store / Web / Shell; `1`-`7` + `Alt`+`1`-`7` + `Tab`/`F1`/`?`; header shows AI Tier + version
  - [x] Blocks tab `r`/`k`/`l` restart/unload/load; Web tab full spec keymap (`g j k o u d PageUp PageDown b B n`); Shell tab full command set (`ps blocks kill spawn store list/search/install net get/set status logs restart help clear`) typed inline
  - [x] `--safe-mode` boot flag (skip third-party disk blocks + bridge; `SAFE MODE` header; minimal recoverable shell)
  - [x] GUI restructured to 7 tabs: System Dashboard (overview+metrics+processes merged) / WASM Blocks / AI Studio / App Store / Network Settings / Deps / Native Browser
  - [x] GUI AI Studio: async LLM chat with slash commands, background tokio task, status line
  - [x] GUI Network Settings: form (hostname/port/timeouts/private-access/DNS/user-agent) with Save/Reset + live JSON preview
  - [x] GUI status bar: `HW Tier | IPC: N pkts | F6=Deps F7=Browser` with live IPC packet counter
  - [x] GUI AI Studio parity: streaming + chat/preset persistence (Phase 45b, v2.9.1)

- [x] **Phase 46: aios-autohal — Hardware Auto-Provisioning & Driver Store (Master Brief)**
  - **Role**: automatic device detection by fingerprint; search/download/adapt open-source drivers into isolated `.wasm` modules; safe launch in the WASM sandbox with Capability tokens; local caching with 100% TUI/GUI parity.
  - [x] `fingerprint.rs` — `HardwareFingerprint`/`BusType` (USB/PCI/Bluetooth/ACPI/NVMe), extraction from `aios-hal::HardwareProfile`
  - [x] `manifest.rs` — `DriverManifest` (id, name, version, supported_hardware, required_capabilities, hash_sha256, entry_point), JSON schema + validation, `DriverSource` (Redox Tree / Linux Core / Custom Store / Builtin / Generic)
  - [x] `catalog.rs` — offline builtin catalog + `GENERIC_WAT` generic fallback driver
  - [x] `fetcher.rs` — `DriverFetcher` pipeline: builtin → custom store registry → Redox tree → Linux Core mirror; WASM or C/Rust source, SHA-256 hash validation
  - [x] `adapter.rs` — `SourceAdapter`: rewrite `inb/outb/readl/writel/ioread*` call sites to `hal_*` host imports, compile C/Rust to `wasm32-wasi`
  - [x] `registry.rs` — `DriverStore`/`DriverIndex`: `AIOS://store/drivers/` cache, fingerprint→driver mapping, failure counters, capability overrides
  - [x] `engine.rs` — 5-step async pipeline: detection (HAL event loop) → local store lookup → network fetch/adapt → SHA-256 validation + capability grant (`CapabilityToken`) + Wasmtime instantiation → cache & register
  - [x] `engine.rs` self-healing: after 3 consecutive failures auto-rollback to Generic Fallback Driver with a UI warning toast
  - [x] `ui_tui.rs` — ratatui Hardware Inspector widget: device tree by bus (USB/PCI/NVMe), driver status badges ([Active]/[Downloading...]/[Fallback/Generic]), capability display, hot-plug toasts `[Hardware] Detected USB 046D:0825 -> Fetching WASM Driver... [OK]`
  - [x] `ui_gui.rs` — egui Hardware & Drivers panel: device table with icons, VID/PID, driver source; download/compile progress; interactive capability matrix (checkboxes); [Update Driver]/[Rollback to Generic]/[Uninstall] buttons
  - [x] Tests: unit tests per module (57 total); speed test with dual debug/release thresholds (debug 50us / release 8us per fingerprint op)
  - [x] Docs: ARCHITECTURE/CHANGELOG/INTERFACE (EN + RU)
  - [x] Live integration: `aios-gui` Hardware & Drivers tab (F9) wired to `AutohalEngine` (`hw_init`/`hw_refresh`/`apply_hw_actions`, `tabs/hardware.rs`); kernel TUI `aios` embeds `HardwareInspector` in System & HW tab (`TuiApp` `hw_engine`/`hw_views`/`hw_toasts`, `init_hw_engine` inert in safe mode, tick refresh, `F10` rescan)
  - [x] Hot-plug event loop: `hotplug.rs` — background `HotplugMonitor` thread re-detects the hardware snapshot and emits `Added`/`Removed` fingerprints over `mpsc`; kernel TUI and GUI drain it every tick/frame and apply events to the engine (`provision_blocking` on arrival, `AutohalEngine::remove_device` on removal keeping the cached driver). Adaptive cadence: Linux cheap sysfs-mtime signal (`dir_signal_hash`) triggers full detect only when the device tree moves; other platforms use the fixed `poll_ms` interval. Baseline warm-up + clean stop on drop.
  - [x] Native push-based hot-plug: `native.rs` — `NETLINK_KOBJECT_UEVENT` udev listener on Linux and `RegisterDeviceNotificationW` hidden-window PnP monitor on Windows push a coarse `NativeEvent` (`BusHint`-classified) to `HotplugMonitor`, which triggers an immediate full re-detection; `HotplugConfig::native_enabled` (default on) falls back to the cheap signal + `poll_ms` net (v2.25.0)

### Readiness Targets
| Milestone | Target Readiness | Key Gap |
|-----------|-----------------|---------|
| Current | **100%** | Distributed scheduling |
| + CPU affinity + state migration | 90%+ | Distributed scheduling |

## Microkernel Roadmap (`aios-kernel`)

- [x] **Milestone 0** (v2.26.0): bare-metal `x86_64-unknown-none` kernel boots under QEMU with serial (COM1) + VGA console; bootloader config enables the physical-memory mapping so the VGA text buffer is reachable.
- [x] **Milestone 1** (v2.27.0): interrupts — GDT/TSS (with double-fault IST), 256-entry IDT with real handlers (page fault, double fault, GPF), 8259 PIC remap, PIT timer (100 Hz → `TICKS`), PS/2 keyboard; `sti`/`hlt` idle loop prints `tick Ns` and decoded keys.
- [x] **Milestone 2** (v2.28.0): paging — own page-table walker (`memory::translate`) over the bootloader's physical-memory map, `memory::map_page`/`unmap_page` with on-demand page-table frames, bump frame allocator over `Usable` regions, 2 MiB kernel heap (`heap`, `#[global_allocator]` free-list allocator, `Box`/`Vec`/`String`).
- [x] **Milestone 3** (v2.29.0): preemption — PIT-tick round-robin scheduler (`sched.rs`, switch every TIMER_HZ/4 ticks) using in-ISR frame-copy context switching; ring-0 kernel worker thread + two ring-3 user programs mapped user-mode (`user.rs`, CODE_BASE 0x40000000, STACK_TOP 0x7F000000); `gdt::USER_CS/USER_DS` selectors.
- [x] **Milestone 4** (v2.29.0): kernel IPC — per-pid mailboxes (`ipc.rs`, MAX_PID=4 × MAILBOX_DEPTH=16) behind the `int 0x80` DPL-3 gate (IDT flags 0xEE); SYS_SEND/SYS_RECV syscalls whose packet header mirrors `aios_core::ipc_protocol`; periodic `[stats] switches/sent/recv` proof lines and `scripts/qemu-smoke.ps1` headless QEMU check.
- [x] **Milestone 5** (v2.34.0): Limine + GOP boot — hybrid BIOS+UEFI ISO, Limine-protocol ELF (`_start`, `.requests` sections, `linker.ld`), HHDM paging + memory map from Limine, native framebuffer text console, `aios-kernel-run` ISO builder + OVMF/legacy QEMU launcher; verified under UEFI GOP and legacy BIOS with a screendump pixel histogram.
- [x] **Native boot, M1** (v2.69.0): own UEFI loader (`boot/aios-boot`, `x86_64-unknown-uefi`) reads `/aios/boot.conf` plus the config/block payloads, loads the kernel ELF, builds its own page tables (kernel in PML4[511], HHDM in PML4[256], heap/MMIO in PML4[510], 64 KiB boot stack in PML4[508]), calls `ExitBootServices` and jumps from an identity-mapped stub with `rdi = HHDM + phys(BootInfo)`; `boot/aios-bootinfo` fixes the hand-off contract (`AIOSBOOT`, version 1, 8800 bytes); `boot/aios-image` builds the GPT + FAT32 ESP image and runs it under QEMU/OVMF without external tools. Verified: 30 s clean serial log, `{:08x}` formatting fixed, loader lib 11/11, image 10/10.
- [x] **Native boot, M2** (v2.70.0): configuration modules — `boot/aios-config` (shared `no_std`, allocation-free `key = value` reader: comments, quotes, last-one-wins, `get`/`get_u32`/`get_bool`/`count`/`duplicates`), loader drop-in discovery (`\aios\config\*.conf` and `\aios\blocks\*.wasm` are booted even when `boot.conf` does not list them; explicit entries win and discovered files are sorted by name), and the kernel `config` layer (`aios-kernel/src/config.rs`): every `MODULE_CONFIG` module is parsed in place through the HHDM, the last layer wins, each layer and key is logged with its source. At the time, `scheduler.tick_hz`/`memory.heap_min_kib` were validated against the kernel constants; superseded in v2.79.0 — both keys were removed because `TIMER_HZ`/`HEAP_SIZE` are compile-time constants, and the release version likewise comes from `env!("CARGO_PKG_VERSION")` instead of `system.version`. `config/net.conf` proves the drop-in path (`[cfg] net.dhcp = true (from 'config/net.conf', discovered drop-in)`). In v2.84.0 `KeyPolicy` marks all `net.*` keys (including this `net.dhcp`) Informational: parsed, validated and logged, never applied as runtime knobs.
- [x] **Native boot, M3.1** (v2.71.0): the sandbox runtime — `boot/aios-wasmhost` (`no_std` + `alloc`, standalone crate): in-place parser/validator for the `i32` subset (≤ 8 params/1 result, one memory ≤ 16 pages, ≤ 16 imports/64 functions/16 exports/16 data segments; table/global/element/data-count sections rejected), `Rights`/`Token` capability gate, a non-recursive fuel-bounded interpreter (16 call frames, 96 value slots) and the host ABI `aios.log/exit/now_ms/yield` behind `Env`; 42 unit tests + 1 doc test.
- [x] **Native boot, M3.2** (v2.72.0): kernel wiring — `blocks::init()` reads `blocks.<name>.rights`/`blocks.<name>.fuel` through the `config` layer, parses and validates each `MODULE_BLOCK` in place, checks the capability token against `required_rights()`, allocates the linear memory from the kernel heap, instantiates the module and calls its `run`/`_start` export as boot step 6 (before the scheduler), logging a proof line per block.
- [x] **Native boot, M3.3** (v2.73.0): EasyLang Core → WASM — `boot/aios-easylang` (`no_std` + `alloc` library plus a CLI): positioned lexer/parser, two-pass codegen that targets exactly the `aios-wasmhost` subset, 21 tests that compile, validate and run programs through the host; `aios-image` stages the assets, compiles `aios/easylang/*.easy` to `blocks/<stem>.wasm` and verifies `hello.wasm`; the committed `.wasm` is replaced by `hello.easy` as the single source of truth. Blocks stay boot-time only until the scheduler can host them as processes (M4).
- [x] **Native boot, M4.1** (v2.74.0): persistent A/B store on the ESP — `boot/aios-bootstore` (`no_std`, dependency-free): fixed 1000-byte manifest (40-byte header + 16 entries, CRC32) written as two copies, 32-byte `SlotState` headers (`Empty`/`Staging`/`Active`/`Retired`/`Bad`) bound to a manifest sequence and CRC, newest-copy selection with a stale-copy writer rule, and `UpdatePlan` for update/rollback. `aios-image` writes the initial generation (slot 0 = every staged block, slot 1 empty) and verifies it; `aios-boot` verifies the slot header and every payload (size + CRC32), boots the active slot with a `previous_slot` fallback, treats a valid store as the authoritative block set (drop-in discovery is skipped) and falls back to `/aios/blocks` when it is missing or broken. 24 store tests; QEMU/OVMF proves the read path end to end.
- [x] **Native boot, M4.2** (v2.75.0): live-update plumbing — `boot/aios-storectl` (`std`, standalone): `StoreIo`/`DirStore` over an ESP-mirroring tree with `init`, `commit`, `rollback` and `verify`; `commit` copies payloads into the inactive slot and applies the `UpdatePlan` order (payloads → `Staging` → `Active` → stale manifest → `Retired`) with `--fail-after` at any checkpoint. `aios-image` now writes the initial store into the staging tree through the same writer, verifies it with `aios-storectl::verify` and supports `--reuse-assets` for rebuilding from an updated tree. `UpdatePlan::retired_header()` was fixed to carry the new sequence and manifest CRC so `previous_slot` really boots; 11 storectl tests and 26 bootstore tests, plus QEMU/OVMF runs of a successful update, a tampered active payload (fallback to slot 0) and an interrupted commit (old generation kept).
- [x] **Native boot, M5.1** (v2.76.0): host-side installer `aios-install` (`std`, standalone): validates the AIOS GPT/ESP image (protective MBR, both GPT headers + CRC, ESP entry, FAT32 signature, exact size), refuses a smaller target or the source itself, copies in 1 MiB chunks with per-chunk read-back and CRC32, then re-inspects and fingerprints the target prefix. The CLI is a dry run by default and requires `--write --yes`; `--list` probes physical disks read-only. 6 unit tests; a real 321 MiB image was installed onto a 400 MiB file-backed target (CRC32 `466BA1BB`) and booted under QEMU/OVMF.
- [x] **Native boot, M5.1 physical-write fix** (v2.76.1): `aios-install` now writes to Windows physical disks. `SeekFrom::End(0)` was replaced with `IOCTL_DISK_GET_LENGTH_INFO` (invalid on raw block devices) in `plan()` and `--list`, and physical targets are opened via `CreateFileW(GENERIC_READ|GENERIC_WRITE, FILE_SHARE_READ|FILE_SHARE_WRITE, OPEN_EXISTING, 0)` and written through a sector-aligned buffer without `flush` (`OpenOptions` was rejected by Windows). Failures now name the step and byte offset. Verified elevated on a Kingston DataTraveler 3.0 USB (`\\.\PhysicalDrive3`): 336 609 792 bytes written, every chunk read back, CRC32 `466BA1BB`; Windows reports one 320 MiB ESP partition at offset 1 MiB. 6 unit tests, fmt/clippy clean.
- [x] **Native boot, M5.2 signing and QEMU proof** (v2.79.0): standalone host crate `boot/aios-sbctl` (`std`, excluded from the workspace, `openssl` CLI only) generates the PK/KEK/db hierarchy, Authenticode-signs `BOOTX64.EFI` with the edk2/`sbsign` `SpcIndirectDataContent` layout and produces edk2-compatible `EFI_VARIABLE_AUTHENTICATION_2` enrollment payloads (`EFI_SIGNATURE_LIST` + detached CMS over `VariableName/Guid/Attributes/TimeStamp/Payload`). `aios-image` gained `--sign-keys`, `--enroll-out`, `--secure-fw` and `--ovmf-vars`; the signed loader is verified before assembly. 16 unit tests; QEMU/OVMF accepts the signed image (`aios-boot: entering kernel`, `AIOS 2.79.0 ...`) and rejects unsigned and tampered images with `Access Denied` (`kernel_entries=0`).
- [ ] **Native boot, M5.2 real-hardware validation**: Secure Boot acceptance outside QEMU. **Hardware finding (v2.77.1):** the available laptop is a 2008 AMI Legacy-BIOS machine (Core 2 Duo T5750) with no UEFI/CSM/Secure Boot setup, so the UEFI-only image cannot boot there (black screen + blinking cursor) and there is no USB↔COM adapter. The stick was reflashed with the Limine isohybrid kernel image for that machine and was not rewritten again in M5.2. Real-hardware Secure Boot validation still needs a UEFI-capable host. Direct firmware `SetVariable` of the generated `.auth` files is now verified in OVMF with a temporary UEFI test app (`PK: OK`, `KEK: OK`, `db: OK`), although `virt-fw-vars` still cannot consume them as certificates.
- [x] **Retire Linux Live USB path** (v2.77.0): removed the whole `live/` tree (`build.sh`, `init.rs`, `sfs-up.sh`, `rcS`, `aios-launch`, the old `aios-install`, `grub.cfg`, `inittab`, `blocks.conf`, `blocks/`, `out/aios-live.iso`), the `scripts/build-live-iso.*` / `scripts/fix-wsl2.ps1` build helpers, the temporary `scripts/_*.ps1` debug scripts, the dead `.github/workflows/live-iso.yml` and the stale `live/build.sh` note in `aios/Cargo.toml`. The native UEFI-only GPT/ESP image (`aios-image` + `aios-install`) is now the only bare-metal deployment path; `scripts/install.*`, `scripts/qemu-smoke.ps1` and `scripts/flash-usb.ps1` are retained. Earlier Live USB milestones above remain as history.
- [x] **Restore the Limine/legacy BIOS boot path** (v2.78.0): `aios-kernel` again has a `limine` Cargo feature (optional `limine` 0.6.5, `default = []`) alongside the unchanged UEFI `aios-boot` path. The feature build declares the Limine requests, keeps `.requests*` in `linker.ld`, translates Limine responses into `BootInfo` and enters the shared `kmain` from a no-argument `_start`; `aios-kernel-run` builds with `--features limine`. Both feature configurations build and pass clippy `-D warnings`; a QEMU legacy BIOS boot from a patched image copy reaches the scheduler, IPC and sockets with a valid framebuffer. Full ISO/USB rebuild still needs the external Limine binaries and `xorriso`; the physical stick was not rewritten (see BUGS/CHANGELOG v2.78.0).
- [x] **Milestone 6, part 1** (v2.35.0): PCI enumeration (`pci.rs`, `0xCF8`/`0xCFC`, `PciDevice` records + class names) and the `crt` module (`memcpy`/`memmove`/`memset`/`memcmp`/`bcmp`); `port.rs` gained `outl`/`inl`. Verified in QEMU (6 devices on the default `pc` machine).
- [x] **Milestone 6, part 2a** (v2.36.0): native storage — AHCI (SATA) block driver (`ahci.rs`: PCI bus-master/mem-space enable, HBA + port bring-up, `IDENTIFY DEVICE`, `READ`/`WRITE DMA EXT` via PRDT) and `memory::map_mmio`/`physical_to_virtual` for device BARs. `crt.rs` (v2.35.0) was **removed** — its strong `memset` self-referenced a PLT stub and hung the boot (see BUGS). Verified in QEMU (`ich9-ahci` + 16 MiB `ide-hd`: 1 drive, `QEMU HARDDISK`, 32768 sectors, LBA0 magic read); baseline (no AHCI) still boots.
- [x] **Milestone 6, part 2b** (v2.37.0): native NVMe block driver (`nvme.rs`: PCI memory + bus-master enable, 64-bit BAR0 via `map_mmio`, controller reset and `CC.EN` bring-up with `AQA`/`ASQ`/`ACQ`, polled admin queue; `Identify Controller`, `Create I/O CQ`/`SQ`, `Identify Namespace`, `Read` via PRP1). Verified in QEMU (`-device nvme` + 16 MiB `nvme-test.img`: `QEMU NVMe Ctrl`, `AIOSNVME`, 32768 blocks, LBA0 magic read); coexists with AHCI and baseline still boots.
- [x] **Milestone 6, part 2c (keyboard)** (v2.38.14): the xHCI HID boot-keyboard
  path (already present from earlier milestones) is verified end-to-end in QEMU:
  boot with `qemu-xhci` + `usb-kbd`, monitor `sendkey a/b/s` →
  `usb key 'a' (0x1e)`, `'b' (0x30)`, `'s' (0x1f)` through
  report → `usage_to_scancode` → `KEY_SEQ`/`KEY_SCANCODE` →
  `scancode_to_char`. Per-poll/per-event diagnostics (`POLL ENTER`, `any ev`,
  `arm_ep1`, `GET_REPORT`) are gated behind F8 `DEBUG_MODE` (`dbg_kprintln!`),
  so a normal boot is log-clean.
- [x] **Milestone 6, part 2c (mouse)** (v2.38.15): HID boot-mouse — second
  device on its own slot/root port (skipping the keyboard's port), 3-byte boot
  report (buttons + relative X/Y) harvested off the shared event ring, deltas
  published as `MOUSE_DX`/`MOUSE_DY`/`MOUSE_BUTTONS`
  (`MOUSE_SEQ` bump), and an 8x8 arrow cursor moved on the framebuffer by the
  idle loop. QEMU smoke done (v2.38.16): serial proves `usb mouse btns=0x0
  dx=40 dy=25` from monitor `mouse_move 40 25`, and a framebuffer readback
  reproduces the arrow tile exactly; real-hardware (MSI) **visual** cursor
  confirmation still pending — QEMU `-display none` screendumps repeat the
  console region and cannot show the overlay (see BUGS).
- [x] **v2.38.1**: disable PIT interrupt (mask IRQ 0, `0xFC` → `0xFD`) to
  prevent GP#13 on real hardware caused by corrupted PIT IDT gate
  `offset_mid` field. Cooperative scheduling via `yield_kernel()`
  (`int 0xfa`) works. Kernel boots to `scheduler online` on real
  hardware. Keyboard still unavailable due to xHCI single-device
  probe limitation (BUG-044).
- [x] **v2.38.1**: add 0xFFFF timeout to `serial::write_bytes` and
  `SerialWriter::write_str` in `serial.rs`. On real hardware without
  a connected serial device, the COM1 LSR THRE bit may never be set,
  causing an infinite hang at `kprintln!` after `scheduler online`.
  The timeout allows the kernel to continue without serial output.
- [x] **v2.38.1**: fix `yield_kernel()` `asm!("int $$0xfa")` →
  `asm!("int 0xfa")` in `sched.rs`. The `$$` escape produces `$0xfa`
  which is AT&T syntax, but the assembler uses Intel syntax where
  `$` is not a valid immediate prefix. This produces an invalid
  instruction (#UD) on real hardware, preventing cooperative
  scheduling via `yield_kernel()`.
- [x] **v2.38.1**: add `sti; hlt` to all idle/halt loops in
  `main.rs`. The bare `hlt` without explicit `sti` could leave
  interrupts disabled on real hardware where the CPU state differs
  from QEMU.
- [x] **v2.38.11**: on-screen microkernel dashboard (`src/tui.rs`,
  `TUI_ROWS = 8`) — live rows for clock/scheduler/IPC/driver/memory + tick
  progress bar, lock-free, rendered from `idle_loop` at 1 Hz; driver status
  statics `G_AHCI`/`G_NVME`/`G_XHCI`. Also fixes the demo IPC routing
  (spawn order now A → B → C, explicit `SLOT_A`/`SLOT_B` send targets) so the
  `[ipc] send/recv` proof lines finally appear.
- [x] **v2.38.12**: Local APIC timer (`lapic.rs`) as the primary hardware tick
  source on any board — x2APIC preferred (IA32_APIC_BASE + extended MSR
  range), xAPIC MMIO fallback via `memory::map_mmio`; `bus_hz` calibrated
  against the PIT count; 100 Hz periodic tick on vector `0x90`. Fixes
  ring-3 preemption being absent on PIC-less hardware. Also reloads CS/SS/DS
  from Limine's selectors (`gdt::reload_segments`), fixing `#GP err=0x28` on
  the first `iretq` (see `BUGS.md`).
- [x] **v2.38.13**: GOP framebuffer hardening — `memory::verify_region()` walks
  the live page tables over the whole VRAM range (boot log
  `framebuffer pages: N present, M writable, K total`); the direct colour test
  became `framebuffer::direct_test()` with strict `core::ptr::write_volatile`
  stores addressed by the physical stride (`pitch / bytes_per_pixel`) plus
  `sfence` + readback of pixel (0, 0); new `psf.rs` `no_std` PSF1/PSF2 parser
  with a boot round-trip check painting 'A' at bottom-centre.
- [x] **v2.38.19**: interactive microkernel TUI (`src/tui.rs`, `TUI_ROWS` 8 →
  10) — the dashboard becomes a 7-tab panel (System / Sched / USB / IPC /
  Storage / Shell / About) plus a two-sided status bar. Keys (`1`-`7` switch
  tabs) and USB mouse (arrow + left-click on the tab bar) drive it; an
  in-kernel command shell lives on tab 6 (`help`/`tabs`/`info`/`ver`/`clear`/
  `echo …`). Panel text renders through the `psf` parser (`ensure_font()` parses
  the synthesized PSF2 stream back at first draw) with `font8x8` fallback. The
  mouse arrow is repainted last so panel refreshes can never erase it.
- [x] **v2.38.20**: platform sensors + native input — `acpi.rs` walks RSDP →
  XSDT/RSDT → FADT (RSDP accepted already-HHDM or physical, `virt_addr`);
  `ec.rs` probes the ACPI EC on the fixed 0x62/0x66 ports with bounded waits and
  dumps all 256 RAM bytes; `lid.rs` pins the lid bit via a first-bit-flip scan
  of the EC RAM; `thermal.rs` reads TjMax/DTS through a #GP-safe RDMSR assembly
  probe (QEMU advertises DTS but faults on the MSRs) with a 45..92 °C simulated
  fallback and `critical()` throttling; `ps2.rs` raises the i8042 AUX port
  (native touchpad/mouse, real device ID via 0xF2) plus the keyboard on the
  polled path. `sched.rs` skips ring-3 tasks while `thermal::critical()`;
  status bar right side and the System tab show `lid=… T=…c sim=… ps2mouse=id0x..`.
  QEMU smoke green (acpi/thermal/ps2 ok, `[lid] ec unresponsive` expected);
  MSI calibration of the lid offset/bit + real temperature pending real-hardware
  boot.
- [x] **v2.84+**: sensor plumbing — `ec::probe(snapshot)` now hands the boot EC
  dump to `lid::BASELINE`, the scan ring is bounded by answered bytes, and
  `LID_OPEN_LEVEL` exposes active-low polarity. Host `power_mgr` probes Windows
  battery/AC and WMI temperature (cached 5 s), and `SysControlHub::poll_power()`
  is called by the TUI/GUI/bridge/console before publishing snapshots. Still
  open: real-hardware lid polarity/offset calibration and DTS validation.
- [x] **v2.38.21**: TUI becomes the primary screen — `tui.rs` replaces the
  `TUI_ROWS = 10` const with a dynamic `panel_rows()` computed from the live
  framebuffer height, and `console.rs` bounds the scrolling log to a compact top
  strip (`CONSOLE_TOP_ROWS` = 6). Panel + status bar now fill the screen from
  below the log strip to the bottom; full tab content always visible. QEMU smoke
  green (serial ~72 KB, pixel-column scan: console rows 0–5, tab bar row 6,
  `PANEL_BG` through the bottom status strip).
- [x] **v2.45.0**: interactive fault recovery (Ring 0) — `fault.rs` intercepts
  user `#DE`/`#UD`/`#GP`/`#PF` in `interrupts.rs`, snapshots the trap frame and
  freezes the task (`sched::freeze_task/unfreeze_task/remove_task/restore_task`);
  the GUI paints a `Task Error` overlay (`Rollback`/`Terminate`/`Resume`) opened
  by `gui::poll_crash` from the idle loop. Kernel-context faults still halt.
  Verified by build + clippy for `x86_64-unknown-none` (no QEMU/xorriso on this
  host).
- [ ] **Backlog**: switch the console text area (above the TUI panel) from the
  built-in `font8x8` bitmap to fonts loaded through the `psf` parser (PSF2 from
  a future `/boot` font or a synthetic stream) so the console render path uses
  the same parser as the TUI panel and the boot check.
- [x] **Network settings, host link APIs and NIC provisioning (v2.84.0)**: fixed
  nested `dns`/`interfaces` updates in `aios-net-config`, stabilised the DHCP
  xid and filtered stale replies, added host adapter/recheck/lease APIs, exposed
  real host `net recheck|apply|adapters|lease` and `driver nics`, shared kernel
  network text helpers, added AutoHAL NIC classes/capability tokens and kernel
  NIC inventory/`net` commands. Workspace fmt/build/test/clippy and standalone
  kernel check/clippy are green; real-hardware NIC validation remains open.
- [x] **Post-audit hardening (v2.84.0)**: one `aios-kernel/src/version.rs`
      source for every user-visible version string, `KeyPolicy` separating
      Effective block keys from Informational `system.*`/`boot.*`/`net.*`
      keys, `memory::translate_user` as the sole `int 0x80` buffer gate,
      hardened `scripts/flash-usb.ps1` and clean Limine/xorriso image tooling.
      Verified: fmt/clippy check, `cargo test --workspace` (1,824 passed / 0
      failed in 100 suites), standalone kernel check/clippy with and without
      `limine`, `aios-kernel-run` tests 2/2, PowerShell parser check. No fresh
      hybrid ISO/IMG was built here (external tools missing).

## Web3 browser roadmap (open)

- [ ] Provider events (`accountsChanged`, `chainChanged`) and a richer account
      flow (multiple accounts, `eth_sendTransaction` with a human-readable
      approval dialog and nonce/gas estimation) instead of the current
      read-only + `personal_sign` surface.
- [ ] EIP-1559 fee fields and transaction receipts; the local wallet currently
      signs EIP-191 messages and never broadcasts a signed transaction.
- [ ] Hardware-wallet / Ledger-style key source behind the same EIP-1193 API;
      the shipped wallet derives one key from `aios_core::secrets`.
- [ ] A WebView or host process launcher in the bare-metal `aios-kernel`
      desktop, so Native Browser no longer has to point to `aios-gui`.

## Historical Issues (Fixed)

## Voice pipeline (2026-11-27)

Completed:
- `aios-voice` capture/STT/pipeline crate with mock-first testing.
- EasyLang script generation with strict code-only validation and offline fallback.
- Capability-checked WASM host calls and session ACL confirmation flow.
- Bridge endpoints, `/ws/voice`, Studio mic panel and TUI AI Console voice markers.
- Integration test from mock audio buffer to sandboxed WASM execution.
- Audio-device and driver inventory in `aios-hal::audio`, AutoHAL fingerprints
  and builtin audio driver, hotplug sound events and bridge inventory endpoints.
- Bounded `script_diff()` streamed in `AwaitingConfirmation`, `/api/v1/voice/status`
  and Studio before approval.
- RU/EN keyword hints in the LLM system prompt for domain-specific workflows.
- Host-call audit records mirrored to `FlightRecorder`, `TelemetryStore` and
  `<AIOS_DATA_DIR>/voice_audit.jsonl`, inspectable via `GET /api/v1/voice/audit`.
- Stable audio identifiers: ALSA card aliases improve real PCI/USB matching,
  and name-only endpoints receive deterministic ids marked by `id_source`.
- Flexible voice assistant settings: `AssistantSettings` persisted in
  `<AIOS_DATA_DIR>/voice_assistant.json`, `GET/PUT /api/v1/voice/settings`,
  configurable capture/STT/confirmation/persona/workflow behavior, and
  capability-aware auto-approve without bypassing WASM checks or audit.
- Generation and hard-deny controls: response language, `max_script_chars`,
  `max_capabilities`, deterministic `prefer_offline`, and
  `behavior.denied_capabilities` enforced before confirmation/token issuance
  and revalidated when a pending script is confirmed.
