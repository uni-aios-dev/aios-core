# Дорожная карта разработки AIOS

## Завершённые

- [x] Полноценный браузер с Web3-провайдером и кошельком (28.11.2026) — настоящий
      WebView (`aios-webview`) с JS/CSS/куки, общий EIP-1193 `window.ethereum`
      (`aios-browser/src/provider.js`), локальный secp256k1-кошелёк `aios-web3`,
      подпись EIP-191, разрешения по origin, встроенные EVM-сети, безопасный по
      SSRF JSON-RPC, окна хостового GUI `F7` / `F10` и честный статус в «Пуске» ядра
- [x] Усиление безопасности после аудита (27.11.2026) — централизованный resolver
      секретов (`aios_core::secrets`), PBKDF2-аутентификация моста с блокировками
      и default-deny, ограниченные DTO, SSRF-безопасные запросы браузера,
      изолированные пути блоков, восстановление отравленных блокировок,
      ограниченный учёт неудачных входов, проверка границы URL для прямых
      сетевых клиентов, профиль untrusted-браузера для URL моста, защита
      планировщика от нуля/переполнения, ограничение JS-длины, отравление
      исполнителей кластера и CI-проверка задокументированных `unsafe`-блоков
- [x] Программы рабочего стола ядра (v2.83.0) — App Store (`F4`), Калькулятор,
      просмотр Files, Текстовый редактор и запуск Terminal/Network работают на
      голом железе; каталог `STORE_IDS`, управление мышью/клавиатурой,
      proof-строки и исправление стрелок PS/2/xHCI
- [x] Экономичные ring-3 демо (v2.82.0) — пять демо-задач спят по умолчанию и
      запускаются один раз из `Пуск → Ring-3 демо` либо feature `ring3-demo`;
      A/B спят вместо busy-spin, GUI-клиент 250 мс, рендер 60/30 Гц,
      сэмплированные proof-строки, переменная `AIOS_KERNEL_FEATURES`
- [x] Нативный рабочий стол ядра (`aios-kernel/src/gui.rs`) — единственный GUI,
      запускаемый из `idle_loop()` при загрузке: тёмный фон, нижняя панель с
      `☰ Пуск`, отсортированный «Пуск» с поиском, кнопки открытых окон,
      функции `F1`-`F9` и управление окнами `F10`-`F12`; TUI ядра — резервный экран
- [x] Настройки рабочего стола в нативном ядре (v2.84.0) — окно
      `WinKind::Settings` с семью пресетами обоев и семью пресетами акцента плюс
      переключателями часов в трее / значка сети / каскада окон / 24-часового
      формата; живые цвета
      обоев, заголовков и панели задач; управление мышью и клавиатурой
      (`←/→`, `↑/↓`, `C`/`G`/`W`/`T`); самопроверяемая запись в CMOS
      (`gui_settings.rs`, байты `0x7B..=0x7E`), переживающая перезагрузку на
      реальном железе
- [x] Настенные часы ядра (v2.84.0) — read-only драйвер CMOS RTC (`rtc.rs`) с
      обработкой BCD/бинарного, 12/24-часового режимов и update-in-progress;
      часы на панели задач показывают реальное `HH:MM:SS` (с откатом к uptime), а
      окно Clock — день недели, полную дату, настенное время, uptime и счётчик
      тиков
- [x] Кириллические глифы фреймбуфера и функции работы с Unicode — русские
      «Пуск», панель задач, заголовки и поля ввода; навигация ↑/↓/Enter/Esc/Win
- [x] Политика «один GUI» — хостовые TUI больше не запускают `aios-gui`,
      устаревший лаунчер `aios-webview` помечен как совместимый хелпер
- [x] Рабочие каталоги официального store — объектный/массивный `index.json`,
      вложенные `blocks/<name>/block.wasm`, локализованные описания, псевдонимы
      прав и восполнение хеша/размера
- [x] Блоки с состоянием в консоли — `block run <name> <text...>` через общий
      `BlockExecutor`; калькулятор и сапёр поставляются в `aios-official-store`
- [x] Фаза 1: Каркас рабочего пространства + IPC бинарный протокол
- [x] Фаза 2: Hardware Abstraction Layer с определением и классификацией tiers
- [x] Фаза 3: Block Manager (реестр, загрузчик, маршрутизатор сообщений)
- [x] Фаза 4: Process Manager (планировщик, устойчивость к сбоям, IPC управление)
- [x] Фаза 5: Live-Update Engine (горячая замена, откат, передача состояния)
- [x] Фаза 6: AI Orchestrator (intent engine) + TUI панель управления
- [x] Фаза 7: Интеграционные тесты (10 тестов полного жизненного цикла)
- [x] Документация: архитектура, журнал изменений, баги, TODO, правила агентов
- [x] Фаза 8: AI Watchdog и Engine аварийного восстановления (heartbeat, safe mode shell)
- [x] Фаза 9: Capability-Based Security и sandboxing (токены, контроль доступа, песочница)
- [x] Фаза 10: Persistent System Context Store (телеметрия, воркфлоу, стабильность)
- [x] Фаза 11: Системная интеграция (watchdog↔TUI, context↔scheduler, старение, очередь приоритетов)
- [x] Фаза 12: Docker + CI/CD инфраструктура
- [x] Фаза 13: Persistent DB (redb), CLI Shell, определение хранилища, RT-планировщик, стресс-тесты
- [x] Фаза 14: Мультибинарная совместимость (`aios-exec-compat`) — POSIX/Win32 трансляция, исцеление зависимостей, совместимость песочницы
- [x] Рабочий стол GUI (`aios-gui`) — нативное окно egui/eframe, меню «Пуск», окна функций, панель задач, тёмная тема, навигация клавиатурой
- [x] Меню «Пуск» GUI и общий каталог программ — `src/desktop.rs` (`DesktopApp`, `StartAction`, `StartEntry`, `DesktopState`/`DesktopWindow`) и `src/voice.rs` (`Program`, `ProgramAction`, `PROGRAMS`, `programs()`, `run_program()`); отсортированные пункты с поиском, настоящие действия `Обновить всё` / `Приостановить всё`, 41 проходящий тест
- [x] Сохраняемые настройки рабочего стола (`aios-gui`) — `src/desktop_settings.rs` (`DesktopSettings`, `Wallpaper`, JSON загрузка/сохранение/сессия), окно настроек `src/tabs/settings.rs` (`F11`, `⚙` на панели задач, «Пуск» → `Настройки`); живые обои/акцент/масштаб/трай/значки/окна, явное сохранение и автосохранение при выходе в `<AIOS_DATA_DIR>/desktop_settings.json`
- [x] Документация интерфейса (`docs/INTERFACE.md`) — полное руководство по GUI/TUI, двуязычное
- [x] Реальные ОС-потоки планировщика — `RealThread`, `TerminateFlag`, `SuspendFlag`, кооперативное завершение/приостановка
- [x] BlockExecutor — мост выполнения WASM-блоков между `BlockRegistry` + `WasmSandbox`
- [x] WatchdogRunner — реальный фоновый поток с `AtomicBool` остановки, обнаружение тайм-аутов, сбор действий
- [x] RealTcpBlock — реальные `std::net::TcpListener`/`TcpStream` сокеты с неблокирующим accept
- [x] WasmLiveUpdateEngine — реальное развёртывание/замена/откат WASM-модулей при live-обновлении
- [x] RealUdpBlock — реальный `std::net::UdpSocket` с broadcast, плюс метод `port()`
- [x] Интеграционные тесты: реальный I/O — 55 тестов в 6 файлах (файлы, сеть, WASM, потоки, горячая замена, жизненный цикл)
- [x] Привязка к CPU в планировщике — `SetThreadAffinityMask` (Win) / `sched_setaffinity` (Linux), привязка по ядрам
- [x] Фаза 15: Zero-Copy IPC Ring Buffers — lock-free кольцевой буфер с producer/consumer индексами
- [x] Фаза 16: Hardware-Enforced Memory Protection (MPK / PKS) — Intel MPK, ARM Memory Domains, 27 тестов
- [x] Фаза 17: AI KV-Cache & State Compression — квантизация FP8/INT4, сжатие ZSTD, LRU кэш
- [x] Фаза 18: Atomic Copy-on-Write (CoW) Persistence — SnapshotManager, RecoveryLog, атомарный коммит
- [x] Фаза 19: IOMMU Support for DMA Isolation — управление DMA, таблицы страниц, домены IOMMU, 25 тестов
- [x] Фаза 20: TEE (Trusted Execution Environment) Integration — SGX/TrustZone/SEV, запечатывание, аттестация, анклавы, 28 тестов
- [x] Docker: Multi-stage production сборка — builder + runtime (debian:bookworm-slim), entrypoint aios-tui
- [x] Фаза 21: aios-bridge — HTTP/WS API шлюз + Intent engine (RU/EN) + контроль capabilities
- [x] Фаза 44: TUI ядра из 7 вкладок + `--safe-mode` + GUI AI Studio/Network Settings (v2.8.0)
- [x] Фаза 45: сохранение чата AI Console + шаблоны `/preset` + стриминг (v2.9.0)
- [x] Фаза 46: загрузочный Live USB образ — гибридный BIOS+UEFI ISO с ядром Linux, автозапуском TUI AIOS, установщиком `aios-install`, воспроизводимой сборкой `live/build.sh` (v2.9.5)
- [x] Фаза 47: Виртуальная файловая система (`aios-vfs`) + двухпанельный файловый менеджер (`aios-fm`) со вкладкой Files в TUI и GUI — схемы AIOS:// и HOST://, доступ к хосту через capability-токены, отменяемые асинхронные copy/move/delete с прогрессом, AI-превью файлов (v2.10.0)
- [x] Фаза 48: Многоузловой распределённый кластер (`aios-cluster`) — TCP/in-memory транспорты, обнаружение через heartbeat, размещение по нагрузке/round-robin/tier, удалённые spawn/kill/приоритет, failover-перезапуск, конфигурация из env/JSON (v2.11.0)
- [x] Фаза 49: `aios-init` — статический musl init PID 1 для initramfs: монтирование базовых VFS, `/dev/console`, супервизор блока с перезапусками и сборкой зомби, запасной спасательный шелл, упаковка `build_initramfs.sh` через cpio/gzip, настройка GRUB/Syslinux `init=/init console=tty0` (v2.12.0)
- [x] Фаза 50: `aios-init` передаёт управление реальному ядерному TUI — `build_initramfs.sh` собирает и размещает статический musl `aios` как `/system/aios-core` (загрузка сразу в ядерный TUI, спасательный шелл — запасной вариант), добавлены `--keep-rootfs` и защита очистки rootfs; `live/build.sh` получает опциональный режим `USE_AIOS_INIT=1` с отдельным GRUB-меню (v2.13.0)
- [x] Фаза 51: `aios-init` — `/init` initramfs по умолчанию в Live ISO — `live/build.sh` шаг [4] упаковывает initramfs на базе `aios-init` по умолчанию (`aios-init` как `/init`, `aios` как `/system/aios-core`, busybox только как спасательный шелл), шаг [5] записывает GRUB-меню `init=/init console=tty0`; прежний путь busybox `switch_root` сохранён за `USE_BUSYBOX_INIT=1`, переключатель `USE_AIOS_INIT=1` удалён (v2.14.0)
- [x] Фаза 52: Управление кластером из Shell ядерного TUI — команды `cluster status/nodes/spawn/kill/migrate` управляют `DistributedScheduler` на реальных потоках `SchedulerProcessExecutor`; `OrchestratorState` удерживает handle планировщика; миграция процессов между узлами (спавн-затем-убийство) (v2.18.0–v2.19.0)
- [x] Фаза 53: Миграция процессов с переносом состояния — `ProcessExecutor::extract_state`/`restore_state`, `Spawn` несёт снимок состояния по сети (`GetState`/`GetStateReply`), `migrate` восстанавливает его на узле назначения до убийства исходника (v2.20.0)
- [x] Фаза 54: Репликация контрольных точек — воркеры рассылают снимок состояния каждого процесса всем пирам каждый heartbeat; `tick()` восстанавливает самую свежую реплицированную контрольную точку при потере узла-хоста и вычищает устаревшие снимки по `checkpoint_ttl` (builder + `AIOS_CLUSTER_CHECKPOINT_TTL_MS`, по умолчанию 15 с) (v2.21.0)
- [x] Полный аудит проекта + схема программы и карта функций — прогон build/clippy/fmt/test (1338 тестов зелёные), исправлен «мигающий» порог RT-стресс-теста (двойной debug/release), новые `docs/AUDIT.ru.md` + `docs/SCHEME.ru.md` с картами функций по крейтам, двуязычно (v2.28.1)
- [x] Phase 55 / `aios-sys-control` — системная управляющая плоскость: `NetManager` (имитируемый/host Wi-Fi через netsh, DHCP craft/parse, сохранение lease), `LayoutManager` (EN/RU-хоткеи ввода с переопределениями по окнам), `PowerManager` + термал-гувернёр 80/70 °C с уходом LLM в облако, `KeyringVault` (AES-256-GCM redb, привязка к TEE); sys-строка статуса в TUI + хоткей `l`, сегменты в top-bar GUI, bridge REST `/api/v1/sys/{status,wifi/scan,wifi/connect,layout}`; 47 юнит + 32 интеграционных теста (v2.29.0)
- [x] Веб-аутентификация для `aios-studio` + ужесточение CORS — локальные аккаунты (`AIOS_DATA_DIR/users.json`), солёные + key-stretched (SHA-256 × 10 000) пароли, самоподписанные HMAC-SHA256 сессионные токены (TTL 12 ч), middleware `require_auth` для `/api/v1/*`, UI входа/создания аккаунта, `apiFetch` + `localStorage`-токен, user badge / sign-out в сайдбаре (v2.30.0; сборка Rust на этом хосте пока НЕ проверена)
- [x] `scripts/build-live-iso.sh` — Linux/macOS Docker/podman обёртка сборки ISO (v2.31.4); переключатель offline в `live/build.sh` через `CARGO_NET_OFFLINE`
- [x] Phase 56: Bare-metal этап 1 — загрузка через Limine + GOP (`limine` 0.6.5). `aios-kernel` теперь ELF по протоколу Limine, грузится с гибридного BIOS+UEFI ISO; нативная framebuffer-консоль (`framebuffer.rs`/`console.rs`, вендоренный шрифт 8x8) заменила удалённый VGA-драйвер; карта памяти + HHDM берутся из Limine; `aios-kernel-run` собирает ISO (`xorriso` + `limine bios-install`) и грузит его в QEMU под OVMF/GOP или legacy BIOS (v2.34.0)
- [x] **Bare-metal ядро загружается с USB-флешки (v2.38.0)**: isohybrid ISO копируется байт-в-байт в `aios-kernel-usb.img`; тот же образ загружается на legacy BIOS (MBR Limine → `limine-bios.sys`) и UEFI (ESP → `BOOTX64.EFI`). `aios-kernel-run` производит USB-образ и поддерживает `AIOS_QEMU_USB=1` для полного smoke-теста загрузки с флешки. `scripts\flash-usb.ps1` записывает образ на флешку с проверкой SHA-256 и сигнатуры MBR.
- [x] **Сетевой стек bare-metal ядра (v2.38.34)**: окно Network в GUI (глобус-трие / иконка `Net` → кнопки режимов DHCP+Static, пять полей адреса с Apply/Test и Wi-Fi-группа ssid/pass + Scan/Connect/Disc), драйверы NIC e1000 + rtl8139 на общей state-машине DHCP/ARP/ICMP/DNS/`state` (аплинк переключается на ассоциацию Wi-Fi, когда проводного NIC нет), полный софт-стек Wi-Fi (станция + AP) на явно помеченном тест-радио — сканирование проб, открытая и WPA2-PSK-ассоциация с настоящим 4-way handshake (PBKDF2-SHA1 PMK, PRF-512 PTK, обёртка GTK по RFC 3394, EAPOL MIC, AES-CCM для данных) и AP-LAN `10.0.9.0/24`, отвечающий на DHCP/ARP/ICMP/DNS, так что `state internet` — настоящая проба, — плюс персистентность сетевых настроек в CMOS (`config loaded from cmos`). Попутно исправлено (всё в BUGS v2.38.34): panic среза RA у e1000, AES decrypt/обёртка RFC 3394, удвоенные заголовки ICMP/DNS, промах скана из-за сдвига IE beacon на 2, отбрасывание wildcard-проб, смещение IE ассоциации (`connect timeout`), panic переполнения PRF-512 на M1, инвертированный гейт ответов DHCP-сервера (принимал только OFFER/ACK) и гонка shift в опрошенном PS/2, из-за которой каждая заглавная печаталась строчной. Проверено на релизном ISO: QEMU-смоуки A 7/7, B 10/10, C 12/12; гейты ядра и workspace зелёные (94 сьюта).
- [x] **Окно «Диспетчер задач» + фикс прыжка указателя (v2.38.35)**: на рабочий стол добавлен «Диспетчер задач» в духе Windows — иконка `Tasks` → `WinKind::Tasks` (440×248) с шапкой `Task`/`Status`, по одной строке на каждое открытое окно в ранговом порядке панели задач (`Running`/`Background`/`Minimized`), выбор кликом по строке (`[gui] tasks select <label>`, ключуется `WinKind` в `TASK_SEL`, так что переживает сдвиги слотов), `End Task` через `close_window` (действует модальный гейт заметки) и `Switch To`/`Enter` через `focus_window`, оба с доказательствами `no selection`/`<label> gone` для устаревшего выбора; `spawn()` теперь логирует `[gui] open <label>` для каждого окна. Попутно исправлено (BUGS v2.38.35): телепорт курсора на панель задач — `ps2::decode_packet` теперь отбрасывает целиком пакеты с переполнением i8042 (`b0 & 0xC0 != 0`), оба драйвера мыши клампят одно применение до `MOUSE_MAX_STEP = 256` px на ось с парковкой остатка в аккумуляторе (`ps2::drain_axis`, closure в `xhci::take_mouse_delta`), обе полосы idle-цикла сливаются каждую итерацию (carry-over больше не ждёт свежего отчёта), а счётчик последовательности — только edge смены кнопки. Проверено на релизном ISO: QEMU-смоуки A 7/7 ×2, B 10/10, C 12/12, D pass, новый E 12/12, PANIC 0; гейты ядра и workspace зелёные (задокументированный флейк `cow_live_update` проходит в изоляции).
- [x] **Честный Wi-Fi + FIFO клавиатуры + фикс пропущенных кликов (v2.38.36)**: ядро теперь правдиво сообщает о радио — `wifi::init(&pci_devices)` детектит контроллер через `pci::is_wifi` (PCI класс `02`/под `80`) и логирует `[wifi] card: <bdf>` / `card: none`; радио по умолчанию — **real** (`radio: real (test radio off, shell: wifi sim)`), реальный скан без карты отказывается (`[wifi] scan: no wifi card`, статус окна `no card`), пустой результат рисует подсказку `no networks found`, а симулированное 3-AP тест-радио включается только новыми командами шелла `wifi` / `wifi sim` / `wifi real` (лог `test radio enabled (sim, 3 APs)` / `test radio disabled`); проводные аплинки также пропускают класс 02:80, чтобы `has_nic` не маскировал карту. Укрепление ввода: байты клавиатуры теперь встают в 256-слотовый lock-free FIFO (`interrupts::key_push`/`key_pop`, вектор IRQ1 33 + `ps2::feed_key`) с слива до мышиной полосы — простой idle-цикла на 1–2 с больше не затирает непрочитанные скан-коды, — а на edge PS/2-кнопки цикл сбрасывает до 64 ожидающих шагов `drain_axis` до вызова `on_mouse`, так что press диспатчится по устоявшемуся курсору, а не посреди бэклога (корневая причина пропущенных кликов в смоуке B). Харнесс получил `Type-Keys -Gui` / `Send-Bs -Gui` с посимвольным подтверждением по serial (`[gui] type '<c>' focus=N …`, `[gui] backspace focus=N len=N`), чтобы клик не мог обогнать необработанные клавиши; шелл эхоит `[serial] [shell] > <line>`. Проверено на релизном ISO: QEMU-смоуки A 7/7, B 14/14, C 14/14, D pass, E 13/13, новый F 11/11, PANIC 0; гейты ядра зелёные (fmt/clippy/build).
- [x] **Отказоустойчивость и восстановление — изоляция задач + интерактивный crash-диалог (v2.45.0)**: вместо глобальной остановки фолтнувшая задача замораживается, снимается снапшот (только метаданные) и пользователю предъявляется решение `Rollback / Terminate / Resume`. Host-сторона: `aios-core::fault` (`FaultKind`/`RecoveryAction`/`FaultInfo`) + IPC-полезные нагрузки `FaultReport`/`RecoveryDecision`; `aios-process-mgr` оборачивает потоки-задачи в `run_isolated` (`catch_unwind` + тихий panic-хук) и добавляет очередь сбоев `Scheduler`, `task_snapshot` и `resolve_fault`; `aios-gui` получает модал `CrashDialogState`. Сторона ядра: `aios-kernel/src/fault.rs` перехватывает пользовательские `#DE`/`#UD`/`#GP`/`#PF`, замораживает задачу (`sched::freeze_task`, `sleep_until = u64::MAX`) и рисует в GUI рабочий стол-оверлей `Task Error` (`gui::poll_crash`). Фолты ring 0 по-прежнему останавливают систему (см. BUGS OPEN v2.45.0). Зелёные тесты: `aios-core` 34 / `aios-process-mgr` 86 / `aios-gui` 22; ядро собирается и линтуется чисто.
- [x] **Укрепление ядерного восстановления (v2.45.1)**: `TaskSnapshot` получил требуемый спецефикацией `state_hash` (FNV-1a набора регистров, повторно проверяется Rollback'ом → serial-строка `state verified|mismatch`); пер-задачный бюджет сбоев (`MAX_FAULTS_PER_TASK = 3`) запирает crash-диалог на только-Terminate при исчерпании (приглушённые пластины Rollback/Resume, блокируемые `R`/`S`/`Enter`, сброс `counters()[pid]` на terminate), поэтому дефективная задача не может зациклить диалог; каждое решение уходит в ограниченное кольцо `FAULT_HISTORY_LEN = 8` с агрегатами `fault_total()` / `resolution_count()` в строке `[fault] totals faults=N resume=N terminate=N rollback=N`. Диалог показывает `(crash #N/3)` и хэш состояния. Ядро собирается и линтуется чисто; новые `#[cfg(test)]`-кейсы покрывают стабильность/чувствительность хэша, принудительный terminate по бюджету, заворот истории и счётчики решений.
- [x] **Shell-команда `faults` (v2.45.2)**: шелл ядра `/init` получил `faults` — выводит агрегаты восстановления (`total`/`resume`/`terminate`/`rollback`), затем по строке на запись кольца истории (`pid N <kind> (crash #k) rip=… hash=…`, от старой к новой) через новый публичный `fault::history_records()`, плюс маркер `(dialog pending …)`, пока задача ждёт решения. `HISTORY_ITEMS` (ограничен `FAULT_HISTORY_LEN`) отслеживает заполненные слоты, чтобы обход не спотыкался о `None`-дыры; тест кольца теперь проверяет и порядок «от старых к новым».
- [x] **Сторожевой таймер зависаний ядра (v2.45.3)**: пункт спецификации «hang detection». Обновление outgoing-контекста в `schedule()` ведёт пер-слотовые `STALL_SINCE`/`STALL_RIP`; ring-3 задача, чей сохранённый `rip` не менялся `HANG_WATCHDOG_TICKS` (10 с) при отсутствии ожидающего решения, передаётся в новый `fault::record_hang`, который публикует `FaultCode::Hang` и замораживает её — crash-диалог озаглавливает это `Task Hung` (`pid N hung: hang (crash #k/3)`), запись попадает в кольцо истории (её показывает `faults`) и списывает тот же бюджет сбоев. Учёт сбрасывается на spawn/remove/rollback/resume. `intercept`/`record_hang` используют общий хелпер `publish`. Ядро собирается и линтуется чисто; новый тест `hang_record_publishes_and_resolves` + тест имени `Hang`. Известное эвристическое ограничение зафиксировано в BUGS (v2.45.3).
- [x] **Системная очередь фолтов (v2.45.4)**: пункт спецификации «fault queue / system queue» и исправление BUGS OPEN v2.45.0 #3 (однослотовость). `Option<FaultRecord>` стал ограниченным FIFO (`FAULT_QUEUE_LEN = MAX_TASKS`, `QUEUE_HEAD`/`QUEUE_LEN`); `publish` ставит в очередь, `peek()` возвращает начало, `resolve()` выталкивает его, и следующая запись становится текущей без закрытия диалога (обработчики GUI вызывают `dirty_all()`; serial `[fault] queue: pid N <kind> next (K queued)`). Новые `queued()`/`pending_records()`; команда `faults` сообщает `queued=N` + строки `queued:`, а диалог добавляет `(+N more queued)`. Сторож зависаний теперь встаёт в очередь за существующим фолтом, а не подавляется. Ядро собирается и линтуется чисто; новый тест `queue_preserves_order_and_drains`; существующие тесты переведены на очередь.

- [x] **Восстановление по полному CPU-фрейму (v2.46.0)**: закрывает два оставшихся пробела отказоустойчивости. `TaskSnapshot` теперь хранит **весь сохранённый CPU-фрейм** (16 GPR + `rip`/`cs`/`rsp`/`rflags`/`ss`) через `TaskSnapshot::capture`, запечатанный FNV-1a `hash_of()`/`verify()`; `sched::restore_task` записывает обратно все регистры, поэтому **Rollback** возобновляет точное CPU-состояние на момент сбоя. **Resume** охраняется шлюзом `sched::task_snapshot(pid)` — живой фрейм, чей запечатанный хэш больше не совпадает со снапшотом в очереди, принудительно Terminate вместо возобновления. **Сторож зависаний** стал учитывать прогресс: срабатывает только когда ring-3 задача за 10 с **ни** меняла `rip`, **ни** делала syscall (`sched::LAST_ACTIVITY`, обновляется каждым `int 0x80` через `note_activity`), что закрывает OPEN-баг v2.45.3; новый syscall `SYS_PING` (7) — кооперативный heartbeat для долгих вычислительных циклов. Ограниченное **кольцо событий фолтов ядра** (`FAULT_EVENT_LEN = 16`) вычерпывается `SYS_FAULT_POLL` (8) — freestanding-двойник host-IPC `FaultReport` — а shell-команда `faults` сообщает `events=N`. Ядро собирается и линтуется чисто; новые тесты `capture_seals_frame`, `fault_events_are_drained_oldest_first`, переработанный `state_hash_is_stable_and_sensitive`. Оставшиеся ограничения зафиксированы в BUGS OPEN v2.45.0 (нет образа памяти; фолты ring 0 по-прежнему останавливают систему).

- [x] **Гибридная поблочная загрузка — фабрика базового набора + дисковые блоки, выбираемые установщиком (v2.57.0)**: `aios-block-mgr::factory` (`BlockFactory`/`BlockFactoryRegistry`, отклонение дубликатов имён) + `aios/src/blocks.rs` (`base_factories`, `register_base_blocks`, `load_disk_blocks`, `looks_like_wasm`). Загрузка подключает вкомпилированный базовый набор (hal, browser, net_settings как настоящие `StatefulBlock`) через фабрику в `MessageRouter` и исполняет дисковые `.wasm`-блоки блок за блоком через `BlockExecutor` (`init`/`start`); не-wasm `.bin` payload только регистрируются. `OrchestratorState` хранит `base_blocks`, `disk_blocks` и `executor` (удерживается живым, чтобы дисковые блоки оставались резидентными). Выбор блоков установщиком: `live/blocks.conf` (набор по умолчанию), каталог `live/blocks/`, `aios-install` копирует выбранный набор в `/blocks` цели и записывает `/etc/aios/blocks.conf`, `live/build.sh` кладёт каталог в `/usr/share/aios/blocks`. Вкладка Blocks в TUI печатает сводку загрузчика `base/disk/failed/live`. (aios-block-mgr 82 теста, вкл. +5 фабрики; aios 19 тестов, вкл. +5 загрузчика.)

- [x] **Маршрутизация wasm-блоков по IPC — ABI `handle_message` (v2.58.0)**: `BlockExecutor::dispatch_wasm_packet` / `dispatch_wasm` доставляют bincode-`IpcPacket` исполненному дисковому блоку и декодируют упакованный ответ `(resp_ptr << 32) | resp_len` (`len == 0` → нет ответа). У `WasmBlock` появились `has_func`/`memory_size`/`grow_memory`/`write_linear_memory`/`read_linear_memory`, а запросы размещаются через необязательный экспорт гостя `aios_alloc` либо в выращенной хостом `StoreState::ipc_scratch`, не пересекающейся с данными блока. `load_disk_blocks` регистрирует обработчик `MessageRouter` для каждого блока с экспортом `handle_message` (`DiskBlockInfo.routed`); `OrchestratorState.executor` теперь `Arc<Mutex<BlockExecutor>>`. Закрывает BUGS OPEN v2.57.0 #1. (aios-wasm +4 теста, aios +1.)
- [x] **Паритет GUI: сводка загрузчика в вкладке Blocks (v2.59.0)**: `GuiRuntime::loader_report()` фиксирует base/disk/failed при старте; вкладка Blocks выводит `base [...] | disk [...] | failed N | live M` как в TUI.
- [x] **Feature-флаги базового набора (v2.59.1)**: `base-*` (`base-hal/browser/net-settings/all`, по умолчанию `base-all`); фабрики базовых блоков зависят от флагов; скрипты сборки добавляют `--features base-all` при `--no-default-features`.
- [x] **Формализация `.bin`-пэйлоадов (v2.59.1)**: не-WASM `.bin`/placeholder регистрируются только (не исполняются); добавлен `DiskBlockReport::registered_only_count()`; уточнены логи.

## Единая текстовая консоль (`aios-console`) — В РАЗРАБОТКЕ

- [x] Ядро крейта `aios-console`: реестр, парсер, проверка прав, контракт вывода,
  трейт бэкенда, генерируемый `help`, закоментированные отложенные команды,
  18 контрактных тестов. Конфликтующие имена разведены в разные канонические команды.
- [x] Хостовый бэкенд: `HostBackend` в `aios-console/src/host.rs` делегирует
  команды процессов, блоков, сети, store и VFS настоящим библиотечным крейтам,
  разделяет дескрипторы планировщика и реестра блоков с оркестратором, хранит
  историю/лог/счётчик рестартов сессии и возвращает `unavailable` для
  нереализованных подкоманд. 14 интеграционных тестов покрывают жизненный цикл
  и коды ошибок.
- [x] Подключить `HostBackend` к шеллу `aios`: `console <команда> [аргументы]`
  направляется в `TuiApp.console`, созданный из дескрипторов `BridgeContext`;
  `BridgeContext.registry` теперь `Arc<Mutex<BlockRegistry>>`. Старые команды
  остаются основными до проверки паритета.
- [x] Ядерный бэкенд: `aios-kernel/src/console_backend.rs` адаптирует
  `run_command`, `cmd_udp`, `cmd_http`, `cmd_socktest`, Wi-Fi и fault API как
  зависимость без `std`; доступен как `console <...>` в ядерном шелле через общий
  префикс без учёта регистра. `tabs`/`gui`/`tui` остаются отложенными, а голое
  `info` — неоднозначным. Проверено для `x86_64-unknown-none` (release, limine).
  Остальные ядерные команды возвращают `unavailable`, пока не появятся реальные
  адаптеры.
- [x] Вынести общую точку входа `console_prefix` в
  `aios-console/src/frontend.rs` для всех четырёх текстовых фронтендов; три
  юнит-теста ядра консоли и один тест `aios` фиксируют регистронезависимость,
  сохранение регистра аргументов и справку для голого ввода.
- [x] Адаптер `source <file>` в `HostBackend`: выполняет UTF-8-сценарий через общий
  диспетчер, пропускает комментарии, сообщает первый ненулевой код, передаёт
  действия `clear`/`exit` и ограничивает вложенность 8 уровнями (5 интеграционных
  тестов). Токенизатор теперь экранирует только значимые для разбора символы,
  сохраняя разделители Windows-путей в аргументах.
- [x] Адаптеры `metrics` и `health` в `HostBackend`: один снимок реального состояния
  питает обычный, `--json` и `--prometheus` вывод `metrics`, а также статус
  `HEALTHY`/`DEGRADED`/`UNHEALTHY` с причиной по каждой проблеме (6 интеграционных
  тестов).
- [x] Адаптер `telemetry` в `HostBackend` на базе настоящего `TelemetryStore` из
  `aios-context`: `record` с необязательными RAM/block/process-метаданными,
  а также `query`, `latest`, `avg`, `peak` и `clear` (6 интеграционных тестов).
- [x] Адаптер `ipc` в `HostBackend` поверх общей шины `IpcBus` из bridge: `stats`,
  `send`, `peek`, `reroute`, `flush`, `freeze` и `unfreeze`; `BridgeContext`
  предоставляет `ipc_bus` как `Arc<Mutex<IpcBus>>` (6 интеграционных тестов).
- [x] Адаптеры `sys`/`hw` в `HostBackend` на реальных профилях `aios-hal`:
  `sys info`, `sys tier`, `hw detect`, `hw rescan` и `hw profile [name]`;
  подставляемый профиль делает тесты независимыми от оборудования
  (6 интеграционных тестов).
- [x] Адаптер `hw fingerprints` в `HostBackend` на базе
  `aios_autohal::extract_fingerprints`: выводит ключи USB/PCI/NVMe и id
  драйверов для активного профиля (1 интеграционный тест).
- [x] Добавить тесты паритета перед заменой старых диспетчеров:
  `aios-console/tests/legacy_parity.rs` закрепляет словарь и канонические,
  неоднозначные или отложенные результаты для `aios-tui`, `aios`, TUI ядра,
  `SafeModeShell` и `aios-shell`; чистые точки входа сравниваются в юнит-тестах
  `aios-watchdog`, `aios-tui` и `aios-shell`. Добавлены алиасы `processes`,
  `ver`, `cls` и работающие без аргументов `log`/`wifi`, чтобы старые написания
  разрешались, не перехватывая настоящие подкоманды.
- [x] Закрепить целевой вывод для последнего старого диспетчера `SafeModeShell`
  в `aios-watchdog/src/safe_mode.rs`: для каждой ветки дословно проверяются флаг
  `success` и строка `output`, включая формулировки ошибок и старую раскладку
  колонок. Отдельный TUI теперь разделяет свои дескрипторы состояния с консолью,
  а команды без префикса `ps`/`processes`/`list`, `blocks`/`ls`, `status`/`info`,
  `exit`/`quit`/`q`, `help`/`?`, `logs`/`log`, `kill`, `spawn`, `load`, `unload`,
  `restart` и `recover` используют хостовые адаптеры (`aios-console/src/legacy.rs`)
  с побайтовым совпадением вывода с `SafeModeShell`; откат на неизвестную команду
  тоже использует адаптер, поэтому ни одна команда без префикса не выполняет
  `SafeModeShell`. Каноническое `console info` остаётся неоднозначным.
- [x] Добавлен первый адаптер точного вывода (`aios-console/src/legacy.rs` и
  `HostBackend::process_list_legacy_text`); команды без префикса
  `ps`/`processes`/`list` в `aios-tui` идут через него. Юнит-тесты ядра фиксируют
  преобразование канонической формы в старую, а два теста бинарика сравнивают
  строки с `SafeModeShell` для заполненного и пустого списка процессов.
  EN/RU документация синхронизирована.
- [x] Добавлен адаптер точного вывода списка блоков
  (`HostBackend::block_list_legacy_text` и `legacy::block_list_text`); команды без
  префикса `blocks`/`ls` в `aios-tui` идут через него. Юнит-тесты ядра фиксируют
  преобразование канонической раскладки в старую, а два теста бинарика сравнивают
  заполненный и пустой списки блоков с `SafeModeShell`. EN/RU документация
  синхронизирована.
- [x] Добавлен адаптер точного вывода статуса
  (`HostBackend::status_legacy_text` и `legacy::status_text`); команды без
  префикса `status`/`info` в `aios-tui` идут через него. Число крашей берётся из
  общего планировщика, так как канонический статус его не содержит; юнит-тесты
  ядра и два теста бинарика сравнивают вывод с `SafeModeShell` для пустой и
  заполненной системы. EN/RU документация синхронизирована.
- [x] Добавлен адаптер точного вывода выхода (`HostBackend::exit_legacy_text` и
  `legacy::exit_text`); команды без префикса `exit`/`quit`/`q` в `aios-tui` идут
  через него. Он преобразует канонический `OutputControl::Exit` в старую строку,
  сохраняя флаг завершения команд без префикса, поэтому только `console exit`
  разрывает event loop. Юнит-тесты ядра и тест бинарика сравнивают все три
  написания с `SafeModeShell`. EN/RU документация синхронизирована.
- [x] Добавлен адаптер точного вывода справки (`HostBackend::legacy_help_text` и
  `legacy::help_text`); команды без префикса `help`/`?` в `aios-tui` идут через
  него. Адаптер отображает генерируемую общую справку в старой формулировке и
  оставляет `TUI_HELP_EXTRAS` отдельным блоком фронтенда; справка по теме, не
  совпадающая с канонической формой, откатывается на старый диспетчер. Юнит-тесты
  ядра и тест бинарика сравнивают оба написания побайтово с `SafeModeShell`.
  EN/RU документация синхронизирована.
- [x] Добавлен адаптер точного вывода журнала (`HostBackend::legacy_log_text` и
  `legacy::log_text`); команды без префикса `logs`/`log` в `aios-tui` идут через
  него. `SafeModeShell::with_event_log` и `HostBackend::set_event_log` разделяют
  `Arc<Mutex<Vec<String>>>` событий, поэтому оба пути видят одни и те же события
  безопасного режима без зависимости console→watchdog. Юнит-тесты ядра и тест
  бинарика сравнивают оба написания с `SafeModeShell` для пустого и заполненного
  журнала. EN/RU документация синхронизирована.
- [x] Добавлены адаптеры точного вывода мутаций (`HostBackend::legacy_kill`,
  `legacy_spawn`, `legacy_load`, `legacy_unload` и `legacy.rs::LegacyMutation`);
  команды без префикса `kill`, `spawn`, `load` и `unload` в `aios-tui` идут через
  них. Каждый адаптер разбирает команду точно так же, как `SafeModeShell`,
  выполняет реальную операцию планировщика или реестра через общие дескрипторы,
  сохраняет точный старый текст успеха и формулировку `Failed: <error>`, а при
  успехе добавляет legacy-событие в общий журнал. Юнит-тесты ядра и тест бинарика
  сравнивают все четыре команды побайтово с `SafeModeShell`, включая побочные
  эффекты и общие записи журнала, для успеха и неудачи. EN/RU документация
  синхронизирована.
- [x] Добавлен адаптер точного вывода перезапуска (`HostBackend::legacy_restart` и
  `legacy.rs::restart_success` / `restart_limit_reached`); команды без префикса
  `restart`/`recover` в `aios-tui` идут через него. Он использует
  `HostBackend::restarts` и `config.max_restarts` вместо `WatchdogControl::reset`,
  записывает legacy-событие при успехе и сохраняет точную ошибку лимита без
  префикса `Failed:`. Юнит-тесты ядра и тест бинарика сравнивают четыре
  последовательных вызова (включая смешанный регистр и ошибку лимита) побайтово с
  `SafeModeShell::new(3)`. EN/RU документация синхронизирована.
- [x] Последний откат `SafeModeShell` на неизвестную команду в `aios-tui`
  заменён на `legacy.rs::unknown_text`. Он формирует точную старую строку из
  дословного ввода, включая регистр и пробелы, поэтому неизвестные команды без
  префикса больше не выполняют старый шелл. Юнит-тесты ядра и тест бинарика
  закрепляют побайтовое совпадение с `SafeModeShell`. EN/RU документация
  синхронизирована.
- [x] Вторая партия хостовых адаптеров в `HostBackend` на реальных библиотечных
  крейтах: `sleep`, `alias`/`unalias`, `fault resolve`,
  `sched mode|quantum|aging|rt-deadline|rt-clear`,
  `net validate|config|status|apply|lease`, `store trust|verify`, `vfs readat`,
  `caps list|issue|revoke|check`, `sandbox start|stop|log|mem`,
  `hw-protect status|mpk|tee|iommu|clear`, `wasm compile|call|mem|grow`,
  `wasi policy`, `exec detect|caps|<program>`, `deps scan|heal`,
  `compat list|kill`, `context stats|export|compact|persist`,
  `workflow list|priority`, `stability list|best|worst`, `trace list`,
  `crash report`, `driver list|failures|remove|rollback|install|provision`,
  `hotplug start|events|drain`, `wifi status|scan|connect|disconnect|sim|real`
  и `hub status|scan|wifi|layout`. Добавлен `execute_line()` для раскрытия
  алиасов и span'ов `TraceContext`, а также
  `HostBackendConfig.context_db_path` для redb (9 интеграционных тестов на
  временных путях и подставленных mock-профилях).
- [x] Реализовать `block swap|rollback` и `update history|pending|recover` на
  реальном журнале `PersistedLiveUpdateEngine`, записях отката и восстановлении
  после краша (вывод сообщает о записи swap и отката, а не о замене кода).
- [x] Разрешить адаптеры с циклическими зависимостями вне `aios-console` через
  точки внедрения `control.rs` и реальные адаптеры `aios`:
  `wd start|stop|force-safe-mode|escalate`, `bridge status|start|stop`,
  `auth register|login|me`. `bridge stop` использует `start_server_with_shutdown`.
- [x] Зафиксировать точный блокер для шести команд `ERR unavailable` на хосте
  в `aios-console/src/unavailable.rs` и EN/RU документации. Исследование
  подтвердило, что это не недостающие адаптеры: `jobs|fg|bg` требуют принадлежащую
  фронтенду таблицу заданий с OS-группами процессов, сигналами и foreground TTY;
  `acl` требовал API ACL для путей (существующие
  гранты `AclContext` глобальны, а токены `caps` привязаны к блоку); `ping` —
  ICMP с привилегиями raw-сокета; `state` — живые дескрипторы `StatefulBlock` в
  `BlockRegistry`; `fm` — живой `FileManager` в хосте. Имитация невозможна.
  `net recheck` больше не недоступен: ядро вызывает `crate::net::recheck()`, а
  хост — `NetManager::recheck()` для нового сетевого обмена. `fm` реален через
  внедрённый адаптер `FileManagerControl`, `jobs|fg|bg` реальны через
  внедрённый в `aios-shell` адаптер `JobControl`, `state` реален поверх живой
  линейной памяти исполнителя WASM, а `acl`/`ping` теперь реальны поверх
  `PathAcl` и `aios-net::icmp` (см. ниже).
- [x] Добавить точку входа `console <команда> [аргументы]` в отдельный
  `aios-shell`: `main` владеет одним `HostBackend`, `console_prefix` распознаёт
  префикс без учёта регистра до раскрытия алиасов, а один `console` выводит
  генерируемую справку. `OutputControl::Clear` очищает терминал, `Exit(code)`
  завершает процесс. Все остальные строки идут по POSIX-пути шелла; два
  юнит-теста покрывают распознавание префикса и маршрутизацию в бэкенд.
- [x] Добавить такую же точку входа `console <команда> [аргументы]` в отдельный
  бинарик `aios-tui`: один `HostBackend` в `main`, префикс без учёта регистра до
  TUI-дополнений и отката на `SafeModeShell`, `Clear` очищает буфер шелла, а
  `Exit` корректно завершает event loop. Три юнит-теста покрывают разбор
  префикса, маршрутизацию и действия.
- [x] Разделять `Scheduler` и `BlockRegistry` отдельного `aios-tui` с
  `HostBackend::from_handles` как `Arc<Mutex<...>>`; `console ps` и
  `console block list` теперь видят то же состояние, что `SafeModeShell` и
  дашборд. Один юнит-тест бинарика наполняет общие процессы/блоки и проверяет оба
  консольных вида и старый список процессов; вывод команд без префикса не изменился.
- [x] Добавить реальный адаптер `WatchdogControl::reset` поверх общего `Watchdog`;
  `wd reset` теперь вызывает его до увеличения ограниченного счётчика перезапусков
  и возвращает `unavailable` без адаптера. Тесты покрывают сброс с раннером и без
  него, вызов адаптера и лимит перезапусков.
- [x] Перенести первые команды без префикса в шелле `aios`: голые `clear`/`cls`
  теперь идут через `console_execute`/`HostBackend`, не выводят строк и дают только
  `OutputControl::Clear`. Шесть новых тестов `aios` фиксируют старый вывод для
  `help`/`?`, неизвестной команды, usage и пустого `ps`, а расширенные проверки
  `aios-console/tests/host_backend.rs` — канонический вывод `help`, `clear` и
  usage-ошибок. Остальные команды без префикса сохраняют старый диспетчер до
  доказательства паритета вывода.
- [x] Расширить миграцию шелла `aios` адаптерами точного вывода для `help`/`?`,
  `ps`, `blocks`, корректного `kill`, `logs`, `status`, usage-строк
  `kill`/`spawn`/`store`/`net` и отката на неизвестную команду. Восемь бинарных
  тестов паритета сравнивают путь адаптера с `shell_execute_legacy` побайтово;
  форматтеры текста `aios` находятся в `legacy.rs`, адаптеры данных — в
  `HostBackend`.
- [x] Расширить адаптеры шелла `aios` командами без префикса `restart`,
  `store list` и usage-строками при отсутствии аргументов
  `store search`/`store install`. В `legacy.rs` добавлены `aios_restart_text` и
  `aios_restart_log`; в `HostBackend` — `aios_store_list_text` над теми же
  установленными блоками, что и каноническое `store list`. Проходят одиннадцать
  бинарных тестов паритета и один тест строки журнала restart.
- [x] Перенести команды без префикса `cluster` шелла `aios` в хостовый адаптер
  `legacy_host.rs::aios_cluster_text`, работающий с общим `DistributedScheduler`.
  Два бинарных теста паритета покрывают отключённую кластеризацию и живой
  планировщик; зависимость `aios-cluster` за признаком `std` сохраняет сборку ядра
  `no_std`.
- [x] Перенести команду `spawn <path>` без префикса в шелле `aios` в
  `HostBackend::aios_spawn_path`, сохранив общий реестр блоков и точные
  legacy-строки журнала без вывода в шелл. Один бинарный тест сравнивает оба пути.
- [x] Перенести последние команды `aios` без префикса (`store search`/`store install`
  с аргументами и `net get`/`net set`) на форматтеры консоли, сохранив асинхронный
  переход и роутер во фронтенде. Шестнадцать бинарных тестов паритета покрывают весь
  шелл без префикса.
- [x] Перенести команды ядерного TUI без префикса (`help`, `ver`, `info`, `faults`,
  `wifi` с `sim`/`real`, `echo`, `clear` и откат на неизвестную команду) на
  форматтеры без `std` в `aios-console/src/legacy.rs` и адаптер
  `aios-kernel/src/tui.rs::execute_kernel_adapter`. Тесты паритета сравнивают оба
  пути побайтово с `run_command_legacy`; `KernelFaultStats` объединяет счётчики
  ошибок без подавления clippy. `tabs`, `gui`, `tui`, `udp`, `http` и `socktest`
  остаются на старом пути. EN/RU документация синхронизирована.
- [x] Перенести `store sign` и `store publish` в единый `aios-console`: реальная
  подпись Ed25519, полезная нагрузка SHA-256/base64, очистка путей sidecar и
  вызов `POST /api/v1/store/publish` моста. Команды снова зарегистрированы как
  подкоманды, покрыты тестами с локальным HTTP-сервером и контрактными тестами;
  EN/RU документация синхронизирована.
- [x] Подключить настоящий `net::recheck()` из ядра к `KernelBackend` как
  `console net recheck`: он сбрасывает кэшированный вердикт доступности и
  перезапускает цепочку ARP -> ICMP -> DNS, если адрес привязан, затем печатает
  `network recheck requested` из нового форматтера без `std`. Хостовая команда
  остаётся честно `unavailable`, потому что `NetManager` возвращает только кэш.
  EN/RU документация синхронизирована.
- [x] Включить `console fm jobs`/`console fm cancel <id>` на хосте через новый
  адаптер `FileManagerControl` в `aios-console/src/control.rs`.
  `aios-fm/src/console_control.rs` оборачивает живой `FileManager`: он отображает
  реальный снимок заданий в текст консоли и вызывает `Progress::cancel()` для
  выбранного задания, сообщая о неизвестных id как об ошибке бэкенда. Добавлены
  `FileManager::cancel_job(id)` и точные форматтеры без `std`; `aios-tui`
  внедряет адаптер после запуска своего `FileManager`, поэтому канонические
  команды наблюдают и отменяют реальные фоновые передачи. Обычный `HostBackend`
  без адаптера по-прежнему сообщает `unavailable`. Новые контрактные тесты
  покрывают jobs/cancel/неизвестный id/usage/отсутствие адаптера, а два теста
  живого адаптера лежат в `aios-fm`. EN/RU документация синхронизирована.
- [x] Включить `console state extract|restore <block>` на хосте поверх общего
  `BlockExecutor`: `extract_state`/`restore_state` используют живую линейную
  память исполняемого WASM-блока (тот же механизм миграции, что в
  `WasmLiveUpdateEngine`), а `HostBackend` хранит снимок в рамках сессии. Для
  restore нужны предыдущий extract и живой экземпляр; отсутствующие блоки,
  отсутствующие снимки и блоки без экспортируемой памяти возвращают ошибки
  бэкенда. Два теста `aios-wasm` покрывают круговорот и отказы, контрактный тест
  хоста — usage, отсутствующий блок/снимок и текст extract/restore. Таблица
  причин `unavailable` и EN/RU документация обновлены.
- [x] Реализовать оставшиеся хостовые API, не подменяя их через `caps`,
  TCP connect или кэшированный статус сети:
  - [x] `acl grant|revoke <cap> <path>` теперь использует
    `aios-vfs::security::PathAcl` (нормализованный `PathScope`, право,
    grant/revoke/check/rules) с проверкой в `AiosVfs` после `canonicalize_inside`.
    `HostBackend` делит одну политику с `vfs` через `set_path_acl()`. `AclContext`
    и `AccessControlLayer` не переиспользуются: у первого нет измерения пути,
    вторые привязаны к block ID.
  - [x] `ping <host>` теперь использует `aios-net::icmp::ping`: резолв IPv4,
    echo-запрос с контрольной суммой RFC 1071, сопоставление
    identifier/sequence, 1..16 запросов, таймаут 1 мс..60 с, измерение RTT через
    `Instant` и структурированный отчёт. В Windows `IcmpSendEcho`, в Unix
    ICMP-датграмный/raw-сокет; без TCP connect и вызова внешней утилиты `ping`.
  - [x] хостовый `net recheck` теперь работает через `NetManager::recheck()`:
    он выполняет новый обмен, обновляет кэшированный вердикт link/lease и
    сообщает результат проверки. `net apply` сохраняет конфиг перед recheck, а
    `net adapters` показывает строки адаптеров ОС, разобранные `host_net`.
- [x] Перенести статические команды `aios-shell` без префикса (`help`/`?`,
  `clear`/`cls`, `pwd`, `echo`, `history`, `alias`, `unalias`) на точные
  текстовые форматтеры в `aios-console/src/legacy.rs` и адаптер `ShellOutcome`
  в `aios-shell/src/main.rs`. Фронтенд по-прежнему управляет файлами истории
  и алиасов, раскрытием `$VAR` и выводом на экран. Четыре теста паритета
  сравнивают оба пути побайтово, включая исходный ANSI-баннер шириной 60
  столбцов. EN/RU документация синхронизирована.
- [x] Завершить POSIX-команды `aios-shell`: `cd`, `env`, `export`, `unset` и
  `source`/`.` теперь проходят через `execute_shell_adapter`, а реальные
  побочные эффекты (переменные окружения и файловая система) остаются во
  фронтенде. `cd` сохраняет `OLDPWD` и выводит ошибки через
  `ShellOutcome::Stderr`; `source` сохраняет защиту от рекурсии без паники
  legacy-кода из-за повторного `RefCell::borrow_mut`. Добавлено ещё три теста:
  текст env/export/unset, побочные эффекты `cd`, а также отсутствие файла,
  выполнение и рекурсия в `source`. EN/RU документация синхронизирована.
- [x] Перенести команды `jobs`/`fg`/`bg` без префикса в `aios-shell` на
  `execute_shell_adapter` с точными форматтерами. Реальная очистка мёртвых PID,
  вывод заданий и отправка `SIGCONT` остаются во фронтенде. Изначально канонические
  `console jobs`/`fg`/`bg` оставались честно `unavailable` на `HostBackend`, у
  которого нет таблицы заданий шелла; теперь они реальны через адаптер `JobControl`
  ниже. EN/RU документация синхронизирована.
- [x] Включить канонические `console jobs`/`fg <id>`/`bg <id>` через новый адаптер
  `JobControl`. `aios-shell` владеет одной `JobTable`, общей с командами без
  префикса и `HostBackend`; `fg`/`bg` находят нужный id и отправляют настоящий
  `SIGCONT` на Unix, а обычный бэкенд без адаптера сохраняет точную причину
  `unavailable`. Контрактные тесты покрывают адаптер, usage, неизвестный id и
  отсутствие адаптера; тест `aios-shell` проверяет общую таблицу. EN/RU документация
  обновлена.
- [ ] Оставшиеся legacy-ветки намеренны, а не незавершены: внешние программы,
  запуск GUI/TUI, `logs`, `hw`, `services`, `type`/`exec`/`which` и `exit` —
  фронтендные операции без чистого текстового эквивалента. `tabs`, `gui` и `tui`
  в TUI ядра остаются отложенными; `udp`, `http` и `socktest` уже имеют реальные
  канонические бэкенды `console ...`, а их команды без префикса остаются на
  старом пути. `shell_execute_legacy`, `SafeModeShell` и обе функции
  `run_command_legacy` остаются эталонами паритета.
- [ ] Синтаксис фазы 2 (конвейеры, перенаправление, фон) и любой GUI/LLM/кластерный
  функционал остаются в `deferred.rs` до появления настоящего текстового бэкенда.

## Бэклог

- [x] Сделать подключение `aios-init` + `build_initramfs.sh` в `live/build.sh` шаг [4] как `/init` initramfs режимом по умолчанию (сделано в v2.14.0; прежний путь busybox сохранён за `USE_BUSYBOX_INIT=1`)
- [x] Защита очистки `rootfs` / флаг `--keep-rootfs` в `build_initramfs.sh` — сделано (v2.13.0)
- [x] Загрузочный двухпунктовый ISO (Limine **AIOS Live** + **AIOS Installer**) с полностью автоматическим установщиком — сделано (v2.33.0): `rdinit=/installer`, интерактивная или безлюдная (`aios.target=<устройство>` / `aios.yes`) загрузка, GPT (1 МиБ BIOS boot + 512 МиБ EFI + ext4 root), GRUB BIOS+UEFI, проверено end-to-end в QEMU и записано на физическую флешку. Чёрный экран на реальном железе после меню загрузки полностью исправлен в v2.33.3: замена одиночной serial-консоли на `console=ttyS0 console=tty0` (v2.33.2), затем пре-инит загрузчик GPU-модулей, внедрённый в `/init` initramfs для ранней инициализации fbcon, плюс `loglevel=7`. **В ожидании: повторный физический тест Live/Installer на ноутбуке с BIOS, затем безлюдная приёмка установки на реальном железе.**
- [x] Исправлена совместимость `scripts/flash-usb.ps1` с хостом (после аудита v2.84.0): скрипт блокирует/размонтирует тома (`FSCTL_LOCK_VOLUME` / `FSCTL_DISMOUNT_VOLUME`), открывает `\\.\PhysicalDriveN` через `FileMode.Open` + `FileShare.ReadWrite`, пишет выровненные по 512 байтам блоки с дополнением до сектора, вызывает `Flush($true)`, ограничивает `Update-Disk` / `pnputil /rescan-disks` через `AIOS_FLASH_RECOVERY_TIMEOUT` (по умолчанию 30 с), ждёт готовности без зависания на `ERROR_NOT_READY`, проверяет полный SHA-256 чтения образа назад и MBR `55 AA`, а также выводит один лог после перезапуска с повышенными правами. Оговорка: для чистого ISO/IMG всё равно нужны `xorriso.exe` и бинарники Limine (здесь отсутствуют), а в чистых клонах требуется настоящий резервный ELF через `AIOS_FALLBACK_KERNEL`.
- [x] Инструмент чистой сборки двухядерного ISO/IMG (после аудита v2.84.0): `aios-kernel-run` разбирает `[package] version` из `aios-kernel/Cargo.toml`, выводит текущую подпись меню `v<major>.<minor>+` (`v2.84+`), размещает текущий и резервный ELF, пишет двухпунктовое меню Limine, удаляет устаревшие ISO и проверяет MBR `55 AA` + ISO9660 `CD001` в ISO и USB IMG; резерв по умолчанию — `out/aios-kernel-v279.elf`, а `AIOS_FALLBACK_VERSION` — `v2.79`. Чистая пересборка гибридного образа здесь не выполнялась (нет `xorriso.exe` / Limine).
- [ ] Перепрошить физическую флешку чистым двухядерным образом и принять загрузку BIOS и UEFI на реальном железе (после аудита v2.84.0): образ с исправлением GUI уже записан на Disk 3, но флешка остаётся совместимой только с Legacy BIOS, пока на неё не запишут чистый гибридный образ. Усилить `scripts/flash-usb.ps1`: при неудачной блокировке/отмонтировании томов запись должна прерываться, а не сообщать об успехе поверх устаревших данных.
- [ ] Найти первопричину `fatal … code=0x20000000: PAGE FAULT` после долгой работы на железе: диагностическая сборка печатает `addr/ip/err/rsp` на экране (без serial) и проверена на Disk 3 (только Legacy BIOS). Воспроизвести, прочитать поля с экрана, затем исправить конкретную проблему кучи / аллокатора страниц / стека / драйвера. Для UEFI по-прежнему нужна чистая гибридная пересборка.

## Планируемые follow-up (из ревью v2.30.0)

- [x] Аутентификация WebSocket: защитить `/ws/telemetry` сессионным токеном — сделано (v2.31.2): мост проверяет `?token=<session>` внутри обработчика.
- [x] Подтверждения опасных действий в `aios-studio` (kill process, unload block, compact memory) — диалог второго шанса перед деструктивными операциями. Сделано (v2.31.3): модальное окно `#confirm-overlay` закрывает командную палитру, Stop в таблице блоков, быстрое действие Compact Memory на дашборде и воркфлоу с шагами `kill` / `unload_block` / `compact`.
- [x] Паритет GUI (`aios-gui`): реальные живые данные + рабочие действия — сделано (v2.31.2): `GuiRuntime` (реальные scheduler/registry/watchdog/ipc/live-update/marketplace) питает вкладки процессов/блоков/RAM/IPC/watchdog и действия kill/suspend/resume/load/unload/install/uninstall/update/hot-swap.
- [x] Повторно проверить сборку Rust v2.30.0 на машине с MSVC linker (`cargo test --workspace` + `cargo clippy --workspace`) — проверено для всех затронутых крейтов (process-mgr, block-mgr, bridge, gui) на этом хосте; `cargo clippy --workspace` — 0 предупреждений (v2.31.2).
- [ ] Follow-up по надёжности установщика: переключатель `verbose`, журнал установки на целевом диске, защита от повторной установки и фиксация размера root — **сделано (v2.33.1)** (`aios.verbose`, `/aios-install.log` с `AIOS INSTALL COMPLETE`, `Type YES to FORCE reinstall`, размер root в журнале; безлюдный QEMU-приём повторно проверен). Осталось: цели LUKS/LVM/software-RAID, retry/resume после прерванной копии (сейчас — повторная копия) и безлюдный приёмочный прогон `--auto` на реальном (legacy BIOS) железе.

## Оценка готовности (2026-07-28, обновлено)

**Общая: ~100% готовности к реальным (не mock) тестам.** (рост с 90%)

| Компонент | Статус | Что реально |
|-----------|--------|-------------|
| Определение HAL | **НАСТОЯЩИЙ** | Реальные запросы ОС (nvidia-smi, wmic, /proc/cpuinfo) |
| IPC Шина/Канал | **НАСТОЯЩИЙ*** | Реальный mpsc + Arc<Mutex<VecDeque>>, только внутри процесса |
| WASM Песочница | **НАСТОЯЩАЯ** | Реальная компиляция + выполнение wasmtime |
| Файловая система | **НАСТОЯЩАЯ** | Реальные std::fs read/write |
| Планировщик | **НАСТОЯЩИЙ** | Реальное порождение ОС-потоков, кооперативное завершение/приостановка, привязка к ядрам CPU |
| BlockRegistry | **НАСТОЯЩИЙ** | `load_from_path()` сканирует .wasm/.bin с диска при старте |
| BlockLoader | **НАСТОЯЩИЙ** | `load_from_path_and_execute()` компилирует + инстанцирует WASM |
| Watchdog | **НАСТОЯЩИЙ** | Фоновый поток + ступенчатое восстановление (kill/dump/shell) |
| TCP Сеть | **НАСТОЯЩАЯ** | Реальные std::net::TcpListener/TcpStream сокеты |
| UDP Сеть | **НАСТОЯЩАЯ** | Реальный std::net::UdpSocket с broadcast |
| Live Update | **НАСТОЯЩИЙ** | WasmLiveUpdateEngine — развёртывание, замена WASM-модулей, откат, миграция памяти, IPC-reroute |
| BlockExecutor | **НАСТОЯЩИЙ** | Мост между BlockRegistry + WasmSandbox для полного выполнения блоков |
| Интеграционные тесты | **НАСТОЯЩИЕ** | 61 тест с реальным file I/O, network loopback, WASM-выполнением, ОС-потоками, горячей заменой с состоянием |

### Все целевые показатели вех достигнуты ✅

## Приоритет 0: Продвинутая оптимизация и надёжность оборудования (РЕАЛИЗОВАНО)

### 0.1 Zero-Copy IPC Ring Buffers ✅
- [x] Замена стандартного IPC сокетов/каналов на буферы общей памяти с кольцевой структурой
- [x] Реализация паттерна `shm` + `io_uring` для обхода ядра при передаче данных
- [x] Обеспечение O(1) эффективности передачи данных между AI Orchestrator, Storage Blocks и Execution Subsystems
- [x] Исключение копирования полезной нагрузки в пространство ядра для больших IPC сообщений
- [x] Проектирование lock-free кольцевой буферной структуры данных с индексами producer/consumer
- [x] Интеграция с существующими `IpcBus` и `IpcChannel` транспортами
- [x] Бенчмарки: измерение снижения задержки по сравнению с текущей VecDeque-based шиной

### 0.2 Hardware-Enforced Memory Protection (MPK / PKS) ✅ РЕАЛИЗОВАНО
- [x] Использование Intel MPK (Memory Protection Keys) / ARM Memory Domains для изоляции
- [x] Назначение ключей доступа оборудования изолированным системным блокам
- [x] Предотвращение межблочного доступа к памяти непосредственно на уровне MMU (Memory Management Unit)
- [x] Реализация проверки capabilities во время выполнения с накладными расходами CPU < 1%
- [x] Управление доступом per-block через модификацию PKEY регистра (x86-64) или DACR (ARM)
- [x] Fallback soft-изоляция для неподдерживаемых архитектур
- [x] Интеграция с `aios-security` capability токенами
- [x] 27 unit-тестов, охватывающих Intel MPK, ARM домены и security bridge
- [x] Мост безопасности оборудования: единый интерфейс MPK/TEE/IOMMU

### 0.3 AI KV-Cache & State Compression ✅
- [x] Реализация квантизации памяти во время выполнения (FP8/INT4) для неактивных буферов контекста AI Orchestrator
- [x] Сжатие неактивных таблиц состояния системы в RAM с помощью кодека ZSTD
- [x] Минимизация размера памяти на низкоспецифичном оборудовании (Tier 3 устройства)
- [x] Автоматические пороги сжатия на основе обнаружения нехватки памяти
- [x] Ленивая распаковка при доступе с LRU кэшем распаковки
- [x] Бенчмарк: измерение коэффициента сжатия и стоимости CPU на различных типах состояния
- [x] Интеграция с `aios-context` хранилищем телеметрии (сжатая телеметрия)

### 0.4 Atomic Copy-on-Write (CoW) State Persistence ✅
- [x] Все операции дисков блоков и live-updates пишут в структуры хранилища Copy-on-Write
- [x] Обеспечение мгновенного атомарного отката при потере питания
- [x] Реализация CoW таблиц страниц для снимков состояния блоков
- [x] Атомарный протокол коммита: запись в теневой регион → flush fsync → атомарное переименование
- [x] Журнал восстановления для устойчивости к сбоям при передаче состояния
- [x] Интеграция с `aios-live-update` движком горячей замены (CowLiveUpdateEngine)
- [x] Бенчмарки: время создания снимка, задержка отката, накладные расходы диска

### 0.5 Движок оптимизации во время выполнения ✅
- [x] Профилировщик производительности со скользящими средними, гистограммами, перцентилями
- [x] Обнаружение горячих путей с подсчётом попаданий и выводом flamegraph
- [x] Оптимизатор раскладки памяти для выравнивания по кеш-линии
- [x] Авторегулировщик со стратегиями сетки/случайного/бинарного поиска
- [x] 29 модульных тестов для всех модулей оптимизации

## Приоритет 1: Дополнительные спецификации (критическая безопасность)

### 1.1 AI Watchdog и Engine аварийного восстановления
- [x] Реализация структуры `Watchdog` с отслеживанием heartbeat
- [x] Добавление криптографических heartbeat-пакетов (HMAC-SHA256) от AI Orchestrator к ядру
- [x] Настраиваемый интервал heartbeat (N мс) и порог пропусков (X подряд)
- [x] Safe Mode fallback: детерминированный CLI Kernel Shell при зависании AI
- [x] Дамп журнала выполнения состояния при срабатывании watchdog
- [x] Интеграция watchdog в главный цикл TUI с потоком heartbeat
- [x] Unit-тесты: пропуск heartbeat, восстановление, целостность дампа состояния

### 1.2 Capability-Based Security и sandboxing (Zero-Trust)
- [x] Реализация перечисления `CapabilityToken` с конкретными возможностями:
  - `CAP_NET_BIND`, `CAP_NET_CONNECT`
  - `CAP_FS_READ`, `CAP_FS_WRITE`
  - `CAP_HW_ACCESS`, `CAP_MEM_ALLOC`
  - `CAP_SCHED_MODIFY`
- [x] `AccessControlLayer` для выдачи и валидации токенов
- [x] Проверка capabilities во время выполнения каждого системного вызова
- [x] WebAssembly sandboxing через `wasmtime` для выполнения блоков
- [x] Запрет прямых указателей на память (обмен данными только через IPC)
- [x] Перехват нарушений: завершение блока + уведомление AI Orchestrator
- [x] Интеграция с BlockManager: хранение токенов в `BlockEntry`
- [x] Unit-тесты: предоставление/отзыв capabilities, обнаружение нарушений, изоляция песочницы
- [x] Мультибинарная совместимость: POSIX/Win32 трансляция, исцеление зависимостей, совместимость песочницы (89 тестов)

### 1.3 Persistent System Context и Vector Memory Store
- [x] Интеграция встроенной БД (`heed` / `redb` / `sled`)
- [x] Структура `EmbeddedContextStore` с типизированными коллекциями:
  - [x] История телеметрии (метрики CPU/RAM для каждого блока)
  - [x] Паттерны воркфлоу пользователя (изученные профили приоритетов)
  - [x] Журналы обновлений (исторические оценки стабильности по бинарникам блоков)
- [x] Требование zero-cloud: все данные хранятся локально
- [x] Автоматическая компактификация при запуске, если БД превышает порог
- [x] Query API: `get_telemetry_range()`, `get_workflow_profile()`, `get_stability_score()`
- [x] Интеграция с планировщиком для автонастройки приоритетов на основе изученных паттернов
- [x] Unit-тесты: запись/чтение/запросы, компактификация, восстановление после сбоя

## Приоритет 2: Укрепление системы

### 2.1 Улучшения IPC Bus
- [x] Ограниченная очередь с обратным давлением (политики DropOldest и Reject)
- [x] Упорядочение очереди по приоритету (send_priority для извлечения по приоритету)
- [x] Дедупликация сообщений через отслеживание packet_id (на базе HashSet)
- [x] Метрики bus: отправлено/получено/отброшено/дедуплицировано/пиковая глубина очереди/средняя задержка

### 2.2 Улучшения планировщика
- [x] Справедливое планирование внутри уровня приоритета (взвешенный round-robin)
- [x] Старение процессов: предотвращение голода процессов с низким приоритетом
- [x] Уведомление о нехватке памяти AI Orchestrator (система колбэков)
- [x] Группы процессов и управление сессиями
- [x] Режим планирования реального времени для критических по задержке блоков

### 2.3 Улучшения Block Manager
- [x] Граф зависимостей блоков (топологический порядок загрузки/выгрузки, обнаружение циклов)
- [x] Версионирование блоков с семантическим сравнением версий (parse, ord, compat, bump)
- [x] Горячая перезагрузка из файловой системы (мониторинг новых .bin файлов)
- [x] Поддержка маркетплейса/репозитория блоков

## Приоритет 3: Оборудование и runtime

### 3.1 Расширение определения оборудования
- [x] Определение NVIDIA GPU через nvidia-smi
- [x] Определение AMD GPU через ROCm/SMI
- [x] Определение NPU для Intel Meteor Lake, Qualcomm X Elite
- [x] Перечисление устройств USB/Thunderbolt
- [x] Определение устройств хранения (NVMe, SATA)

### 3.2 Интеграция WebAssembly runtime
- [x] Встраивание Wasmtime для sandboxing блоков
- [x] Интерфейс WASI для фильтрации системных вызовов
- [x] Ограничения памяти на экземпляр WASM-блока
- [x] Изоляция между блоками без общего состояния

### 3.3 Возможности реального времени
- [x] Детерминированный режим планировщика для RT-блоков
- [x] Инфраструктура измерения задержки
- [x] Отслеживание и отчётность по джиттеру
- [x] Протокол наследования приоритетов

### 3.4 Сетевой стек
- [x] TCP блок (клиент/сервер, управление соединениями, отправка/получение)
- [x] UDP блок (привязка, отправка, широковещание, получение)
- [x] Отслеживание соединений и статистика

### 3.5 Базовые абстракции
- [x] Абстракция файловой системы (виртуальная, локальная, наложенная)
- [x] Модель прав доступа к файлам

## Приоритет 4: Пользовательский интерфейс

### 4.1 Улучшения TUI
- [x] Визуализация дерева процессов в реальном времени (таблица с PID, именем, приоритетом, состоянием, RAM, CPU, сбоями)
- [x] Визуализация графа зависимостей блоков
- [x] Графики системных метрик (индикатор RAM, распределение приоритетов, история RAM)
- [x] Интерактивное управление блоками (загрузка/выгрузка/горячая замена из UI)
- [x] Управление процессами с клавиатуры (j/k навигация, K для убийства, 1-4 вкладки)

### 4.2 CLI Kernel Shell (Safe Mode)
- [x] Детерминированный shell для восстановления системы
- [x] Базовые команды: ps, kill, load, unload, status, logs
- [x] Без зависимости от AI — работает автономно
- [x] Доступен при приостановке AI Orchestrator

## Приоритет 5: Тестирование и качество

### 5.1 Расширение покрытия тестами
- [x] Property-based тестирование IPC протокола (proptest)
- [x] Fuzzing для сериализации/десериализации
- [x] Нагрузочные тесты: 1000+ параллельных блоков (708 тестов всего)
- [x] Chaos-тестирование: случайные сбои, нехватка памяти
- [x] Бенчмарки: пропускная способность IPC, задержка планировщика

### 5.2 CI/CD
- [x] Pipeline GitHub Actions
- [x] Цели кросс-компиляции (Linux ARM64, Windows x64)
- [x] Clippy + fmt проверка в CI
- [x] Отчёт о покрытии (tarpaulin)
- [x] Автоматизация релизов

## Отложенные

- [ ] GUI интерфейс
- [x] Многоузловое распределённое планирование — кластер построен (v2.11.0) и управляется из Shell ядерного TUI (v2.19.0)
- [ ] Формальная верификация свойств безопасности

## Чеклист перехода runtime (Mock → Real)

**Цель:** трансформация всех mock/симулированных подсистем в реальное выполнение на уровне ОС. Целевой показатель: 90%+ готовности.

### 1. Менеджер процессов и планировщик — реальное порождение потоков
- [x] Структура `RealThread`: `Thread` + `JoinHandle` + `TerminateFlag` + `SuspendFlag`
- [x] `spawn_real_process<F>()`: реальный ОС-поток с кооперативным завершением
- [x] `kill_process()`: установка флага завершения, разблокировка, присоединение handle
- [x] `suspend_process()` / `resume_process()`: приостановка/возобновление реальных потоков
- [x] `check_real_threads()`: обнаружение завершённых потоков через `is_finished()`
- [x] Маппинг `ProcessId` → `JoinHandle` в постоянном реестре
- [x] Привязка к CPU: `SetThreadAffinityMask` (Win) / `sched_setaffinity` (Linux) по tier из `aios-hal`
- [x] Thread-local storage для per-process метрик

### 2. BlockRegistry и BlockLoader — реальный File I/O и выполнение
- [x] `BlockExecutor`: связывает `BlockRegistry` + `WasmSandbox`, компилирует/инстанцирует/вызывает
- [x] `deploy_block()`: автоматически вызывает `init`/`start` на WASM-блоках
- [x] `BlockRegistry::load_from_path(path)`: сканирование директории на `.wasm` и `.bin` файлы, парсинг манифестов, регистрация
- [x] `BlockExecutor::load_from_path_and_execute()`: загрузка + компиляция WASM с диска за один шаг
- [x] `BlockLoader::load_from_directory()`: теперь обрабатывает `.wasm` файлы наряду с `.bin`
- [x] Автообнаружение: обход директории `blocks/` при старте, регистрация всех валидных `.wasm` файлов
- [x] Парсинг манифеста из sidecar `.json` файлов (имя, версия, capabilities, TTL)

### 3. Активный AI Watchdog — фоновый супервайзер
- [x] `WatchdogRunner`: реальный фоновый поток с `AtomicBool` остановки
- [x] `start()` / `stop()` / `receive_heartbeat()` / `pop_actions()`
- [x] Обнаружение тайм-аута → `WatchdogAction::EnterSafeMode`
- [x] Активное восстановление: `WatchdogAction::KillProcess(pid)` — серьёзность 4
- [x] Активное восстановление: `WatchdogAction::DumpState(path)` — серьёзность 5, с таймстампом
- [x] Активное восстановление: `WatchdogAction::SafeModeShell` — серьёзность 7
- [x] `escalate()` на раннере — вызывает контекстно-зависимые действия восстановления
- [x] Упорядочивание по серьёзности и `is_terminal()` для `WatchdogAction`
- [x] Ступенчатая эскалация: предупреждение → приостановка → завершение → safe mode (graduated response в check_timeout)

### 4. Сетевой стек TCP/UDP — реальные OS-сокеты
- [x] `RealTcpBlock`: реальные `std::net::TcpListener`/`TcpStream` с неблокирующим accept
- [x] `start_listening()`, `accept_pending()`, `connect()`, `send()`, `receive()`, `close_connection()`
- [x] `RealUdpBlock`: реальный `std::net::UdpSocket` с `bind()`, `send_to()`, неблокирующим `receive_from()`
- [x] `broadcast()` для UDP broadcast (через `SO_BROADCAST`)
- [x] Опции сокетов: `SO_REUSEADDR`, `SO_KEEPALIVE`, `TCP_NODELAY`
- [x] Привязка capability-токенов: `CAP_NET_BIND` → `socket.bind()`, `CAP_NET_CONNECT` → `socket.connect()`

### 5. Движок live-обновлений — реальная замена WASM
- [x] `WasmLiveUpdateEngine`: развёртывание/замена/откат через `LiveUpdateEngine` + `WasmSandbox`
- [x] `swap_block()`: атомарная замена + компиляция + инстанцирование нового WASM-модуля
- [x] `rollback_block()`: удаление активного экземпляра + восстановление из `HotSwapEntry`
- [x] Миграция состояния: извлечение состояния WASM linear memory перед заменой, восстановление в новый экземпляр
- [x] Перенаправление IPC-каналов: атомарное переключение ожидающих сообщений на новый handle блока
- [x] Swap без даунтайма: обеспечение непотери IPC-сообщений в полёте во время перехода

### 6. Интеграционные тесты — реальный I/O
- [x] `tests/real_file_io.rs`: реальное чтение/запись файлов через `aios-core::filesystem`
- [x] `tests/real_network.rs`: TCP loopback отправка/получение, UDP broadcast
- [x] `tests/real_wasm.rs`: компиляция + выполнение WASM-блоков end-to-end
- [x] `tests/real_threads.rs`: порождение процессов, проверка реальных thread handles
- [x] `tests/real_hot_swap.rs`: развёртывание блока v1, замена на v2, проверка изменения функции
- [x] `tests/full_lifecycle.rs`: загрузка → загрузка блоков → планирование → выполнение → watchdog → выключение

- [x] Phase 22: aios-studio веб-интерфейс — SPA дашборд с Command Palette, WebSocket-графиком RAM, Security Center, матрицей capability, автоподключением, раздачей из aios-bridge через ServeDir

## Запланировано

- [x] **Отчёт загрузчика на вкладке Blocks в GUI (v2.59.0)**: `GuiRuntime::loader_report()` + `AiosApp::block_load_summary()` выводят `base [...] | disk [...] | failed N | live M` на вкладке Blocks в GUI — паритет со сводкой TUI.
- [x] **Доработки загрузчика блоков (v2.59.1)**: вкомпилированный базовый набор выбирается фичами `base-hal` / `base-browser` / `base-net-settings` (`base-all` включает все).
- [x] **Профильные базовые наборы (v2.62.0)**: `base_factories_for(total_ram_mb)` / `register_base_blocks(..., total_ram_mb)` урезают вкомпилированный набор под обнаруженное оборудование; флаги `base-*` остаются верхней границей. Сейчас единственная политика — RAM (ниже `BROWSER_MIN_RAM_MB` = 4096 Миб блок `browser` пропускается и пишется в лог). Остаётся: политики по возможностям GPU/NPU и сборочные скрипты под профиль, урезающие сам бинарь.
- [x] **Неблокирующие сетевые команды Shell (v2.61.0)**: `store search` / `store install` / `store update` (в обоих TUI), а также `fetch` и `search` в standalone TUI выполняются фоновыми задачами — интерфейс не замирает на сетевых запросах.
- [x] **Команда `intent` в standalone TUI (v2.61.0)**: встроенный `IntentEngine` доступен из оболочки standalone TUI; он переводит запрос на естественном языке в IPC-интент, план и целевой блок (только перевод — исполняют интенты AI Console ядра).
- [x] **Подпункт Фазы 24: Backend эндпоинт workflow** — `POST /api/v1/workflow` batch-исполнитель интентов в `aios-bridge`
- [x] **Фаза 23: Многорежимный AI-движок (`aios-llm`) и гибридный маршрутизатор намерений — ЗАВЕРШЕНА**
  - [x] Крейт `aios-llm` с унифицированным trait/enum дизайном: LlmConfig, BackendKind, CloudProvider, LlmRequest/Response
  - [x] Cloud-First: HTTP/JSON бэкенд для Groq, OpenRouter, Google AI Studio через `reqwest`
  - [x] Micro-Local: Qwen2.5-0.5B-Instruct-GGUF через candle 0.11 (`quantized_qwen2::ModelWeights`, `LogitsProcessor`)
  - [x] Full-Local: Qwen2.5-7B-Instruct-GGUF квантованный (INT4), тот же пайплайн инференса
  - [x] Интеграция `hf-hub` 1.0: `HFClientSync` для загрузки моделей с Hugging Face Hub (blocking)
  - [x] Интеграция с aios-bridge: эндпоинт `POST /api/v1/llm/query` + `parse_with_llm_fallback()` в маршрутизаторе интентов
- [x] **Фаза 24: EasyLang Engine и No-Code Builder (`aios-builder`) — ЗАВЕРШЕНА**
  - [x] Крейт `aios-builder` создан: тип Workflow, AutoManifestGenerator (анализ WASM + интентов), WorkflowCompiler (генерация WAT)
  - [x] In-Memory EasyLang Compiler: декларативный текст → `.wasm` за миллисекунды (пайплайн WAT→WASM готов)
  - [x] EasyLangParser: построчный DSL (`spawn`, `timer`, `load`, `unload`, `kill`, `query`, `compact`, `status`) с опциональным префиксом label, поддержка комментариев, авто-генерация label
  - [x] Auto-Manifest Generator: анализ WASM-бинарников + ключевой анализ интентов workflow
  - [x] Визуальный редактор workflow (step-редактор) в `aios-studio` — палитра, добавление/удаление/перестановка шагов, inline редактирование prompt, последовательный запуск
  - [x] Персистентность workflow — именованные сохранение/загрузка/удаление через localStorage с выпадающим списком
- [x] **Фаза 25: Безопасный веб-сёрфинг и поиск (`aios-browser` и `aios-search`) — ЗАВЕРШЕНА**
  - [x] WASM-векторный HTML/CSS рендерер с изолированным сетевым стеком (HtmlParser, Renderer, BrowserEngine)
  - [x] Анонимный веб-поиск через DuckDuckGo / SearXNG / Brave Search API (SearchEngine, 3 бэкенда)
  - [x] Синтез TL;DR локальным ИИ через aios-llm (SearchSummarizer)
  - [x] `POST /api/v1/browse` и `POST /api/v1/search` REST-эндпоинты в aios-bridge
- [x] **Фаза 26: Атомарные обновления и магазин приложений (`aios-updater` и `aios-store`) — ВЫПОЛНЕНО**
  - [x] Atomic Dual-Boot (Slot A / Slot B) с откатом за 1 секунду
  - [x] Горячая замена драйверов и приложений без перезагрузки (HotSwapEngine)
  - [x] Децентрализованный реестр WASM с подписями Ed25519 (ManifestValidator + StoreRegistry)
  - [x] `GET /api/v1/store/index` и `POST /api/v1/store/register` REST-эндпоинты
- [x] **Фаза 27: Система отладки и чёрный ящик (`aios-telemetry` и `aios-debug`) — ВЫПОЛНЕНО**
  - [x] Сквозной `TraceID` structured tracing (TraceContext)
  - [x] Flight Recorder — кольцевой буфер с фильтрацией по типу и дампом (FlightRecorder)
  - [x] Zero-Knowledge анонимизированные отчёты об ошибках (CrashReporter + PanicHandler)
  - [x] Prometheus-совместимый endpoint `/api/v1/metrics`
  - [x] `GET /api/v1/traces` и `POST /api/v1/crash-report` REST-эндпоинты

- [x] **Фаза 33: Браузерный блок «из коробки» — ЗАВЕРШЕНА**
  - [x] `BrowserBlock`, реализующий `StatefulBlock` в `aios-browser` (IPC: `browse`, `open_native`, `browser_status`, `HealthCheck`)
  - [x] Ядро (`aios`) регистрирует hal/ipc_bus/scheduler/browser при загрузке + boot-обнаружение `AIOS_BLOCKS_DIR` + подключение браузерного обработчика к `MessageRouter`
  - [x] Клавиша `b` в TUI ядра — открытие любого URL в системном браузере через браузерный блок
  - [x] Браузер работает «из коробки» на новом компьютере (без конфига, установленного браузера и сети)

- [x] **Фаза 34: Полноценный нативный браузер (`aios-webview`) — ЗАВЕРШЕНА**
  - [x] Новый крейт `aios-webview`: нативное окно WebView (wry 0.56 + winit 0.30) с куки, JavaScript и историей «из коробки»
  - [x] `WebBrowser::open/navigate/back/forward/close` — неблокирующие команды через `EventLoopProxy`; браузер работает на фоновом потоке
  - [x] Персистентный профиль через `WebContext` (`AIOS_DATA_DIR`/`aios/webview`) — куки и хранилище переживают перезапуск
  - [x] `resolve_target()` — правило омнибокса, общее с TUI (URL / голый хост / запрос DuckDuckGo)
  - [x] Модуль `launcher` — поиск и запуск бинарника `aios-gui` (рядом с exe, затем PATH)
  - [x] Окно Native Browser (F7) в `aios-gui` — омнибокс, Back/Forward, Open/Close, строка статуса
  - [x] Медиа: нативный WebView отображает изображения/видео/звук; автовоспроизведение и фоновое воспроизведение заданы явно
  - [x] Кнопка `Open media test` во вкладке Browser со встроенными изображением/звуком и сетевым примером видео
  - [x] Горячая клавиша `W` в TUI (и `aios-tui`, и ядро `aios`) запускает рабочий стол GUI
  - [ ] Будущее: встроить webview как дочернее окно внутри окна egui через `build_as_child` (Windows/macOS/X11), заменив окно-компаньон

- [x] **Фаза 35: WHATWG-рендеринг HTML и навигация вкладки Web в TUI — ЗАВЕРШЕНА**
  - [x] `HtmlParser` перестроен на `scraper`/html5ever — структурированный текст (заголовки `#`, списки `•`/`1.`, таблицы `|`, `pre`, `hr`, изображения `[alt]`), WHATWG-совместимый
  - [x] Резолвинг ссылок относительно базового URL + дедупликация + фильтр не-web-схем + канонизация корневых URL (без завершающего слэша)
  - [x] `Renderer` адаптирован под реальное DOM-дерево html5ever
  - [x] `WebState.history` — навигация назад во вкладке Web (`b`)
  - [x] Клавиши прокрутки текста страницы `u`/`d` (±1 строка) и `PageUp`/`PageDown` (±20 строк) с индикатором прокрутки `X–Y`
  - [x] Панель страницы рендерится по видимой высоте с переносом (без переполнения)

- [x] **Фаза 36: Отзывчивая вкладка Web — фоновая загрузка, кэш страниц, прокрутка ссылок — ЗАВЕРШЕНА**
  - [x] Веб-загрузки вынесены на фоновые потоки (никогда не блокируют TUI) со счётчиком поколений, отбрасывающим устаревшие результаты
  - [x] Ограниченный кэш страниц (`WebState.cache`, 20 страниц, старейшие вытесняются) — мгновенный возврат назад (`b`) и повторные визиты
  - [x] Окно ссылок прокручивается за выбором (6 видимых строк, видимый диапазон в заголовке)
  - [x] Текст страницы раскрашивает структуру: заголовки жирным циановым, пустые строки тёмно-серым

- [x] **Фаза 37: Перенос текста страницы по ширине — ЗАВЕРШЕНА**
  - [x] Хелпер `wrap_text()`: перенос по границам слов, принудительный разрыв длинных слов, сохранение пустых строк и отступов
  - [x] Единицы прокрутки равны визуальным строкам — `u`/`d`/`PageUp`/`PageDown` двигают ровно на одну/20 видимых строк, низ длинной страницы достижим
  - [x] `WebState.wrap_width` отслеживается из `crossterm::terminal::size()` и обновляется на `Event::Resize`

- [x] **Фаза 38: Навигационный сайдбар вкладки Web — ЗАВЕРШЕНА**
  - [x] Сайдбар истории фиксированной ширины (`SIDEBAR_WIDTH = 26`) слева от панели страницы: текущая страница первая (отмечается `▸`), история от новых к старым, без дублей
  - [x] Компактные ярлыки URL (`compact_url_label`) обрезаются до ширины панели
  - [x] Фокус сайдбара через `\`: `j`/`k`/`Up`/`Down` двигают выбор, `Enter`/`o` открывают запись, `Esc` — назад к ссылкам; выбор зациклен
  - [x] `web_page_width()` — ширина переноса текста из ширины терминала минус сайдбар/рамки/префикс; применяется при старте и на ресайзе (пропорциональная панель завершена)
  - [x] Будущее: закладки с сохранением во вкладке Web — `a` добавить (имя предзаполняется заголовком), `m` открыть панель, `j`/`k`/`o`/`d`/`Esc` управление, сохранение в `AIOS_DATA_DIR/web_bookmarks.json` (v2.14.1)
  - [x] Будущее: вкладки (несколько открытых страниц) во вкладке Web — `t` новая вкладка, `x` закрыть активную, `[`/`]` переключение; состояние страницы/прокрутки/выбора/истории/ошибки на каждую вкладку, фоновые загрузки направляются во вкладку-источник (v2.15.0)

- [x] **Фаза 39: Полноценный нативный браузер из вкладки Web — ЗАВЕРШЕНА**
  - [x] `B` открывает текущую страницу в полноценном нативном браузере (`aios-webview` WebView2 — JS/CSS/картинки); окно переиспользуется и пересоздаётся автоматически, открытие в фоновом потоке
  - [x] `n` открывает выбранную ссылку в нативном браузере
  - [x] Handle браузера в модульном `OnceLock<Mutex<Option<WebBrowser>>>` — ядро не тронуто
  - [x] `http_client()`: десктопный User-Agent + `Accept: text/html` + таймаут 15с для текстовых загрузок (меньше бот-блокировок, нет зависаний)
  - [ ] Будущее: встроить webview как дочернее окно окна Native Browser через `build_as_child` (Windows/macOS/X11), заменив companion window
  - [ ] Будущее: нативный браузер в Live ISO — добавить WebKitGTK в Alpine rootfs и собирать `aios`/`aios-gui` с включённой фичей `webview`, чтобы клавиши `B`/`n` и окно Native Browser работали и на live USB (в v2.32.0 образ поставляется без неё)
  - [x] Будущее: headless render-to-text fallback для JS-тяжёлых сайтов — `aios-browser::headless` дампит DOM в headless-браузере класса Chromium (`msedge`/`chromium`/`google-chrome`, переопределение через `AIOS_HEADLESS_BROWSER`, `--no-sandbox` через `AIOS_HEADLESS_NO_SANDBOX`), когда обычная загрузка не даёт читаемого текста; принимается только если отрендеренный текст заметно богаче (v2.17.0)

- [x] **Фаза 25c: Встроенный JS-движок и состоятельная браузерная сессия — ЗАВЕРШЕНА (v2.39.0)**
  - [x] Исполнение `<script>` страницы при загрузке через встроенный boa 0.22 (свежий контекст на страницу; DOM-мост JSON-in/JSON-out с нулём host-функций; `script_prelude.js` гидратит DOM/console/location/хранилища/таймеры, `__aiosFlushTimers` один раз после всех скриптов)
  - [x] Сериализатор DOM → HTML (`src/serialize.rs`, с учётом VOID/RAW_TEXT), чтобы мутации возвращались в конвейер парсинга
  - [x] `BrowserSession`: стеки back/forward на вкладку, `reload`, вкладки (`new_tab`/`close_tab`/`select_tab`), закладки (JSON-персистентность), `normalize_url`, `eval_js` (воспроизведение сохранённого post-script HTML), `SessionSnapshot` для передачи состояния при live-update (старые блобы `(config, state)` тоже восстанавливаются)
  - [x] IPC-команды `BrowserBlock`: `back`, `forward`, `reload`, `new_tab`, `close_tab`, `select_tab`, `session_status`, `add_bookmark`, `list_bookmarks`, `remove_bookmark`, `eval_js`, `add_user_script`; `browser_status` отдаёт `execute_scripts` + вкладки + флаги навигации
  - [x] Userscripts: инжект с матчем паттерна (`url_matches`) после скриптов страницы; `BrowserConfig.execute_scripts = false` выключает конвейер; `Page` несёт `console`/`scripts_executed`/`script_errors`
  - [x] UI: клавиша `J` в TUI `aios` — панель JS-консоли (число скриптов, ошибки, строки console), подсказка в футере, лог статистики после загрузки, `web_navigate` использует `normalize_url`; `aios-tui::fetch_url` гонит полный `BrowserEngine`
  - [ ] Известные ограничения (задокументированы, BUGS OPEN v2.44.0): `document.write` — no-op, нет event loop для ввода, события `error` хранятся, но не диспатчатся автоматически

- [x] **Фаза 25d: Итерация движка 2 — события жизненного цикла, динамические скрипты, навигация — ЗАВЕРШЕНА (v2.40.0)**
  - [x] Синтетические `DOMContentLoaded`/`load`: реальное ядро диспетчеризации (`fireAt`) для документа/окна/узлов, обработчики-свойства `on<type>`, цепочка `readystatechange`, `document.readyState` проходит `loading → interactive → complete`, исключения обработчиков перехватываются в консоль
  - [x] Поверхность событий: конструкторы `Event`/`CustomEvent`, работающий `dispatchEvent`, `window.addEventListener/removeEventListener`, рефлексивные атрибуты `src`/`href`
  - [x] Исполнение динамических `<script>`: раунды обнаружения `__aiosMarkScripts`/`__aiosCollectScripts` по всем фазам жизненного цикла (общие лимиты 8 раундов / 20 скриптов), инлайн выполняется на месте, `src` грузится через `NetworkClient`, skip-заметки module/не-JS сохранены
  - [x] Цикл навигации: `location.href`/`assign`/`replace` и meta refresh с нулевой задержкой (`HtmlParser::extract_meta_refresh`) выполняются с `MAX_NAV_HOPS = 5`, `[nav]`-трассировками в консоли, защитами (same-URL петля, не-http схема, ошибка загрузки), `Page::url` = финальный URL
  - [x] `unsafe impl Send for ScriptEngine` (документировано): движок закономерно пересекает асинхронные fetch'и, а `block_on` требует `Send`-фьючерсы
  - [x] Тесты: +23 (порядок lifecycle/readyState, изоляция упавшего обработчика, инлайн/цепочка/внешний/ошибка динамических скриптов, завершение на лимите раундов, end-to-end навигация против локального HTTP тест-сервера, meta refresh немедленный/с задержкой/same-URL, hop-лимит, отказ схемы); всего в crate 102
  - [x] ES-модули через загрузчик модулей boa (`Module::parse` + `load_link_evaluate`); host-backed `fetch`/XHR через `NetworkClient` — кооперативная двухфазная очередь (`globalThis.__net`), `MAX_FETCH_ROUNDS = 8` / `MAX_FETCHES = 32`, шимы `URL`/`URLSearchParams` (v2.44.0)
  - [ ] Будущее: event loop для ввода, `document.write`, авто-рассылка событий `error`

- [x] **Фаза 40: Хранилище блоков — источники, каталог, установщик, сервис обновлений — ЗАВЕРШЕНА**
  - [x] `aios-store::source`: `StoreSource`/`SourceKind` — GitHub (`github:owner/repo`), локально (`local:path`), HTTP-сервис обновлений (`http://host:port`)
  - [x] `aios-store::catalog`: `fetch_index`/`download_block` (async HTTP + локальное сканирование `*.wasm`/`*.bin` + sidecar JSON), `parse_name_version`
  - [x] `aios-store::installer`: `BlockInstaller` — `{name}_{version}.wasm` + sidecar, проверка SHA-256, `list_installed`/`find_installed`/`uninstall`, `backup`/`rollback` (`.bak`), `check_updates`, семантический `cmp_version`
  - [x] `aios-store::manager`: фасад `StoreManager` — `search`/`install`/`update` (автооткат)/`check_updates`/`parse_source_spec`/`block_on`
  - [x] Крейт `aios-net-config`: `NetworkConfig` + частичные `apply_updates`, `NetworkConfigStore` (атомарный JSON), `NetSettingsBlock` (`net_get`/`net_set`/`net_reset`/`net_persist`, StatefulBlock + roundtrip состояния)
  - [x] Сервис обновлений в `aios-bridge`: `GET /index.json`, `GET /blocks/{name}.wasm`, `GET /store/index.json`, `GET /store/blocks/{name}.wasm`, `POST /api/v1/store/publish`
  - [x] Команды TUI-шелла: `store list|sources|add-source|search|install|update|uninstall|rollback` и `net get|set|reset`
  - [x] Тесты: 32 (`aios-net-config`) + 42 (`aios-store`) юнит-теста, 2 новых интеграционных теста (поток обновлений + roundtrip net-блока)

- [x] **Фаза 41: Блок сетевых настроек в ядре + store publish — ЗАВЕРШЕНА**
  - [x] Блок `net_settings` регистрируется в реестре ядра при загрузке (`aios/src/orchestrator.rs`), подключается к `MessageRouter`, id доступен как `OrchestratorState::net_block_id`
  - [x] Горячая клавиша `n` в TUI ядра: режим ввода пар `key=value` для обновления сетевой конфигурации через IPC (`net_set`) с выводом результата в панель событий
  - [x] `store publish <file.wasm> [name] [version]` в шелле `aios-tui` — SHA-256 + base64 → `POST /api/v1/store/publish` (порт из `AIOS_BRIDGE_PORT`)
  - [x] Тесты роутера ядра (4): регистрация в реестре + маршрутизация `net_get`/`net_set`/`net_reset` через IPC

- [x] **Фаза 42: Подписанные манифесты блоков Ed25519 с политикой доверия — ЗАВЕРШЕНА**
  - [x] Реальная подпись/проверка Ed25519 в `aios-store::manifest`: `canonical_bytes()` + `sign_manifest()` + реальный `verify_strict` в `verify_signature` + `verify_signature_with_keys` (11 тестов)
  - [x] Enforcement в `BlockInstaller`: `trusted_keys`, `with_trusted_keys`/`from_env`, `Default` читает `AIOS_TRUSTED_PUBLIC_KEYS`; sidecar сохраняет полный манифест включая подпись (16 тестов)
  - [x] Политика доверия по источникам: `StoreSource.trusted_public_keys`, `StoreManager::verify_source_manifest` в `install()`/`update()`, официальный ключ GitHub через `AIOS_OFFICIAL_PUBLIC_KEY` (2 теста менеджера)
  - [x] TUI-шелл `store sign <file.wasm> [name] [version] [--key <hex>]` + `store verify <name>`
  - [x] Будущее: подписанный `store publish` (манифест подписывается до установки мостом) — `store publish --key` подписывает манифест по Ed25519, и мост проверяет подпись (плюс свою локальную политику доверия) перед установкой — и команда `store trust <source> [--key <public_hex>] [--clear]` для задания доверенных ключей источника из шелла, сохраняется через конфиг источников (реализовано, задокументировано в v2.16.0; доступно также через `aios-console`)

- [x] **Фаза 43: AI Console — слэш-команды, панель справки, смена бэкенда на лету — ЗАВЕРШЕНА (v2.6.0)**
  - [x] AI Console ядра (вкладка 3): слэш-команды `/help /status /clear /history /system /model /backend /key /temp /tokens`
  - [x] Смена бэкенда/модели/ключа на лету применяется к общему движку (HTTP `/api/v1/llm/query` остаётся согласованным)
  - [x] Встроенная панель справки по `h` или `/help`; история промптов (последние 50) через `Up`/`Down`
  - [x] Строка состояния + отчёт `/status` включая обнаружение локальных GGUF-моделей; перенос ответов по ширине с подсветкой промптов/ошибок
  - [x] Интроспекция конфигурации в `aios-llm`: `LlmEngine::config()`, `provider_name()`, `backend_label()`; 1 новый unit-тест
  - [x] Продолжение в Фазе 45: сохранение чата на диск + шаблоны `/preset` + потоковые ответы (v2.9.0)

- [x] **Фаза 45: AI Console — сохранение чата, шаблоны `/preset`, стриминг — ЗАВЕРШЕНА (v2.9.0)**
  - [x] Стриминговый API `aios-llm::LlmEngine::query_stream` (SSE-дельты OpenAI + Google AI Studio, локальная генерация по токенам); `extract_stream_delta` + 4 теста
  - [x] AI Console стримит ответы вживую (жёлтая частичная строка во время запроса)
  - [x] Чат сохраняется в JSON Lines в `AIOS_DATA_DIR/chat.jsonl`; автосохранение после каждого ответа и при выходе; восстановление при старте; ручное `/save` `/load`
  - [x] Семейство команд `/preset` со встроенными шаблонами (`assistant`, `code`, `translator`, `explainer`): применить / создать / список / удалить

- [x] **Фаза 45b: паритет GUI AI Studio — стриминг, персистентность, `/preset` — ЗАВЕРШЕНО (v2.9.1)**
  - [x] GUI AI Studio стримит ответы вживую (жёлтая частичная строка) через тот же канал `query_stream`; запросы дедуплицируются в один рабочий слот
  - [x] Чат GUI сохраняется в общий `AIOS_DATA_DIR/chat.jsonl`; автосохранение после каждого ответа и при закрытии окна; восстановление при старте; ручное `/save` `/load`
  - [x] Шаблоны `/preset` GUI сохраняются в `AIOS_DATA_DIR/presets.json`; встроенные шаблоны при старте перекрываются сохранёнными
  - [x] Новые команды GUI: `/system <text>`, `/history`, `/preset`, `/save`, `/load` + обновлённая справка и подсказки

- [x] **Фаза 44: TUI ядра из 7 вкладок, safe mode, GUI AI Studio + Network Settings — ЗАВЕРШЕНО (v2.8.0)**
  - [x] TUI ядра (`aios`) переструктурирован под спецификацию из 7 вкладок: System & HW / Blocks & Svc / AI Console / Studio Bridge / Network & Store / Web / Shell; `1`-`7` + `Alt`+`1`-`7` + `Tab`/`F1`/`?`; в шапке AI Tier + версия
  - [x] Вкладка Blocks `r`/`k`/`l` перезапуск/выгрузка/загрузка; вкладка Web полный набор клавиш (`g j k o u d PageUp PageDown b B n`); вкладка Shell полный набор команд (`ps blocks kill spawn store list/search/install net get/set status logs restart help clear`) с вводом инлайном
  - [x] Флаг загрузки `--safe-mode` (пропуск сторонних блоков с диска + мост; шапка `SAFE MODE`; минимальная восстанавливаемая оболочка)
  - [x] GUI переструктурирован в 7 вкладок: System Dashboard (объединённые overview+metrics+processes) / WASM Blocks / AI Studio / App Store / Network Settings / Deps / Native Browser
  - [x] GUI AI Studio: асинхронный чат с LLM со слэш-командами, фоновая tokio-задача, строка статуса
  - [x] GUI Network Settings: форма (hostname/port/таймауты/private-access/DNS/user-agent) с Save/Reset + живой JSON-предпросмотр
  - [x] Строка состояния GUI: `HW Tier | IPC: N pkts | F6=Deps F7=Browser` с живым счётчиком IPC-пакетов
  - [x] Паритет GUI AI Studio: стриминг + персистентность чата/шаблонов (Фаза 45b, v2.9.1)

- [x] **Фаза 46: aios-autohal — автоматическое обеспечение оборудованием и хранилище драйверов (Master Brief)**
  - **Роль**: автоматическое определение подключённого оборудования по слепку; поиск, скачивание и адаптация открытых драйверов в изолированные `.wasm`-модули; безопасный запуск в WASM-песочнице с выдачей Capability-токенов; локальное кэширование со 100% паритетом TUI/GUI.
  - [x] `fingerprint.rs` — `HardwareFingerprint`/`BusType` (USB/PCI/Bluetooth/ACPI/NVMe), извлечение из `aios-hal::HardwareProfile`
  - [x] `manifest.rs` — `DriverManifest` (id, name, version, supported_hardware, required_capabilities, hash_sha256, entry_point), JSON-схема + валидация, `DriverSource` (Redox Tree / Linux Core / Custom Store / Builtin / Generic)
  - [x] `catalog.rs` — офлайн-каталог встроенных драйверов + generic fallback `GENERIC_WAT`
  - [x] `fetcher.rs` — конвейер `DriverFetcher`: builtin → реестр custom store → Redox tree → зеркало Linux Core; WASM или исходники C/Rust, проверка хэша SHA-256
  - [x] `adapter.rs` — `SourceAdapter`: переписывание вызовов `inb/outb/readl/writel/ioread*` на host-импорты `hal_*`, компиляция C/Rust в `wasm32-wasi`
  - [x] `registry.rs` — `DriverStore`/`DriverIndex`: кэш `AIOS://store/drivers/`, маппинг fingerprint→driver, счётчики сбоев, override прав
  - [x] `engine.rs` — асинхронный конвейер из 5 шагов: детекция (HAL event loop) → локальный поиск в store → сетевой поиск/адаптация → проверка SHA-256 + выдача прав (`CapabilityToken`) + инстанцирование в Wasmtime → кэширование и регистрация
  - [x] `engine.rs` self-healing: после 3 сбоев подряд автопереход на Generic Fallback Driver с предупреждением в UI
  - [x] `ui_tui.rs` — ratatui-виджет Hardware Inspector: дерево устройств по шинам (USB/PCI/NVMe), бейджи статуса ([Active]/[Downloading...]/[Fallback/Generic]), отображение прав, hot-plug тосты `[Hardware] Detected USB 046D:0825 -> Fetching WASM Driver... [OK]`
  - [x] `ui_gui.rs` — egui-панель Hardware & Drivers: таблица устройств с иконками, VID/PID, источником драйвера; прогресс скачивания/компиляции; интерактивная матрица прав (checkbox'ы); кнопки [Update Driver]/[Rollback to Generic]/[Uninstall]
  - [x] Тесты: unit-тесты каждого модуля (всего 57); speed-тест с двойными порогами debug/release (debug 50 мкс / release 8 мкс на операцию fingerprint)
  - [x] Доки: ARCHITECTURE/CHANGELOG/INTERFACE (EN + RU)
  - [x] Живая интеграция: вкладка `aios-gui` Hardware & Drivers (F9) подключена к `AutohalEngine` (`hw_init`/`hw_refresh`/`apply_hw_actions`, `tabs/hardware.rs`); kernel TUI `aios` встраивает `HardwareInspector` во вкладку System & HW (`TuiApp` `hw_engine`/`hw_views`/`hw_toasts`, `init_hw_engine` инертен в safe mode, обновление по тику, рескан по `F10`)
  - [x] Цикл hot-plug событий: `hotplug.rs` — фоновый `HotplugMonitor` пере-определяет аппаратный снимок и выдаёт отпечатки `Added`/`Removed` через `mpsc`; kernel TUI и GUI разгребают его каждый тик/кадр и применяют события к движку (`provision_blocking` при появлении, `AutohalEngine::remove_device` при удалении с сохранением кэша драйвера). Адаптивная частота: на Linux дешёвый сигнал по mtime sysfs (`dir_signal_hash`) запускает полное определение только при движении дерева устройств; другие платформы используют фиксированный интервал `poll_ms`. Warm-up базовой линии + чистая остановка в drop.
  - [x] Нативные push-события: `native.rs` — слушатель `NETLINK_KOBJECT_UEVENT` (udev) на Linux и PnP-монитор `RegisterDeviceNotificationW` со скрытым окном на Windows шлют грубое `NativeEvent` (классификация по `BusHint`) в `HotplugMonitor`, который сразу запускает полное пере-определение; `HotplugConfig::native_enabled` (по умолчанию вкл.) откатывается на дешёвый сигнал + сетку `poll_ms` (v2.25.0)

### Целевые показатели готовности
| Веха | Целевая готовность | Ключевой разрыв |
|------|-------------------|-----------------|
| Текущее | **100%** | Распределённое планирование |
| + Привязка к CPU + миграция состояния | 90%+ | Распределённое планирование |

## Дорожная карта микроядра (`aios-kernel`)

- [x] **Веха 0** (v2.26.0): голое ядро `x86_64-unknown-none` загружается под QEMU с последовательной (COM1) и VGA консолью; конфиг загрузчика включает маппинг физической памяти, чтобы текстовый буфер VGA был доступен.
- [x] **Веха 1** (v2.27.0): прерывания — GDT/TSS (с double-fault IST), IDT на 256 записей с настоящими обработчиками (page fault, double fault, GPF), ремап 8259 PIC, таймер PIT (100 Гц → `TICKS`), клавиатура PS/2; idle-цикл `sti`/`hlt` печатает `tick Ns` и раскодированные клавиши.
- [x] **Веха 2** (v2.28.0): страничная память — собственный обход таблиц страниц (`memory::translate`) по карте физической памяти загрузчика, `memory::map_page`/`unmap_page` с выделением кадров под таблицы по требованию, bump-аллокатор кадров по `Usable`-регионам, куча ядра 2 МиБ (`heap`, `#[global_allocator]` free-list аллокатор, `Box`/`Vec`/`String`).
- [x] **Веха 3** (v2.29.0): вытеснение — round-robin-планировщик по тикам PIT (`sched.rs`, переключение каждые TIMER_HZ/4 тиков) через frame-copy контекста внутри ISR; ring-0 worker-поток ядра + две ring-3 пользовательские программы с user-мапингом (`user.rs`, CODE_BASE 0x40000000, STACK_TOP 0x7F000000); селекторы `gdt::USER_CS/USER_DS`.
- [x] **Веха 4** (v2.29.0): IPC ядра — почтовые ящики на pid (`ipc.rs`, MAX_PID=4 × MAILBOX_DEPTH=16) за вентилем `int 0x80` c DPL-3 (флаги IDT 0xEE); syscall'ы SYS_SEND/SYS_RECV, заголовок пакета зеркалит `aios_core::ipc_protocol`; периодические proof-строки `[stats] switches/sent/recv` и headless-проверка `scripts/qemu-smoke.ps1`.
- [x] **Веха 5** (v2.34.0): загрузка Limine + GOP — гибридный BIOS+UEFI ISO, ELF по протоколу Limine (`_start`, секции `.requests`, `linker.ld`), HHDM-маппинг + карта памяти из Limine, нативная framebuffer-текстовая консоль, сборщик ISO `aios-kernel-run` + запускатор QEMU (OVMF/legacy); проверено под UEFI GOP и legacy BIOS с гистограммой пикселей screendump.
- [x] **Собственная загрузка, M1** (v2.69.0): собственный UEFI-загрузчик (`boot/aios-boot`, `x86_64-unknown-uefi`) читает `/aios/boot.conf` и полезные нагрузки config/block, загружает ELF ядра, сам строит таблицы страниц (ядро в PML4[511], HHDM в PML4[256], куча/MMIO в PML4[510], загрузочный стек 64 КиБ в PML4[508]), вызывает `ExitBootServices` и прыгает из identity-mapped stub-страницы с `rdi = HHDM + phys(BootInfo)`; `boot/aios-bootinfo` фиксирует контракт передачи (`AIOSBOOT`, версия 1, 8800 байт); `boot/aios-image` собирает образ GPT + FAT32 ESP и запускает его в QEMU/OVMF без сторонних утилит. Проверено: чистый серийный лог 30 с, исправлено форматирование `{:08x}`, библиотека загрузчика 11/11, сборщик образа 10/10.
- [x] **Собственная загрузка, M2** (v2.70.0): модули настройки — `boot/aios-config` (общий `no_std`-ридер `key = value` без аллокаций: комментарии, кавычки, last-one-wins, `get`/`get_u32`/`get_bool`/`count`/`duplicates`), автопоиск drop-in-файлов загрузчиком (`\aios\config\*.conf` и `\aios\blocks\*.wasm` грузятся, даже если их нет в `boot.conf`; явные записи главнее, найденные файлы сортируются по имени) и слой `config` ядра (`aios-kernel/src/config.rs`): каждый модуль `MODULE_CONFIG` парсится на месте через HHDM, последний слой побеждает, каждый слой и ключ логируется с источником. Тогда `scheduler.tick_hz`/`memory.heap_min_kib` сверялись с константами ядра; устарело в v2.79.0 — оба ключа удалены, поскольку `TIMER_HZ`/`HEAP_SIZE` — compile-time константы, а версия релиза берётся из `env!("CARGO_PKG_VERSION")`, а не из `system.version`. `config/net.conf` доказывает работу drop-in (`[cfg] net.dhcp = true (from 'config/net.conf', discovered drop-in)`). В v2.84.0 `KeyPolicy` относит все ключи `net.*` (включая этот `net.dhcp`) к `Informational`: они разбираются, проверяются и логируются, но не применяются как параметры рантайма.
- [x] **Собственная загрузка, M3.1** (v2.71.0): рантайм песочницы — `boot/aios-wasmhost` (`no_std` + `alloc`, отдельный крейт): парсер/валидатор на месте для подмножества `i32` (≤ 8 параметров/1 результат, одна память ≤ 16 страниц, ≤ 16 импортов/64 функций/16 экспортов/16 сегментов данных; секции таблиц/глобалов/элементов/data-count отвергаются), вентиль capability `Rights`/`Token`, нерекурсивный интерпретатор с топливом (16 кадров вызовов, 96 слотов значений) и host ABI `aios.log/exit/now_ms/yield` за трейтом `Env`; 42 юнит-теста + 1 doc-тест.
- [x] **Собственная загрузка, M3.2** (v2.72.0): обвязка в ядре — `blocks::init()` читает `blocks.<name>.rights`/`blocks.<name>.fuel` через слой `config`, разбирает и валидирует каждый `MODULE_BLOCK` на месте, сверяет capability-токен с `required_rights()`, выделяет линейную память из кучи ядра, инстанцирует модуль и вызывает его экспорт `run`/`_start` шагом 6 загрузки (до планировщика), логируя строку-доказательство по каждому блоку.
- [x] **Собственная загрузка, M3.3** (v2.73.0): компилятор EasyLang Core → WASM — `boot/aios-easylang` (библиотека `no_std` + `alloc` и CLI): лексер/парсер с позициями, двухпроходный codegen ровно под подмножество `aios-wasmhost`, 21 тест, который компилирует, валидирует и исполняет программы через хост; `aios-image` стейджит ассеты, компилирует `aios/easylang/*.easy` в `blocks/<stem>.wasm` и проверяет `hello.wasm`; закоммиченный `.wasm` заменён на `hello.easy` как единственный источник правды. Блоки остаются только загрузочными, пока планировщик не научится держать их как процессы (M4).
- [x] **Собственная загрузка, M4.1** (v2.74.0): постоянное A/B-хранилище на ESP — `boot/aios-bootstore` (`no_std`, без зависимостей): фиксированный манифест на 1000 байт (заголовок 40 байт + 16 записей, CRC32) в двух копиях, 32-байтные заголовки `SlotState` (`Empty`/`Staging`/`Active`/`Retired`/`Bad`), привязанные к sequence и CRC манифеста, выбор новейшей копии с правилом замены устаревшей и `UpdatePlan` для обновления/отката. `aios-image` пишет начальное поколение (слот 0 — все стейдженные блоки, слот 1 пуст) и проверяет его; `aios-boot` проверяет заголовок слота и каждый payload (размер + CRC32), грузит активный слот с откатом на `previous_slot`, считает валидное хранилище авторитетным набором блоков (drop-in-поиск пропускается) и откатывается на `/aios/blocks`, если оно отсутствует или повреждено. 24 теста хранилища; QEMU/OVMF доказывает путь чтения сквозно.
- [x] **Собственная загрузка, M4.2** (v2.75.0): обвязка живых обновлений — `boot/aios-storectl` (`std`, отдельный крейт): `StoreIo`/`DirStore` над деревом, зеркалящим ESP, с операциями `init`, `commit`, `rollback` и `verify`; `commit` копирует payload в неактивный слот и применяет порядок `UpdatePlan` (payload → `Staging` → `Active` → устаревший манифест → `Retired`), а `--fail-after` останавливает запись на любой контрольной точке. `aios-image` теперь пишет начальное хранилище в дерево стейджа тем же писателем, проверяет его через `aios-storectl::verify` и поддерживает `--reuse-assets` для пересборки из обновлённого дерева. `UpdatePlan::retired_header()` исправлен: он несёт новый sequence и CRC манифеста, поэтому `previous_slot` действительно загружается; 11 тест storectl и 26 тестов bootstore плюс прогоны QEMU/OVMF успешного обновления, повреждённого активного payload (откат на слот 0) и прерванного коммита (сохранение старого поколения).
- [x] **Собственная загрузка, M5.1** (v2.76.0): установщик на хосте `aios-install` (`std`, отдельный крейт): проверяет образ AIOS GPT/ESP (защитный MBR, оба заголовка GPT + CRC, запись ESP, сигнатуру FAT32, точный размер), отвергает цель меньше образа или совпадающую с источником, копирует чанками по 1 МиБ с перечитыванием каждого чанка и CRC32, затем повторно проверяет и хеширует префикс цели. CLI по умолчанию только сухой прогон и требует `--write --yes`; `--list` читает список физических дисков. 6 юнит-тестов; настоящий образ 321 МиБ установлен на файловую цель 400 МиБ (CRC32 `466BA1BB`) и загружен в QEMU/OVMF.
- [x] **Собственная загрузка, M5.1: запись на физический диск** (v2.76.1): `aios-install` теперь пишет на физические диски Windows. `SeekFrom::End(0)` заменён на `IOCTL_DISK_GET_LENGTH_INFO` (неприменим к raw-блочным устройствам) в `plan()` и `--list`; физические цели открываются через `CreateFileW(GENERIC_READ|GENERIC_WRITE, FILE_SHARE_READ|FILE_SHARE_WRITE, OPEN_EXISTING, 0)` и пишутся через выровненный по сектору буфер без `flush` (`OpenOptions` отвергался Windows). Сообщения об ошибках теперь содержат шаг и смещение. Проверено с повышенными правами на Kingston DataTraveler 3.0 USB (`\\.\PhysicalDrive3`): записано 336 609 792 байт, каждый чанк перечитан, CRC32 `466BA1BB`; Windows видит один ESP-раздел 320 МиБ со смещением 1 МиБ. 6 юнит-тестов, fmt/clippy чисто.
- [x] **Собственная загрузка, M5.2: подпись и доказательство в QEMU** (v2.79.0): отдельный хостовый крейт `boot/aios-sbctl` (`std`, исключён из workspace, только CLI `openssl`) создаёт иерархию PK/KEK/db, подписывает `BOOTX64.EFI` в формате Authenticode по схеме edk2/`sbsign` `SpcIndirectDataContent` и создаёт совместимые с edk2 payload'ы `EFI_VARIABLE_AUTHENTICATION_2` (`EFI_SIGNATURE_LIST` + отсоединённый CMS по `VariableName/Guid/Attributes/TimeStamp/Payload`). В `aios-image` добавлены `--sign-keys`, `--enroll-out`, `--secure-fw` и `--ovmf-vars`; подписанный загрузчик проверяется перед сборкой. 16 юнит-тестов; QEMU/OVMF принимает подписанный образ (`aios-boot: entering kernel`, `AIOS 2.79.0 ...`) и отвергает неподписанный и изменённый с `Access Denied` (`kernel_entries=0`).
- [ ] **Собственная загрузка, M5.2: проверка на реальном железе**: приёмка Secure Boot вне QEMU. **Находка на железе (v2.77.1):** доступный ноут — машина с AMI Legacy BIOS 2008 года (Core 2 Duo T5750), без UEFI/CSM/Secure Boot в Setup, поэтому UEFI-only образ на нём не грузится (чёрный экран + мигающий курсор), и нет переходника USB↔COM. Флешка перезаписана гибридным Limine-образом ядра для этого ноута и в M5.2 больше не трогалась. Для проверки Secure Boot на железе нужен хост с UEFI. Прямая передача сгенерированных `.auth` через firmware `SetVariable` теперь проверена в OVMF с помощью временного UEFI-приложения (`PK: OK`, `KEK: OK`, `db: OK`), хотя `virt-fw-vars` по-прежнему не принимает их как сертификаты.
- [x] **Упразднён Linux Live USB-путь** (v2.77.0): удалён всё дерево `live/` (`build.sh`, `init.rs`, `sfs-up.sh`, `rcS`, `aios-launch`, старый `aios-install`, `grub.cfg`, `inittab`, `blocks.conf`, `blocks/`, `out/aios-live.iso`), хост-скрипты `scripts/build-live-iso.*` / `scripts/fix-wsl2.ps1`, временные `scripts/_*.ps1`, мёртвый `.github/workflows/live-iso.yml` и устаревшее упоминание `live/build.sh` в `aios/Cargo.toml`. Нативный UEFI-only образ GPT/ESP (`aios-image` + `aios-install`) — единственный путь загрузки на железо; `scripts/install.*`, `scripts/qemu-smoke.ps1` и `scripts/flash-usb.ps1` сохранены. Прежние вехи Live USB выше остались как история.
- [x] **Восстановлен путь загрузки Limine / Legacy BIOS** (v2.78.0): у `aios-kernel` снова есть Cargo-feature `limine` (опциональная зависимость `limine` 0.6.5, `default = []`) рядом с неизменённым UEFI-путём `aios-boot`. Сборка с feature объявляет запросы Limine, сохраняет `.requests*` в `linker.ld`, преобразует ответы Limine в `BootInfo` и входит в общий `kmain` из `_start` без аргументов; `aios-kernel-run` собирает ядро с `--features limine`. Обе конфигурации собираются и проходят clippy `-D warnings`; загрузка в QEMU с Legacy BIOS с пропатченной копии образа доходит до планировщика, IPC и сокетов с валидным framebuffer. Полная пересборка ISO/USB всё ещё требует внешних бинарников Limine и `xorriso`; флешка не перезаписывалась (см. BUGS/CHANGELOG v2.78.0).
- [x] **Веха 6, часть 1** (v2.35.0): перечисление PCI (`pci.rs`, `0xCF8`/`0xCFC`, записи `PciDevice` + имена классов) и модуль `crt` (`memcpy`/`memmove`/`memset`/`memcmp`/`bcmp`); в `port.rs` добавлены `outl`/`inl`. Проверено в QEMU (6 устройств на машине `pc` по умолчанию).
- [x] **Веха 6, часть 2a** (v2.36.0): нативное хранилище — блочный драйвер AHCI (SATA) (`ahci.rs`: включение bus-master/mem-space PCI, подъём HBA и портов, `IDENTIFY DEVICE`, `READ`/`WRITE DMA EXT` через PRDT) и `memory::map_mmio`/`physical_to_virtual` для BAR устройств. `crt.rs` (v2.35.0) **удалён** — его сильный `memset` ссылался на собственный PLT-стаб и вешал загрузку (см. BUGS). Проверено в QEMU (`ich9-ahci` + 16 МиБ `ide-hd`: 1 диск, `QEMU HARDDISK`, 32768 секторов, чтение магии LBA0); базовый запуск (без AHCI) по-прежнему грузится.
- [x] **Веха 6, часть 2b** (v2.37.0): нативный блочный драйвер NVMe (`nvme.rs`: включение memory + bus-master PCI, 64-битный BAR0 через `map_mmio`, сброс контроллера и подъём `CC.EN` с `AQA`/`ASQ`/`ACQ`, admin-очередь с опросом; `Identify Controller`, `Create I/O CQ`/`SQ`, `Identify Namespace`, `Read` через PRP1). Проверено в QEMU (`-device nvme` + 16 МиБ `nvme-test.img`: `QEMU NVMe Ctrl`, `AIOSNVME`, 32768 блоков, чтение магии LBA0); уживается с AHCI, базовый запуск по-прежнему грузится.
- [x] **Веха 6, часть 2c (клавиатура)** (v2.38.14): путь HID boot-клавиатуры
  xHCI (заложенный в ранних вехах) проверен сквозно в QEMU: загрузка
  с `qemu-xhci` + `usb-kbd`, monitor-команды `sendkey a/b/s` →
  `usb key 'a' (0x1e)`, `'b' (0x30)`, `'s' (0x1f)` через
  репорт → `usage_to_scancode` → `KEY_SEQ`/`KEY_SCANCODE` →
  `scancode_to_char`. По-poll/событийные диагностики (`POLL ENTER`, `any ev`,
  `arm_ep1`, `GET_REPORT`) убраны за F8 `DEBUG_MODE` (`dbg_kprintln!`) —
  обычная загрузка логируется чисто.
- [x] **Веха 6, часть 2c (мышь)** (v2.38.15): HID boot-mouse — второе
  устройство на собственном слоте/root-порту (порт клавиатуры пропускается),
  3-байтный boot-репорт (кнопки + относительные X/Y) выбирается из общего
  event ring, дельты публикуются как `MOUSE_DX`/`MOUSE_DY`/`MOUSE_BUTTONS`
  (с bump'ом `MOUSE_SEQ`), а idle-цикл двигает на фреймбуфере курсор-стрелку
  8x8. Смоук в QEMU выполнен (v2.38.16): serial доказывает
  `usb mouse btns=0x0 dx=40 dy=25` от monitor-`mouse_move 40 25`, readback
  фреймбуфера воспроизводит тайл стрелки точно; **визуальное** подтверждение
  курсора на реальном железе (MSI) ещё впереди — в QEMU `-display none`
  screendump повторяет консольную область и оверлей не показывает (см. BUGS).
- [x] **v2.38.1**: исправлен `yield_kernel()` — `asm!("int $$0xfa")` →
  `asm!("int 0xfa")` в `sched.rs`. `$$` экранирует `$`, но `$0xfa`
  — это AT&T синтаксис, а ассемблер использует Intel синтаксис
  где `$` не является валидным префиксом немедленного значения.
  Это создает невалидную инструкцию (#UD) на реальном железе,
  блокируя кооперативное планирование через `yield_kernel()`.
- [x] **v2.38.1**: добавлен `sti; hlt` во все циклы ожидания
  в `main.rs`. Голый `hlt` без явного `sti` мог оставить прерывания
  отключенными на реальном оборудовании, где состояние CPU
  отличается от QEMU.
- [x] **v2.38.11**: экранный дашборд микроядра (`src/tui.rs`,
  `TUI_ROWS = 8`) — живые строки часы/планировщик/IPC/драйверы/память +
  прогресс-бар тика, без блокировок, рисуется из `idle_loop` на 1 Гц;
  статики статуса драйверов `G_AHCI`/`G_NVME`/`G_XHCI`. Заодно исправлена
  маршрутизация демо-IPC (порядок спавна теперь A → B → C, явные адресаты
  `SLOT_A`/`SLOT_B`) — proof-строки `[ipc] send/recv` наконец появляются.
- [x] **v2.38.12**: таймер Local APIC (`lapic.rs`) как основной аппаратный
  источник тиков на любой плате — предпочтителен x2APIC (IA32_APIC_BASE +
  расширенный MSR-диапазон), фолбэк на xAPIC MMIO через
  `memory::map_mmio`; `bus_hz` калибруется по отсчёту PIT; периодический
  тик 100 Гц на векторе `0x90`. Возвращает вытеснение ring-3 задач на
  платах без PIC. Также перезагружает CS/SS/DS из селекторов Limine
  (`gdt::reload_segments`), исправляя `#GP err=0x28` на первом `iretq`
  (см. `BUGS.md`).
- [x] **v2.38.13**: ужесточение GOP framebuffer — `memory::verify_region()`
  проходит по живым таблицам страниц на весь диапазон VRAM (в лог загрузки
  `framebuffer pages: N present, M writable, K total`); прямой цветотест стал
  `framebuffer::direct_test()` — строгие записи через `core::ptr::write_volatile`
  с адресацией по физическому stride (`pitch / bytes_per_pixel`) плюс
  `sfence` и readback пикселя (0, 0); новый `no_std`-парсер `psf.rs` для
  PSF1/PSF2 с загрузочной проверкой round-trip — глиф 'A' рисуется в центре
  нижней полосы.
- [x] **v2.38.19**: интерактивный TUI микроядра (`src/tui.rs`, `TUI_ROWS` 8 →
  10) — дашборд превращается в панель из 7 вкладок (System / Sched / USB /
  IPC / Storage / Shell / About) плюс двусторонний статус-бар. Управление —
  клавиши (`1`-`7` переключают вкладки) и USB-мышь (стрелка + левый клик по
  строке вкладок); командный шелл внутри ядра на вкладке 6
  (`help`/`tabs`/`info`/`ver`/`clear`/`echo …`). Текст панели рендерится через
  парсер `psf` (`ensure_font()` разбирает синтезированный PSF2-поток при
  первом draw) с фолбэком `font8x8`. Стрелка мыши перерисовывается последней,
  так что обновление панели не может её стереть.
- [x] **v2.38.20**: платформенные датчики + родной ввод — `acpi.rs` обходит RSDP →
  XSDT/RSDT → FADT (RSDP принимается уже-HHDM или physical, `virt_addr`);
  `ec.rs` пробует ACPI EC на фиксированных портах 0x62/0x66 с ограниченными
  ожиданиями и дампит все 256 байт RAM; `lid.rs` пинит бит крышки сканом
  первого флипа по RAM EC; `thermal.rs` читает TjMax/DTS через #GP-безопасную
  asm-пробу RDMSR (QEMU рекламирует DTS, но фолтится на MSR) с синтетическим
  фолбэком 45..92 °C и троттлингом `critical()`; `ps2.rs` поднимает AUX-порт
  i8042 (родной тачпад/мышь, реальный ID устройства по 0xF2) и клавиатуру на
  поллинг-пути. `sched.rs` пропускает ring-3 задачи, пока стоит
  `thermal::critical()`; правая часть статус-бара и вкладка System показывают
  `lid=… T=…c sim=… ps2mouse=id0x..`. QEMU-смоук зелёный (acpi/thermal/ps2 ок,
  `[lid] ec unresponsive` ожидаемо); калибровка оффсета/бита крышки и реальной
  температуры на MSI — после реальной загрузки на железе.
- [x] **v2.84+**: подключение датчиков — `ec::probe(snapshot)` теперь передаёт
  загрузочный дамп EC в `lid::BASELINE`, кольцо скана ограничено ответившими
  байтами, а `LID_OPEN_LEVEL` задаёт инверсную полярность. Хост `power_mgr`
  опрашивает батарею/AC в Windows и температуру через WMI (кэш 5 с), а
  `SysControlHub::poll_power()` вызывается из TUI/GUI/моста/консоли перед
  публикацией снимка. Открытым остаётся калибровка оффсета/полярности крышки
  и проверка DTS на реальном железе.
- [x] **v2.38.21**: TUI становится основным экраном — `tui.rs` заменяет
  константу `TUI_ROWS = 10` на динамическую `panel_rows()`, вычисляемую из
  живой высоты framebuffer, а `console.rs` ограничивает скроллящийся журнал
  компактной верхней полосой (`CONSOLE_TOP_ROWS` = 6). Панель + статус-бар
  заполняют экран от низа полосы журнала до нижней кромки; полное содержимое
  вкладок всегда видно. QEMU-смоук зелёный (serial ~72 КБ, скан пикселей по
  колонке: строки консоли 0–5, строка вкладок 6, `PANEL_BG` до нижней
  статус-полосы).
- [x] **v2.45.0**: интерактивное восстановление после фолтов (Ring 0) —
  `fault.rs` перехватывает пользовательские `#DE`/`#UD`/`#GP`/`#PF` в
  `interrupts.rs`, снимает снапшот trap-фрейма и замораживает задачу
  (`sched::freeze_task/unfreeze_task/remove_task/restore_task`); GUI рисует
  оверлей `Task Error` (`Rollback`/`Terminate`/`Resume`), открываемый
  `gui::poll_crash` из idle-цикла. Фолты ядрового контекста по-прежнему
  останавливают систему. Проверено build + clippy для `x86_64-unknown-none`
  (на этой машине нет QEMU/xorriso).
- [ ] **Бэклог**: перевести текстовую область консоли (над панелью TUI) со
  встроенного bitmap-шрифта `font8x8` на шрифты через парсер `psf` (PSF2 из
  будущего `/boot`-шрифта или синтетического потока), чтобы путь рендера
  консоли использовал тот же парсер, что панель TUI и загрузочная проверка.
- [x] **Оконный GUI ядра (команда `gui`, v2.38.22)**: команда шелла `gui`
  переключает весь экран на полноэкранный оконный рабочий стол (`src/gui.rs`)
  — колонка иконок (System/Uptime/About), нижний таскбар, окна в z-порядке
  со строкой заголовка + кнопкой закрытия + перетаскиванием, цикл фокуса
  `Tab`, закрытие/выход по `Esc`, живые окна System/Uptime/Welcome на том же
  PSF-текстовом пути TUI; возврат к консоли+TUI — `tui`/`Esc`. Проверено в
  QEMU через monitor `sendkey` (переход в Shell, запуск `gui`), пиксельный скан
  screendump и живость `[serial] tick`.
- [x] **Стабильность GUI на реальном железе (v2.38.23)**: полевая обратная связь
  по первой сборке GUI — рабочий стол мерцал на панели, а клавиша Windows
  (extended-сканкод 0xE0/0x5B) валила ядро. Исправлено: `gui::render()`
  переведён на частичный repaint по damage (`Rect`/`DIRTY`,
  `dirty_all`/`dirty_rect`/`dirty_window`, `mark_live_dirty`) — простые кадры
  обновляют только живые окна System/Uptime вместо всего framebuffer;
  таймер-бар из прерываний (~100 Гц) заглушён, пока GUI владеет экраном;
  extended-клавиши гасятся в источнике (latch `EXT` в `ps2::feed_key` и фильтр
  `last_sc_ext` в ветке `LAST_SCANCODE`); паники/fatal теперь рисуются прямо на
  framebuffer (`console::panic_report`/`panic_screen`) — краш виден без serial.
  Проверено в QEMU: статичный рабочий стол байт-в-байт идентичен между кадрами
  с интервалом 1 с, `sendkey meta_l` + `meta_r` без паник, живость тиков 496 с.
- [x] **Плавный GUI-пайплайн (v2.38.24)**: полная двойная буферизация + каденция
  60 FPS. `render()` рисует кадр целиком в RAM-бэкбуфер, замапленный один раз
  из frame-аллокатора (`ensure_backbuffer`, `Framebuffer::from_ram`,
  `BACKBUF_BASE = 0xFFFF_FF00_0040_0000`, никогда не освобождается; 4 МиБ на
  1280×800), и публикует в VRAM только dirty-прямоугольник через
  `Framebuffer::blit_region` (одна `copy_nonoverlapping` на строку) — панель
  всегда видит полный кадр: ни тиринга, ни фликера, ни шлейфа от мыши; при
  сбое маппинга деградация на прямой VRAM-путь (`BACKBUF_FAIL`, без паники).
  `idle_loop` гоняет `gui::render()` на собственном гейте «каждый тик»
  (≈100 FPS), а TUI и датчики (крышка/термия) держат свои гейты ~20 Гц и
  5 тиков. Проверено в QEMU (UEFI): `[serial] gui backbuffer 4000 KiB at
  0xffffff0000400000`; два screendump'а с интервалом 1 с различаются в 832 из
  1 024 000 пикселей, все внутри бокса телеметрии (606,326)–(727,389);
  `meta_l/meta_r` без паник; тики до 470 с.
- [x] **Окна от ring-3 (v2.38.25)**: оконная система открыта для user space.
  `SYS_GUI` (id вентиля 6) диспетчеризует CREATE (`rdi = 0`, `rsi` →
  16-байтовая `CreateReq { w, h, buf, title }` из user-VAs; каждый указатель
  проверяется через `memory::translate_user` (запросы, буферы и заголовки
  перепроверяются при каждом композите), размеры ограничены 8..=512 px /
  512×512×4 байта, заголовок копируется ≤ 24 байт) и PRESENT (заново помечает
  повреждённым окно клиента, пересоздавая его, если закрыли). Реестр `CLIENTS`
  (`MAX_CLIENTS = 4`) хранит pid/буфер/размер/заголовок; окна
  `WinKind::Client(id)` композитят плотный буфер клиента через новый
  `Framebuffer::blit_at` под тайтл-баром, заголовок через `win_live_title` в
  тайтл-баре и на панели задач; `enter()` поднимает зарегистрированных
  клиентов над встроенными (`raise_clients()` — они регистрируются, пока экран
  ещё у консоли). Добавлена четвёртая ring-3 задача (`MAX_TASKS`/`MAX_PID`
  5 → 6): сырой asm-художник 96×64 с цветом, вращающимся каждые 6 тиков.
  Проверено в QEMU (UEFI): `ring3 pid 5 registered client window 0 (96x64)`;
  тело клиента ровно (592,284)–(687,347) = 6144 пикселя одного цвета,
  меняющегося между screendump'ами; bbox diff ограничен боксами клиента и
  телеметрии; без паник; тики до 499 с.
- [x] **События ввода для ring-3 клиентов (v2.38.26)**: клиентские окна стали
  интерактивными. `client_syscall` диспетчеризует `rdi` 0 CREATE / 1 PRESENT /
  2 GET_EVENT (иначе `u64::MAX`); GET_EVENT забирает единственное ожидающее
  событие клиента — `EV_NONE = 0`, `EV_KEY = 1 | ascii << 8`,
  `EV_CLICK = 2 | rel_x << 8 | rel_y << 24` (относительно тела), keep-first,
  неизвестный pid → `u64::MAX`. `handle_scancode` отдаёт печатные клавиши
  сфокусированному клиенту (вместо ядерного поля набранного текста),
  `dispatch_click` публикует клики по телу ДО перестановки z-порядка
  (адресация по id клиента — не зависит от сдвигов слотов в
  `bring_to_front`); `raise_clients()` фокусирует самое верхнее клиентское
  окно при входе в GUI. Демо D опрашивает GET_EVENT каждый цикл: клавиша →
  красная заливка + `write 6: ui key`, клик → зелёная заливка +
  `write 8: ui click` (новые сырьё-asm-опкоды: `test rax,rax`,
  `mov ecx,eax`, `and ecx,0xFF`, `cmp ecx,imm8`, прямые `jz`/`je`/`jmp` с
  `patch_rel8`). Проверено в QEMU (UEFI, порт 45617): `[gui] client 0 click
  (48, 36)` + `[sysc] pid 5 write 8: ui click`, `[gui] client 0 key 'r'`;
  цветовая математика screendump (XRGB, верхний байт отброшен): f1 = база +
  226 шагов, f2 = цвет клика + 5 шагов, f3 = цвет клавиши + 5 шагов; без
  паник; тики до 473 с.

## Дорожная карта GUI (полноценный рабочий стол, бэклог)

С v2.81.0 единственный пользовательский GUI — нативная оконная оболочка
`aios-kernel`; хостовый `aios-gui` остаётся устаревшим справочным кодом.
Веха v2.38.22 была первым шагом этой оболочки; остальные задачи оконной системы:

- [x] **Частичный repaint по damage (v2.38.23)** — `gui::render()` теперь
  перерисовывает только dirty-прямоугольники (объединение `Rect` на каждую
  мутацию для окна/курсора, `mark_live_dirty` держит живые окна в обновлении).
- [x] **Двойная буферизация / backframebuffer (v2.38.24)** — кадр целиком
  рисуется в RAM-бэкбуфер, а в буфер сканирования публикуется только
  dirty-прямоугольник через `blit_region`, поэтому панель никогда не видит
  наполовину нарисованный кадр; это убирает остаточный риск tearing на реальной
  панели. (Полноценный flip по vsync — будущая работа; текущий dirty-rect блit
  строго лучше копирования всего кадра на 1280×800.)
- [x] **Окна ring-3 приложений через оконный syscall + IPC** — ядерная часть
  ворот сделана в v2.38.25: CREATE/PRESENT `SYS_GUI`, реестр `CLIENTS`,
  `WinKind::Client`, композит через `blit_at`, авто-открытие при present,
  четвёртая ring-3 демо-задача (96×64, вращающийся цвет) доказывает путь
  end-to-end. Остаётся: вариант через IPC-шину, чтобы host-задачи
  `aios-process-mgr` могли create/present без `int 0x80`.
- [x] **Адресный ввод для ring-3 клиентов (v2.38.26)** — клавиши и клики
  сфокусированного клиентского окна складываются в его однослотовый буфер
  событий (`SYS_GUI` GET_EVENT) и потребляются приложением: демо реагирует
  сменой цвета + эхо через `SYS_WRITE`. Остаётся для ядерных окон: покадровая
  маршрутизация текста за пределами единственного сфокусированного поля
  набранного текста; UTF-8 ввод и буфер обмена.
- [x] **Resize по краю/углу (v2.38.27)** — перетаскивание в пределах 5 px от
  любого края/угла окна меняет размер вживую (минимум 96 × тайтл+64, зажато
  до десктопа над таскбаром); `Drag` ключируется по `WinKind`, поэтому
  перестановка фокуса в момент старта drag не перенацеливает его; буферы
  ring-3 клиентов остаются родными и масштабируются nearest-neighbour
  (`Framebuffer::blit_scaled`); отпускание логирует `[gui] resize … -> WxH`.
- [x] **Minimize/maximize (v2.38.28)** — строка заголовка получила полный
  48-пиксельный кластер `TitleBtn` (minimize `[w-48,w-32)`, maximize/restore
  `[w-32,w-16)`, close `[w-16,w)`); `Window` несёт флаги
  `minimized`/`maximized` + сохранённый прямоугольник `restore`,
  render/hit-testing/`cycle_focus` пропускают свёрнутые окна,
  `minimize_window` передаёт фокус самому верхнему видимому окну,
  `toggle_maximize` разворачивает на рабочий стол минус таскбар, а
  `focus_window` разминимизирует (единый путь восстановления по кликам
  таскбара/иконок). Кнопки таскбара теперь идут по
  `taskbar_slots()`/`kind_rank` — стабильному порядку, который перестановка
  фокуса не меняет, — и свёрнутые окна приглушаются до `BAR_MIN`. Логи:
  `[gui] minimize …`, `[gui] maximize|restore … -> WxH`,
  `[gui] restore … -> WxH`.
- [x] **Горячие клавиши (v2.38.29)** — управление окнами с клавиатуры на
  обычных make-кодах F-клавиш (отслеживание модификаторов не нужно:
  `idle_loop` уже отбрасывает break/E0-байты): F2 максимизировать/
  восстановить, F4 закрыть (общий путь `close_window` с Esc/X), F5 свернуть,
  F9 цикл фокуса — всё диспетчеризуется через `focused_kind()`/существующие
  действия и возвращает `true`, ничего не доходя до поля набранного текста.
  Новые serial-строки: `[gui] close <label>` (close_window был последним
  «молчаливым» переходом) и `[gui] focus <label>` (снимается до
  `focus_window`, так как `bring_to_front` перекладывает окно в другой слот).
- [x] **Модальный диалог + защита от фокус-стила (v2.38.30)** — закрытие
  окна, в котором ещё лежит набранный текст (Esc / `X` / `F4`), открывает
  центрированный диалог 464×140 `Confirm` (`Close <label>?`, подсказки,
  пары кнопок `OK`/`Cancel` по центру) вместо потери текста; пока он открыт,
  оконный менеджер полностью закрыт: Enter/Esc (или пластины) разрешают его,
  каждый другой make-код логирует `[gui] modal blocks scancode 0xNN`,
  клики вне пластин — `[gui] modal blocks click (x,y)`, а
  `focus_window`/`spawn`/`cycle_focus` отказывают наотрез — ни окно, ни
  ring-3 клиент не могут украсть фокус. Разрешения логируют
  `[gui] modal close <label> confirmed|canceled`; подтверждение сносит окно
  через `close_window_raw` (гейт заметки не может открыть то, что сам же
  разрешает). Попутно исправлена гонка потери мышиных дельт при бёрсте в
  *обоих* входных бандах (накопление-и-слив, см. BUGS v2.38.30).
- [x] **Набор виджетов + маршрутизация ввода (v2.47.0)** — `Widget` выходит за
  пределы `Button` в варианты `TextField` / `List` / `Scrollbar` / `Menu`, все
  единообразно хит-тестятся и рисуются (`widget_rect`, `draw_widgets`); новое
  окно `WinKind::Widgets` *Widget Lab* демонстрирует их (два поля,
  прокручиваемый список из десяти строк с привязанным скроллбаром, выпадающее
  меню `Edit`, кнопка закрытия). Ввод теперь маршрутизируется в фокусного
  хозяина до глобальных горячих клавиш: `widget_key` перебирает фокус полей по
  `Tab`, редактирует по `Backspace`, активирует по `Enter`, набирает печатные
  символы (или двигает список `n`/`p`) и закрывает открытое меню по `Escape`;
  `lab_dropdown_click` отправляет клики по пунктам меню их команде до обычного
  хит-теста. Ещё открыто: UTF-8 текстовый ввод, буфер обмена и полностью
  по-оконное хранилище форм (в v2.47.0 демо завязано на один глобал, как
  `NET_DRAFT`).
- [x] **Чекбокс-виджет (v2.63.0)** — шестой вариант `Widget`, `Widget::Checkbox`
  (бокс + подпись + `id` в форму), присоединяется к набору: `draw_checkbox`
  рисует его, а `widget_click` переключает бит (`lab_check_toggle`, доказательство
  `[gui] widget Widget Lab/check <label> = on|off`). Два демо-чекбокса
  (`Auto-connect` / `Persist config`) живут в Widget Lab; флаги хранятся в
  `LAB_FORM.checks`. Ещё открыто из v2.47.0: по-оконное хранилище форм, группы
  радиокнопок и обобщённое (не-Lab) действие чекбокса.
- [x] **Виджет радиокнопки (v2.64.0)** — седьмой вариант `Widget`,
- [x] **По-оконные формы виджетов (v2.65.0)** — `WidgetForm` заменяет `LabForm` только для Widget Lab и живёт в `FORMS: [WidgetForm; FORM_SLOTS]`, по слоту на каждый встроенный `WinKind` (`form_slot`), поэтому состояние виджетов не пересекается между окнами. `form_load`/`form_msg` стали общими (`lab_form_load`/`lab_msg` остаются совместимыми обёртками); `form_check_toggle`/`form_checked`/`form_radio`/`form_radio_select` проводят клики и отрисовку для любого хозяина. Окно Network получает общий чекбокс `Remember settings` (y=208) с proof `[gui] widget Network/check Remember settings = on|off`.
- [x] **Общий роутинг клавиатуры виджетов (v2.66.0)** — `widget_key` стал host-generic: любое сфокусированное окно с таблицей виджетов (кроме Network, у которого остаётся `net_key`) направляет Tab/Backspace/Enter/печатные клавиши в свою форму через новые хелперы `form_focus_cycle`/`form_backspace`/`form_type_char`/`form_enter`/`form_menu`/`form_menu_set`/`form_focus`. Отрисовка текстовых полей и клики по виджетам работают через общее хранилище `form(host)`.
- [x] **Виджет-слайдер (v2.67.0)** — восьмой вариант `Widget`, `Widget::Slider` (трек + бегунок + `id` в форму хозяина в диапазоне `min..=max`): `draw_slider` рисует подпись, утопленный трек с залитой частью `BAR_ON`, бегунок `TEXT` и числовое значение; `slider_value_at` отображает x клика по треку в значение, `form_slider_set` сохраняет его, а `widget_click` логирует `[gui] widget <host>/slider <label> = <value>`. Значения живут в `WidgetForm.sliders: [u8; FORM_SLIDER_N]`. В Widget Lab добавляется слайдер `Volume` 0–100 (окно растёт до 460×332). Ещё открыто из v2.47.0: UTF-8 текстовый ввод и буфер обмена.
- [x] **Буфер обмена, UTF-8-поля и USB-модификаторы (v2.68.0)** — `Ctrl+C`/`Ctrl+X`/`Ctrl+V` копируют/вырезают/вставляют содержимое сфокусированного текстового поля через внутренний буфер ядра `CLIP` на 128 байт (`form_clip_copy`/`form_clip_cut`/`form_clip_paste`, proof `[gui] clipboard copy|cut|paste <n> bytes`); поля хранят целые UTF-8-скаляры, Backspace, каретка и отрисовка работают по скалярам (не-ASCII всё ещё рисуется как `?` до масштабируемого шрифта). В состоянии ввода появился `CTRL_DOWN` — он отслеживается по PS/2 `0x1D`/`0x9D` (включая `0xE0`-префиксные формы) и по байту модификаторов USB HID, что заодно возвращает Shift на USB-клавиатурах. Ещё открыто из v2.47.0: масштабируемый шрифт для не-ASCII глифов и WM-задача.
  `Widget::Radio` (круг + подпись + `group`/`value` в форму), присоединяется к
  набору: `draw_radio` рисует окружность и её точку, а `widget_click` выбирает
  значение (`lab_radio_select` снимает соседей по группе, доказательство
  `[gui] widget Widget Lab/radio <label> = <value>`). Две демо-радиокнопки
  (`DHCP` / `Static`) живут в Widget Lab; выбор хранится в `LAB_FORM.radios`.
  Ещё открыто из v2.47.0: по-оконное хранилище форм, UTF-8 текстовый ввод и
  буфер обмена.
- [x] **Расширение проводных NIC + укрепление стабильного интернета (v2.48.0)** —
  `nic::driver_kind()` заменяет диспетчеризацию только по vendor точной таблицей
  PCI vendor/device-id над шестивариантным `Kind`, а `Nic::init`/`net::init`
  поднимают первый **поддерживаемый** проводной NIC (логируя
  `nic <kind> <vid>:<did> mac=…` либо `nic unsupported …`). Новые бэкенды:
  `e1000e`/`igb` (общее ядро e1000), **virtio-net legacy** (split-virtqueue,
  used-кольцо на следующей границе 4 КиБ, `VIRTIO_NET_F_MAC`), **rtl8169**/8168
  (MMIO 16-байтные дескрипторы, замок `Cfg9346`, запуск `TPPoll.NPQ`), **AMD
  PCnet** (16-битный I/O, init-блок `SSIZE32` `BCR20=0x0102`, запуск `TDMD`).
  IPv4-клиент укреплён: обработка DHCP NAK, продление на T1 и rebind на T2
  (broadcast REQUEST) с **откатом на статику**, **восстановление при смене
  линка** (`net::poll` детектит фронт и перезапускает получение адреса),
  **стареющий ARP-кэш** (`ARP_TTL` = 5 мин) и экспоненциальный backoff проверки
  доступности (потолок 60 с). Ещё открыто: нет модели rtl8169 в QEMU для
  runtime-проверки и нет реального драйвера 802.11 Wi-Fi (без изменений).
- [x] **Сокетный слой IPv4 в ядре (v2.49.0)** — фиксированная таблица из
  `MAX_SOCKS = 8` дескрипторов (`aios-kernel/src/sock.rs`), каждый — либо
  connectionless **UDP**-эндпоинт (кольцо из 3 дейтаграмм, MTU 1024), либо
  минимальный **TCP** active-open сокет (`Closed`→`SynSent`→`Established`→
  `CloseWait`/`FinWait1`/`FinWait2`/`LastAck`→`TimeWait`; stop-and-wait,
  RX-кольцо 2048 байт, один TX-буфер `TCP_MSS`, 4 ретрансмита, фиксированное
  `TCP_WINDOW = 64240`). В `net` добавлены помощники маршрутизации
  (`now_ticks`, `bound_ip`, `next_hop`, `arp_resolve`, `emit_ipv4`,
  `l4_checksum`, `PROTO_TCP`) и диспетчеризация входящих TCP/UDP в `sock`;
  ring-3 достигает слоя через `SYS_SOCK_*` (id 9–15) с побайтовыми копиями
  через `memory::translate_user` и проверкой владения, а в shell добавлены `udp`/
  `http`. Дополнение по состоянию TCP-порта и серверная проверка — в v2.50.0
  (следующий пункт).
- [x] **Серверная сторона TCP + самотест через обратную петлю (v2.50.0)** —
  `listen`/`accept` завершают серверное направление сокетного слоя: входящий
  SYN выделяет дочерний слот с полем `parent` в `SynRecv`, отвечает
  ретранслируемым SYN-ACK и переводит в `Established` по финальному ACK клиента;
  закрытие слушателя освобождает его невыданных детей, а
  `SYS_SOCK_LISTEN`/`SYS_SOCK_ACCEPT` (id 16–17) открывают это для ring-3.
  `emit_ipv4` теперь отправляет кадры на привязанный IP / `127.0.0.1` в кольцо
  16 × 1472 байт, вычерпываемое `net::poll`, — так что новый самотест `socktest`
  проверяет UDP-круг и TCP connect/accept/echo/close на одной машине **без NIC**,
  закрывая часть пробела ручной проверки из v2.49.0. Ещё открыто: TCP-опции /
  window scaling / контроль перегрузки, backlog больше `MAX_SOCKS = 8`, UDP
  broadcast/multicast, а внешняя проверка по-прежнему зависит от моделей NIC в
  QEMU.
- [x] **Сокеты из ring-3 через обратную петлю (v2.51.0)** — сокетный слой теперь
  полноценный гражданин userspace: syscall `SYS_SOCK_ADDR` (id 18) отдаёт ring-3
  привязанный IPv4 (big-endian, `0`, пока адреса линка нет); `MAX_PID` и
  `MAX_TASKS` растут 6 → 7; пятая ring-3 демо-задача (программа E, слот 6,
  `aios-kernel/src/user.rs`) открывает два UDP-сокета на фиксированных портах
  40110/40111, узнаёт собственный IP и гоняет пинг-понг по обратной петле через
  сырой вентиль `int 0x80` (send `"ring3"` + recv с гейтом по длине, обратная
  нога `"ack!"`, вердикт `sock-e ok`; неудачные шаги ретраятся после короткого
  сна). Это закрывает userspace-половину пробела ручной проверки — fd в r8d/r9d
  и снимок IP в ebx переживают вентиль ядра, а строки serial `[sock]` доказывают
  вертикальный срез ring-3 → вентиль → таблица сокетов ядра → обратная петля →
  сокет ядра → вентиль → ring-3. Ещё открыто: TCP-опции / window scaling /
  контроль перегрузки, backlog больше `MAX_SOCKS = 8`, UDP broadcast/multicast, а
  внешняя проверка по-прежнему зависит от моделей NIC в QEMU.
- [x] **TCP из ring-3 через обратную петлю (v2.52.0)** —
  вторая нога демо сокетов доказывает *потоковую* сторону
  из userspace: программа E открывает два TCP-сокета
  (фиксированные локальные порты 40112/40113), слушает
  на серверной стороне (`SYS_SOCK_LISTEN`), connectит
  клиента (`SYS_SOCK_CONNECT` к снимку `SYS_SOCK_ADDR`),
  ждёт, пока `SYS_SOCK_ACCEPT` выдаст выросшего ребёнка
  (fd живут в r12d/r13d/r14d через вентиль), эхит `tcp`
  (3 байта) клиент→ребёнок и `ok` (2 байта) ребёнок→клиент
  с gated по длине ожиданиями `SYS_SOCK_RECV`, печатает
  `sock-t ok` и забирает ребёнка **двойным**
  `SYS_SOCK_CLOSE` (первый лишь шлёт FIN и паркует слот в
  `FinWait2`; второй забирает немедленно), так что таблица
  `MAX_SOCKS = 8` никогда не теряет слот между кругами.
  Слой теперь упражняется из ring-3 в обоих направлениях —
  дейтаграммном и потоковом — дополняя ring-0 `socktest`.
  Ещё открыто: TCP-опции / window scaling / контроль
  перегрузки, backlog больше `MAX_SOCKS = 8`, UDP
  broadcast/multicast, а внешняя проверка по-прежнему
  зависит от моделей NIC в QEMU.
- [x] **Сегментация TCP (v2.53.0)** — отправки
  больше одного сегмента больше не проваливаются:
  очередь передачи на сокет (кольцо `tx_q_head`/
  `tx_q_len`, 8 КиБ) принимает полезную нагрузку
  целиком, и новая `kick` выдаёт её на провод
  сегментами размера `TCP_MSS` с одним сегментом
  в полёте — `send` пинает первый, каждый ACK,
  завершающий сегмент в полёте (сравнение с
  `tx_seq + tx_len`, а не с `snd_nxt`, который теперь
  уходит вперёд провода), пинает следующий. Кольцо
  RX выросло 2048 → 8192, чтобы собиралась вся
  очередь. Самотест `socktest` получил фазу bulk:
  3000-байтная передача по шаблону (3 сегмента) с
  проверкой сборки и коротким эхом — две новые
  строки PASS/FAIL. Известный предел: `close`
  отбрасывает неотправленные байты очереди (поток
  обрезается на последнем переданном сегменте).
  Ещё открыто: TCP-опции / window scaling / контроль
  перегрузки, backlog больше `MAX_SOCKS = 8`, UDP
  broadcast/multicast, а внешняя проверка
  по-прежнему зависит от моделей NIC в QEMU.
- [x] **Контроль перегрузки TCP: учёт cwnd/ssthresh (v2.54.0)** —
  поля `Socket` `cwnd`/`ssthresh` отслеживают Reno-стиль аддитивного
  увеличения / мультипликативного уменьшения: `kick` растёт `cwnd` на
  каждый переданный сегмент, `tick` уполовинивает его после превышения
  лимита ретрансмита. Только учёт: отправки никогда не ограничиваются
  `cwnd` (доминирует stop-and-wait), поэтому поля не меняют поведение
  TCP. Window scaling **не** реализован (нет `wscale`, нет TCP-опций,
  фиксированный `TCP_WINDOW = 64240`). Ещё открыто: настоящий window
  scaling, ограничение отправок по `cwnd` и вывод состояния перегрузки
  через `SYS_SOCK_STATUS`.
- [x] **MAX_SOCKS увеличен 8 → 16 (v2.55.0)** — статическая
  таблица сокетов `SOCKS` теперь держит 16 записей вместо 8,
  позволяя больше одновременных TCP/UDP-сокетов. Все обращения к
  таблице (`open`/`bind`/`connect`/`accept`/`recv`/`send`/`close`
  `/status`/`owner`) переведены на новую константу; ни один путь не
  сломался, потому что проверка индекса `fd >= MAX_SOCKS` теперь
  допускает индексы 8‑15. Ещё открыто: UDP broadcast/multicast, а
  внешняя проверка по-прежнему зависит от моделей NIC в QEMU.
- [x] **UDP broadcast & multicast: веерная доставка (v2.56.0)** —
  подключение UDP-сокета к `255.255.255.255` делает его участником
  широковещания (флаг `broadcast`), а подключение к class‑D адресу
  (224.0.0.0/4) — участником multicast-группы; `deliver_udp` теперь
  получает адрес назначения кадра и раздаёт broadcast/групповые
  дейтаграммы **каждому** сокету-участнику на порту назначения, тогда
  как unicast-доставка по-прежнему матчит одного пира. `emit_ipv4`
  заворачивает `255.255.255.255`, направленные subnet-broadcast и
  class‑D назначения в кольцо обратной петли (`LOOP_DST`), поэтому
  новые фазы `socktest` broadcast/multicast (`udp bc` / `udp mc`)
  проверяют без NIC, что одна дейтаграмма доходит до всех
  приёмников. Ещё открыто: внешняя проверка по-прежнему зависит от
  моделей NIC в QEMU.
- [x] **Восстановление z-порядка закрытых окон (v2.38.31)** — закрывающееся
  окно записывает свой логический z-ранг (0 = низ, считается по открытым
  окнам ниже слота) в новую таблицу `CLOSED_Z`, а линия доказательства
  получает совместимый суффикс `[gui] close <label> (z <rank>)`; оба пути
  открытия (`spawn` и `spawn_client`, включая пересоздание из
  `present_client`) ставят окно через `place_window` — на запомненный ранг,
  если вид закрывался раньше (с логом `[gui] reopen <label> at z <rank>`),
  иначе наверх (прежнее поведение), попутно уплотняя дыры слотов в плотную
  последовательность снизу вверх. `leave()` очищает таблицу. Закрыта и
  последняя дыра фокус-стила: `spawn_client` теперь учитывает модальный гейт
  v2.38.30 — ring-3 клиент, presentующий во время диалога, не может
  создаться сфокусированным под ним. Проверено в QEMU (порт 45631): закрытие
  Uptime по `X`, когда окно **не** в фокусе (`(z 1)`), переоткрытие по
  иконке рабочего стола (`reopen … at z 1`), позиция в середине стека
  доказана обходом `f9` и по serial (`client` → `Welcome` → `Uptime`;
  старый порядок дал бы `Welcome` → `client` → `Uptime`), и пиксельно
  (client по-прежнему перекрывает заголовок Uptime в (640,340) на кадре f3).
- [x] **Слой виджетов: кнопки (v2.38.32)** — первый инкремент набора
  виджетов: плитки `Widget::Button` с координатами относительно окна
  (следуют за хостом при move/resize/maximize), объявленные в таблицах по
  видам (`widgets_for`, `WELCOME_WIDGETS`: System/Uptime/About/Close на
  Welcome), рисуемые поверх тела через `draw_widgets` (`BTN_BG`, при
  наведении — `BAR_ON`), с подсветкой, отслеживаемой на каждом движении
  курсора в `WIDGET_HOVER` (сверху вниз, заморозка под модалкой, очистка в
  `leave()`). `dispatch_click` проверяет плитки раньше любых событий
  клиента и пишет `[gui] widget <host>/<label> click`; `Open` пропускает
  фокус хоста (он зеркально исказил бы восстановленный v2.38.31 z-ранг),
  `CloseHost` идёт через `close_window` — введённый текст по-прежнему
  поднимает модалку v2.38.30. Проверено в QEMU (порт 45632): пиксели
  наведения (`BAR_ON` против `BTN_BG`), все четыре лога кликов по порядку,
  перекрёстное доказательство `reopen Uptime at z 1`, открытие и
  подтверждение модалки кнопкой Close.
- [ ] **Масштабируемые шрифты / раскладка** — пока только 8x8 PSF-глифы ASCII;
  добавить масштабируемый шрифт с кэшем отрисованных глифов, перенос текста
  и темизацию раскладки окон.
- [ ] **Цикл событий + таймеры** — сейчас GUI рисуется по таймеру
  `idle_loop` и после репортов мыши; приложениям нужен настоящий event loop
  (события paint/mouse/key/timer) с коалесценцией repaint'ов.
- [ ] **GPU-ускоренный blitting** — сейчас чистый software `fill_rect`;
  реальному десктопу на высоком разрешении нужен blitter (пока только VGA/
  линейный framebuffer).
- [ ] **Драйвер SMBus/I2C тачпада (известный OPEN-баг)** — путь PS/2 тачпада
  покрывает ноутбуки с легаси i8042-указателем; SMBus-only тачпады остаются `--`.
- [x] **Сетевые настройки, хостовые API link и обеспечение NIC (v2.84.0)**:
  исправлены вложенные обновления `dns`/`interfaces` в `aios-net-config`,
  стабилизирован xid DHCP и отфильтрованы устаревшие ответы, добавлены хостовые
  API адаптеров/recheck/lease, реальные `net recheck|apply|adapters|lease` и
  `driver nics`, общие ядерные форматтеры сети, классы NIC и токены возможностей
  AutoHAL, а также инвентарь NIC и команды `net` ядра. fmt/build/test/clippy
  рабочего пространства и check/clippy ядра проходят чисто; проверка NIC на
  реальном железе остаётся открытой.
- [x] **Укрепление после аудита (v2.84.0)**: единый источник всех видимых
      пользователю строк версии — `aios-kernel/src/version.rs`, `KeyPolicy`
      разделяет эффективные ключи блоков и информационные `system.*`/`boot.*`/
      `net.*`, `memory::translate_user` — единственный шлюз буферов `int 0x80`,
      а `scripts/flash-usb.ps1` и инструмент чистой сборки Limine/xorriso
      обновлены. Проверено: fmt/clippy, `cargo test --workspace` (1 824 пройдено
      / 0 провалено в 100 наборах), check/clippy ядра с `limine` и без,
      тесты `aios-kernel-run` 2/2, парсер PowerShell. Новый гибридный ISO/IMG
      здесь не собирался (нет внешних инструментов).

## Реализуемо силами одного микроядра (следующие вехи)

Double-buffer + damage, оконный syscall + композитор, набор виджетов —
этого достаточно, чтобы превратить демо-GUI в настоящую
оконную систему, пригодную для ring-3 приложений.
## Дорожная карта Web3-браузера (открытые задачи)

- [ ] События провайдера (`accountsChanged`, `chainChanged`) и более полный
      поток работы с аккаунтами (несколько аккаунтов, `eth_sendTransaction` с
      человекочитаемым диалогом подтверждения, оценка nonce/gas) вместо текущего
      read-only-поверхности + `personal_sign`.
- [ ] Поля комиссии EIP-1559 и квитанции транзакций: локальный кошелёк сейчас
      подписывает сообщения EIP-191 и не рассылает подписанные транзакции.
- [ ] Аппаратный кошелёк / источник ключей в стиле Ledger за тем же API EIP-1193;
      поставляемый кошелёк выводит один ключ через `aios_core::secrets`.
- [ ] WebView или запуск хост-процесса в bare-metal-десктопе `aios-kernel`, чтобы
      пункт Native Browser больше не указывал на `aios-gui`.

## Голосовой конвейер (2026-11-27)

Выполнено:
- Крейт `aios-voice` для захвата, STT и состояний с тестами на моках.
- Генерация EasyLang со строгой проверкой «только код» и офлайн-фолбэком.
- Host-вызовы WASM с проверкой возможностей и подтверждением через ACL сессии.
- Эндпоинты моста, `/ws/voice`, панель микрофона Studio и маркеры голоса в AI Console TUI.
- Интеграционный тест от мок-аудио до выполнения WASM в песочнице.
- Инвентарь аудиоустройств и драйверов в `aios-hal::audio`, отпечатки AutoHAL
  и встроенный аудиодрайвер, sound-события hotplug и эндпоинты моста.
- Ограниченный `script_diff()` передаётся в `AwaitingConfirmation`,
  `/api/v1/voice/status` и Studio до подтверждения.
- Подсказки по ключевым словам RU/EN в системном промпте LLM для предметных сценариев.
- Журнал host-вызовов дублируется в `FlightRecorder`, `TelemetryStore` и
  `<AIOS_DATA_DIR>/voice_audit.jsonl`, доступен через `GET /api/v1/voice/audit`.
- Стабильные аудио-идентификаторы: алиасы карт ALSA улучшают сопоставление с
  реальными PCI/USB, а устройства только с именем получают детерминированные ID
  с пометкой `id_source`.
- Гибкие настройки голосового ассистента: `AssistantSettings` сохраняются в
  `<AIOS_DATA_DIR>/voice_assistant.json`, `GET/PUT /api/v1/voice/settings`,
  настраиваемые capture/STT/confirmation/persona/workflow, и авто-одобрение
  возможностей без обхода проверок WASM и аудита.
- Управление генерацией и жёсткие запреты: язык ответа, `max_script_chars`,
  `max_capabilities`, детерминированный `prefer_offline` и
  `behavior.denied_capabilities`, проверяемые до подтверждения/выдачи токена
  и повторно при подтверждении ожидающего скрипта.
