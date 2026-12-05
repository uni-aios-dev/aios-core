# Журнал разработки AIOS

## Unreleased — настенные часы ядра из CMOS RTC (2026-12-03)

### Добавлено
- `aios-kernel/src/rtc.rs`: read-only драйвер CMOS RTC. `read()` возвращает
  разобранный `WallClock` (год/месяц/день/час/минута/секунда), защищается от
  окна update-in-progress сравнением двух подряд снимков, понимает режимы
  BCD/бинарный и 12/24 часа из `Status B` и отвергает неправдоподобные
  значения. Unit-тесты покрывают преобразование BCD, декодирование
  binary/BCD, валидацию и round-trip упаковки кэша. `read()` кэширует
  упакованное показание на одну тик-секунду (`TICKS`/`TIMER_HZ`), поэтому
  60-Гц перерисовка панели задач не делает CMOS port I/O в каждом кадре;
  неудачные чтения кэшируются так же, поэтому неотзывчивый RTC повторяется не
  чаще раза в секунду. `gui::enter` пишет одну доказательную строку загрузки:
  `[rtc] wall clock YYYY-MM-DD HH:MM:SS` или `[rtc] unavailable, clock falls
  back to uptime`.
- `aios-kernel/src/gui_settings.rs`: в окне Desktop Settings появляется
  четвёртый переключатель *24-часовой формат* (`clock_24h`), хранимый в
  существующем байте флагов (бит 3) и переключаемый кликом или `T`. Часы в
  трее и окно Clock показывают `hh:MM:SS AM`/`PM`, когда он выключен.
- `aios-kernel/src/rtc.rs`: `WallClock::weekday`/`weekday_name` вычисляют
  григорианский день недели (алгоритм Сакамото) из разобранной даты, и окно
  Clock теперь начинается с трёхбуквенного дня недели (`Fri 2026-12-04`).
  Unit-тест проверяет границы 2000-01-01, високосный 2024-02-29, 2026-12-04 и
  2099-12-31.

### Изменено
- `aios-kernel/src/gui.rs`: часы на панели задач теперь показывают реальное
  `HH:MM:SS` из RTC и откатываются к uptime по тикам, если RTC не
  стабилизируется; `tray_clock` общий для `draw_taskbar`/`hit_taskbar`. Окно
  Clock (переименовано из *Uptime*, пункт «Пуска» и кнопка Welcome теперь
  *Clock*) показывает дату и настенное время отдельными строками (окно 300 px
  обрезало совмещённую строку `YYYY-MM-DD  HH:MM:SS`), затем uptime и счётчик
  тиков; подсказка настроек теперь помещается в ширину окна
  (`Клавиши: ←→ ↑↓ C/G/W/T`). Доказательная строка настроек получает
  `fmt24=B`.
- `aios-kernel/src/main.rs`: зарегистрирован `mod rtc`.

### Проверка
- `cargo fmt --all`, `cargo build --target x86_64-unknown-none` и
  `cargo clippy --target x86_64-unknown-none` проходят без предупреждений.

### Исправлено
- `aios-kernel-run/src/main.rs`: `verify_hybrid_image` читал
  `head[0x9001..0x9006]` из буфера размером `0x9000` байт, поэтому каждая
  свежесобранная ISO паниковала сразу после `limine bios-install`. Буфер
  увеличен до `0xA000` байт; пересобранные `aios-kernel.iso` и USB-образ
  проходят гибридные проверки `0x55AA`/`CD001` и загружаются в QEMU в режиме
  legacy BIOS, логируя `[gui] settings defaults (no valid cmos)` и
  доказательную строку `[rtc] wall clock ...`.

## Unreleased — настройки рабочего стола в нативном ядре (2026-12-03)

### Добавлено
- `aios-kernel/src/gui_settings.rs`: сохраняемая модель настроек рабочего стола
  для bare-metal GUI — перечисления пресетов `Wallpaper` и `Accent`,
  `DesktopSettings` (`taskbar_clock`, `network_globe`, `cascade_windows`),
  живые аксессоры `settings()`/`set()`/`init()` и самопроверяемая запись,
  упакованная в свободные байты пользовательского CMOS `0x7B..=0x7E` (магия
  `0xD5`, упакованные обои/акцент, байт флагов, XOR-контрольная сумма) сразу
  после сетевого блока `0x40..=0x7A`. Включены unit-тесты pack/unpack.
- `aios-kernel/src/gui.rs`: окно `WinKind::Settings` Desktop Settings (пункт
  «Пуска» `Desktop Settings`, 440×320) с семью образцами обоев, семью
  образцами акцента и тремя переключателями; ввод
  `settings_click`/`settings_key` (мышь, стрелки, `C`/`G`/`W`); живые
  цветовые помощники и часы на панели задач.

### Изменено
- `aios-kernel/src/gui.rs`: константы `DESK_TOP`/`DESK_BOT`/`TITLE_ON`/`BAR_ON`
  стали живыми чтениями `desk_top()`/`desk_bottom()`/`title_on()`/`bar_on()`,
  поэтому смена обоев/акцента перерисовывает рабочий стол без перезапуска;
  `gs::init()` вызывается в `enter()`; `kind_rank` ставит Settings на ранг 7
  (клиенты 8+id); `spawn` учитывает `cascade_windows`;
  `draw_taskbar`/`hit_taskbar` резервируют место под необязательные часы
  uptime, а `hit_globe` учитывает `network_globe`.
- `aios-kernel/src/main.rs`: зарегистрирован `mod gui_settings`.

### Проверка
- `cargo fmt --all`, `cargo build --target x86_64-unknown-none` и
  `cargo clippy --target x86_64-unknown-none` проходят без предупреждений.

## Unreleased — сохраняемые настройки рабочего стола (2026-12-03)

### Добавлено
- `aios-gui/src/desktop_settings.rs`: сохраняемая модель `DesktopSettings` (пресет обоев, акцент RGB, масштаб всего интерфейса `ui_scale`, переключатели/размер ярлыков рабочего стола, видимость групп трая, поведение окон) с перечислением пресетов градиента `Wallpaper`, построителем живого градиента, нормализацией границ и JSON-хелперами загрузки/сохранения/сессии в `<AIOS_DATA_DIR>/desktop_settings.json` и `<AIOS_DATA_DIR>/desktop_session.json`. Опциональная сессия запомненных окон.
- `aios-gui/src/tabs/settings.rs`: полноценное окно Настроек рабочего стола (`F11`) с образцами обоев, пресетами акцента и своим color picker, ползунком масштаба интерфейса, переключателями рабочего стола/панели задач/окон, живым JSON-превью, действиями сохранения и сброса к значениям по умолчанию и строкой статуса с путём хранения и состоянием несохранённых изменений.
- `aios-gui`: окно `DesktopApp::Settings` (кнопка `⚙` на панели задач, пункт «Пуск» `Настройки` и `F11`); значки ярлыков приложений на рабочем столе с настраиваемым размером; локальные часы на панели задач; производная от акцента тема `AiosTheme::from_settings`; хелперы `DesktopApp::icon()`/`short_label()`; зависимость `chrono` для локальных часов.

### Изменено
- `aios-gui/src/app.rs`: состояние настроек/темы, `desktop_startup()` с загрузкой сохранённых настроек и опциональной сессии окон из `main`, применение изменений на лету, явное сохранение, немедленная запись при сбросе, автосохранение несохранённых правок и сессии окон при выходе из GUI, настраиваемый каскад окон и рендер каждой группы трая только когда она включена.
- `aios-gui/src/theme.rs`: `AiosTheme` теперь `Clone` и выводит цвет выделения из настроенного акцента.
- `aios-gui/src/voice.rs`: программа `Настройки` теперь информационное уведомление с указанием `F11` / `⚙` вместо попытки запуска внешнего менеджера настроек.

### Тесты
- `aios-gui`: **41 проходящий тест** (было 33), добавлены сериализация настроек, нормализация масштаба, сессия окон, доступность `F11`/«Пуска», а также проверка уникальности значков и коротких подписей ярлыков.

### Верификация
- `cargo fmt --all`, `cargo check -p aios-gui`, `cargo test -p aios-gui` (41 passed), `cargo clippy -p aios-gui --all-targets -- -D warnings` и `cargo check -p aios-gui --no-default-features` проходят.

## Unreleased — гибкие настройки голосового ассистента (2026-12-01)

### Добавлено
- `aios-voice/src/config.rs`: постоянные `AssistantSettings` для голосового конвейера с `CaptureSettings`, `SttSettings`, `BehaviorSettings` и `PersonaSettings`; `SttEnginePreference::{Auto,Local,Cloud,Disabled}` и `ConfirmationMode::{Always,WhenPrivileged,Never}`; JSON-сохранение в `<AIOS_DATA_DIR>/voice_assistant.json` с валидацией, нормализацией и атомарной записью.
- `aios-voice`: `VoicePipeline` учитывает настройки (`with_parts`, `from_settings`, `update_settings`, `settings`, `capture_is_active`); конфиг захвата применяется при следующем старте, STT-движок пересобирается сразу, обновления отклоняются во время активного захвата; отключённый ассистент отклоняет старт/транскрибацию/текстовый ввод.
- `aios-bridge`: аутентифицированные `GET/PUT /api/v1/voice/settings`; DTO `VoiceSettingsResponse` и `VoiceSettingsUpdateRequest`; runtime применяет и сохраняет настройки через `VoiceRuntime`.
- Поведение выполнения: политика подтверждения (`always` / `when_privileged` / `never`, по умолчанию `when_privileged`), опциональные `auto_approve_capabilities` для режима `when_privileged` (канонические имена `CAP_*` или алиасы, без обхода проверок возможностей WASM/аудита), `save_workflows` и `max_generation_attempts`.
- Настройки STT: выбор движка, язык, опциональный каталог локальной модели, cloud URL/model/timeout/max audio bytes; API-ключи STT остаются в `AIOS_STT_API_KEY` / `aios_core::secrets`, а не в JSON настроек.
- Персона: `assistant_name` и `extra_system_prompt`, добавляемый после встроенных правил EasyLang; проверка «только код» остаётся границей безопасности. `BorrowedLlmScriptLlm`/`LlmScriptLlm` получили `with_system_prompt`.
- Настройки генерации: `generation.language` (`auto`/`russian`/`english`), `max_script_chars` (1000–64000), `max_capabilities` (1–32) и `prefer_offline`; мост проверяет лимиты после генерации и повторно при подтверждении ожидающего скрипта, добавляет языковую подсказку в системный промпт и может выбрать детерминированный офлайн-генератор.
- Жёсткие запреты: `behavior.denied_capabilities` блокируют сгенерированные скрипты независимо от режима подтверждения до подтверждения/выдачи токена и перепроверяются при `confirm:true`; конфликты с `auto_approve_capabilities` (включая `CAP_ALL`) отклоняются валидацией настроек.
- Редактор Assistant settings в AIOS Studio теперь показывает язык ответа, лимиты скрипта/возможностей, предпочтение офлайн-генерации и жёстко запрещённые возможности.
- `aios-voice::stt::Language` и `config::ResponseLanguage` сериализуются в нижнем регистре (`auto`/`russian`/`english`) и принимают `ru`/`en` и старые имена с заглавной буквы, поэтому значения Studio и API согласованно проходят roundtrip.
- `aios-security::Capability::from_name` разбирает канонические, короткие и алиасные имена возможностей для валидации настроек.
- Unit-тесты bridge voice для roundtrip/валидации настроек runtime, политики подтверждения, композиции промпта персоны/генерации, лимитов и жёстких запретов `validate_generated`, повторной проверки подтверждения, serde-алиасов языков и обработчиков `GET/PUT /api/v1/voice/settings`.
- Router-level интеграционные тесты (`aios-bridge/src/server.rs`) проверяют обязательность auth и roundtrip `GET/PUT /api/v1/voice/settings` через `build_router` + `tower::ServiceExt::oneshot`; `build_router` вынесен для тестируемой композиции роутера. Дополнительные router-тесты покрывают 401 без auth для voice status/audit/settings/start/stop/transcribe/execute-text, 200 с auth для чтения status/audit, валидацию/disabled-setting поведение execute-text (`VOICE_TEXT_INVALID`, `VOICE_DISABLED`), capture/transcribe валидацию (`VOICE_CAPTURE` при stop без capture, `VOICE_AUDIO_EMPTY`, успешный transcribe валидного raw s16le PCM через mock STT), а также поведение start (отказ при disabled setting, успешный start mock capture при enabled).
- Панель Voice Control в AIOS Studio: редактор Assistant settings загружает/сохраняет `AssistantSettings` через `GET/PUT /api/v1/voice/settings` (поля capture/STT/behavior/persona).

### Проверено
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (0 ошибок)
- `python scripts/check_unsafe_safety.py HEAD`

## Unreleased — медиавоспроизведение в нативном браузере (28.11.2026)

### Добавлено
- WebView на wry теперь явно включает `with_autoplay(true)` и
  `with_background_throttling(BackgroundThrottlingPolicy::Disabled)`, поэтому
  `<video>` и `<audio>` продолжают играть, когда окно-компаньон теряет фокус.
- Встроенная страница проверки медиа (`aios-gui/src/tabs/media_test.html`),
  доступная из вкладки Browser: встроенное SVG-изображение, встроенный WAV-аудио
  фрагмент с кнопкой воспроизведения и сетевой MP4-ролик с постером и кнопкой
  снятия mute.

### Проверено
- Сборка workspace, тесты, clippy и fmt остаются зелёными (детали проверки Web3 —
  в предыдущей записи).

## Unreleased — полноценный браузер с Web3-провайдером и кошельком (28.11.2026)

### Добавлено
- Новый крейт `aios-web3`: типы запросов/ответов EIP-1193, таблица встроенных
  EVM-сетей, локальный кошелёк secp256k1 (подпись EIP-191, адреса EIP-55),
  разрешения по origin, одноразовое одобрение подписи и RPC-пересылка с
  SSRF-политикой.
- `window.ethereum` внедряется в нативный WebView через
  `with_initialization_script()`; мост `window.ipc.postMessage()` →
  `Web3Host::handle_wire()` → `window.__aiosWeb3Resolve()` завершает запрос.
  Поддерживаются `eth_requestAccounts`, `eth_accounts`, `eth_chainId`,
  `eth_getBalance`, `eth_call`, `personal_sign`, `wallet_getChains`,
  `wallet_switchEthereumChain` и `wallet_addEthereumChain`.
- Встроенный браузер Boa использует тот же скрипт провайдера и предоставляет
  read-only мост `__aiosWeb3Invoke()`; подпись и смена сети возвращают ошибки
  EIP-1193 с указанием на нативный браузер.
- Хост-GUI: окно Web3 Wallet (`F10`) с адресом, выбором сети и локальной
  страницей проверки провайдера; браузер `F7` открывается с общим Web3-хостом.
  Пункт «Пуска» теперь честно описывает полноценный браузер и кошелёк.
- Записи ядерного «Пуска» Native Browser/Браузер честно сообщают, что полный
  браузер и Web3-кошелёк работают в `aios-gui` (`cargo run --bin aios-gui`).

### Проверено
- 8 новых модульных тестов `aios-web3` (адрес по известному вектору, длина
  подписи, разрешения, отказ во встроенном режиме, одноразовое одобрение,
  round-trip через wire) и существующий тест модуля провайдера.
  `cargo build --workspace`, `cargo test --workspace` и
  `cargo clippy --workspace --all-targets -- -D warnings` проходят чисто.

## Unreleased — базовый снимок крышки и живые хост-датчики (28.11.2026)

### Добавлено
- Хост-проба в Windows в `power_mgr`: `GetSystemPowerStatus` для батареи/AC и
  кэшированный на 5 с запрос WMI `MSAcpi_ThermalZoneTemperature` для самой
  горячей зоны CPU. Состояние крышки в Windows остаётся `None`: переключатель
  живёт в ACPI EC и относится к детектору ядра.
- `SysControlHub::poll_power()` явно пересэмплирует бэкенд и запускает
  гувернёр; TUI, GUI, REST `/api/v1/sys/status` и консольная команда
  `hub status` вызывают его перед публикацией кэшированного снимка.

### Исправлено
- `lid::init()` ядра теперь захватывает дамп RAM EC в `BASELINE` через
  `ec::probe(snapshot)`, а кольцо скана ограничено числом ответивших байт.
  Непрочитанный (нулевой) оффсет EC больше не может быть принят за ложный
  переход крышки. Добавлен `LID_OPEN_LEVEL` для плат с инверсным сигналом
  и `raw=` в логе флипа для калибровки полярности.
- Снимки состояния хоста больше не застывают на 0 °C / без троттлинга в Windows.

### Проверено
- 3 новых модульных теста покрывают разбор вывода WMI, декодирование Win32
  `SYSTEM_POWER_STATUS` и путь опроса hub: `cargo test -p aios-sys-control` —
  58 тестов. Clippy workspace, сборка ядра и clippy ядра чистые. Реальные
  чтения DTS и полярность крышки требуют проверки на ноутбуке.

## Unreleased — стабильные идентификаторы аудиоустройств (27.11.2026)

### Добавлено
- `AudioIdSource` и `AudioDevice::id_source` различают ID от ОС, детерминированные
  синтетические ID и неизвестное состояние; старые сериализованные записи
  по умолчанию получают `"unknown"`.
- `stable_ids_for_name()` выводит стабильные vendor/device id из нормализованного
  имени и шины, сохраняя реальный vendor id для известных производителей.
- Драйверные записи Linux получили алиасы ALSA из `/proc/asound/cards`, связанные
  через `/sys/class/sound/cardN/device`; WMI-записи добавляют алиасы имени и
  производителя. `annotate_devices()` выбирает запись с лучшей оценкой, а не
  первое совпадение подстроки.

### Исправлено
- Устройства, открывающие только имя, больше не имеют нулевых vendor/device id;
  их ID стабильны между загрузками и явно помечены как синтетические.

### Проверено
- 6 новых модульных тестов покрывают детерминированность ID и подсказки
  производителя, разбор алиасов ALSA, выбор лучшей записи, сохранение
  реальных ID и обратную совместимость serde. `cargo test --workspace` — 1913
  проходящих тестов; fmt, clippy и проверка unsafe чистые.

### Добавлено
- `aios_builder::diff::script_diff()`: ограниченный LCS-diff с лимитами строк
  и длины; передаётся в `VoiceEvent::AwaitingConfirmation` и в
  `VoiceStatusResponse.script_diff` до подтверждения привилегированного скрипта.
- Подсказки по ключевым словам RU/EN в `ScriptGenerator::SYSTEM_PROMPT` для
  `net_check`, `browse`, `console_cmd` и `notify`, закреплённые тестом.
- Защищённые host-вызовы берутся из `audit_log` WASM и пишутся в
  `FlightRecorder` (`Syscall`), `TelemetryStore` (`voice.host_calls`) и
  добавочный файл `<AIOS_DATA_DIR>/voice_audit.jsonl`; аутентифицированный
  `GET /api/v1/voice/audit` возвращает последние записи.
- Studio отображает ожидающий diff скрипта и аудит host-вызовов последнего
  выполнения, включая поля `/api/v1/voice/status` `script_diff` и `host_calls`.

### Исправлено
- Ожидающий diff теперь проходит через подтверждение, а не пересчитывается после
  выполнения, поэтому подтверждённый скрипт не может тихо отличаться от показанного.

### Проверено
- Новые тесты покрывают построение и ограничения diff, подсказки промпта,
  ограничение аудиозаписей, дописывание/чтение JSONL-хвоста и поля DTO статуса.
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` (1907 тестов) и `scripts/check_unsafe_safety.py HEAD` чистые.

## Unreleased — обнаружение аудиоустройств и драйверов (27.11.2026)

### Добавлено
- `aios-hal::audio`: `AudioDirection`, `AudioBus`, `AudioDevice`, `DriverRecord`,
  `detect_audio_devices()`, `has_microphone()` и `bus_from_name()`. Активные
  входные/выходные устройства берутся из `cpal`, данные о драйверах — из sysfs
  Linux (PCI-класс `0x04`, USB-аудиокласс `03`) или из `wmic sounddev` в Windows.
- `HardwareProfile::audio_devices` передаёт инвентарь через IPC, HAL пишет его
  в лог обнаружения, а `aios-console` выводит строку `audio`.
- AutoHAL распознаёт аудиоустройства: `BusType::Audio`, `BusHint::Audio`,
  сигнал hotplug `/sys/class/sound`, `AUDIO_WAT` и встроенный драйвер
  `driver.audio.generic` по PCI-классу мультимедиа.
- Эндпоинты моста `GET /api/v1/audio/devices` и `POST /api/v1/audio/rescan`
  возвращают устройства, наличие микрофона и число найденных драйверов под
  bearer-авторизацией.

### Исправлено
- Аудиоустройства отсутствовали в профиле железа, отпечатках AutoHAL, каталоге
  встроенных драйверов и hotplug-уведомлениях; голосовой конвейер знал только,
  есть ли устройство ввода по умолчанию.

### Проверено
- Новые модульные тесты покрывают вывод шины по имени, объединение данных
  драйвера, разбор вывода WMI, аудио-отпечатки и каталог, классификацию
  нативных событий, сериализацию инвентаря консоли и DTO моста. Реальное
  аудиооборудование не требуется.

## Unreleased — устранение остаточных panic-путей (27.11.2026)

### Изменено
- `Scheduler::with_aging_threshold` и `with_time_slice` ограничивают ноль значением
  `1 мс`; деление при старении всегда использует ненулевой порог, а взвешенный
  слайс считается через `saturating_mul`, поэтому `sched aging 0` и
  `sched quantum <u64::MAX>` не паникуют и не крутятся с нулевым слайсом.
- Исполнители кластера восстанавливают отравленные мьютексы планировщика/состояний
  при каждом обращении, включая засевание состояния mock и реальные
  spawn/kill/priority/status.

### Исправлено
- Преобразование JS → Rust принимало любой `length` объекта и приводило его к
  `usize`, поэтому `eval_js` с огромным `length` мог зависнуть или исчерпать
  память. Массивом считаются только конечные неотрицательные значения,
  а материализация ограничена 10 000 элементов.
- Остаточные P2-проблемы из `BUGS.ru.md` закрыты. P0/P1/P2 после аудита URL и
  panic-путей не осталось; давний page fault в ring 0 по-прежнему открыт.

### Проверено
- `cargo fmt --all -- --check`: чисто. `cargo clippy --workspace --all-targets --
  -D warnings`: 0 предупреждений.
- `cargo test --workspace`: 1 865 пройдено / 0 провалено в 100 наборах.
  `python scripts/check_unsafe_safety.py HEAD`: новых unsafe-блоков без
  комментария `// SAFETY:` нет.
- Новые тесты: нулевой порог старения, слишком большой слайс, ограничение длины
  JS-массива и восстановление после отравления для обоих исполнителей.

## Unreleased — обход SSRF через headless-браузер моста (27.11.2026)

### Добавлено
- `BrowserConfig::for_untrusted()` задаёт профиль браузера для URL от вызывающего:
  `headless_fallback` и `execute_scripts` отключены, приватные цели запрещены,
  а единственным путём загрузки остаётся усиленный `NetworkClient`.

### Изменено
- `/api/v1/browse` теперь создаёт движок через `BrowserConfig::for_untrusted()`,
  а не через `BrowserConfig::default()`.

### Исправлено
- Аутентифицированный вызывающий мог обойти SSRF-политику браузера: публичная
  страница, похожая на JS-shell, запускала нативный headless-браузер, который
  заново переходил по URL, резолвил DNS, сам следовал редиректам и выполнял
  скрипты вне проверенного пути. Мост больше не вызывает этот fallback для
  пользовательских URL. Аудит конфигурации URL не нашёл других удалённо
  управляемых сетевых целей; оставшиеся локальные panic-пути зафиксированы
  в `BUGS.ru.md`.

### Проверено
- `cargo fmt --all -- --check`: чисто. `cargo clippy --workspace --all-targets --
  -D warnings`: 0 предупреждений.
- `cargo test --workspace`: 1 860 пройдено / 0 провалено в 100 наборах.
  `python scripts/check_unsafe_safety.py HEAD~1`: новых unsafe-блоков без
  комментария `// SAFETY:` нет.
- Новые тесты: граница конфигурации browse в мосте и `BrowserConfig::for_untrusted()`.

## Unreleased — усиление безопасности моста, браузера и секретов (27.11.2026)

### Добавлено
- `aios_core::secrets`: единый resolver секретов (`AIOS_<NAME>_SECRET` →
  `<data_dir>/secrets/<name>.key` → CSPRNG). Встроенные в код секреты
  issuer/heartbeat в `aios-gui`, `aios`, `aios-console`, `aios-autohal`,
  `aios-tui`, `aios-daemon` и `aios-watchdog` удалены.
- Аутентификация `aios-bridge` использует PBKDF2-HMAC-SHA256 (100 000 итераций),
  соль на пользователя, constant-time сравнения и блокировку после 5 неудач
  на 5 минут; `BridgeError::Unauthorized` / `TooManyRequests` дают HTTP 401/429.
  Десять новых тестов покрывают эти случаи.
- `AuthStore::login` теперь использует общий `validate_credentials()` с
  `register`: имена 3–64 байта и пароли 12–1024 байта отклоняются до PBKDF2,
  а учёт неудачных входов очищается и ограничен 10 000 записей (два новых теста).
- DTO `aios-bridge` ограничивают размеры: `MAX_PROMPT_CHARS`,
  `MAX_SYSTEM_PROMPT_CHARS`, `MAX_WORKFLOW_PROMPTS`, `MAX_TOKENS`,
  `MAX_WASM_BASE64_CHARS` и `MAX_WASM_BYTES` (четыре новых теста).
- `BrowserConfig::allow_private_targets` и `max_response_bytes` (по умолчанию
  8 МиБ) делают SSRF-политику браузера явной и настраиваемой.
- `scripts/check_unsafe_safety.py` и шаг CI требуют комментарий `// SAFETY:`
  для каждой новой строки с `unsafe`; существующие unsafe-блоки boot/ICMP
  задокументированы.
- `BridgeContext::with_auth()` внедряет изолированный `AuthStore`; E2E-тест моста
  теперь использует временный каталог данных и пароль, соответствующий политике.

### Изменено
- `require_auth` по умолчанию закрывает `/api/*` и `/ws/*`; WebSocket всегда
  требует bearer-токен, регистрация включается явно через `with_signup(true)`
  или `AIOS_BRIDGE_ALLOW_SIGNUP=true`, CORS работает по fail-closed.
- Отравленные мьютексы восстанавливаются (201 вызов `lock().unwrap()` в 21
  production-файле) вместо паники в долгоживущих сервисах.
- Бинарники блоков при загрузке/hot-swap ограничены каноническими путями внутри
  `AIOS_BLOCKS_DIR`.
- `NetworkClient` выполняет редиректы вручную и проверяет схему/DNS/IP на каждом
  hop (только HTTP(S), без loopback/private/link-local/non-global без явного
  включения); тела ответов читаются потоком под жёстким лимитом байт. DNS-имена
  привязываются к проверенным адресам на время запроса, что закрывает окно
  rebinding, а сборка HTTP-клиента теперь падает явно вместо тихого отката к
  `reqwest::Client::default()`.
- Проверены прямые `reqwest`-клиенты в `aios-llm`, `aios-search`, `aios-store`
  и `aios-autohal`: URL приходят только из конфигурации/окружения оператора или
  фиксированных провайдерных значений, а DTO моста не содержат полей `api_url`
  или store URL — удалённо управляемого SSRF-пути не найдено.
- `HostBackend::executor` теперь `Option`; сбой WASM-песочницы больше не роняет
  запуск. `exec` консоли запрещён по умолчанию, пока программа не указана в
  `AIOS_CONSOLE_EXEC_ALLOWLIST`.
- `Sandbox::compile_any` больше не вызывает `unsafe Module::deserialize` для
  внешних байт.
- `AGENTS.md` описывает новые правила безопасности.

### Исправлено
- Предсказуемые/жёстко заданные секреты, обход путей через `wasm_path`,
  небезопасная десериализация WASM, паники при запуске и отравленных блокировках,
  неограниченные промпты/воркфлоу/бюджеты токенов/загрузки WASM, SSRF через
  редиректы или приватные адреса, случайно публичные WS/регистрация/CORS, а также
  удалённый DoS логина через слишком длинные учётные данные и неограниченный учёт
  неудачных входов.

### Проверено
- `cargo fmt --all -- --check`: чисто. `cargo clippy --workspace --all-targets --
  -D warnings`: 0 предупреждений.
- `cargo test --workspace`: 1 858 пройдено / 0 провалено в 100 наборах
  (на 34 теста больше предыдущего счёта).
  `python scripts/check_unsafe_safety.py HEAD~1`: новых unsafe-блоков без
  комментария `// SAFETY:` нет.

## Unreleased — ACL по путям и реальный ICMP ping (27.11.2026)

### Добавлено
- `aios-vfs::security` добавляет `VFS_READ_CAP` / `VFS_WRITE_CAP`, `PathScope`,
  `PathAclRule` и `PathAcl` с `grant` / `revoke` / `check` / `require` /
  `rules`. `AiosVfs::with_path_acl()` разделяет одну политику с хостом и
  проверяет её после `canonicalize_inside` при каждой операции чтения/записи;
  пока у права нет правил, оно открыто, а побеждает самая специфичная область
  (запрет на потомке перекрывает разрешение на родителе).
- `aios-net::icmp` добавляет реальный ICMPv4 `ping()`: контрольная сумма RFC 1071,
  построение echo-запроса, проверенная разборка ответа, резолв IPv4, измерение RTT
  через `Instant` и `PingReport` с TTL, размером и процентом потерь. В Windows
  используется `IcmpSendEcho`, в Unix — ICMP-датграмный сокет с откатом на raw;
  IPv6 явно отклоняется, а не подменяется TCP connect.
- `aios-console` получает `PingControl`, `PingReplyInfo` и `PingReportInfo` в
  `control.rs`. `HostBackend` реализует `console acl grant|revoke <cap> <path>`
  поверх общего `PathAcl` и `console ping <host>` поверх `IcmpPingControl` по
  умолчанию; `set_path_acl()` и `set_ping_control()` — точки внедрения для тестов.

### Изменено
- `acl` и `ping` больше не значатся недоступными: `unavailable.rs` объясняет
  только `jobs|fg|bg` (нет внедрённого `JobControl`) и `fm` (нет внедрённого
  `FileManagerControl`).

### Проверено
- Проходят 35 тестов `aios-vfs`, 57 тестов `aios-net` и 71 хостовый тест
  `aios-console`; `cargo fmt --all`, `cargo clippy --workspace --all-targets --
  -D warnings`, `cargo test --workspace` зелёные.

## Unreleased — диагностика page fault в ring 0 (26.11.2026)

### Добавлено
- `aios-kernel/src/interrupts.rs` добавляет `fatal_fmt(code, Arguments)`;
  `fatal_with` и кадровая `fatal` делегируют ему, поэтому один отчёт попадает
  в serial, консоль F8 и framebuffer. `#PF` из ring 0 теперь рисует на экране
  `PAGE FAULT <class> addr=0x.. ip=0x.. err=0x.. rsp=0x..` вместо просто
  `PAGE FAULT` — краш после долгой работы можно диагностировать без кабеля COM1.
  `pf_kind(err)` разбирает биты кода ошибки x86 в классы
  `READ/WRITE/FETCH-NOT-PRESENT`, `WRITE-PROTECTED` и `USER-*`. Page fault из
  ring 3 по-прежнему уходит в `fault::intercept` и диалог сбоя.

### Изменено
- Пять тестов `#[cfg(test)]` в `interrupts.rs` покрывают классы кодов ошибок.
  Исходники ядра проходят rustfmt через `cargo fmt --manifest-path
  aios-kernel/Cargo.toml` (отдельное ядро не входит в workspace `cargo fmt --all`).

### Проверено
- Подготовлен диагностический образ
  `aios-kernel-run/out/aios-kernel-usb-limine-v284-pfdiag.img` (`4 683 776` байт,
  SHA-256 `3DB811A1…E62F9F9F…43692E9`; ELF ядра `1 046 488` байт, SHA-256
  `BD2D6AEE…C95CDB02`) заменой ELF в LBA 32 образа с GUI-исправлением. Legacy BIOS
  QEMU дошёл до `scheduler online`, 4 МиБ backbuffer GUI и чистых self-тестов
  кучи/пейджинга без `FATAL`.
- **Физическая прошивка:** после явного согласия диагностический образ заменил
  образ с GUI-исправлением на Disk 3 (`boot/out/flash-pfdiag-disk3.log`).
  Независимый read-back всего диска (`boot/out/verify-pfdiag-disk3.log`)
  подтверждает полный SHA-256, ELF в LBA 32 `7F 45 4C 46`, хеш полезной нагрузки
  `BD2D6AEE…C95CDB02`, размер записи `1 046 488`, MBR `55 AA` и меню. Дополнительный
  шаг `ReadFile(LBA32)` в самом скрипте прошивки упал на повторно используемом
  handle после цикла SHA; независимый верификатор прошёл, значит записанный образ
  корректен.

### Открытое
- Краш на реальном железе после долгой работы с `code=0x20000000` ещё не разобран;
  для следующего воспроизведения нужна новая строка `addr/ip/err/rsp` на экране.

## v2.84.0 - Укрепление после аудита (26.11.2026)

### Добавлено
- `aios-kernel/src/version.rs` определяет `SEMVER` и `KERNEL` через
  `env!("CARGO_PKG_VERSION")`; boot-баннер/строка конфига, отчёты panic/fatal,
  статус TUI/About/`ver`, заголовки GUI About/окон и превью Files берут эти
  константы. `aios-kernel/Cargo.toml` (`2.84.0`) — единственный источник
  версии; в `aios-kernel/src` не осталось устаревших захардкоженных строк
  `v2.x.y`, кроме намеренных идентификаторов.
- `aios-kernel/src/config.rs` добавляет `KeyPolicy { Effective, Informational }`,
  `policy(key)`, `validate_informational()` и `Summary.invalid_values`; лог
  `[cfg] key = "value" (layer, effective|informational)` и сводные счётчики
  теперь честно показывают, применяется ли ключ. Эффективны только
  `blocks.<name>.rights` / `blocks.<name>.fuel`; `system.*`, `boot.*`, `net.*` и
  неизвестные ключи разбираются, проверяются и логируются с источником, но не
  применяются. Проверяются булевы `boot.debug` / `net.dhcp` и положительное
  целое `net.mtu`: некорректные значения вызывают предупреждение и учитываются;
  таймер, куча и версия остаются фактами сборки. Штатные шаблоны в
  `boot/assets/aios/config/*` обновлены, копии в `boot/out` побайтово совпадают.
- `aios-kernel/src/memory.rs` добавляет `USER_SPACE_LIMIT`
  (`0x0000_8000_0000_0000`), `user_range()`,
  `translate_user(virt, len, write)` и `walk_user_leaf()` — единственный шлюз
  буферов `int 0x80`. Отвергаются null при `len > 0`, upper-half/не-canonical
  адреса и переполнение `virt + len`, а также неотображённые, только супервизор
  и read-only страницы при записи. `PRESENT|USER` проверяется на всех уровнях
  (включая huge pages), `WRITABLE` — при записи. `syscalls.rs` возвращает
  `Option` из `user_read`/`user_write`, делает `write_user_string` устойчивым к
  переполнению, возвращает `u64::MAX` для некорректных буферов сокета и один
  раз проверяет весь диапазон; запросы/буферы/заголовки `SYS_GUI` CREATE
  проверяются, а `draw_client()` повторно проверяет каждый композит.
  `memory::translate` по-прежнему только для ядра/драйверов/DMA.
- `scripts/flash-usb.ps1` теперь блокирует и размонтирует тома
  (`FSCTL_LOCK_VOLUME` / `FSCTL_DISMOUNT_VOLUME`), открывает
  `\\.\PhysicalDriveN` через `FileMode.Open` + `FileShare.ReadWrite`, пишет
  выровненные по 512 байтам блоки с дополнением до сектора, вызывает `Flush($true)`,
  ограничивает `Update-Disk` и `pnputil /rescan-disks` через
  `AIOS_FLASH_RECOVERY_TIMEOUT` (по умолчанию 30 с), ждёт готовности без зависания
  на `ERROR_NOT_READY` и проверяет полный SHA-256 чтения образа назад и MBR
  `55 AA`. При перезапуске с повышенными правами весь вывод пишется в один лог
  `%TEMP%`, который родительский процесс выводит один раз.
- `aios-kernel-run/src/main.rs` разбирает `[package] version` из
  `aios-kernel/Cargo.toml`, выводит текущую подпись меню `v<major>.<minor>+`
  (`v2.84+`), размещает текущий и резервный ELF, пишет двухпунктовое меню
  Limine, удаляет устаревший ISO и проверяет MBR `55 AA` и ISO9660 `CD001` в ISO
  и USB IMG. Резервный ELF по умолчанию — `out/aios-kernel-v279.elf`, если он
  есть; в чистых клонах нужен настоящий ELF через `AIOS_FALLBACK_KERNEL`, а
  `AIOS_FALLBACK_VERSION` по умолчанию `v2.79`. Чистая пересборка гибридного
  образа здесь не выполнялась: `xorriso.exe` и бинарники Limine отсутствуют,
  а текущая физическая флешка остаётся только для Legacy BIOS, пока её не
  перезапишут чистым образом.
- `aios-kernel/src/console.rs` добавляет `TEXT_ADVANCE = GLYPH_W + SCALE` как
  единственный горизонтальный шаг для boot-консоли, panic-экрана, TUI и GUI.
  `aios-kernel/src/tui.rs` добавляет `set_text_clip` / `clear_text_clip`, а
  `aios-kernel/src/gui.rs` задаёт отсечение по поверхности через
  `set_surface_clip` и добавляет `...` для длинных подписей через `fit_label` /
  `short_label`.

### Исправлено
- `scripts/flash-usb.ps1` завершает SHA-256 через `New-Object byte[] 0` вместо
  `[byte[]]::Empty` (в Windows PowerShell 5.1 это `$null`), поэтому проверка
  чтения больше не падает после записи. Перезапуск с повышением использует один
  параметр `-Log` вместо `-RedirectStandardOutput`/`-RedirectStandardError`,
  несовместимых с `-Verb RunAs`; родитель выводит лог один раз, убирая дубли
  `[FAIL]`.
- Проверено на Disk 3 (Kingston DataTraveler 3.0 USB): записан
  `aios-kernel-usb-limine-v284.img` (4 683 776 байт), SHA-256 источника и диска
  совпадают, MBR `0x55AA`, дублирования вывода нет. Для UEFI всё ещё нужны
  чистая пересборка гибридного образа и проверка загрузки на железе.
- Глифы GUI ядра больше не слипаются, а текст не выходит за свою поверхность:
  заголовки таскбара получают `...` до трея, строки «Пуск», поле запроса и
  кнопки диалогов рассчитаны на новый шаг, а окно Network стало `420x400` со
  строками Wi-Fi на сетке 16 px. Пять тестов `#[cfg(test)]` покрывают шаг текста,
  подсчёт UTF-8 скаляров, подгонку `...` и ширины подписей виджетов.

### Верификация
- `cargo fmt --all --check`; `cargo build --workspace`; `cargo clippy --workspace`;
  `cargo test --workspace` (1 824 пройдено / 0 провалено в 100 наборах); отдельные
  check/clippy `aios-kernel` с настройками по умолчанию и `--features limine`
  (оба с `-D warnings`); тесты `aios-kernel-run` 2/2.
- Свежее релизное ядро (`1 046 336` байт, SHA-256 `FD69FF2D…B713EE17`) записано
  в LBA 32 ISO известного образа. Получившийся
  `aios-kernel-usb-limine-v284-gui.img` (`4 683 776` байт, SHA-256
  `3B9DA3E1…DE6050525F`) грузится в Legacy BIOS QEMU до `Limine handoff`, GOP
  `1280x800` и полученной DHCP-аренды; клавиши `F4`/`F5`/`F9` открыли App Store,
  Network и окно оборудования, а ни в одной строке текста нет непрерывного
  участка шире ячейки глифа 16 px. Затем GUI-образ записан на Disk 3 проверенным
  путём `diskpart clean` + P/Invoke `WriteFile`/`FlushFileBuffers`, поскольку
  `scripts/flash-usb.ps1` не сохранил байты при неудачной блокировке томов;
  полный read-back SHA-256, хеш ELF в LBA 32, размер записи `AIOS_KER.;1` и
  сигнатура MBR совпали (`boot/out/flash-gui-disk3.log`). Флешка остаётся
  совместимой только с Legacy BIOS.
- `cargo test --manifest-path aios-kernel/Cargo.toml` по замыслу падает из-за
  дублирования lang item `panic_impl` в freestanding `no_std`-бинарике; это не
  обязательный гейт.
- Проверка парсера PowerShell для `scripts/flash-usb.ps1` прошла.

## v2.84.0 - Сетевые настройки, хостовые проверки link и обеспечение NIC (25.11.2026)

### Добавлено
- `aios-autohal::nic` классифицирует PCI-сетевое железо как `Ethernet` и
  `Wifi`; `SupportedHardware::for_class` поддерживает сравнение по маске класса,
  каталог содержит `NIC_WAT` с точными и классовыми NIC-драйверами, а
  `driver nics` показывает найденные карты, драйвер, состояние и статус токена.
- `aios-console::net_text` предоставляет общий совместимый с `no_std` разбор и
  вывод для ядерных команд `net show|config|status|lease|set|apply|validate|
  reset|adapters|recheck`.
- `aios-sys-control::host_net` разбирает вывод `netsh`/`ip addr` в
  `AdapterState`; `NetManager` получил `recheck()`, `adapters()` и `lease()`,
  поэтому хостовые `net recheck|apply|adapters|lease` выполняют реальный ввод/вывод.

### Изменено
- `ProvisioningEngine` сохраняет подписанные `CapabilityToken` и открывает их
  через `tokens()`/`token()`; токены удаляются при откате, удалении или
  деинсталляции.
- `aios-kernel::nic` предоставляет `Kind::name()`, `NicDeviceInfo`,
  `SUPPORTED_DEVICES` и `describe()`; лог загрузки называет и тип драйвера, и
  бэкенд.
- `NetworkConfig::apply_updates` принимает `dns` как объект, строку-адрес,
  массив поисковых доменов или `null`, а также проверяет и заменяет `interfaces`,
  сохраняя `version >= 2`.

### Исправлено
- DHCP записывал и читал transaction id по неверному смещению, менял xid между
  DISCOVER и REQUEST и принимал ответы любой транзакции. Теперь xid стабилен,
  читается из `p[4..8]`, а устаревшие ответы игнорируются.
- Хостовый `net recheck` был заглушкой `unavailable` с кэшированным статусом;
  теперь он выполняет новую проверку link. `net apply` сохраняет конфиг перед
  проверкой, а сохранение lease больше не затирает соседние поля конфига.

### Документация
- EN/RU-документы `ARCHITECTURE`, `CHANGELOG`, `BUGS`, `TODO` и `INTERFACE`
  описывают классификацию NIC, токены возможностей, хостовые/ядерные сетевые
  команды и исправления DHCP/конфига.
- В `AGENTS.md` и `CONTRIBUTING.md` добавлены `docs/SCHEME.md` /
  `docs/SCHEME.ru.md` в обязательные правила документации и двуязычной
  синхронизации; оба файла схемы получили явную пометку о паре, чтобы карта
  функций уровня вызовов обновлялась и переводилась вместе.
- Полный аудит кода и схемы: `cargo fmt --all -- --check`, `cargo clippy
  --workspace --all-targets -- -D warnings` и `cargo test --workspace`
  (1 824 теста в 100 наборах) проходят чисто. `docs/SCHEME.md` /
  `docs/SCHEME.ru.md` переписаны под v2.84.0: 41 участник воркспейса + 13
  standalone-крейтов, новые разделы `aios-console`/`aios-shell`, актуальная
  таблица маршрутов bridge (auth/sys), fault/recovery в IPC, вехи NIC/Limine/
  desktop, исправленные потоки загрузки и статистика по крейтам.
- Находки аудита кода зафиксированы (без исправлений в коде): захардкоженные
  секреты эмитентов, предсказуемый fallback аутентификации bridge, открытая
  саморегистрация и лимиты SSRF/больших входных данных, `unwrap()` на mutex в
  обработчиках bridge, `Module::deserialize` для недоверенных байт, редкие
  комментарии `// SAFETY:` и исключение ядра/boot из CI воркспейса.

### Верификация
- `cargo fmt --all`, `cargo build --workspace`, `cargo test --workspace` и
  `cargo clippy --workspace` проходят чисто.
- Отдельная сборка `aios-kernel` с `cargo check`/`clippy` под
  `x86_64-unknown-none` проходит с настройками по умолчанию и
  `--features limine`.
  Новый запуск NIC на реальном железе не заявляется.

### Физическая запись образа (25.11.2026)
- Собрано ядро `aios-kernel` с `--features limine` (1 054 032 байта, SHA-256
  `BA534ECF802153D64D70D04FD0BBE9A5A4CD10E2FE2D7FFA1D3D4C0E1CB563D9`); оно
  вписано в проверенный двухядерный образ по ISO LBA 32 с обновлением записи
  каталога `AIOS_KER.;1` и подписи меню
  `AIOS Desktop v2.84 (native kernel)`. Эта подпись описывает исторический
  образ, собранный вручную; чистый сборщик теперь выводит `v2.84+` из
  `aios-kernel/Cargo.toml` (см. раздел после аудита выше). Полученный
  `aios-kernel-usb-limine-v284.img` имеет размер 4 683 776 байт и SHA-256
  `C172387199711E544EF5CEE1F112170B49096C77C8284F07064EBD78B0D43929`;
  резервное ядро v2.79 в LBA 600 не изменено.
- Загрузка этого образа в QEMU Legacy BIOS дошла до `Limine handoff`, валидного
  GOP-фреймбуфера `1280x800`, новой строки лога NIC
  (`nic Intel PRO/1000 MT Desktop (e1000) ...`) и полного цикла DHCP
  discover/request/bound на `10.0.2.15` без паники. Лог:
  `aios-kernel-run/out/serial-v284-legacy.log`.
- После явного подтверждения `\\.\PhysicalDrive3` (Kingston DataTraveler 3.0,
  серийный номер `EE05DB505AE9`) записан образом v2.84. Полное чтение диска
  дало совпавший SHA-256, MBR `EB 3C 90 LIMIT` / `55 AA`, ядро в LBA 32 совпало
  с хешем ELF, запись каталога сообщила экстент 32 / размер 1 054 032, обе
  записи меню прочитаны с диска. Флешка остаётся совместимой только с Legacy
  BIOS: пропатченный LBA 32 по-прежнему перезаписывает старую UEFI-стадию.
- Первые попытки записи упёрлись в устаревшее состояние USB-устройства Windows
  (`ERROR_NOT_READY` в `WriteFile`); отключение и повторное включение активного
  экземпляра `USBSTOR` восстановило прямую запись. Это исторический инцидент:
  после аудита `scripts/flash-usb.ps1` блокирует/размонтирует тома, ограничивает
  шаги восстановления и проверяет весь образ (см. раздел после аудита и `BUGS`).

## v2.83.0 - Настоящие программы ядра и исправления ввода (24.11.2026)

### Добавлено
- Нативный рабочий стол `aios-kernel` теперь запускает настоящие приложения
  `no_std` вместо уведомлений о хостовых программах: App Store (`F4`),
  Калькулятор, просмотр Files и шестистрочный Текстовый редактор. Каталог
  `STORE_IDS` запускает System, App Store, Files, Calculator, Terminal и Editor
  через ↑/↓, Enter или кнопку Run.
- Калькулятор имеет сетку кнопок 4×4 для мыши и клавиатуры, целочисленные
  `+ - * /`, `C`, Backspace и `=`/Enter; QEMU подтверждает `12-3=9`.
- Новые proof-строки: `[gui] store select`, `[gui] store launch`,
  `[gui] app launch` и `[gui] calc result`.

### Изменено
- Пункт «Терминал» и программный псевдоним сетевых настроек теперь открывают
  консоль ядра и настоящее окно `WinKind::Network`. `handle_scancode()` передаёт
  клавиши сфокусированному приложению ядра раньше общих виджетов, а `app_click()`
  связывает клики по телу окна с элементами приложения. По-настоящему хостовые
  пункты по-прежнему объясняют свои ограничения.

### Исправлено
- PS/2 `feed_key()` выбрасывал байт после `0xE0`/`0xE1`, поэтому Win и стрелки не
  доходили до GUI при закрытом «Пуске». Теперь префикс гасится, а следующий
  make-код попадает в очередь; `idle_loop()` больше не держит второй latch
  расширенных кодов.
- HID-usage навигации `0x49..=0x52` отображались в неверные Set-1-коды; стрелки
  и Home/End/Page теперь двигают выделение «Пуска» и App Store и на USB-, и на
  PS/2-клавиатуре.

### Документация
- EN/RU-документы `ARCHITECTURE`, `CHANGELOG`, `BUGS`, `TODO` и `INTERFACE`
  описывают каталог программ ядра и исправления ввода PS/2/xHCI.

### Верификация
- `cargo fmt --all`, `cargo build --workspace`, `cargo test --workspace`,
  `cargo clippy --workspace`, а также standalone-сборка и clippy ядра с
  `--features limine` — всё чисто.
- QEMU Legacy BIOS с `aios-kernel-usb-limine-apps.img` (4 683 776 байт, SHA-256
  `D5BE46C70628CA664D4C3CAA7B6E3DE9D57A01555198BF157DFB64A150844ECD`) доказал
  `store launch`, `calculator launch`, `calc result 9`, `editor launch` и
  `files launch` через COM1. SHA-256 ядра:
  `1BCF9FA7C8AC3FCE17A7D06411A8B0C94E686640B54194CEB28A15460F3BAE87`.
  После явного подтверждения физический диск 3 (Kingston DataTraveler 3.0,
  серийный номер `EE05DB505AE9`) был перепрошит этим проверенным в QEMU образом:
  после raw-записи полный SHA-256 совпал
  `D5BE46C70628CA664D4C3CAA7B6E3DE9D57A01555198BF157DFB64A150844ECD`, новое ядро
  в секторе ISO 32 сохранило SHA-256
  `1BCF9FA7C8AC3FCE17A7D06411A8B0C94E686640B54194CEB28A15460F3BAE87`, а старое
  ядро v2.79 в секторе 600 осталось неизменным с SHA-256
  `8CF8A46F76135F4545A05ED5F773824B7872666F0D3EECD986D3417AF9CD2044`. Двойное
  меню Limine по-прежнему загружает первым оптимизированный десктоп, а вторым —
  v2.79; предыдущий образ
  (`F16C54FADE37AF89132B7BE16B76BD7A068BEB052CACF3966D97652913B38879`)
  остаётся в `aios-kernel-run/out` как копия для отката. Название первого пункта
  остаётся `AIOS Desktop v2.82 (native kernel)`: образ прошит побайтно таким,
  каким проходил QEMU, а внутри него уже ядро v2.83.0.

## v2.82.0 - Экономичные ring-3 демо и спокойная каденция десктопа (2026-11-24)

### Добавлено
- Новый Cargo-feature `ring3-demo` для `aios-kernel` автоматически запускает пять
  ring-3 демо-задач при загрузке — для headless-проверок. Обычная сборка десктопа
  держит их спящими, пока пользователь не выберет `Пуск → Ring-3 демо`; пункт
  исчезает после запуска задач, а `start_demos()` идемпотентен, поэтому действие
  «Пуск» не может продублировать задачи в таблице планировщика.
- Переменная окружения `AIOS_KERNEL_FEATURES` в `aios-kernel-run` (всегда
  сохраняет `limine`) позволяет `scripts/qemu-smoke.ps1` запросить
  `limine,ring3-demo` для proof-строк, не меняя поставляемый образ десктопа.

### Изменено
- Демо A/B IPC теперь отдыхают через `SYS_SLEEP` (200 мс) плюс heartbeat
  `SYS_PING` вместо busy-spin на 64 миллиона итераций; ring-3 GUI-клиент
  презентует кадр каждые 250 мс (было 60 мс). `gui::render()` работает на 60 Гц
  (было 250 Гц), TUI ядра — на 30 Гц (было 100 Гц); датчики крышки/термии
  остаются на гейте 20 Гц. Пустые кадры по-прежнему не перерисовываются.
- Proof-строки `SYS_SLEEP` выводятся один раз на задачу (`note_sleep`), а строки
  `SYS_SEND`/`SYS_RECV` сэмплируются каждое 64-е значение (было 8-е), поэтому
  COM1 больше не затапливается при новой частоте.

### Исправлено
- Сборки десктопа в простое больше не планируют пять крутящихся ring-3 задач:
  QEMU сразу доходит до `[sched] idle`; демо запускаются по запросу из «Пуска».

### Документация
- EN/RU-документы `ARCHITECTURE`, `CHANGELOG`, `BUGS`, `TODO` и `INTERFACE`
  описывают демо по запросу, feature `ring3-demo` и новую каденцию отрисовки.

### Верификация
- `cargo fmt --all`, `cargo build --workspace`, `cargo test --workspace`,
  `cargo clippy --workspace`, сборка и clippy standalone-ядра для дефолтной
  конфигурации и `limine,ring3-demo` — всё чисто. QEMU Legacy BIOS:
  `aios-kernel-usb-limine-optimized-default.img` (4 683 776 байт, SHA-256
  `B9C89D47B4360E62E41431ADB8089C40CBE5F84571D092BCA7032CDD58C69F48`) не запускает
  ring-3 задач и доходит до `[sched] idle`;
  `aios-kernel-usb-limine-optimized-demo.img` (4 683 776 байт, SHA-256
  `42FE016B50B64F3CEF6194A5358698161719DEC1428882A840EBB78E4D1EFD3E`) показывает
  все пять задач, `u1`/`u2`, `[usleep] up`, зарегистрированный ring-3 GUI-клиент
  и `sock-e ok`. Чистые хеши ядер: дефолтное
  `1B8BC1D80260C0C5A93CBBD92C5205CDEF9945C7A3FEEA370ACFF926B99814F9`, demo
  `A6A131C8649080DC176DA3D7D3511E1AC9123D3A9A09B992C9574091DE9115C1`.
### Развёртывание оптимизированного двухядерного образа (24.11.2026)
- Собран `aios-kernel-usb-limine-dual-optimized.img` (4 683 776 байт, SHA-256
  `F16C54FADE37AF89132B7BE16B76BD7A068BEB052CACF3966D97652913B38879`) на базе
  оптимизированного дефолтного образа: новое ядро desktop остаётся в ISO-секторе 32
  (SHA-256 `1B8BC1D80260C0C5A93CBBD92C5205CDEF9945C7A3FEEA370ACFF926B99814F9`),
  неизменный ELF v2.79 — в ISO-секторе 600 (SHA-256
  `8CF8A46F76135F4545A05ED5F773824B7872666F0D3EECD986D3417AF9CD2044`). Конфиг
  `limine.conf` размером 202 байта сохраняет `timeout: 3` и предлагает сначала
  `/AIOS Desktop v2.82 (native kernel)`, затем `/AIOS Legacy v2.79 (old GUI)`.
- В QEMU Legacy BIOS запись по умолчанию грузит новый desktop без запущенных
  ring-3 задач (`ring3`-строк 0, пять строк `[sched] idle`); временный конфиг с
  поменянными местами записями грузит старое ядро (`five ring-3 tasks armed`).
- После явного подтверждения `\\.\PhysicalDrive3` (Kingston DataTraveler 3.0,
  серийный номер `EE05DB505AE9`) был очищен и перезаписан raw-путем `CreateFileW`.
  SHA-256 полной перечитки совпал с образом, MBR содержал `EB 3C 90` / `55 AA`,
  хеши обоих ядер совпали в байтах 65536 и 1228800, обе записи меню прочитаны
  прямо с диска. Логи: `boot/out/flash-dual-optimized-disk3.log`,
  `boot/out/verify-flash-dual-optimized.log`. Флешка остаётся совместимой только
  с Legacy BIOS; новых перепрошивок без отдельного подтверждения не планируется.

## v2.81.0 - Один GUI: AIOS Desktop в aios-kernel (2026-11-24)

### Добавлено
- `aios-kernel` теперь сразу при загрузке входит в оконный рабочий стол на
  фреймбуфере из `idle_loop()`. Тёмный фон, нижняя панель задач с `☰ Пуск`,
  отсортированное меню «Пуск» с поиском, кнопка для каждого открытого окна и
  перемещаемые/масштабируемые окна реализованы в `aios-kernel/src/gui.rs`.
  Хостовый процесс `aios-gui` не запускается.
- Кириллические глифы (`aios-kernel/src/font8x8.rs`) и функции работы с
  символами (`aios-kernel/src/tui.rs`) отображают «Пуск», панель задач, заголовки
  и поля ввода по-русски. «Пуск» управляется ↑/↓/Enter/Esc и клавишей Win;
  сканкоды стрелок и Win для USB-клавиатуры добавляются в
  `aios-kernel/src/xhci.rs`.
- `F1`-`F9` открывают или фокусируют девять функций рабочего стола;
  `F10`/`F11`/`F12` разворачивают, закрывают и сворачивают активное окно.

### Изменено
- Крейт `aios-gui` остаётся в репозитории только как устаревший справочный
  код. Клавиша `W` в обоих хостовых TUI теперь сообщает о политике «один GUI»
  вместо запуска хостового процесса, а `aios-webview/src/launcher.rs` помечен
  как совместимый хелпер, который не следует использовать в новом коде.
- TUI ядра — резервный диагностический экран (`tui` или `Esc` без фокусного
  окна). Хостовые пункты «Пуск» остаются в каталоге, но открывают честное
  уведомление: в голом ядре нет запуска процессов, WebView, аудиостека и LLM.

### Исправлено
- Блокирующие диалоги краша/модалки теперь имеют приоритет над «Пуском», а
  «Пуск» — над переключением Win; расширенные сканкоды больше не открывают
  «Пуск» поверх блокирующего диалога.
- Поиск по-русски и отрисовка текстовых полей используют тот же путь
  Unicode-сворачивания регистра и глифов, что и остальной рабочий стол, поэтому
  запрос `систем` находит `Система`.

### Документация
- EN/RU-документы `ARCHITECTURE`, `CHANGELOG`, `BUGS`, `TODO` и `INTERFACE`
  обновлены под нативный рабочий стол ядра, его горячие клавиши и честные
  ограничения хостовых программ.

### Развёртывание на железо (2026-11-24)
- Ядро `aios-kernel` пересобрано с `--features limine` (1 140 440 байт, SHA-256
  `776ACE38F96E9BFFAB5A5882915B8EA8C0DB9AC7500C5A0E665CF34CCBECEFD4`) и записано
  в проверенный гибридный Limine-образ в ISO-сектор 32 с обновлением записи
  каталога `AIOS_KER.;1`. Полученный
  `aios-kernel-usb-limine-native-desktop.img` имеет размер 4 683 776 байт и
  SHA-256 `F0270E3F2665F8EEE9C5557406F77D26B8AA09A3B4F040BF442FAF940977AADA`.
- Загрузка этого образа в QEMU Legacy BIOS дошла до `Limine handoff`,
  валидного фреймбуфера `1280x800`, `gui backbuffer`, зарегистрированного
  ring-3 GUI-клиента и тиков планировщика до 8 с без паники.
- После явного подтверждения `\\.\PhysicalDrive3` (Kingston DataTraveler 3.0,
  серийный номер `EE05DB505AE9`) был очищен через `diskpart` и записан raw-путем
  `CreateFileW`. Полная перечитка дала SHA-256, совпавший с образом; MBR —
  `EB 3C 90 LIMIT` / `55 AA`, ELF-магия ядра присутствует в байте 65536.
  Лог: `boot/out/flash-native-desktop-disk3.log`. Флешка остаётся совместимой
  только с Legacy BIOS, так как новое ядро перезаписывает старую UEFI-стадию
  в LBA 32; нативный UEFI-only образ GPT/ESP по-прежнему собирает `aios-image`.

### Двухпунктовое меню загрузки (2026-11-24)
- В образ для физической флешки добавлен второй пункт Limine:
  `aios-kernel-usb-limine-dual.img` (4 683 776 байт, SHA-256
  `8E0CE7F3F3CF5A0B66D6D9CCD2CFC196A5E74A6DE3540A4C55DEB98D0ED296A5`).
  Конфиг `limine.conf` размером 202 байта содержит `timeout: 3` и предлагает
  `/AIOS Desktop v2.81 (native kernel)` как запись по умолчанию и
  `/AIOS Legacy v2.79 (old GUI)` как вторую запись.
- Старый ELF v2.79 (1 121 104 байт, SHA-256
  `8CF8A46F76135F4545A05ED5F773824B7872666F0D3EECD986D3417AF9CD2044`) скопирован
  из `aios-kernel-usb-limine-current.img` в ISO-сектор 600 и открыт через новую
  запись `/boot` — `AIOS_KER2;1` (Rock Ridge `aios-ker2`). Новое ядро desktop
  остаётся в ISO-секторе 32. В QEMU Legacy BIOS запись по умолчанию грузит новый
  desktop; временный конфиг с поменянными местами записями грузит старое ядро,
  и его RIP в тике LAPIC совпадает с эталонной загрузкой `current.img` — значит,
  оба ELF загружаются.
- После явного подтверждения `\\.\PhysicalDrive3` перезаписан двойным образом.
  SHA-256 полной перечитки совпал, MBR `EB 3C 90 LIMIT` / `55 AA` неповреждён,
  ELF-магия присутствует в байтах 65536 и 1228800, обе записи меню прочитаны
  прямо с диска. Логи: `boot/out/flash-dual-disk3.log`,
  `boot/out/verify-dual-disk3.log`. Образ остаётся совместимым только с Legacy
  BIOS: UEFI-стадия была перезаписана ещё предыдущим патчем с одним ядром.

## v2.80.0 - Рабочий стол в aios-gui (2026-11-23)

### Добавлено
- `aios-gui` теперь рабочий стол, а не дашборд с вкладками: тёмный фон, нижняя
  панель задач с `☰ Пуск`, кнопка для каждого открытого окна функции и системный
  трай с голосовым вводом, AI Tier, счётчиками RAM/IPC и статусом системы.
  Встроенные функции открываются в отдельных окнах egui; меню «Пуск» поддерживает
  поиск и отсортировано по алфавиту без учёта регистра, в нём есть встроенные
  функции, внешние программы и системные действия `Обновить всё` /
  `Приостановить всё`. `F1`-`F9` открывают или фокусируют нужное окно, `J`/`K`
  перемещают выделение в активном окне Blocks/App Store, `Escape` закрывает
  «Пуск». Старый левый сайдбар, верхняя панель и полоса вкладок удалены.
- `aios-gui/src/desktop.rs` описывает оболочку типами `DesktopApp`,
  `StartAction`, `StartEntry`, `DesktopWindow` и `DesktopState`
  (открытие/фокус/сворачивание/закрытие).

### Изменено
- Общий каталог программ перенесён в `aios-gui/src/voice.rs`: `Program`,
  `ProgramAction`, `PROGRAMS`, `programs()` и `run_program()`;
  `desktop::start_entries()` использует его, поэтому голосовые команды и пункты
  «Пуск» берутся из одного источника.
- `Обновить всё` заново читает все живые источники данных, а `Приостановить всё`
  приостанавливает все отслеживаемые планировщиком процессы вместо того, чтобы
  только писать в журнал.
- EN/RU-документы `INTERFACE`, `ARCHITECTURE`, `CHANGELOG`, `BUGS` и `TODO`
  синхронизированы с рабочим столом.
- Заголовок нативного окна теперь `AIOS Desktop v1.0.0`, а не старый
  `AIOS Dashboard v1.0.0`.

### Исправлено
- При старте больше не создаются демо-процессы `ai_orchestrator`, `io_handler`,
  `health_monitor`, `telemetry_agg` и поток пакетов `ipc_generator`: таблица
  процессов и счётчик IPC начинаются пустыми и заполняются только явными
  действиями.

### Проверено
- `cargo test -p aios-gui`: 33 теста пройдено. Покрытие включает
  отсортированность/уникальность/полноту пунктов «Пуск», фокус и сворачивание
  окон, отсутствие демо-процессов, завершение явного процесса, ручные
  IPC-пакеты и навигацию по окнам рабочего стола.

## Не выпущено — ядро единой текстовой консоли (`aios-console`)

### Добавлено
- Задокументированы конкретные недостающие API для трёх оставшихся честных
  команд `unavailable`. `acl grant|revoke` требует ACL-хранилища с учётом пути и
  проверки в VFS; `ping` требует хостового ICMP-API с измерением RTT и привилегиями
  сокета; хостовый `net recheck` требует нового сетевого обмена в `NetManager`,
  который сбрасывает кэшированный вердикт link. Повторный аудит подтвердил, что
  таких API в репозитории нет, поэтому имитация не добавлялась. EN/RU `TODO`
  синхронизированы.
- Команды `console jobs`/`fg <id>`/`bg <id>` теперь реальны на хосте через новый
  адаптер `JobControl` в `aios-console/src/control.rs`. `aios-shell` держит одну
  общую `JobTable` для команд без префикса и канонических команд консоли; `main`
  внедряет её в `HostBackend`, `jobs()` возвращает живой снимок, а `fg`/`bg` находят
  нужный id и отправляют настоящий `SIGCONT` на Unix. Обычный `HostBackend` без
  адаптера по-прежнему сообщает `unavailable` с прежней точной причиной. Новые
  контрактные тесты покрывают jobs/fg/bg/неизвестный id/usage/отсутствие адаптера
  в `aios-console` и общую таблицу в `aios-shell`; EN/RU документация синхронизирована.
- Команды `console state extract|restore <block>` теперь реальны на хосте.
  `BlockExecutor` получил методы `extract_state`/`restore_state`, работающие с
  живой линейной памятью исполняемого WASM-блока (тот же механизм миграции, что
  использует `WasmLiveUpdateEngine`), а `HostBackend` хранит снимок в рамках
  сессии и записывает его обратно в живой экземпляр при restore. Отсутствующие
  блоки и снимки, неисполненные блоки и блоки без экспортируемой `memory`
  возвращают ошибки бэкенда. Два теста `aios-wasm` покрывают круговорот и отказы,
  один контрактный тест хоста — usage, отсутствующий блок/снимок и текст вывода.
  Таблица причин `unavailable` и EN/RU документация обновлены.
- Команды `console fm jobs` и `console fm cancel <id>` теперь реальны на хосте
  через новый адаптер `FileManagerControl` (`aios-console/src/control.rs`).
  `aios-fm/src/console_control.rs` оборачивает живой `FileManager`: он отображает
  реальный снимок заданий в текст консоли (id, метка, процент, статус, ошибка) и
  вызывает `Progress::cancel()` для выбранного задания, сообщая о неизвестных id
  как об ошибке бэкенда. Добавлены `FileManager::cancel_job(id)` и точные
  форматтеры без `std`; `aios-tui` внедряет адаптер после запуска своего
  `FileManager`, поэтому канонические команды наблюдают и отменяют реальные
  фоновые передачи. Обычный `HostBackend` без адаптера по-прежнему сообщает
  `unavailable`. Новые контрактные тесты покрывают jobs/cancel/неизвестный
  id/usage/отсутствие адаптера, а два теста живого адаптера лежат в `aios-fm`.
  EN/RU документация синхронизирована.
- Команды `jobs`/`fg`/`bg` без префикса в `aios-shell` теперь используют
  `execute_shell_adapter` с новыми точными форматтерами в
  `aios-console/src/legacy.rs`. Адаптер сохраняет реальные побочные эффекты
  фронтенда: очистку мёртвых PID, вывод таблицы заданий шелла, отправку
  `SIGCONT` и завершение/снятие заданий как раньше. Канонические команды
   `console jobs`/`fg`/`bg` изначально оставались честно `unavailable` на
   `HostBackend`, у которого нет таблицы заданий шелла; адаптер `JobControl` выше
   теперь делит эту таблицу с консолью.
- `console net recheck` теперь реален в ядерном бэкенде: `KernelBackend` вызывает
  `crate::net::recheck()`, который сбрасывает кэшированный вердикт ARP/ICMP/DNS и
  перезапускает цепочку проверки, если адрес привязан, затем печатает
  `network recheck requested` из нового форматтера без `std` в
  `aios-console/src/legacy.rs`. Хостовая команда остаётся честно `unavailable`,
  потому что `NetManager` даёт только кэш. EN/RU документация синхронизирована.
- Все POSIX-команды `aios-shell` без префикса теперь используют адаптеры:
  `cd`, `env`, `export`/`unset` и `source`/`.` проходят через
  `execute_shell_adapter` с точными форматтерами из `aios-console/src/legacy.rs`,
  а вариант `ShellOutcome::Stderr` выводит строки ошибок. Фронтенд по-прежнему
  выполняет реальные побочные эффекты: текущую директорию, `OLDPWD`, переменные
  окружения и выполнение строк из исходимого файла. Защита от рекурсии в
  `source` освобождает заём `RefCell` до выполнения строк. Три новых теста
  `aios-shell` покрывают текст и изменение окружения, побочные эффекты `cd`,
  а также отсутствие, выполнение и рекурсию `source`; новый тест форматтеров ядра
  закрепляет точный текст. EN/RU документация синхронизирована.
- Отдельный `aios-shell` теперь направляет статические команды без префикса `help`/`?`, `clear`/`cls`, `pwd`, `echo`, `history`, `alias` и `unalias` через точные текстовые форматтеры в `aios-console/src/legacy.rs` (`SHELL_HELP`, `shell_echo_text`, `shell_pwd_text`, `shell_alias_text`, `shell_alias_set_text`, `shell_history_text`) с помощью нового `execute_shell_adapter`, возвращающего `ShellOutcome`. Фронтенд по-прежнему управляет файлами истории и алиасов, раскрытием `$VAR` и выводом на экран, сохраняя раскрытие алиасов и фоновую комбинацию `&`. Четыре юнит-теста сравнивают оба пути побайтово с защищённым временным `AIOS_DATA_DIR`; обнаруженная регрессия ANSI-баннера шириной 60 столбцов исправлена, и адаптер выводит исходный баннер точно. POSIX-команды из этой первой партии завершены в последующем изменении; задания и внешние программы остаются фронтендными. EN/RU документация синхронизирована.
- Шелл TUI ядра теперь направляет команды без префикса `help`, `ver`, `info`, `faults`, `wifi` (`sim`/`real`), `echo`, `clear` и откат на неизвестную команду через работающие без `std` форматтеры точного вывода в `aios-console/src/legacy.rs` и тонкий адаптер `execute_kernel_adapter` в `aios-kernel/src/tui.rs`. `KernelFaultStats` объединяет счётчики ошибок, чтобы форматтер не превышал лимит аргументов clippy без подавления предупреждения. `run_command_legacy` остаётся эталоном паритета; `tabs`, `gui`, `tui`, `udp`, `http` и `socktest` остаются на старом пути. Команда `clear` без префикса теперь очищает историю шелла так же, как `console clear`. EN/RU документация синхронизирована.
- Последние команды `aios` без префикса переведены на адаптеры: корректные `store search`/`store install` используют `aios_store_search_start`/`aios_store_install_start` над существующим асинхронным `store_spawn`, а `net get`/`net set` — новый `AiosNetResult` с форматтерами `aios_net_get_text`/`aios_net_set_text`. Фронтенд сохраняет IPC-роутер и tokio-дескрипторы; `shell_execute_legacy` теперь служит только эталоном паритета в тестах. Проходят шестнадцать бинарных тестов паритета и три новых теста чистых форматтеров. EN/RU документация синхронизирована.
- Команда `spawn <path>` без префикса в основном шелле `aios` теперь вызывает `HostBackend::aios_spawn_path`, который загружает блок через общий реестр и возвращает точные legacy-строки журнала (`usage`, `read`, `loaded`, `load failed`) для журнала TUI. Как и раньше, команда не выводит строк в шелл; бинарный тест паритета сравнивает с `shell_execute_legacy` и вывод, и строки журнала. EN/RU документация синхронизирована.
- Команды без префикса `cluster` в основном шелле `aios` теперь используют хостовый адаптер `aios-console/src/legacy_host.rs::aios_cluster_text` с тем же handle `DistributedScheduler`. Форматтер и все подкоманды (`status`, `nodes`, `spawn`, `kill`, `migrate`, usage-строки и подсказка об отключении) вынесены из TUI-диспетчера; `aios-console` получил необязательную зависимость `aios-cluster` за признаком `std`, поэтому сборка ядра `no_std` не изменилась. Два бинарных теста паритета покрывают отключённую кластеризацию и живой планировщик. EN/RU документация синхронизирована.
- Вторая партия адаптеров `aios` добавляет команды без префикса `restart`, `store list` и usage-строки при отсутствии аргументов `store search`/`store install`. В `legacy.rs` добавлены `aios_restart_text` и `aios_restart_log`, расширен `aios_usage_text`; в `HostBackend` добавлен `aios_store_list_text`, форматирующий те же установленные блоки, что и каноническое `store list`. Команда `restart` без префикса оставляет повторное зондирование оборудования во фронтенде, а фиксированные строки вывода и журнала получает из `aios-console` (в отличие от `wd reset` и `recover` безопасного режима). Одиннадцать бинарных тестов паритета сравнивают путь адаптера с `shell_execute_legacy` побайтово, плюс один тест проверяет строку журнала restart. EN/RU документация синхронизирована.
- Основной шелл `aios` теперь направляет первую партию команд без префикса через адаптеры точного вывода `aios-console`: `help`/`?`, `ps`, `blocks`, корректный `kill`, `logs`, `status`, usage-строки для `kill`/`spawn`/`store`/`net` и откат на неизвестную команду. В `legacy.rs` добавлены `AIOS_HELP`, `aios_unknown_text`, `aios_usage_text`, `aios_kill_success`, `aios_kill_failed`, `aios_log_text` и `aios_status_text`; в `HostBackend` — `aios_process_list_text`, `aios_block_list_text` и `aios_kill`. `execute_aios_adapter` возвращает флаг, а `shell_execute` сохраняет `shell_execute_legacy` для остальных команд. Адаптер `kill` сохраняет особую формулировку `aios` и не записывает событие. Восемь бинарных тестов паритета сравнивают путь адаптера с `shell_execute_legacy` побайтово; сравнения для чтения используют один `TuiApp`, чтобы порядок процессов в `HashMap` совпадал. EN/RU документация синхронизирована.
- Последний откат `SafeModeShell` в `aios-tui` теперь использует адаптер:
  `aios-console/src/legacy.rs::unknown_text` формирует точную старую строку
  `Unknown command: '<input>'. Type 'help' for available commands.` (с префиксом
  TUI `Error: `) из дословного ввода, поэтому неизвестные команды без префикса
  больше не выполняют `SafeModeShell`. Юнит-тест ядра закрепляет сохранение
  регистра и пробелов, а тест бинарика сравнивает выведенную строку побайтово со
  старым диспетчером. `SafeModeShell` остаётся в TUI только для действий вне
  шелла и прямых тестов паритета со старым диспетчером; все команды без префикса
  теперь используют адаптеры. EN/RU документация синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `restart` и
  `recover` через `HostBackend::legacy_restart` и функции
  `legacy.rs::restart_success` / `restart_limit_reached`. Адаптер использует
  счётчик перезапусков хоста и `config.max_restarts` (не `WatchdogControl::reset`),
  поэтому команды без префикса сохраняют точную старую семантику:
  `Orchestrator restart initiated (n/max)` при успехе, событие
  `Orchestrator restart attempt n/max` в общем журнале и ошибку лимита
  `Max restarts (max) reached. Manual intervention required.` без префикса
  `Failed:`. Юнит-тест ядра и тест бинарика сравнивают четыре последовательных
  вызова (включая смешанный регистр и ошибку лимита) побайтово с
  `SafeModeShell::new(3)`, включая общие записи журнала. EN/RU документация
  синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `kill`, `spawn`,
  `load` и `unload` через `HostBackend::legacy_kill`, `legacy_spawn`, `legacy_load`
  и `legacy_unload` с форматтерами `legacy.rs::LegacyMutation`. Каждый адаптер
  разбирает команду точно так же, как `SafeModeShell`, выполняет реальную операцию
  планировщика или реестра через общие дескрипторы, сохраняет точный старый текст
  успеха и формулировку `Failed: <error>` (печатается как `Error: Failed: <error>`),
  а при успехе добавляет legacy-событие в общий журнал. Новые юнит-тесты ядра и
  тест бинарика сравнивают все четыре команды побайтово с `SafeModeShell`, включая
  побочные эффекты и общие записи журнала, для успеха и неудачи. EN/RU документация
  синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `logs` и `log` через
  `HostBackend::legacy_log_text` и `legacy::log_text`. `SafeModeShell::with_event_log`
  и `HostBackend::set_event_log` разделяют `Arc<Mutex<Vec<String>>>`, поэтому консоль
  читает те же события безопасного режима, которые записывает шелл, без зависимости
  console→watchdog. Новые юнит-тесты ядра и тест бинарика сравнивают оба написания с
  `SafeModeShell` для пустого и заполненного журнала. EN/RU документация
  синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `help` и `?` через
  `HostBackend::legacy_help_text` и `legacy::help_text`. Адаптер отображает
  генерируемую общую справку в точную старую формулировку `SafeModeShell`, а
  TUI-дополнения остаются отдельным блоком фронтенда. Справка по теме, не
  совпадающая с канонической формой, откатывается на старый диспетчер. Новые
  юнит-тесты ядра и тест бинарика сравнивают оба написания побайтово.
  EN/RU документация синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `exit`, `quit` и `q`
  через `HostBackend::exit_legacy_text` и `legacy::exit_text`. Адаптер преобразует
  канонический `OutputControl::Exit` обратно в точную старую строку `SafeModeShell`,
  не изменяя флаг завершения команд без префикса, поэтому только `console exit`
  разрывает event loop. Новые юнит-тесты ядра и тест бинарика сравнивают все три
  написания побайтово с `SafeModeShell` и закрепляют старую семантику флага.
  EN/RU документация синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `status` и `info`
  через `HostBackend::status_legacy_text` и `legacy::status_text`. Адаптер
  преобразует канонический статус обратно в точный старый текст `SafeModeShell`,
  включая загрузку RAM и число крашей планировщика, получаемое от общего
  бэкенда; новые юнит-тесты ядра и два теста бинарика покрывают заполненную и
  пустую системы. Каноническое `console info` остаётся неоднозначным.
  EN/RU документация синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `blocks` и `ls`
  через `HostBackend::block_list_legacy_text` и общий адаптер в
  `aios-console/src/legacy.rs`. Канонические списки блоков преобразуются обратно
  в точный старый текст `SafeModeShell`, включая строку пустого списка и исходные
  ширины колонок; новые юнит-тесты ядра и два теста бинарика покрывают заполненный
  и пустой списки. Вместе с алиасами процессов это стали первые две мигрированные
  группы команд безопасного режима. EN/RU документация синхронизирована.
- Отдельный `aios-tui` теперь направляет команды без префикса `ps`, `processes` и
  `list` через единый `HostBackend` с новым адаптером `aios-console/src/legacy.rs`.
  Он преобразует канонический список процессов обратно в точный старый текст
  `SafeModeShell`, включая строку пустого списка и исходную раскладку колонок;
  новые тесты бинарика сравнивают все три написания побайтово с `SafeModeShell`.
  Оставшиеся команды без префикса остаются на старом диспетчере до появления
  своих адаптеров. EN/RU документация синхронизирована.
- `WatchdogControl` получил реальную операцию `reset`. Адаптер `aios` сбрасывает
  общий `Watchdog`, сохраняя подключённый `WatchdogRunner`, а `wd reset` вызывает
  этот адаптер до увеличения ограниченного счётчика перезапусков; без адаптера
  команда возвращает `unavailable` вместо ложного успеха. Тесты покрывают сброс
  с потоком мониторинга и без него, вызов адаптера и прежний лимит перезапусков.
  EN/RU документация синхронизирована.
- В отдельном `aios-tui` `Scheduler` и `BlockRegistry` теперь создаются как
  `Arc<Mutex<...>>` и передаются в `HostBackend::from_handles`, поэтому
  `console ps` и `console block list` видят процессы и блоки, которые
  используют `SafeModeShell` и дашборд. Команды без префикса по-прежнему идут
  через старый диспетчер с неизменным выводом; новый юнит-тест бинарика наполняет
  общее состояние и проверяет оба консольных вида и список процессов безопасного
  режима. EN/RU документация синхронизирована.
- `aios-watchdog/src/safe_mode.rs` теперь закрепляет точные старые флаг `success`
  и строку `output` в `ShellResponse` для каждой ветки `SafeModeShell`: пустые и
  заполненные списки процессов и блоков, успех и ошибки kill/spawn/load/unload,
  `status`, пустые и нумерованные логи, успешный перезапуск и лимит, `help`,
  `exit` и неизвестную команду в смешанном регистре. Последний старый диспетчер
  получил целевой вывод для миграции на уровне строк вместо одних только таблиц
  разрешения команд; поведение во время выполнения не изменилось. EN/RU документация
  синхронизирована.
- `aios-console/src/frontend.rs` содержит общую точку входа `console_prefix` для
  `aios`, `aios-shell`, `aios-tui` и ядерного шелла: она работает без `std`,
  распознаёт `console` без учёта регистра, сохраняет регистр аргументов, а голый
  или состоящий только из пробелов ввод превращает в запрос справки. Путь ядра
  `console <...>` стал регистронезависимым (`CONSOLE VER`,
  `CoNsOlE echo MiXeD Case`), а голые старые команды не изменились.
  `KernelBackend` также принимает прямую форму `wifi` без подкоманды, а тесты
  резолвера фиксируют все канонические формы ядра; три юнит-теста ядра консоли и
  один тест `aios` покрывают общую точку входа. EN/RU документация синхронизирована.
- Шелл `aios` теперь направляет голые `clear`/`cls` в единый `HostBackend`: они
  не выводят строк и возвращают только `OutputControl::Clear`, как и прежняя
  очистка буфера, и попадают в историю единой консоли. Шесть юнит-тестов `aios`
  фиксируют точный старый вывод для `help`/`?`, неизвестной команды, usage
  `kill`/`store`/`net` и пустого `ps`, а расширенные интеграционные проверки
  `aios-console` — канонические строки `help`, `clear` и usage-ошибок. Остальные
  команды без префикса остаются на старом диспетчере до доказательства паритета
  вывода; EN/RU документация синхронизирована.
- Рабочие блоки официального store: `aios-store` теперь понимает и объектный
  `index.json` (`schema_version` + `blocks`), и устаревший массив манифестов,
  нормализует локализованные описания и хеши с префиксом `sha256:`, преобразует
  дружелюбные псевдонимы прав (`filesystem:read`) в `CAP_*` и читает вложенную
  раскладку `blocks/<name>/block.wasm` с откатом на плоские бинарники.
  Отсутствующие хеш и размер восполняются из бинарника при чтении каталога.
- Новая команда консоли `block run <name> <text...>`. `HostBackend` один раз
  регистрирует установленный блок, выполняет его через общий `BlockExecutor` и
  отправляет остаток строки как запрос `Payload::Custom`. Экземпляр и его
  состояние сохраняются между вызовами; TUI передает исполнитель оркестратора,
  поэтому консоль и загруженные при старте блоки используют одну среду.
  Четыре теста `aios-store` и два теста `aios-console` покрывают новые пути;
  EN/RU документация синхронизирована.
- `store sign` и `store publish` теперь реализованы в `aios-console` с тем же
  форматом запроса, что и в старом TUI. `HostBackend` вычисляет хеш и base64
  wasm, подписывает манифест по Ed25519 при наличии `--key` или
  `AIOS_STORE_SIGNING_KEY`, пишет sidecar с очищенным именем и отправляет запрос
  публикации мосту; `HostBackend::set_publish_url` и тест с локальным HTTP-сервером
  фиксируют запрос без запущенного моста. Контрактные тесты, считавшие эти
  команды отложенными, обновлены; EN/RU документация синхронизирована.
- Вкладка Shell отдельного `aios-tui` теперь принимает
  `console <команда> [аргументы]` через один `HostBackend`, созданный в `main`.
  Префикс распознаётся без учёта регистра до TUI-дополнений и отката на
  `SafeModeShell`; `console clear` очищает буфер шелла, а `console exit [code]`
  прерывает event loop, поэтому очистка терминала всё равно выполняется. Три
  юнит-теста покрывают разбор префикса, маршрутизацию и действия; EN/RU
  документация приведена в соответствие.
- Отдельный `aios-shell` теперь принимает `console <команда> [аргументы]` как
  точку входа в единый `HostBackend`. Префикс распознаётся без учёта регистра до
  раскрытия алиасов (поэтому алиас не может его перехватить), один `console`
  выводит генерируемую справку, `console clear` очищает терминал, а
  `console exit <code>` завершает процесс. Все остальные строки сохраняют
  прежнее POSIX-поведение (алиасы, задания, внешние программы). Два юнит-теста
  покрывают разбор префикса и маршрутизацию в бэкенд; EN/RU документация
  приведена в соответствие.
- `aios-console/src/unavailable.rs` указывает точную причину для каждой
  зарегистрированной, но неподдерживаемой хостовой команды вместо универсального
  `has no host backend yet`: `jobs|fg|bg` (нет OS job control), `acl` (нет API ACL
  для путей), `ping` (нет ICMP/raw-socket API), `net recheck` (`recheck()` только
  в ядре), `state` (нет живых дескрипторов `StatefulBlock`) и `fm` (нет хостового
  `FileManager`). Исследование подтвердило, что ни у одной из них сейчас нет
  подходящего реального API; они остаются честно `unavailable`, а не подменяются
  через `caps`, TCP connect или кэшированный статус сети. EN/RU документация и
  контрактные тесты хоста приведены в соответствие.
- Новый крейт в workspace: `aios-console` (ядро `no_std` + `alloc`, `std`-функция
  только для тестов хоста). Он задаёт один текстовый командный язык для хоста и
  ядра: реестр `CommandSpec`/`SPECS`, токенизатор с кавычками, экранированием и
  комментариями `#`, регистронезависимые имена команд при сохранении регистра
  аргументов, `CapabilitySet` с проверкой области и прав, трейт `CommandBackend`
  с `dispatch()`, а также `CommandOutput` с кодами `0..4` и действиями
  `Clear`/`Exit` для фронтенда. `help` генерируется из реестра, а не ведётся
  вручную в трёх файлах TUI.
- Адаптеры live-update и точек внедрения: `aios-console` получил необязательную
  std-зависимость `aios-live-update` и реализует `block swap|rollback` и
  `update history|pending|recover` на реальном журнале `PersistedLiveUpdateEngine`,
  записях отката и восстановлении после краша. Вывод swap сообщает, что swap
  записан и сохранена запись отката; он не утверждает, что код работающего блока
  был заменён. `aios-console/src/control.rs` задаёт точки внедрения
  `WatchdogControl`, `BridgeControl` и `AuthProvider`, чтобы бинарник, владеющий
  подсистемами, мог предоставить реальные реализации без циклической зависимости.
- `aios/src/console_control.rs` реализует эти точки поверх общего `Watchdog`,
  слушателя bridge и `AuthStore`: `wd start|stop` подключает/отключает
  `WatchdogRunner` через новый API `WatchdogRunner::from_watchdog`,
  `wd status|force-safe-mode|escalate` читают и меняют тот же watchdog, который
  использует endpoint статуса bridge, `auth register|login|me` обращаются к
  реальному хранилищу пользователей, а `bridge status|start|stop` используют
  `BridgeRuntime` и новый API `start_server_with_shutdown` для корректного
  завершения и перезапуска слушателя. `BridgeContext.watchdog` стал общим
  `Arc<Mutex<Watchdog>>`. Без внедрённого адаптера команды по-прежнему возвращают
  `unavailable`.
- Два новых интеграционных теста `aios-console` и три юнит-теста хостовых
  адаптеров покрывают журнал live-update, диспетчеризацию точек внедрения,
  общий watchdog, реальные токены авторизации и остановку/перезапуск bridge.
- Команды с несовместимой семантикой разведены в разные канонические имена:
  `process spawn` / `block load` / `block mock` (отложено `cluster spawn`),
  `wd reset` / `block rollback` / `hw rescan`, `status` / `sys info` /
  `kernel info`, `net show|set|reset|status`, `hub status` против `sys info`.
  Устаревшие коллизии (`spawn`, `load`, `restart`, `recover`, `info`, `list`,
  `ls`) теперь возвращают явную ошибку неоднозначности со списком вариантов.
- 18 контрактных тестов в `aios-console/tests/console_contract.rs`: кавычки,
  регистр и флаги парсера, конфликты алиасов, канонические имена, генерация
  `help`, проверка области/прав и действия `clear`/`exit`.
- `aios-console/src/host.rs`: настоящий `std`-бэкенд `HostBackend`, который
  выполняет команды сессии, системы, процессов, блоков, watchdog, сети, store
  и VFS через те же библиотечные крейты, что и хостовый TUI.
  `HostBackend::from_handles` разделяет планировщик и реестр блоков с
  оркестратором; `HostBackendConfig` задаёт пути store/VFS/сетевого конфига,
  квоту RAM и лимит рестартов. Неподдерживаемые подкоманды возвращают
  `unavailable`; 14 интеграционных тестов в `aios-console/tests/host_backend.rs`
  покрывают полный жизненный цикл, отказ в правах и коды ошибок.
- Вкладка шелла `aios` теперь направляет `console <команда> [аргументы]` в единый
  бэкенд, сохраняя все старые команды. `TuiApp` владеет одним `HostBackend`,
  который разделяет планировщик и реестр блоков с оркестратором; действия
  `Clear`/`Exit` отображаются на буфер шелла и `app.running`.
  `BridgeContext.registry` стал `Arc<Mutex<BlockRegistry>>` для общего доступа.
  Три TUI-теста покрывают маршрутизацию, общее состояние реестра и действия.
- `aios-kernel/src/console_backend.rs`: `no_std`-бэкенд `KernelBackend`,
  подключённый к ядерному шеллу как `console <...>`. Он реализует команды с
  реальными ядерными реализациями (генерируемый help, echo, version, телеметрия
  ядра, fault'ы, Wi-Fi, udp/http/socktest), остальные возвращают `unavailable`.
  Ядерный `clear` теперь очищает историю шелла, а не оставляет эхо команды.
  Проверено через `cargo check`, `cargo clippy` и `cargo build` для
  `x86_64-unknown-none` (release, `--features limine`).
- `source <file>` теперь реализован в `HostBackend`: команда читает UTF-8-сценарий,
  выполняет каждую непустую строку через тот же `dispatch()`, пропускает
  комментарии `#`, сообщает первый ненулевой код, продолжая выполнять остальные
  строки, и передаёт действия `Clear`/`Exit`. Глубина вложенности ограничена 8
  уровнями во избежание бесконечной рекурсии. Пять интеграционных тестов покрывают
  сценарии, отсутствующие файлы, передачу действий, агрегацию ошибок и рекурсию.
- Токенизатор теперь считает `\` экранированием только перед `"`, `'`, `\`, `#`
  и пробелами. Литеральные разделители Windows-путей сохраняются, поэтому
  аргументы вроде `C:\Users\script.txt` доходят до команд без искажений.
  Один контрактный тест покрывает разделители вместе с экранированными кавычками.
- `metrics` и `health` теперь реализованы в `HostBackend` только на реальном
  состоянии рантайма: счётчики и состояния процессов планировщика, лог крашей,
  использование RAM, состояния блоков из реестра, рестарты watchdog и лог сессии.
  `metrics` выводит обычный снимок либо принимает `--json` / `--prometheus`;
  `health` определяет `HEALTHY` / `DEGRADED` / `UNHEALTHY` по аварийным или
  приостановленным процессам, блокам в состояниях Frozen/Error, крашам, высокой
  загрузке RAM и лимиту рестартов, добавляя неоднозначную причину для каждой
  проблемы. Шесть интеграционных тестов покрывают все три формата `metrics` и
  все три статуса `health`.
- `telemetry` теперь использует настоящий `TelemetryStore` из `aios-context` в
  `HostBackend`: `record` принимает метрику, конечное числовое значение,
  необязательный RAM (по умолчанию текущее использование планировщика), флаги
  `--block` и `--process`; `query`, `latest`, `avg`, `peak` и `clear` читают или
  очищают то же кольцо. Шесть интеграционных тестов покрывают запись, запросы,
  средние, пики, очистку, проверку аргументов и пустое кольцо.
- `ipc` теперь настоящий хостовый адаптер поверх общего `IpcBus` из `aios-ipc`:
  `stats` показывает метрики шины, `send`/`peek` добавляют и просматривают
  пакеты, `reroute`, `flush`, `freeze` и `unfreeze` управляют очередью.
  `BridgeContext` предоставляет `ipc_bus` как `Arc<Mutex<IpcBus>>`, а `TuiApp`
  передаёт его консоли, поэтому команды видят тот же трафик, что и bridge.
  Шесть интеграционных тестов покрывают метрики, peek, валидацию,
  reroute/flush, freeze/unfreeze и внешне разделённую шину.
- `sys info`, `sys tier`, `hw detect`, `hw rescan` и `hw profile [name]` теперь
  используют настоящие данные `aios-hal` вместо `ERR unavailable`. `sys` показывает
  инвентарь и производный AI-tier, `hw detect` читает кэшированный снимок,
  `hw rescan` принудительно выполняет новое определение через HAL, а `hw profile`
  выбирает детерминированный mock-профиль (`modern`, `legacy`, `legacy-2012`,
  `nvidia`, `intel-meteor-lake`, `qualcomm-x-elite`).
  `HostBackend::set_hardware_profile` позволяет подставить снимок, поэтому тесты
  не зависят от физического оборудования. Шесть интеграционных тестов покрывают
  инвентарь, вывод tier, переключение профилей, проверку имён, кэшированное
  определение и принудительный rescan.
- `hw fingerprints` теперь использует `aios-autohal::extract_fingerprints` для
  активного `HardwareProfile` и выводит ключи поиска USB/PCI/NVMe, id драйверов,
  классы и признак пригодности. Один интеграционный тест проверяет извлечённые
  ключи на mock-профиле, не обращаясь к физическим устройствам.
- Паритет командных поверхностей теперь закреплён тестами.
  `aios-console/tests/legacy_parity.rs` покрывает словарь `aios-tui`, шелла
  `aios`, ядерного шелла, `SafeModeShell` и `aios-shell`, проверяя канонические
  цели, неоднозначные и отложенные имена, а также префикс фронтенда `console`.
  Чистые точки входа сравниваются в юнит-тестах `aios-watchdog`, `aios-tui` и
  `aios-shell`. В реестр добавлены алиасы `processes`, `ver` и `cls`, а также
  алиасы без аргументов `log`/`wifi`: каждое старое написание получило
  каноническую цель без перехвата `log clear` и `wifi scan`.
- Вторая партия хостовых адаптеров теперь делегирует реальным библиотечным
  крейтам вместо `ERR unavailable`: `sleep`, `alias`/`unalias`, `fault resolve`,
  `sched mode|quantum|aging|rt-deadline|rt-clear`,
  `net validate|config|status|apply|lease`, `store trust|verify`, `vfs readat`,
  `caps list|issue|revoke|check`, `sandbox start|stop|log|mem`,
  `hw-protect status|mpk|tee|iommu|clear`, `wasm compile|call|mem|grow`,
  `wasi policy`, `exec detect|caps|<program>`, `deps scan|heal`,
  `compat list|kill`, `context stats|export|compact|persist`,
  `workflow list|priority`, `stability list|best|worst`, `trace list`,
  `crash report`, `driver list|failures|remove|rollback|install|provision`,
  `hotplug start|events|drain`, `wifi status|scan|connect|disconnect|sim|real`
  и `hub status|scan|wifi|layout`. `aios-console/Cargo.toml` получил
  необязательные std-зависимости `aios-debug`, `aios-exec-compat`,
  `aios-iommu`, `aios-mpk`, `aios-security`, `aios-sys-control`, `aios-tee`,
  `aios-telemetry` и `aios-wasm`; сборка ядра `no_std` не затронута.
  `HostBackend::execute_line()` раскрывает алиасы сессии до диспетчеризации и
  записывает каждый вызов как span трассировки, видимый через `trace list`.
  `HostBackendConfig.context_db_path` задаёт файл redb для `context persist`.
  Девять интеграционных тестов используют временные пути и подставленные
  mock-профили; ни один не зависит от физического оборудования и не выполняет
  длительный `sleep`.
- Команды, для которых потребовался бы циклический доступ (`wd start|stop|
  force-safe-mode|escalate`, `bridge status|start|stop`,
  `auth register|login|me`), а также команды без реального библиотечного API
  (`jobs|fg|bg`, `acl grant|revoke`, `ping`, `net recheck`,
  `block swap|rollback`, `update history|pending|recover`,
  `state extract|restore`, `fm jobs|cancel`) по-прежнему возвращают
  `ERR unavailable`.

### Исправлено
- Корневой пакет `aios-integration-tests` объявлял бинарный `aios-shell` как
  неиспользуемую dev-зависимость, из-за чего Cargo при каждой команде workspace
  печатал `ignoring invalid dependency aios-shell which is missing a lib target`.
  Зависимость удалена; тесты её не использовали. `aios-shell` добавлен в
  `members` workspace в явном виде, чтобы его тесты и clippy оставались под
  проверкой.
- При сканировании локального каталога store файлы из `blocks/` обнаруживались
  дважды (при обходе корня источника и при обходе самого `blocks/`), поэтому
  `store search` показывал дубли манифестов. `collect_block_files` теперь
  сортирует и дедуплицирует найденные пути; регрессионный тест покрывает плоский
  файл в `blocks/`.
- `store sign` использовал имя и версию как есть в имени sidecar, поэтому значение
  `../evil` давало `.._evil_1.0.0.json` вместо безопасного имени рядом с входным
  файлом. `HostBackend::safe_file_token` теперь берёт последний компонент пути
  для обоих разделителей и отклоняет `.`/`..`; регрессионный тест покрывает
  `../evil`.
- Аргументы консоли с Windows-путями (например `source C:\Users\script.txt` или
  `block load C:\blocks\mod.wasm`) теряли обратные слеши, поскольку токенизатор
  считал каждый `\` экранированием. Теперь экранируются только символы,
  значимые для токенизации.
- Сгруппированные команды с `allow_bare_args` больше не возвращают
  `MissingSubcommand` при вводе без аргументов; `faults` и голый `exec` теперь
  разрешаются нормально.

### Примечания
- Это только этап языка и ядра. Старые диспетчеры в `aios-tui`, `aios`,
  `aios-kernel` и `SafeModeShell` пока остаются; в следующих этапах их заменят
  реализации бэкендов для хоста и ядра.
- GUI, WebView, веб-серфинг, LLM-интенты, управление кластером,
  конвейеры/перенаправление и темы закоментированы в
  `aios-console/src/deferred.rs` и возвращают понятный результат `unavailable`.
  `store sign` и `store publish` теперь являются реальными командами хоста.

## v2.79.0 (M5.2) - Подпись Secure Boot и проверка в OVMF (2026-11-18)

### Добавлено
- `boot/aios-sbctl` (`std`, отдельный крейт, исключён из workspace): хостовый
  инструмент подписи с командами `keygen` (ключи RSA PK/KEK/db и сертификаты
  X.509 через CLI `openssl`), `sign`/`verify` (образы Authenticode PE/COFF) и
  `enroll` (временны́е аутентифицированные переменные). Внешних Rust-зависимостей
  нет, `sbsign` не используется; единственная внешняя программа — `openssl`.
- Формат Authenticode соответствует edk2/`sbsign`: `eContentType` равен
  `SPC_INDIRECT_DATA_OBJID` (1.3.6.1.4.1.311.2.1.4), хеш считается по телу
  `SpcIndirectDataContent` без внешнего заголовка SEQUENCE, а `eContent` содержит
  полное DER-значение. Подпись пишется в таблицу сертификатов PE, а подписанный
  загрузчик проверяется перед сборкой образа.
- `PK.auth`, `KEK.auth` и `DB.auth` — корректные буферы
  `EFI_VARIABLE_AUTHENTICATION_2`: 16-байтовое время GMT `EFI_TIME`,
  `WIN_CERTIFICATE` с `wCertificateType = WIN_CERT_TYPE_EFI_GUID (0x0ef1)`,
  `EFI_CERT_TYPE_PKCS7_GUID` и `dwLength = 24 + signature_len`, отсоединённая
  подпись CMS по сериализации edk2
  `(VariableName UTF-16LE, VendorGuid, Attributes, TimeStamp, Payload)` и
  `EFI_SIGNATURE_LIST` с `EFI_CERT_X509_GUID`, содержащая DER-сертификат.
- В `aios-image` добавлены флаги `--sign-keys DIR`, `--enroll-out DIR` (требует
  `--sign-keys`), `--secure-fw` (код прошивки OVMF с Secure Boot) и
  `--ovmf-vars PATH` (шаблон NVRAM с уже внесёнными ключами).

### Исправлено (2026-11-19)
- Дескрипторы `.auth` писали `wCertificateType = 0x0002`
  (`WIN_CERT_TYPE_PKCS_SIGNED_DATA`, допустимо только для PE/COFF), из-за чего
  EDK2 отвергал внесение PK с `EFI_SECURITY_VIOLATION`.
  `authentication_descriptor` теперь пишет `WIN_CERT_TYPE_EFI_GUID (0x0ef1)`;
  регресс-тест `auth_descriptor_uses_efi_guid_certificate_type` закрепляет формат.

### Проверено
- `aios-sbctl`: fmt чистый, clippy `-D warnings`, 16 юнит-тестов и release-сборка.
  Также проходят проверки workspace (fmt/clippy/test/release) и сборка ядра под
  `x86_64-unknown-none`.
- Подписанный `BOOTX64.EFI`: PE SHA-256
  `068CEA4D587F3A0A5C7A9351A241DB5AC68D079F1118001F438A1F743C6B5F69`, PKCS#7
  1467 байт. `aios-sbctl verify` печатает `signature OK`, а независимый
  `openssl cms -verify -content <SpcIndirectDataContent>` завершается успешно.
- Сгенерированные payload'ы `.auth` (PK/KEK/DB: 2228/2236/2262 байт) проходят
  отсоединённую проверку CMS относительно родительского сертификата с точной
  сериализацией edk2 и корректным `EFI_SIGNATURE_LIST`.
- Позитивный прогон QEMU/OVMF с защищённой прошивкой и внесёнными переменными
  доходит до `aios-boot: entering kernel`, `[cfg] system = AIOS 2.79.0 x86_64
  (3 layer(s), 10 key(s), 0 invalid)` и `periodic 1000 Hz tick armed`.
  Неподписанный и изменённый загрузчики отвергаются с `Access Denied`
  (`kernel_entries=0`, `aios_boot_lines=0`). Логи: `sb-positive.log`,
  `sb-unsigned.log`, `sb-tampered.log` в каталоге тестов M5.2.
- Сгенерированные `PK.auth`/`KEK.auth`/`DB.auth` также были переданы в реальный
  `SetVariable` OVMF через временное UEFI-приложение вне репозитория: все три
  вернули `OK`. Итоговый NVRAM содержит PK/KEK/db (857/865/879 байт, attr `0x27`).
  Подписанный образ с этим NVRAM снова доходит до ядра, а неподписанный и
  изменённый по-прежнему отвергаются с `Access Denied`. Логи:
  `auth-fixed-serial.log`, `sb-fixed-positive.log`, `sb-fixed-unsigned.log` и
  `sb-fixed-tampered.log`.
- Физическая флешка не трогалась: проверка подписанного образа осталась в QEMU.
  Приёмка Secure Boot на реальном железе по-прежнему открыта (доступный ноут —
  машина с Legacy BIOS 2008 года из записи v2.77.1).

## v2.79.0 - Исправлена каденция рендера и гейт runaway переведён на время (2026-11-18)

### Причина ухудшения после 1000 Гц
- Подъём `TIMER_HZ` до 1000 оставил прежние гейты в реальном времени: GUI
  перерисовывался на 100 Гц, TUI — на 20 Гц. Частота тиков и нагрузка от ISR
  выросли в 10 раз без увеличения числа кадров, поэтому ввод казался ещё более
  вялым. QEMU подтвердил: и старый 100-Гц образ, и первый 1000-Гц образ за 20 с
  дошли лишь до `tick 10s`, тогда как 100-Гц сборка с рендером на каждом тике
  доходила до `tick 15s`.
- Гейт runaway-указателя считал 60 пакетов подряд, толкающих курсор в край.
  При 100 Гц это ~0.6 с, а при 1000 Гц — всего 60 мс, так что на ноуте с историей
  «шторма» указателя он почти сразу глушил нормальный ввод.

### Изменения
- `gui.rs` / `tui.rs`: гейт runaway теперь использует временное окно в один
  секунду (`RUNAWAY_TICKS = TIMER_HZ`) через `PIN_SINCE`, а serial-сообщение
  сообщает миллисекунды вместо числа пакетов. Пути сброса GUI переименовали
  `PIN_STREAK` в `PIN_SINCE`; мигание глобуса масштабируется от `TIMER_HZ`.
- `main.rs`: GUI рендерится на 250 Гц (`TIMER_HZ / 250`), TUI — на 100 Гц
  (`TIMER_HZ / 100`); датчики крышки/термии остаются на 20 Гц. Репорты мыши
  по-прежнему вызывают немедленный repaint.
- `interrupts.rs`: таймер-бар прерываний двигается с каденцией 100 Гц независимо
  от `TIMER_HZ`.

### Проверено
- `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` и `cargo build --workspace --release` проходят.
- Bare-metal ядро собрано с `--features limine`: 1 003 208 байт. Подготовленный
  Legacy-BIOS образ `aios-kernel-usb-limine-1000hz-render.img` имеет SHA-256
  `0B2A3E8F8CC888F9A90EB6340576586DDB57298B142B8A63D5754352EF940286`; в LBA 32
  лежит ELF (`7F 45 4C 46`), байт-в-байт совпадающий с собранным ядром.
- 20-секундные прогоны в QEMU старого 1000-Гц образа и образа с исправлением
  логируют `periodic 1000 Hz tick armed`, доходят до `tick 10s` и не дают
  паник.
- После отдельного явного подтверждения диск `\\.\PhysicalDrive3` (Kingston
  DataTraveler 3.0, serial `EE05DB505AE9`) был очищен и перезаписан образом
  v2.79.0 через привилегированный raw-записыватель `CreateFileW`. Полный
  readback дал SHA-256 `0B2A3E8F…0286`, MBR — `EB 3C 90 LIMIT` / `55 AA`, ELF
  ядра (`7F 45 4C 46`) лежит в LBA 32. Логи:
  `boot/out/flash-limine-1000hz-render-disk3.log` и
  `boot/out/flash-verify-1000hz-render.log`. Как и раньше, пропатченный
  гибридный образ грузится только в Legacy BIOS.

### Follow-up: один источник версии и никаких фиктивных настроек (v2.79.0)
- `aios-kernel/Cargo.toml` теперь содержит `2.79.0`, а `tui::VERSION` равен
  `concat!("AIOS kernel v", env!("CARGO_PKG_VERSION"))`, поэтому вкладка About,
  строка статуса, команда `ver` и GUI About больше не могут показать устаревшее
  `v2.57.0`. Boot-баннер тоже берёт версию из `CARGO_PKG_VERSION`, а не из
  `system.version = 0.1.0`, который раньше переопределял её из `system.conf`.
- Удалены `system.version`, `scheduler.tick_hz` и `memory.heap_min_kib` из
  `boot/assets/aios/config/system.conf` и примера/тестов `aios-config`.
  `TIMER_HZ` и `HEAP_SIZE` — compile-time константы и не настраиваются через
  `.conf`; serial-лог теперь печатает их один раз как факты сборки. Общий
  парсинг (`get_u32`, `get_bool`, drop-in) остаётся для ключей, которые ядро
  реально использует, включая `blocks.<name>.fuel` и `net.dhcp`.
- Обновлены EN/RU `ARCHITECTURE`, `BUGS`, `TODO` и `INTERFACE`, чтобы текущее
  описание соответствовало поведению; исторические записи changelog помечены
  как устаревшие, а не переписаны.

### Развёртывание (2026-11-18)
- После явного подтверждения пользователя диск `\\.\PhysicalDrive3` (Kingston
  DataTraveler 3.0, serial `EE05DB505AE9`) был очищен и перезаписан образом
  `aios-kernel-run/out/aios-kernel-usb-limine-v279-followup.img` (4 683 776
  байт, SHA-256
  `600E2D2B63B1561C0A4AA4C0203FD72323A79B9EE02E2721043FE377A45F2756`).
  Внешние инструменты Limine/xorriso отсутствуют, поэтому использован уже
  проверенный пропатченный гибридный образ: свежесобранное ядро `aios-kernel`
  (1 003 928 байт, SHA-256
  `43A6642E45C19F828BF915EFD4AA03EB43E228045A5B0FD17CB4C1793694B58E`) записано
  вместо полезной нагрузки в LBA 32, а запись каталога `AIOS_KER.;1` обновлена
  (LBA 32, новый размер).
- Полный readback дал SHA-256, совпавший с образом; MBR `EB 3C 90 LIMIT` /
  `55 AA`, ELF в LBA 32, запись каталога и SHA-256 ядра были перечитаны прямо с
  диска. 20-секундный прогон нового образа в QEMU с legacy BIOS залогировал
  `periodic 1000 Hz tick armed`, `system = AIOS 2.79.0`,
  `timer = 1000 Hz, heap = 4096 KiB (compile-time)` и `panics=0`. Логи:
  `boot/out/flash-v279-followup-disk3.log`,
  `boot/out/flash-verify-v279-followup.log` и
  `boot/out/perf-v279-followup-serial.log`.

## v2.78.3 - Флешка перезаписана ядром с 1000 Гц (2026-11-18)

### Проверено
- По явному подтверждению пользователя диск `\\.\PhysicalDrive3` (Kingston
  DataTraveler 3.0, serial `EE05DB505AE9`) очищен через `diskpart clean` и
  перезаписан образом `aios-kernel-run/out/aios-kernel-usb-limine-1000hz.img`
  (4 683 776 байт, SHA-256
  `4054F225B6B669897DBDCC513877A39B910A10169D109859A4F72C18807F13AA`)
  через привилегированный raw-записыватель `CreateFileW`. Перед очисткой
  проверена личность диска: ровно один диск с таким серийным номером, номер 3.
- Полная перечитка дала совпавший SHA-256; загрузочные байты MBR —
  `EB 3C 90 LIMIT`, сигнатура `55 AA`; ELF ядра начинается с `7F 45 4C 46`
  в LBA 32 (байт 65536). Логи: `boot/out/flash-limine-1000hz-disk3.log` и
  `boot/out/flash-verify-1000hz.log`.
- Прежняя строка `kernel magic: 00 00 00 00` оказалась ложным срабатыванием:
  raw-чтение 16 байт падало с ошибкой 87 (нужен буфер, выровненный по сектору),
  чтение 512 байт подтверждает ELF. Флешка теперь грузит ядро с 1000 Гц
  в режиме Legacy BIOS.

## v2.78.2 - Таймер ядра поднят до 1000 Гц для более отзывчивого ввода (2026-11-18)

### Причина ощущаемого замедления
- Прошивка от 06.10.2026 собрана до `b995771` (v2.68.3), который исправил
  обработку перезагрузки PIT и калибровку частоты шины LAPIC. Её «100 Гц»
  таймер работал в ~5–7 раз быстрее реального времени: `bus_hz=73,922,492` и
  `init_count=739,224` вместо корректных `bus_hz≈1,005,733,407` и
  `init_count≈10,057,334`. За идентичные 20 с в QEMU её uptime дошёл до
  `tick 105s`, тогда как у исправленного ядра — `tick 14s`.
- Всё, что зависит от `TICKS`, работало с этим завышением: цикл `idle_loop`
  просыпался на каждом тике (`hlt`), гейт GUI был равен одному тику,
  вытеснение происходило каждые 25 тиков, демо-задачи ring 3 спали 20 тиков.
  Старая флешка казалась быстрее из-за быстрых часов, а не из-за лучшего рендера.

### Изменения
- `interrupts::TIMER_HZ` теперь равен 1000. Делители PIT/LAPIC, `SWITCH_DIVIDER`,
  сторож зависаний, таймеры сокетов и отображение uptime выводятся из этой
  константы: реальные интервалы не меняются, а опрос ввода становится в ~10 раз
  чаще.
- Гейты рендера и датчиков выражены в единицах `TIMER_HZ`: GUI 100 Гц, TUI 20 Гц,
  датчики крышки и температуры 20 Гц. Сообщения мыши по-прежнему вызывают
  немедленную перерисовку.
- Сны демо-задач ring 3 вычисляются от `TIMER_HZ` (200 мс старт/спящий, 60 мс
  GUI-клиент) вместо захардкоженных 20/6 тиков.
- `boot/assets/aios/config/system.conf` и пример в `aios-config` объявляли
  `scheduler.tick_hz = 1000` (позже удалено в v2.79.0 как нерабочий параметр).

### Проверено
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace` и `cargo build --workspace --release` —
  всё зелёное.
- Bare-metal ядро пересобрано с `--features limine` (1 003 280 байт) и вшито в
  `aios-kernel-run/out/aios-kernel-usb-limine-1000hz.img`
  (SHA-256 `4054F225B6B669897DBDCC513877A39B910A10169D109859A4F72C18807F13AA`).
  За 20 с в QEMU лог содержит `periodic 1000 Hz tick armed`, handoff Limine и не
  содержит паник; эффективная частота тиков под TCG — ~500 Гц против ~75 Гц у
  образа с 100 Гц.
- Физическая флешка НЕ перезаписывалась; для прошивки требуется явное подтверждение.

## v2.78.1 - Флешка перезаписана ядром с восстановленным Limine (2026-11-18)

### Проверено
- По явному подтверждению пользователя диск `\\.\PhysicalDrive3` (Kingston
  DataTraveler 3.0) очищен через `diskpart clean` и перезаписан гибридным
  Limine-образом с только что собранным ядром из v2.78.0
  (`aios-kernel-run/out/aios-kernel-usb-limine-test.img`, 4 683 776 байт,
  SHA-256 `4CBB553228A846C87F923318930FDBDF3B5FD7F4C4E56B4C47456748EC5A9535`).
  Полная перечитка дала совпавший SHA-256; диск начинается с `EB 3C 90 LIMIT`
  и заканчивает первый сектор сигнатурой `55 AA`; ELF ядра (`7F 45 4C 46`)
  находится по байтовому смещению 65 536. Windows видит диск как MBR.
- Прежний рабочий образ сохранён в `aios-kernel-run/out/aios-kernel-usb.img`
  (SHA-256 `F5E8EB7E459D7309FEA4FDCBE258BF13B1DD47A4F6A33A992FD2FFB808DA420B`).

### Заметки
- Поскольку полная пересборка ISO по-прежнему заблокирована отсутствием
  бинарников Limine и `xorriso`, новое ядро размещено в области загрузочного
  раздела существующего образа (ISO LBA 32), чем перезаписана старая UEFI-стадия.
  Флешка поэтому загружается только через Legacy BIOS — это соответствует
  ноуту 2008 года, для которого она используется. Попытка дописать ядро в конец
  ISO и расширить том/MBR была отклонена Limine в QEMU: в `limine.conf` указано
  `kernel_path: boot():/boot/aios-kernel`, поэтому Limine ищет ядро только в
  загрузочном разделе.

## v2.78.0 - Восстановлен путь загрузки Limine / Legacy BIOS (2026-11-18)

### Исправлено
- Рабочий Legacy-образ на ноуте был собран 06.10.2026, но в исходниках путь
  Limine потерялся: коммит `6f03a1a` перевёл `aios-kernel` на UEFI-only handoff
  `aios-boot`. Из актуальных исходников ветка не восстанавливалась. Она
  возвращена через Cargo-feature, не заменяя UEFI-путь:
  - `aios-kernel/Cargo.toml`: опциональная зависимость `limine = "=0.6.5"`,
    `default = []`, `limine = ["dep:limine"]`.
  - `linker.ld`: `KEEP` секций `.requests_start` / `.requests` /
    `.requests_end`, чтобы Limine находил запросы в сборке с `limine`.
  - `main.rs`: статики запросов и `_start` без аргументов существуют только при
    `--features limine`; без feature `_start(bootinfo: *const BootInfo)`
    остаётся прежней точкой входа `aios-boot`. Обе ведут в общий `kmain`.
    `limine_bootinfo()` преобразует запросы в существующий контракт `BootInfo`:
    смещение HHDM, RSDP, первый VBE/GOP-framebuffer (физический адрес =
    `fb.address() - hhdm`, поэтому `Framebuffer::new` применяет offset ровно
    один раз) и регионы `MEMMAP_USABLE`.
  - `aios-kernel-run` теперь собирает ядро с `--features limine`; нативный
    UEFI-образ (`aios-image`) собирает тот же крейт без features. Комментарии
    в `boot.rs` / `framebuffer.rs` описывают оба пути.

### Проверено
- `cargo build --release --target x86_64-unknown-none` и та же команда с
  `--features limine` проходят; `cargo clippy ... -D warnings` чист для обоих
  вариантов, как и `cargo fmt`.
- QEMU с Legacy BIOS, загрузка с пропатченной копии гибридного образа (свежее
  ядро перенаправлено на LBA 32 вместо 1585, рабочий образ не тронут): serial-лог
  `boot/out/limine-legacy-serial.log` содержит `aios-kernel: Limine handoff`,
  `framebuffer = 1280x800 pitch=5120 bpp=4 usable=true addr=0xffff8000fd000000`,
  `framebuffer self-check OK`, `usable memory regions = 3`, `paging selftest OK.`,
  тесты кучи, `interrupts online.`, планировщик, IPC и тики socket ping-pong —
  паники нет.

### Заметки
- Полная пересборка ISO/USB из актуальных исходников в этом окружении по-прежнему
  невозможна: отсутствуют `iso/limine/limine-binary` (`limine-bios-cd.bin`,
  `limine-uefi-cd.bin`, `limine-bios.sys`, `BOOTX64.EFI`) и `xorriso.exe`, а старое
  дерево `C:\MyProject\AIOS` больше не существует. Флешка
  `\\.\PhysicalDrive3` **не перезаписывалась**: на ней остался рабочий образ
  Limine от 06.10.2026 с SHA-256
  `F5E8EB7E459D7309FEA4FDCBE258BF13B1DD47A4F6A33A992FD2FFB808DA420B`.
  Для перепрошивки требуется явное подтверждение.
- Limine передаёт `modules` и `kernel_phys/virt/size` равными нулю;
  `config::init()` корректно обрабатывает ноль модулей, поэтому это задокументированное
  ограничение, а не отказ загрузки.

## v2.77.1 - Проверка на Legacy BIOS: на флешку записан гибридный Limine-образ (2026-11-18)

### Проверено
- Целевой ноут — **AMI Legacy BIOS 2008 года** (`A163NSMS` v1.04,
  Intel Core 2 Duo T5750), без пунктов UEFI/CSM/Secure Boot в Setup. Образ
  UEFI-only GPT/ESP там загрузиться не может: защитный MBR имеет нулевой
  bootstrap-код, поэтому прошивка останавливается на мигающем курсоре чёрного
  экрана.
- Флешка Kingston DataTraveler 3.0 (`\\.\PhysicalDrive3`) очищена через
  `diskpart clean` и перезаписана **гибридным Limine-образом**
  `aios-kernel-run/out/aios-kernel-usb.img` (4 683 776 байт). Образ начинается с
  `EB 3C 90 LIMIT` (MBR-стадия Limine, сигнатура `55 AA`) и грузится через Legacy
  BIOS thanks `limine bios-install`. Полная перечитанная SHA-256 совпала:
  `F5E8EB7E459D7309FEA4FDCBE258BF13B1DD47A4F6A33A992FD2FFB808DA420B`.
  Windows после записи видит диск как MBR. Предыдущий UEFI-образ намеренно
  уничтожен; теперь флешка грузит микроядро `aios-kernel` (framebuffer/serial)
  на старом ноуте.

### Заметки
- Перед записью потребовался `diskpart clean`: пока GPT был смонтирован,
  `CreateFileW` отвергал запись с `ERROR_ACCESS_DENIED` после первого чанка.
  `scripts/flash-usb.ps1` на этом хосте не работает (открывает устройство с
  `FileShare.None`), поэтому использован собственный writer через `CreateFileW`.
- Исходный код и сборки не менялись: M5.2 (Secure Boot и проверка загрузки на
  реальном железе) по-прежнему ждёт результата загрузки на ноуте.

## v2.77.0 - Собственная загрузка: упразднён старый Linux Live USB-путь (2026-11-18)

### Удалено
- Старый Linux Live USB-путь упразднён. Удалён весь каталог `live/`
  (`build.sh`, `init.rs`, `sfs-up.sh`, `rcS`, `aios-launch`, `aios-install`,
  `grub.cfg`, `inittab`, `blocks.conf`, `blocks/README.md`,
  `out/aios-live.iso`), хост-скрипты сборки `scripts/build-live-iso.ps1`,
  `scripts/build-live-iso.sh`, `scripts/fix-wsl2.ps1`, а также временные
  `scripts/_*.ps1`, использовавшиеся при отладке M5.1. Удалён мёртвый
  `.github/workflows/live-iso.yml` (собирал и выкладывал тот ISO) и устаревшее
  упоминание `live/build.sh` в `aios/Cargo.toml`.
- Причина: поддерживаемый путь загрузки на железо — это нативный UEFI-only
  образ GPT/ESP (`aios-image` собирает его, `aios-install` записывает на диск).
  Linux-initramfs/гибридный ISO-установщик дублировал эту роль и больше не
  поддерживается. Прежние вехи Limine/AIOS-LIVE остались в истории журнала и в
  `docs/TODO.md`.

### Сохранено
- `scripts/install.ps1`, `scripts/install.sh`, `scripts/qemu-smoke.ps1` и
  `scripts/flash-usb.ps1` (хост-установка/QEMU/запись Limine-флешки) не относятся
  к Linux Live-пути и остались без изменений.

### Документация
- `docs/ARCHITECTURE.md`, `docs/INTERFACE.md`, `docs/SCHEME.md`, `docs/TODO.md`
  и их `.ru.md`-версии теперь описывают только нативный UEFI-путь; исторические
  записи с упоминанием упразднённого пути оставлены без изменений.

## v2.76.1 - Собственная загрузка M5.1: реальная запись на USB проверена (2026-11-18)

### Исправлено
- Размер физического диска нельзя получить через `SeekFrom::End(0)` в Windows
  (`ERROR_INVALID_FUNCTION`). `aios-install` теперь использует
  `DeviceIoControl(IOCTL_DISK_GET_LENGTH_INFO)` для `\\.\PhysicalDriveN` и в
  `plan()`, и в `--list`.
- Windows отвергала и запись через `std::fs::OpenOptions`. Физические цели
  открываются через `CreateFileW` с `GENERIC_READ|GENERIC_WRITE` и
  `FILE_SHARE_READ|FILE_SHARE_WRITE`, запись идёт через выровненный по сектору
  буфер, а `flush` для диска не вызывается. Сообщения об ошибках теперь
  содержат шаг и байтовое смещение.

### Проверено
- Запуск с повышенными правами на Kingston DataTraveler 3.0 USB
  (`\\.\PhysicalDrive3`, 29 592 МиБ): записано 336 609 792 байт, каждый чанк
  перечитан, CRC32 `466BA1BB`. Windows видит один GPT-раздел со смещением
  1 МиБ, размером 320 МиБ и типом ESP
  (`c12a7328-f81f-11d2-ba4b-00a0c93ec93b`).
- 6/6 тестов установщика, `cargo fmt --check` и `cargo clippy --all-targets
  -D warnings` чисто.

## v2.76.0 - Собственная загрузка M5.1: Rust-установщик образа UEFI (2026-11-18)

### Добавлено
- **`aios-install`** (`boot/aios-install`, отдельный `std`-крейт, 6 юнит-тестов):
  установщик на хосте, который проверяет образ GPT/ESP, собранный `aios-image`,
  и записывает его байт-в-байт в файл или на Windows `\\.\PhysicalDriveN`. Перед
  записью проверяются защитный MBR, оба заголовка GPT и их CRC, запись
  `AIOS ESP`, сигнатура FAT32 и точный размер образа. Целевой диск может быть
  больше образа — хвост сохраняется. Каждый чанк 1 МиБ перечитывается через
  отдельный дескриптор и сравнивается, после чего префикс цели повторно
  проверяется и считается его CRC32.
- **Безопасный CLI по умолчанию**: `aios-install --list` только читает список
  физических дисков; `--image <IMG> --device <PATH>` лишь валидирует образ и
  печатает план (размер, CRC32, backup LBA GPT, диапазон ESP, тип и размер цели);
  запись требует `--write --yes`. Цель меньше образа или совпадающая с исходным
  файлом отвергается. PowerShell, diskpart и сторонние флешеры не нужны.

### Исправлено
- `inspect()` предполагал `last_usable = backup_lba - ENTRY_ARRAY_SECTORS`, но
  `aios-image` резервирует ещё один сектор под резервный заголовок GPT. Теперь
  проверка требует `last_usable + ENTRY_ARRAY_SECTORS + 1 == backup_lba` и
  дополнительно сверяет, что резервный заголовок указывает на резервный массив
  записей: настоящие образы принимаются, несогласованные GPT отвергаются.

### Проверено
- 6/6 тестов установщика, `cargo fmt --check` и `cargo clippy --all-targets
  -D warnings` чисто.
- Сухой прогон на настоящем образе 321 МиБ: CRC32 `466BA1BB`, backup LBA 657440,
  ESP LBA 2048..657407. Файловая цель 400 МиБ записана (336609792 байт, все
  чанки перечитаны, CRC32 `466BA1BB`) и загружена в QEMU/OVMF: ядро 25 с
  выводило строки планировщика/IPC/сокетов.

## v2.75.0 - Собственная загрузка M4.2: писатель живых обновлений и откат на ESP (2026-11-18)

### Добавлено
- **`aios-storectl`** (`boot/aios-storectl`, отдельный `std`-крейт, 11
  юнит-тестов): offline-писатель `/aios/store`. `StoreIo` абстрагирует ESP как
  хранилище с путями-ключами, а `DirStore` отображает его на каталог хоста, так
  что один и тот же код обновляет примонтированный ESP, дерево
  `boot/out/assets` или in-memory тестовое хранилище. `init` создаёт первое
  поколение, `commit` копирует payload в неактивный слот и применяет
  `UpdatePlan` по порядку, `rollback` переключает манифест назад без
  переписывания payload, а `verify` повторяет проверки загрузчика и называет
  каждую причину отказа слота.
- **Симуляция прерывания**: `commit --fail-after
  payloads|staging|active|manifest|retired` останавливается после любой
  контрольной точки. Возвращаемое `Commit::interrupted` и вывод CLI называют
  шаг, поэтому обесточивание воспроизводимо без реального железа.
- **Хранилище в стейдже `aios-image`**: начальное поколение сначала пишется
  реальными файлами в `boot/out/assets/aios/store` через `aios-storectl::init`,
  проверяется через `aios-storectl::verify` и лишь затем переносится в FAT
  функцией `copy_tree`. Дублирующий прямой FAT-писатель удалён. Флаг
  `--reuse-assets` собирает образ из уже обновлённого дерева стейджа,
  сохраняя новое поколение для QEMU.
- **CLI**: `aios-storectl verify|update|rollback|init --esp <DIR> [--add
  <module>=<FILE>] [--fail-after STEP] [--sequence N]`; ненулевой статус
  выхода, если загружаемого слота нет.

### Исправлено
- `UpdatePlan::retired_header()` использовал `sequence - 1`, но загрузчик
  проверяет слот по выбранному манифесту. После обновления retired-слот не
  проходил `matches()`, и откат на `previous_slot` не запускался: плохой новый
  payload оставлял набор блоков нерабочим. Теперь заголовок несёт новый
  sequence и CRC манифеста; два регрессионных теста покрывают откат после
  обновления и после rollback.

### Проверено
- `aios-storectl` 11/11, `aios-bootstore` 26/26, `aios-image` 10/10;
  `cargo clippy --all-targets -D warnings` и `cargo fmt --check` чисто.
- QEMU/OVMF, успешное обновление: `store manifest sequence 2 (copy 0), active
  slot 1, previous slot 0`, `store slot 1 verified at sequence 2 (1 block(s))`,
  новый блок печатает `hello from aios-wasmhost`.
- QEMU/OVMF, повреждённый активный payload: `store slot 1 unusable: payload
  checksum mismatch`, `store slot 0 verified at sequence 2 (2 block(s))`,
  запускается старый блок. QEMU/OVMF, `--fail-after staging`: загрузчик всё ещё
  выбирает sequence 1, слот 0. Отдельный `rollback` через CLI после полного
  обновления выбирает слот 0 на sequence 3.

## v2.74.0 - Собственная загрузка M4.1: постоянное A/B-хранилище на ESP (2026-11-17)

### Добавлено
- **`aios-bootstore`** (`boot/aios-bootstore`, отдельный `no_std`-крейт без
  зависимостей вне `core`, 24 юнит-теста): дисковый контракт постоянного
  хранилища в `/aios/store`. `manifest` задаёт фиксированный манифест на 1000
  байт little-endian (заголовок 40 байт + 16 записей по 60 байт, CRC32 по
  всему буферу), который пишется двумя копиями; `slot` задаёт 32-байтный
  заголовок слота с контрольной суммой и машину `SlotState`
  (`Empty`/`Staging`/`Active`/`Retired`/`Bad`); `Store` выбирает новейший
  валидный манифест, указывает устаревшую копию, которую обязан заменить
  писатель, и строит `UpdatePlan` для обновления или отката. Крейт никогда не
  обращается к файловой системе, поэтому формат и crash-safe порядок коммита
  тестируются на хосте.
- **Протокол коммита**, задокументированный и закодированный в крейте:
  payload-файлы → заголовок `Staging` → заголовок `Active` → устаревшая копия
  манифеста → заголовок `Retired`. Падение до записи манифеста оставляет
  старое поколение загружаемым, после — новое; загрузчик откатывается на
  `previous_slot`, если активный слот не проходит проверку.
- **Начальное поколение при сборке образа**: `aios-image` пишет `/aios/store`,
  где слот 0 содержит все стейдженные `*.wasm`-блоки, слот 1 пуст под первое
  живое обновление, обе копии манифеста имеют sequence 1, а у каждого слота
  есть заголовок; затем хранилище читается обратно (`manifest.a`, заголовок
  слота 0, CRC, число записей) в рамках проверки образа.
- **Интеграция с загрузчиком**: `aios-boot` читает обе копии манифеста,
  выбирает новейшую валидную, проверяет заголовок слота и каждый payload
  (размер + CRC32), пробует активный слот, затем `previous_slot`, и логирует
  `+N from store`. Валидное хранилище становится авторитетным набором блоков,
  поэтому автопоиск в `/aios/blocks` пропускается; записи `block = ...` из
  `boot.conf` сохраняются. Отсутствующее или невалидное хранилище откатывается
  на drop-in-поиск, не ломая загрузку.

### Исправлено
- Поиск каталога в `aios-image` сравнивал только базовое 8.3-имя, поэтому
  `MANIFEST.A` искался как `MANIFEST` и не находился; теперь сравнивается
  полное 8.3-имя вместе с расширением.

### Проверено
- `aios-bootstore` 24/24, `aios-boot --lib` 16/16, `aios-image` 10/10;
  `cargo clippy -D warnings` и `cargo fmt --check` чисто для всех трёх
  крейтов плюс сборка загрузчика под `x86_64-unknown-uefi`.
- Headless QEMU/OVMF: `aios-image: verified store sequence 1, slot0 header 2
  entries`, `aios-boot: store manifest sequence 1 (copy 0), active slot 0,
  previous slot 1`, `store slot 0 verified at sequence 1 (2 block(s))`,
  `modules = 5 (3 conf, 2 wasm; +2 / +0 discovered, +1 from store)`,
  `hello from aios-wasmhost`, `2 block(s): 2 ran`, `scheduler online`, без
  `PAGE FAULT`/`FATAL`.

## v2.73.0 - Собственная загрузка M3.3: EasyLang Core компилирует блоки при сборке образа (2026-11-16)

### Добавлено
- **`aios-easylang` — компилятор EasyLang Core** (`boot/aios-easylang`,
  отдельная библиотека `no_std` + `alloc` и host-CLI, 21 юнит-тест):
  императивный язык над `i32` для блоков (`let`, присваивание, `log "текст"`,
  `exit`, `yield`, `if`/`else`, `while`, `and`/`or`/`not`, сравнения,
  арифметика, `now_ms()`, `true`/`false`, комментарии `#`, разделители
  newline/`;`), нацеленный ровно на подмножество `aios-wasmhost`: один экспорт
  `run`, только реально использованные импорты (`aios.log`, `aios.exit`,
  `aios.now_ms`, `aios.yield`), не более 16 переменных на функцию, без
  пользовательских функций и все строковые литералы в одном data-сегменте на
  одной странице.
- **Двухпроходный генератор кода**: `lexer`/`parser` строят AST с позициями;
  анализ разрешает имена, отвергает дубли и неизвестные переменные и
  упаковывает строковый блоб; эмиссия интернирует типы, упорядочивает импорты
  `log, exit, now_ms, yield`, пишет секции type/import/function/memory/export/
  code/data и понижает `while` в `block`/`loop`, `if`/`else` в `0x04`/`0x05`,
  `and`/`or` — в нормализованные `i32.and`/`i32.or` без короткого замыкания, а
  унарный минус — в `0 - x`. Ошибки содержат `line:column`.
- **Конвейер образа**: `aios-image` стейджит `boot/assets` в `boot/out/assets`,
  компилирует каждый `aios/easylang/*.easy` в `aios/blocks/<stem>.wasm`,
  убирает каталог исходников с ESP и проверяет наличие
  `/aios/blocks/hello.wasm`. Теперь `boot/assets/aios/easylang/hello.easy` —
  единственный источник правды для штатного блока.
- **CLI**: `aios-easylang <input.easy> [-o output.wasm] [--check]`; по
  умолчанию вывод — входной путь с расширением `.wasm`.
- **Справочник**: `docs/EASYLANG.md` и `docs/EASYLANG.ru.md`.

### Изменено
- Закоммиченный `boot/assets/aios/blocks/hello.wasm` удалён; stock-тест
  `aios-wasmhost`, который его включал, убран, а тест «скомпилировать,
  провалидировать, запустить» теперь живёт в `aios-easylang` (направление
  dev-зависимости остаётся ацикличным). `boot/aios-easylang` добавлен в
  `workspace.exclude`.

### Исправлено
- Парсер: `if` без `else` съедал перевод строки после `}`, поэтому следующая
  корректная инструкция считалась ошибкой разделителя; теперь парсер
  просматривает переводы строк вперёд и оставляет их, если `else` нет.
- Лексер: токен `%` сообщал колонку после оператора, а не колонку оператора.
- `now_ms()` лексился как идентификатор, но не разбирался; теперь это
  первичное выражение с обязательным пустым списком аргументов.

### Проверено
- `cargo test` в `aios-easylang` 21/21; `aios-wasmhost` 42/42 + 1 doc-тест;
  `cargo clippy --all-targets -- -D warnings` чисто для `aios-easylang`,
  `aios-image` и `aios-wasmhost`; `cargo fmt --check` чисто.
- Headless QEMU/OVMF: `aios-image: compiled hello.easy -> blocks/hello.wasm
  (95 bytes)`, `[block] blocks/hello.wasm: hello from aios-wasmhost`,
  `ran: entry 'run' (1 page(s))`, `used 5 of 20000 instruction(s)`,
  `2 block(s): 2 ran, 0 skipped, 0 failed`, затем `scheduler online` и 16 с
  тиков без `PAGE FAULT`/`FATAL`.

## v2.72.0 - Собственная загрузка M3.2: ядро исполняет блоки в песочнице (2026-11-16)

### Добавлено
- **Запуск блоков в ядре** (`aios-kernel/src/blocks.rs`): `blocks::init()`
  обходит все `MODULE_BLOCK`, выводит имя из имени модуля
  (`blocks/hello.wasm` → `hello`), читает `blocks.<stem>.rights` и
  `blocks.<stem>.fuel` через слой `config`, разбирает образ на месте через HHDM
  (`aios-wasmhost`), отвергает блок, которому нужно право, не выданное
  токеном, выделяет в куче ядра одну линейную память `pages × 64 КиБ`,
  инстанцирует модуль (сегменты данных и start-функция) и вызывает его экспорт
  `run` или `_start`. `SerialEnv` реализует `Env` хоста: `aios.log`
  превращается в `[serial] [block] <name>: <text>`, `aios.now_ms` читает
  `interrupts::TICKS` с частотой `TIMER_HZ`. Каждый блок пишет строку-
  доказательство (`ran: entry 'run' (N page(s))`,
  `used X of Y instruction(s)`), `Trap::Exited` считается нормальной
  остановкой, а плохие блоки считаются как skipped/failed и не останавливают
  ядро.
- **Порядок загрузки**: запуск блоков — шаг 6 `_start`, между `heap online` и
  GDT/IDT, поэтому блок исполняется в одном потоке и его ограничивает только
  бюджет топлива; остальные шаги перенумерованы 7-15.
- **Доказательство в штатном образе**: `boot/assets/aios/blocks/hello.wasm`
  (95 байт: импорт `aios.log`, одна страница памяти, один сегмент данных,
  экспорт `run`) находится загрузчиком автопоиском (не указан в `boot.conf`) и
  печатает `hello from aios-wasmhost`; найденный
  `boot/assets/aios/config/blocks.conf` выдаёт право `log` и бюджет 20000
  инструкций. `aios-image` теперь проверяет наличие обоих файлов в образе, а в
  `aios-wasmhost` есть постоянный тест, что штатный блок разбирается и
  исполняется.

### Проверено
- Headless-загрузка QEMU/OVMF: `aios-boot: /aios/blocks holds 2 file(s), +1 new
  module(s)`, `[cfg] blocks.hello.rights = "log" (config/blocks.conf)`,
  `[block] blocks/empty.wasm ran: start() only (0 page(s))`,
  `[block] blocks/hello.wasm: hello from aios-wasmhost`,
  `[block] blocks/hello.wasm ran: entry 'run' (1 page(s))`,
  `[block] blocks/hello.wasm used 5 of 20000 instruction(s)`,
  `[block] 2 block(s): 2 ran, 0 skipped, 0 failed, 5 instruction(s)`, затем
  `scheduler online` и 15 с тиков без `PAGE FAULT`/`FATAL`.
- `cargo test` в `aios-wasmhost` 43/43 + doc-тест 1/1, `cargo clippy
  --all-targets -- -D warnings` чисто для `aios-wasmhost` и `aios-image`,
  `cargo clippy --target x86_64-unknown-none --release -- -D warnings` чисто для
  `aios-kernel`, `cargo fmt --check` чисто для всех трёх.

## v2.71.0 - Собственная загрузка M3.1: хост WebAssembly в песочнице для блоков (2026-11-16)

### Добавлено
- **`aios-wasmhost` — рантайм песочницы** (`boot/aios-wasmhost`, отдельный
  крейт `no_std` + `alloc`, 42 юнит-теста + 1 doc-тест): `module` разбирает и
  статически проверяет подмножество бинарного формата на месте — сигнатуры
  только `i32` (до 8 параметров, 1 результат), одна память до 16 страниц
  (1 MiB), не более 16 импортов / 64 функций / 16 экспортов / 16 сегментов
  данных, сбалансированные `block`/`loop`/`if` и проверка каждого опкода,
  ветвления, индекса локальной переменной и функции; секции таблиц, глобалов,
  элементов и data-count отвергаются, а не игнорируются молча.
- **Вентиль capability** (`cap`): `Rights` (`log`, `exit`, `clock`, `yield` —
  то же написание, что в `*.conf`) с `from_names`/`Display`/`BitOr` и
  `Token { block, rights, fuel }`; `Host` отказывает импорту, который токен не
  разрешает, с `Trap::Denied`.
- **Детерминированный интерпретатор** (`interp`): без рекурсии по стеку Rust —
  фиксированные 16 кадров вызовов, стек значений на 96 слотов, 64 локальных
  переменных и 64 кадра управления; каждая инструкция тратит единицу топлива,
  `aios.log` стоит `1 + len/64`, а каждое чтение/запись памяти проверяется по
  объявленным страницам. Единственная поверхность хоста — `Env` (`log`,
  `now_ms`, `idle`) за импортами `aios.log(ptr, len)`, `aios.exit(code)`,
  `aios.now_ms() -> i32`, `aios.yield()`.
- **Тестовый ассемблер на хосте** (`test_asm`): помощники для LEB128, секций,
  типов, импортов, функций, памяти, экспортов, start, кода, данных и
  `i32.const`, поэтому каждый тест собирает настоящий модуль, а не hex-блоб.

### Исправлено
- `br`/`br_if` из `block`/`if` возвращался на уже потреблённый `end` и снимал
  родительский кадр управления; теперь ветвление перепрыгивает этот `end`
  (`interp::Host::branch`).
- Тест ридера для имени с префиксом длины объявлял 5-байтовую строку как
  3 байта, а тест памяти кодировал `i32.const 100` одним байтом `0x64`
  (signed LEB128 читает его как -28); исправлены фикстуры, а не декодер.

### Проверено
- `cargo test` 42/42 + doc-тест 1/1, `cargo clippy --all-targets --
  -D warnings` чисто, `cargo fmt --check` чисто; крейт добавлен в корневой
  `workspace.exclude`, поэтому на host-workspace он не влияет.

## v2.70.0 - Собственная загрузка M2: общий ридер настроек, автопоиск drop-in, слой config в ядре (2026-11-14)

### Добавлено
- **`aios-config` — общий ридер настроек** (`boot/aios-config`, `no_std`, без
  аллокаций, 9 юнит-тестов): `key = value` с комментариями `#`, ключами после
  trim (`[A-Za-z0-9._-]`), необязательными кавычками `"`/`'`, пустыми
  значениями, пропуском некорректных строк и last-one-wins для дублей.
  `Config` заимствует текст и разбирает его лениво (`entries`, `get`,
  `get_u32`, `get_bool`, `count`, `duplicates`); `parse_u32`/`parse_bool`
  декодируют отдельное значение (десятичное или hex `0x`,
  `true/yes/on/1`, `false/no/off/0`). Загрузчик и ядро используют один крейт,
  поэтому значение, принятое загрузчиком, ядро разбирает так же.
- **Автопоиск drop-in в загрузчике** (`boot/aios-boot/src/config.rs`,
  `BootConfig::discover`, 5 новых тестов): `boot.conf` теперь только запускает
  загрузку — каждый остальной `\aios\config\*.conf` передаётся ядру как
  `MODULE_CONFIG`, а каждый `\aios\blocks\*.wasm` как `MODULE_BLOCK`. Только
  простые имена файлов (без разделителей и dot-файлов), фильтр по расширению,
  явные записи `boot.conf` главнее при ASCII-сравнении без учёта регистра
  (FAT32), найденные файлы сортируются по имени. Отсутствующий каталог — не
  ошибка, превышение `MAX_MODULES` — ошибка. `main.rs` перечисляет оба
  каталога через `FileSystem::read_dir` и логирует
  `modules = N (C conf, W wasm; +a / +b discovered)`.
- **Слой настроек в ядре** (`aios-kernel/src/config.rs`, M2): каждый модуль
  `MODULE_CONFIG` читается на месте через direct map (без копирования и
  аллокаций, с проверкой `hhdm_offset`), логируется как
  `[cfg] layer '<name>' = N key(s)`, выводится как
  `[cfg] key = "value" (layer)` с предупреждениями о дублях и разрешается от
  последнего слоя к первому, поэтому drop-in переопределяет базовый файл.
  Тогда `scheduler.tick_hz` сверялся с `interrupts::TIMER_HZ`, а
  `memory.heap_min_kib` с `heap::HEAP_SIZE`; оба расхождения логировались.
  Устарело в v2.79.0: оба ключа удалены, поскольку они не могут изменить
  compile-time константы.
- **`boot/assets/aios/config/net.conf`**: drop-in, намеренно отсутствующий в
  `boot.conf` (`net.dhcp`, `net.hostname`, `net.mtu`), сквозное
  доказательство автопоиска — в логе загрузки появляется
  `[serial] [cfg] net.dhcp = true (from 'config/net.conf', discovered
  drop-in)`.
- **Проверка образа** (`boot/aios-image`): `verify_image` дополнительно
  требует drop-in `net.conf` в `/aios/config`, поэтому образ, молча
  потерявший полезную нагрузку автопоиска, падает на сборке, а не грузится без
  неё.

### Проверено
- Headless-загрузка QEMU/OVMF сгенерированного образа: загрузчик сообщает
  `/aios/config holds 2 file(s), +1 new module(s)`, ядро — 2 слоя и 11 ключей,
  `net.dhcp` берётся из drop-in, обе сверки совпадают (`100 Hz`,
  `4096 KiB`), `scheduler online`, пять ring-3 задач, `sock-t ok`, нет
  `PAGE FAULT` и `FATAL`.
- `cargo fmt` для каждого затронутого крейта; `cargo clippy -- -D warnings`
  чисто для `aios-config` (`--all-targets`), `aios-boot` (host `--lib` и
  `x86_64-unknown-uefi`), `aios-kernel` (`x86_64-unknown-none --release`) и
  `aios-image` (`--all-targets`); юнит-наборы: `aios-config` 9/9,
  библиотека `aios-boot` 16/16, `aios-bootinfo` 5/5, `aios-image` 10/10.

## v2.69.0 - Собственная цепочка загрузки UEFI: свой загрузчик, BootInfo, сборщик GPT/FAT32-образа (2026-11-14)

### Добавлено
- **`aios-boot` - собственный UEFI-загрузчик AIOS** (`boot/aios-boot`, таргет
  `x86_64-unknown-uefi`, `uefi` 0.41): читает `/aios/boot.conf`, файлы
  `config/*.conf` и блоки `blocks/*` с ESP, загружает статический ELF ядра,
  сам строит 4-уровневые таблицы страниц (ядро по `0xffffffff80000000` в
  PML4[511], HHDM `0xffff800000000000` в PML4[256], heap/MMIO в PML4[510],
  загрузочный стек 64 КиБ по `0xfffffe0000000000` в PML4[508]), вызывает
  `ExitBootServices` и передаёт управление из identity-mapped stub-страницы
  4 КиБ с новым CR3, `rsp = BOOT_STACK_TOP - 8` и
  `rdi = HHDM + phys(BootInfo)`. Host-testable библиотека содержит `config`,
  `elf`, `paging` и `BootError` (11 юнит-тестов); UEFI нужны только `main`,
  `framebuffer`, `serial` и `runtime`.
- **`aios-bootinfo` - контракт загрузчика и ядра** (`boot/aios-bootinfo`,
  `no_std`): `#[repr(C)] BootInfo` с магией `AIOSBOOT`, версией 1, физическим
  и виртуальным адресом ядра и его размером, RSDP, GOP-фреймбуфером, 128
  областями памяти и 64 описателями модулей; 8800 байт, фиксированная
  раскладка, без указателей.
- **`aios-image` - сборщик образа на чистом Rust** (`boot/aios-image`):
  собирает загрузчик и ядро, затем пишет GPT-диск с ESP на 320 МиБ (кластеры
  4 КиБ, 2 FAT, 32 зарезервированных сектора, длинные имена VFAT плюс
  сгенерированные псевдонимы 8.3) и заново проверяет MBR, заголовок GPT,
  boot-сектор FAT32 и обязательные пути полезной нагрузки. `--headless`
  загружает образ в QEMU/OVMF и сохраняет COM1 в `boot/out/serial.log`;
  `--no-run` только собирает и проверяет.

### Исправлено
- **Page fault внутри `{:08x}` на idle-стеке ядра**: `IDLE_STACK` - статик
  `[u8; 32 КиБ]` (выравнивание 1), поэтому его вершина оказалась нечётным
  адресом `0xffffffff800caae7`. `core::fmt::Arguments` хранит массив
  аргументов по `rsp + 0x10` и помечает форму «статическая `&str`» битом
  `args & 1`, поэтому нечётный адрес массива декодировался как строка
  размером в эксабайты, и писатель в COM1 уходил за конец образа ядра
  (`addr=0xffffffff80127000`). Теперь все вершины стеков ядра выравниваются
  на 16 байт через `sched::stack_top()`, а `spawn_kernel`/`spawn_user`
  проверяют этот инвариант.
- **Устаревший тест раскладки `BootInfo`**: `layout_is_stable` всё ещё ждал
  8832 байта, хотя структура занимает 8800; теперь ожидаемый размер
  выводится из заголовка (96) и двух массивов, плюс проверяется
  `BootInfo::new().size`.

### Проверено
- Headless-загрузка собранного образа в QEMU/OVMF: чистый серийный лог все
  30 с таймаута, `dhcp discover xid=00a10546` печатается через `{:08x}`,
  `scheduler online`, пять ring-3 задач, GUI и сокетные демо работают, нет
  `PAGE FAULT` и `FATAL`.
- `cargo fmt`, `cargo clippy -- -D warnings` (ядро для `x86_64-unknown-none`,
  загрузчик для `x86_64-unknown-uefi` и host-библиотеки, сборщик образа для
  всех таргетов) и юнит-наборы: библиотека загрузчика 11/11, BootInfo 5/5,
  сборщик образа 10/10.

## v2.68.7 - Live ISO: диагностическое меню загрузки, обход PCIe hotplug, возврат на VT1 (2026-11-10)

### Добавлено
- **Меню GRUB для диагностики на железе** (`live/build.sh`): в ISO теперь шесть
  пунктов - рекомендуемый (с `pcie_ports=compat`), подробный, подробный без
  обхода PCIe, `initcall_debug`, безопасный режим (`nomodeset pci=noacpi`) и
  спасательная оболочка (`rdinit=/rescue.sh`). Таймаут 20 с, чтобы пункт можно
  было выбрать на медленной консоли.
- **`/rescue.sh` в initramfs**: монтирует `/proc`, `/sys` и devtmpfs в `/dev`,
  печатает cmdline, блочные устройства, загруженные модули и хвост `dmesg`,
  после чего отдаёт оболочку. Пункт "rescue shell" показывает, доходит ли ядро
  до инициализации устройств там, где обычная загрузка выглядит зависшей.
- **Обход PCIe hotplug**: рекомендуемый пункт загружается с `pcie_ports=compat`,
  поэтому нативный драйвер `pciehp` не захватывает корневые порты PCIe
  (используется hotplug прошивки/ACPI). На части прошивок опрос нативных
  возможностей hotplug (`pcieport ...: pciehp: Slot #0 ...`) зависает и
  останавливает загрузку ещё до запуска `init`.

### Исправлено
- **Пустой экран после неудачного запуска X** (`live/sfs-up.sh`): `Xorg :0 vt7`
  переключает консоль на VT7 даже если затем падает, поэтому видимая консоль
  оставалась на пустом VT, а TUI работал на VT1 - экран выглядел зависшим.
  Теперь при отсутствии сокета `/tmp/.X11-unix/X0` скрипт делает `chvt 1`.
- **Флешка не находится при медленном определении** (`live/sfs-up.sh`): опрос
  блочных устройств увеличен с 4 до 15 с, а поиск squashfs повторяется до пяти
  раз (с паузой 2 с), поэтому диск `usb-storage`, появившийся позже, всё равно
  находится вместо перехода в режим "только TUI".
- **Блочные устройства virtio** (`live/sfs-up.sh`): модули `virtio`/`virtio_blk`
  тоже загружаются, поэтому образ можно загрузить в QEMU с virtio-диском (так
  проверялась загрузка этого релиза).
- **CI workflow** (`.github/workflows/ci.yml`): в системные пакеты задач
  check/clippy/test/coverage добавлен `libasound2-dev`. `cpal` (голосовое
  управление) тянет `alsa-sys`, чей build-скрипт падал без заголовков ALSA,
  поэтому все прогоны CI ломались с момента появления голосовой функции.

### Проверено
- ISO загружен в QEMU (ядро 6.18.62-0-lts, `-cdrom`): initramfs распакован,
  `/init` запустился, `/scan/boot/aios.squashfs` смонтирован, userland Alpine
  подключён, X поднялся и AIOS стартовал - сам образ исправен, значит сбой на
  железе связан с опросом PCIe в ядре.

## v2.68.6 — Сборка Live ISO починена для CI (ALSA, раздельный static/dynamic, без маскировки tail) (2026-11-09)

### Исправлено
- **`live/build.sh` (CI / GitHub Actions)**: в toolchain Alpine добавлен
  `alsa-lib-dev`, чтобы `aios-gui` собирался с новой голосовой зависимостью
  `cpal` (устранена ошибка pkg-config `alsa-sys`, из-за которой падал последний
  прогон workflow Live ISO).
- **Раздельные бинарники `aios` (static/dynamic)**: скрипт теперь собирает
  динамический `aios-bin` (target `target-dyn`, линковка с
  `libwebkit2gtk-4.1` для rootfs/браузера) и отдельный полностью статический
  `aios-static-bin` (target `target`, `+crt-static`) для initramfs, где нет
  загрузчика `ld-musl`. Раньше динамическая сборка затиралась, а
  `aios-static-bin` не создавался, что приводило к FATAL-проверке/ошибке копирования.
- **Видимость ошибок**: убраны `2>&1 | tail -N` у шагов `cargo build`, чтобы
  падающая компиляция завершалась с реальной ошибкой, а не маскировалась пайпом.
- **Загрузка minirootfs**: переход на `${ALPINE_BRANCH:-latest-stable}` и явный
  `FATAL`, если имя minirootfs не удалось определить (вместо жёсткого `v3.24`,
  который мог вернуть пустое имя).

### Изменено
- `scripts/build-live-iso.sh`: флаги Docker `-it` не передаются, когда TTY нет,
  поэтому обёртка корректно работает на CI-раннерах.
- `.github/workflows/live-iso.yml` (существующий): собирает ISO на
  `ubuntu-latest` и выкладывает артефакт `aios-live-iso` — используется для
  получения образа, когда локальный Docker/WSL2 недоступен.



### Добавлено
- **Голосовое управление в `aios-gui`** (`aios-gui/src/voice.rs`, нижняя
  панель): кнопка `🎤 Голос` открывает микрофон по умолчанию через `cpal`,
  повторный клик останавливает запись. Звук сводится в моно, ресемплируется в
  16 кГц и сохраняется в `AIOS_DATA_DIR/voice.wav`.
- **Внешний STT**: WAV распознаётся командой `AIOS_STT_CMD`, если она задана,
  иначе первым найденным в `PATH` из `whisper-cli` / `whisper` / `main` /
  `vosk-transcriber`; временные метки whisper.cpp отбрасываются перед
  сопоставлением.
- **Диспетчер команд** (русские и английские ключевые слова): калькулятор,
  настройки, браузер, терминал, файловый менеджер, звук, сеть, редактор,
  скриншот, смена обоев, а также подсказки по выключению/перезагрузке. Каждое
  действие сообщает результат рядом с кнопкой и в журнале активности.
- **Текстовый фолбэк**: если STT-движок не установлен, поле ввода принимает
  команду текстом, поэтому интерфейс остаётся рабочим без речевого движка.
- **Тесты**: `voice::tests` покрывает очистку транскрипта, распознавание
  намерений, неизвестные фразы и ресемплер 48 кГц → 16 кГц (всего 29 тестов
  GUI, все зелёные).

### Примечания
- `cpal` и `hound` — новые зависимости `aios-gui`; дополнительных системных
  библиотек не требуется. Без STT-бинарника кнопка сообщает, что установить,
  вместо молчаливого бездействия.

## v2.68.4 — Честная температура CPU: синтетика помечена, реальный DTS укреплён (2026-10-27)

### Исправлено
- **Неверная на вид температура CPU** (`aios-kernel/src/thermal.rs`): интерфейс
  показывал то, что лежало в модуле, не сообщая, откуда взято значение. На
  QEMU (и любом CPU, где термальные MSR фолтятся) демо-волна 45..92 °C
  рисовалась неотличимо от реального измерения, а неудачное чтение `0x19C`
  после успешной инициализации молча выдавало `TjMax` (обычно 100 °C) или
  0 °C.
  Теперь синтетическое значение помечается `~` в статус-баре TUI (`temp …c~ (simulated)` в окне System GUI; во вкладке System уже есть `sim=1`), волна
  держится в 45..60 °C и никогда не пересекает порог, а фолт, бит невалидного
  чтения (31) или неправдоподобная дельта считаются *отсутствием данных* —
  модуль переходит на помеченную волну и логирует это вместо выдуманного
  значения.
- **Укрепление фолбэка DTS** (`aios-kernel/src/thermal.rs`): если
  `IA32_TEMPERATURE_TARGET` (0x1A2) отсутствует, фолтится или содержит
  неправдоподобный TjMax, модуль принимает задокументированные 100 °C и
  продолжает использовать реальное чтение `0x19C`, а не выбрасывает рабочий
  датчик.
- **Перечисление DTS** (`aios-kernel/src/thermal.rs`): проверка возможностей
  теперь спрашивает CPUID.06H:EAX[0] (SDM 14.7.5.1) и оставляет старое поле
  leaf-1 EDX bit 22 как фолбэк, так что CPU с DTS, не выставляющие старый
  флаг, больше не попадают на синтетическую волну.
- **Термальный затвор** (`aios-kernel/src/thermal.rs`): `critical()` теперь
  требует реального чтения DTS, поэтому планировщик больше не ставит ring-3
  задачи на паузу по синтетическому значению. Порог 90 °C не менялся.

## v2.68.3 — база времени PIT исправлена; uptime больше не идёт быстрее (2026-10-27)

### Исправлено
- **Быстрые часы** (`aios-kernel/src/interrupts.rs`, `lapic.rs`): два
  накладывающихся дефекта базы времени PIT заставляли гостя считать секунды
  быстрее реального времени — часы GUI, строка `uptime` в TUI и поток
  `[tick] Ns` могли идти в 2–5 раза быстрее в зависимости от того, куда попал
  отсчёт:
  1. `init_pit` программировал канал 0 командой `0x36` — режим 3 (square
     wave), в котором регистр счётчика уменьшается на **два** за такт
     1.193182 МГц, тогда как все читатели считают один отсчёт за такт.
  2. `delay_ms`, `wait_for_irq32` и `lapic::wait_pit` накапливали разницы
     отсчётов через обычный `wrapping_sub`. Канал 0 перезагружается на
     делителе (`11931` при 100 Гц, это не 16-битное переполнение), поэтому
     пара отсчётов, между которыми произошла перезагрузка, даёт в
     `wrapping_sub` лишние ~65536 тактов — «10-мс» окно калибровки на деле
     могло быть 2–5 мс.
  Теперь канал 0 работает командой `0x34` — режим 2 (rate generator, один
  отсчёт за такт), — а новый помощник `pit_elapsed` берёт каждую разницу по
  модулю `делитель + 1`, то есть перезагрузка считается границей цикла, а не
  переполнением. IRQ0 остаётся на 100 Гц, `delay_ms` снова выдерживает
  заданное время, а `lapic` калибрует `bus_hz` по настоящему 10-мс окну и
  взводит тик на 10 мс.
- **Отпечаток в загрузке** (`docs/BUGS.md`, `docs/BUGS.ru.md`): строка
  калибровки LAPIC — регрессионная проба: с исправлением `pit_delta` лежит
  около 11931 для 10-мс окна (раньше там было ~47–62 тыс.), а `init_count`
  выходит пропорционально больше.

## v2.68.2 — нажатие USB-указателя сначала сливает накопленное движение (2026-10-27)

### Исправлено
- **Короткие/промахнувшиеся клики USB-мыши** (`aios-kernel/src/main.rs`):
  полоса ввода xHCI сливала один шаг дельты с клампом и затем отправляла
  фронт нажатия, применив лишь часть движения, поэтому нажатие, пришедшее
  за недоигранным backlog, срабатывало не в целевой точке — тот же дефект,
  который PS/2-полоса закрыла в v2.38.35. Теперь USB-полоса сливает
  припаркованный остаток (до 64 шагов) до `deliver_pointer`, так что
  USB-указатель не может начать клик или title-drag в точке, до которой ещё
  не дошёл.
- **Устаревшая заметка о сокетном слое** (`docs/BUGS.md`,
  `docs/BUGS.ru.md`): пункт ограничений v2.50.0 всё ещё утверждал, что
  `cwnd`/`ssthresh` «не проброшены через `SYS_SOCK_STATUS`», хотя
  `sock::cc_info` заполняет 10-байтовое расширение этого вызова с v2.57.0.
  Теперь запись это отражает и держит только реальные пробелы
  (stop-and-wait, peer window-scale парсится, но не применяется).

## v2.68.1 — `FC_PROTECTED` приведён к IEEE 802.11 (2026-10-27)

### Исправлено
- **Флаг protected-фрейма** (`aios-kernel/src/wifi.rs`): `FC_PROTECTED` был
  `0x0040` — подтипом Probe Request — вместо бита 14 Frame Control (`0x4000`),
  поэтому каждый CCMP-фрейм данных нёс нестандартный флаг. Сим-пир вырезал тот
  же бит из своего AAD, из-за чего трейс WPA2 всё равно совпадал и ни один
  смоук не краснел. Теперь константа равна `0x4000`, `ccmp_aad` гасит биты
  Protected, Retry, Pwr Mgmt, More Data и Order по 802.11-2016 12.5.3.3.3, а
  `const`-проверка не даёт флагу снова совпасть с `FC_PROBE_REQ`. Байты AAD
  WPA2 не изменились: стандартный пир теперь видит корректный protected-фрейм,
  а сим-трейс остаётся побайтово тем же.

## v2.68.0 — Буфер обмена, UTF-8-поля и USB-модификаторы (2026-10-26)

### Добавлено
- **Буфер обмена GUI** (`aios-kernel/src/gui.rs`): `Ctrl+C`/`Ctrl+X`/`Ctrl+V`
  копируют/вырезают/вставляют содержимое сфокусированного текстового поля через
  внутренний буфер ядра `CLIP` (`CLIP_CAP = 128` байт), общий для всех хостов
  виджетов. Вставка соблюдает `LAB_FIELD_CAP`, никогда не рвёт UTF-8-скаляр и
  пишет `no field` / `full` / `empty` в строку статуса хоста; serial-proof
  `[gui] clipboard copy|cut|paste <n> bytes`.
- **Отслеживание модификатора Ctrl** (`aios-kernel/src/interrupts.rs`, `ps2.rs`,
  `main.rs`): `CTRL_DOWN` следует за make/break левого и правого Ctrl, включая
  `0xE0`-префиксные расширенные формы, которые PS/2-путь отфильтровывает до
  очереди клавиш.
- **Байт модификаторов HID** (`aios-kernel/src/xhci.rs`): `harvest_report`
  отображает байт 0 отчёта в `SHIFT_DOWN`/`SHIFTED`/`CTRL_DOWN`, поэтому
  USB-клавиатура печатает заглавные и shift-символы (раньше все буквы
  приходили строчными), а ярлыки буфера обмена работают на платах только с USB.

### Изменено
- **UTF-8 в текстовых полях**: значения хранятся как UTF-8-скаляры
  (`form_type_char` кодирует символ и проверяет ёмкость на целый скаляр), а
  `Backspace` удаляет один целый скаляр; отрисовка идёт по символам, и каретка
  считается в скалярах. Не-ASCII рисуется как `?`, пока не закрыт пункт
  бэклога про масштабируемый шрифт; сегодня ни один путь ввода не даёт не-ASCII.
- Подсказка Widget Lab получила вторую строку `ctrl+c/x/v copy/cut/paste`
  (y=314).
- Убраны три устаревших doc-комментария, съехавших на чужие функции
  (`dirty_kind`, `draw_lab`, `draw_network`).

## v2.67.0 — Виджет-слайдер в GUI ядра (2026-10-26)

### Добавлено
- **`Widget::Slider`** (`aios-kernel/src/gui.rs`): восьмой вариант виджета —
  горизонтальный трек с бегунком, адресуемый `id` в форме хозяина и покрывающий
  диапазон `min..=max`. `draw_slider` рисует подпись, утопленный трек с залитой
  частью `BAR_ON`, бегунок `TEXT` и числовое значение; `slider_value_at`
  отображает x клика по треку в значение, а `form_slider_set` сохраняет его,
  логируя `[gui] widget <host>/slider <label> = <value>`. `widget_rect`
  покрывает вариант, поэтому хит-тест, наведение и перерисовка остаются
  единообразными; `widget_click` теперь получает и x клика.
- **Хранилище слайдеров в форме**: `WidgetForm.sliders: [u8; FORM_SLIDER_N]` с
  хелперами `form_slider`/`form_slider_set`, сбрасывается в `form_load`.
- **Демо-слайдер**: Widget Lab получает слайдер `Volume` 0–100 (строка y=272);
  окно растёт до 460×332, а строка подсказки переезжает на y=300.

### Изменено
- `LAB_WIDGETS` вырастает до 11 элементов; удалены неиспользуемая заглушка
  `widget_table_empty` и мёртвые обёртки `lab_focus`/`lab_focus_cycle`,
  оставшиеся от v2.66.0.
- Восстановлено тело Task Manager (`draw_tasks` с колонками `Task`/`Status` и
  футером `N tasks`), которое коммит-догонялка v2.66.0 случайно упростила; оно
  снова байт-в-байт совпадает с реализацией v2.65.0.

## v2.66.0 — Общий роутинг клавиатуры виджетов (2026-10-25)

### Изменено
- **Общий роутинг клавиш виджетов** (`aios-kernel/src/gui.rs`): `widget_key`
  теперь направляет Tab/Backspace/Enter/печатные клавиши в форму виджетов
  сфокусированного окна для любого хозяина с таблицей виджетов (кроме Network),
  используя пер-оконное хранилище форм из v2.65.0. Закрытие меню по Escape и
  пометка на перерисовку стали общими для хостов.
- **Общие хелперы формы**: добавлены `form_focus_cycle`/`form_backspace`/
  `form_type_char`/`form_enter`/`form_menu`/`form_menu_set`/`form_focus`;
  текстовые поля и клики по виджетам работают через общие хелперы формы.

## v2.65.0 — Пер-оконные формы виджетов и общий чекбокс в Network (2026-10-23)

### Добавлено
- **Хранилище форм на окно** (`aios-kernel/src/gui.rs`): `WidgetForm` заменяет
  прежний `LabForm` только для Widget Lab и хранится в `FORMS[]` по слоту на
  `WinKind` (`form_slot`). `form_load`/`form_msg` стали общими;
  `lab_form_load`/`lab_msg` остаются совместимыми обёртками для Widget Lab.
  Каждый хозяин виджетов получает собственное состояние
  чекбоксов/радио/текстовых полей.
- **Общий `Widget::Checkbox` в Network**: окно Network получает чекбокс
  `Remember settings` (строка y=208), управляемый слотом формы Network;
  `form_check_toggle`/`form_checked` проводят клики и отрисовку через общее
  хранилище, serial-proof `[gui] widget Network/check Remember settings =
  on|off`.

### Изменено
- `widget_click` и `draw_widgets` направляют чекбоксы/радио через `form_*`
  хелперы для любого хозяина; `LAB_WIDGETS`/радио-хелперы переведены на
  host-aware API `form_*`. `docs/INTERFACE.md` и `docs/ARCHITECTURE.md`
  описывают пер-оконное хранилище и чекбокс Network.

## v2.64.0 — Радиокнопки в GUI ядра (2026-10-23)

### Добавлено
- **`Widget::Radio`** (`aios-kernel/src/gui.rs`): набор виджетов получает
  радиокнопки — круглый бокс с подписью, адресуемый `group` + `value` в форме
  хозяина. `draw_radio` рисует контур круга (рамка `BAR_ON` при наведении) и
  заполненный кружок у выбранного; `widget_click` выбирает значение через
  `lab_radio_select`, снимая остальные в той же группе, и логирует
  `[gui] widget Widget Lab/radio <label> = <value>`, обновляя строку статуса.
  `widget_rect` покрывает вариант, поэтому хит-тест, наведение и перерисовка
  остаются единообразными.
- **Две демо-радиокнопки** (`DHCP` / `Static`) в Widget Lab (строка y=248),
  `LAB_WIDGETS` вырастает до 10 элементов.

## v2.63.0 — Чекбокс-виджет в GUI ядра (2026-10-22)

### Добавлено
- **`Widget::Checkbox`** (`aios-kernel/src/gui.rs`): набор виджетов получает чекбокс —
  квадратный бокс с подписью и `id` в форму хозяина. `draw_checkbox` рисует бокс (рамка
  `BAR_ON` при наведении, заливка `NET_BOX_BG`) и галочку-крест во включённом состоянии;
  `widget_click` переключает бит через `lab_check_toggle` и пишет `[gui] widget Widget Lab/check <label> =
  on|off`, обновляя строку статуса заголовка. `widget_rect` покрывает вариант, так что
  хит-тест, наведение и перерисовка остаются единообразными.
- **Два демо-чекбокса** в Widget Lab (`Auto-connect` / `Persist config`, строка 16 px на y=224): флаги
  хранятся в поле `LAB_FORM` (`checks: [bool; LAB_CHECK_N]`) и сбрасываются при открытии окна.

### Изменено
- Фабричная таблица Widget Lab `LAB_WIDGETS` выросла с шести до восьми виджетов, а тело окна
  теперь документирует строку чекбоксов; `docs/INTERFACE.md` и `docs/ARCHITECTURE.md` описывают новый
  вариант и его линию доказательства.

## v2.62.0 — Профильные базовые наборы: оборудование урезает вкомпилированные блоки (2026-10-22)

### Добавлено
- **Профильный базовый набор** (`aios/src/blocks.rs`, `aios/src/orchestrator.rs`): `base_factories_for(total_ram_mb)`
  строит реестр вкомпилированных фабрик под обнаруженное оборудование, а
  `register_base_blocks(..., total_ram_mb)` подключает только те блоки, что подходят профилю. Флаги сборки
  `base-*` остаются верхней границей — профиль может только урезать набор. Первый фильтр — RAM:
  на машинах с объёмом меньше `BROWSER_MIN_RAM_MB` (4096 Миб) блок `browser` не загружается, так что
  малорамное устройство поднимает меньший набор вместо свопа самого тяжёлого блока.
  Пропущенные блоки пишутся в лог: `AIOS: base block 'browser' skipped for this profile: requires at least 4 GiB RAM`.
- **Хелпер политики профиля** (`blocks::base_block_skip_reason(name, total_ram_mb)`): возвращает
  причину, почему базовый блок не подходит машине с таким объёмом RAM, или `None`. Политика
  намеренно минимальна: каждый блок без жёсткого требования к оборудованию остаётся во всех профилях.

### Изменено
- `register_base_blocks()` теперь принимает обнаруженный объём RAM (`Option<u64>`; `None` — полный
  вкомпилированный набор, как в тестах и у вызовов без профиля). `base_factories()` — тонкая
  обёртка над `base_factories_for(None)`. Оркестратор передаёт уже имеющийся результат опроса,
  так что второго скана оборудования не происходит.

## v2.61.0 — отзывчивые TUI: неблокирующие команды store/web, команда `intent`, чистка текста (2026-10-22)

### Исправлено
- **Команды store замораживали интерфейс** (`aios-tui/src/main.rs`, `aios/src/tui/mod.rs`):
  `store search`, `store install` и `store update` вызывали `StoreManager::block_on` в потоке
  UI, поэтому терминал висел до конца запроса каталога или загрузки. Теперь команды выполняются
  фоновыми задачами, а результат дописывается в вывод оболочки по готовности. Одновременно
  выполняется только одна фоновая задача (`Task already running: <метка>` /
  `store task already running: <метка>`), а счётчик поколений отбрасывает результат
  superseded-задачи.
- **Команды `fetch` и `search` в standalone TUI замораживали интерфейс**
  (`aios-tui/src/main.rs`): загрузка блока и поиск в DuckDuckGo выполнялись через
  `reqwest::blocking::get` прямо в потоке UI. Теперь загрузка идёт в фоновом рабочем потоке,
  а байты загружаются в реестр главным циклом (`DashboardState::take_fetched_block()`); поиск
  тоже выполняется фоновой задачей.
- **Команда `restart` в ядерном TUI была описана неверно** (`aios/src/tui/mod.rs`): команда
  только пере-обнаруживает профиль оборудования и пересканирует hardware engine, но оболочка
  печатала `subsystems re-initialized (hardware re-probed)`, а документация обещала
  переинициализацию подсистем. Теперь сообщение — `hardware re-probed (hardware engine
  rescanned)`, а `docs/INTERFACE.md` описывает реальное поведение.
- **Мojibake в комментариях и сообщениях** (`aios-kernel/src/gui.rs`,
  `aios-kernel/src/interrupts.rs`, `aios-init/src/main.rs`, `aios-gui/src/tabs/blocks.rs`,
  `aios/src/tui/mod.rs`): 54 тире хранились как CP1251-прочтение длинного тире (байты UTF-8 `E2 80 94`,
  прочитанные как CP1251) —
  теперь это настоящие символы `—`.

### Добавлено
- **Команда `intent` в standalone TUI** (`aios-tui/src/main.rs`): встроенный `IntentEngine`
  доступен из оболочки standalone TUI. Команда `intent <запрос>` переводит запрос на
  естественном языке и печатает распознанный интент, план, IPC-команду и целевой блок. В
  standalone TUI нет шины сообщений, поэтому команда только переводит запрос — исполняют
  интенты AI Console ядра через мост.
- **Обратное преобразование command id** (`aios-core/src/ipc_protocol.rs`):
  `CommandId::from_u16()` переводит числовой id команды обратно в вариант enum (`None` для
  неизвестных id).
- **Механика фоновых задач** (`aios-tui/src/dashboard.rs`): в `DashboardState` появилась тройка
  `task_outbox` / `task_gen` / `task_label` с методами `begin_task()`, `task_running()`,
  `task_label()` и `check_task_outbox()`, а также outbox `fetch_out` с
  `take_fetched_block()`.

### Изменено
- Outbox-типы standalone TUI теперь общие для фоновых задач оболочки: `TaskOutbox` (строки
  вывода) и `FetchOutbox` (байты загруженного блока) вместо store-специфичного
  `StoreTaskOutbox`.

### Документация
- `docs/INTERFACE.md` / `docs/INTERFACE.ru.md`: описаны неблокирующие команды оболочки, новая
  команда `intent` в standalone TUI и реальная семантика команды `restart` в ядре.
- `docs/TODO.md` / `docs/TODO.ru.md`: пункт о загрузчике блоков теперь ссылается на
  реализованные фичи `base-*` (остались профильные базовые наборы), а также добавлены пункты
  о неблокирующих командах и команде `intent`.
- `docs/BUGS.md` / `docs/BUGS.ru.md`: RESOLVED-записи о зависающих командах оболочки,
  неверно описанном `restart` и mojibake.

### Проверка
- `cargo build --workspace` без ошибок; `cargo clippy --workspace --all-targets` без
  предупреждений; `cargo fmt --all -- --check` без расхождений.
- Новые тесты: standalone TUI (вывод фоновой задачи, ошибка, устаревшее поколение,
  загруженный блок, перевод `intent` и отсутствие совпадения), ядерный TUI (обработка
  поколений результата store) и `aios-core` (round-trip `CommandId::from_u16` и неизвестный id).

## v2.60.0 — паритет интерфейсов: ядерный TUI, standalone TUI, мост, GUI и Docker (2026-10-22)

### Исправлено
- **Перезапуск блока в ядерном TUI** (`aios/src/tui/mod.rs`): `block_restart()` сохраняет
  исходную версию и бинарник выгруженного блока, регистрирует блок заново с ними и
  активирует **новый** `BlockId` вместо подмены полезной нагрузки на заглушку `b"block"`
  и повторной активации старого id.
- **Устаревшие обработчики роутера** (`aios-block-mgr/src/router.rs`): новый
  `MessageRouter::unregister_handler(block_id)` удаляет и маршрут, и обработчик блока;
  ядерный TUI вызывает его после выгрузки/перезапуска блока, поэтому роутер перестаёт
  маршрутизировать пакеты в незарегистрированный блок. Покрыто новым unit-тестом.
- **Пауза журнала в ядерном TUI** (`aios/src/tui/app_state.rs`): `update_logs()` выходит
  раньше, пока выставлен `log_paused`, поэтому `Space` действительно замораживает журнал
  событий.
- **Клавиши вкладки Blocks в ядерном TUI** (`aios/src/tui/mod.rs`): `j`/`Down` перемещают
  выделение вниз, `k`/`Up` — вверх, `K` выгружает выбранный блок, `r` перезапускает его,
  `l`/`L` загружают блок с диска. `k` больше не выгружает блок по ошибке.
- **Тупик в standalone TUI** (`aios-tui/src/main.rs`): `F10` и `Alt`+`q` завершают работу с
  любой вкладки, `q` завершает работу на вкладке Files, `Alt`+`1`-`8` переключают вкладки
  также с вкладок Shell и Files.
- **Клавиши вкладки Files** (`aios-fm/src/ui_tui.rs`): `key_to_action` теперь сопоставляет
  также `j`/`k` (перемещение), `o` (открыть) и `s` (сменить сортировку) в дополнение к
  стрелкам и F-клавишам.
- **Режим команд Shell** (`aios-tui/src/dashboard.rs`): у `ShellState` появился флаг
  `command_mode` с методами `enter_command_mode()` / `exit_command_mode()`; `:` переключает
  приглашение на `AIOS:cmd>`, любая печатная клавиша делает то же самое, `Esc` очищает
  строку и выходит из режима команд.
- **Устаревший счётчик блоков** (`aios-tui/src/dashboard.rs`):
  `update_from_scheduler()` обновляет `blocks_count` на каждом тике.
- **Код ответа моста при ошибке авторизации** (`aios-bridge/src/server.rs`): ошибки
  авторизации теперь возвращают `401 Unauthorized` с заголовком `WWW-Authenticate: Bearer`
  вместо HTTP 200.
- **Защищённый системный статус** (`aios-bridge/src/server.rs`): `/api/v1/sys/status`
  убран из публичного allowlist — SSID Wi-Fi, уровень сигнала и температура устройства
  больше не доступны анонимным посетителям.
- **Capability-токен моста** (`aios/src/orchestrator.rs`): внутренний сервис моста
  владеет capability-токеном (`BRIDGE_BLOCK_ID` = 42) с правами `ProcessKill`,
  `ProcessSpawn`, `SchedModify`, `BlockLoad`, `BlockUnload` и `MemAlloc`, поэтому
  разрушительные REST-интенты больше не отклоняются с 403.
- **Сохранение настроек сети в GUI** (`aios-gui/src/app.rs`): `net_save()` / `net_reset()`
  пишут через `NetworkConfigStore`, а новый `net_load_persisted()` восстанавливает
  конфигурацию при старте.
- **Системная панель в GUI** (`aios-gui/src/app.rs`): `sync_runtime_snapshot()` заполняет
  историю RAM из 60 записей, uptime измеряется через `Instant::elapsed()` вместо счётчика
  кадров, а `sync_dependency_view()` заполняет представление блоков/рёбер/порядка загрузки
  из графа менеджера блоков.

### Добавлено
- **Конфигурация среды выполнения из переменных окружения**
  (`aios/src/orchestrator.rs`): `AppConfig::from_env()` читает `AIOS_BRIDGE_PORT`
  (по умолчанию 8080) и `AIOS_SAFE_MODE` (`1`/`true`/`yes`/`on`); флаг CLI `--safe-mode`
  объединяется с переменной через «или», а вычисленный порт передаётся в строку состояния
  TUI и в URL Studio.
- **Подгрузка локальной модели** (`aios-llm/src/factory.rs`): `config_from_env()` выбирает
  бэкенд через `AIOS_LLM_BACKEND` (`cloud` / `micro-local` / `full-local`), а локальные
  движки подгружают GGUF-модель из `AIOS_MODEL_PATH`.
- **API роутера** (`aios-block-mgr/src/router.rs`):
  `MessageRouter::unregister_handler()`.

### Изменено
- **Docker-образ** (`Dockerfile`): собирает и устанавливает `aiosd` рядом с `aios`,
  копирует SPA `aios-studio` в `/app/aios-studio` (каталог, который мост отдаёт через
  `ServeDir`), объявляет `EXPOSE 8080` и задаёт `AIOS_BRIDGE_PORT`.
- **Compose** (`docker-compose.yml`): сервис `aios` публикует `8080:8080`, а сервис
  safe-mode стартует с `--safe-mode` в дополнение к `AIOS_SAFE_MODE=1`.
- **Safe mode в daemon** (`aios-daemon/src/main.rs`): `aiosd` учитывает `AIOS_SAFE_MODE` и
  пропускает обнаружение дисковых блоков.

### Документация
- `docs/INTERFACE.md` / `docs/INTERFACE.ru.md`: исправлены таблицы клавиш ядерного TUI
  (`F10` переопрашивает оборудование, `q`/`Ctrl+C` завершают работу), клавиши вкладки
  Blocks, клавиши выхода standalone TUI, режим команд Shell, URL Studio (порт 8080 вместо
  9876), защищённая поверхность `/api/v1/*`, добавлены таблицы переменных окружения для
  `aios` и `aiosd`.
- `docs/BUGS.md` / `docs/BUGS.ru.md`: восемь новых записей RESOLVED по исправлениям выше.

### Верификация
- `cargo build --workspace` — чисто; `cargo clippy --workspace --all-targets` — чисто;
  `cargo fmt --all -- --check` — чисто.
- Полный воркспейс: 1573 пройдено / 0 провалено (94 набора) — +1 тест для
  `MessageRouter::unregister_handler`.

## v2.59.0 — вкладка Blocks в GUI показывает отчёт загрузчика (паритет с TUI) (2026-10-14)

### Добавлено
- **Отчёт загрузчика в рантайме GUI** (`aios-gui/src/runtime.rs`): новый `GuiBlockLoadReport`
  фиксирует вкомпилированный **базовый набор**, засеянный в реестр, **дисковые** блоки,
  обнаруженные в `AIOS_BLOCKS_DIR`, и **неудачные** обнаружения — снимок берётся один раз в
  `GuiRuntime::new`. `GuiBlockLoadReport::summary_line(live)` формирует одну строку ровно в форме
  сводки TUI: `base [...] | disk [...] | failed N | live M`; `GuiRuntime::loader_report()`
  предоставляет её наружу.
- **Строка сводки во вкладке Blocks** (`aios-gui/src/tabs/blocks.rs`): вкладка Blocks в GUI теперь
  рисует эту сводку прямо под панелью инструментов, так что счётчики base/disk/failed/live видны
  без TUI (`AiosApp::block_load_summary` форматирует её, используя число резидентных блоков для
  `live`).

### Изменено
- Базовый набор GUI теперь загружается из явной таблицы `(name, version, binary)`, и каждая
  успешная загрузка попадает в отчёт; строка журнала об обнаружении дисковых блоков также печатает
  сводку.

### Проверка
- `aios-gui` +3 теста (отчёт загрузчика фиксирует базовый набор; `summary_line` совпадает с формой
  TUI на заполненном и пустом отчёте; `block_load_summary` отражает число резидентных блоков).
  `cargo test -p aios-gui` 25 пройдено / 0 не пройдено; clippy чистый; fmt чистый.
- Полный workspace: 1572 пройдено / 0 не пройдено (94 набора тестов) на момент релиза.

## v2.59.1 — Базовый набор блоков вынесен в feature-флаги; `.bin`-пэйлоады формализованы как registered-only (2026-10-14)

### Добавлено
- **Feature-флаги базовых блоков** (`aios/Cargo.toml`, `aios/src/blocks.rs`): добавлены `base-*`
  (`base-hal`, `base-browser`, `base-net-settings`, `base-all`), `default = ["webview","base-all"]`.
  Фабрики базовых блоков обёрнуты в `cfg(feature = "...")`. В `DiskBlockReport` добавлен
  `registered_only_count()` для учёта не-WASM-пэйлоадов.
- **Обновление скриптов сборки** (`live/build.sh`, `build_initramfs.sh`): при `--no-default-features`
  теперь передаётся `--features base-all` — сохраняет штатный базовый набор.
- **Формализация `.bin`/placeholder** (`aios/src/blocks.rs`): в логах явно указывается, что
  не-WASM-пэйлоад считается "registered only" и **не исполняется**. В отчёте доступен
  `registered_only_count()`.

### Изменено
- Тесты сделаны cfg-safe там, где задействованы базовые фабрики.
- Уточнены логи для не-WASM дисковых блоков.

### Проверка
- `cargo test --workspace`: 1572 пройдено / 0 не пройдено (94 набора)
- `cargo clippy --workspace --all-targets`: 0 ошибок, 2 предупреждения (существовали ранее)
- `cargo fmt --all -- --check`: чисто

## v2.58.0 — wasm-блоки маршрутизируются по IPC: ABI `handle_message` (2026-10-14)

### Добавлено
- **IPC-точка входа wasm** (`aios-wasm/src/executor.rs`): `BlockExecutor::dispatch_wasm_packet`
  / `dispatch_wasm` доставляют bincode-сериализованный `IpcPacket` исполненному
  WebAssembly-блоку и декодируют его необязательный ответ. Дисковый блок участвует в IPC,
  экспортируя `handle_message(ptr: i32, len: i32) -> i64`, где упакованный результат —
  `(resp_ptr << 32) | resp_len`, а `resp_len == 0` означает «нет ответа». `has_export` /
  `routes_ipc` проверяют наличие точки входа в модуле.
- **Доступ к памяти гостя** (`aios-wasm/src/sandbox.rs`): у `WasmBlock` появились `has_func`,
  `memory_size`, `grow_memory`, `write_linear_memory` и `read_linear_memory`. Запрос
  размещается через необязательный экспорт гостя `aios_alloc`, иначе — в выращенной хостом
  памяти (`StoreState::ipc_scratch`), которая никогда не пересекается с собственными данными
  блока; имена экспортов ABI — `IPC_ENTRY_EXPORT` (`handle_message`) / `IPC_ALLOC_EXPORT`
  (`aios_alloc`).
- **Дисковые блоки на роутере** (`aios/src/blocks.rs`): `load_disk_blocks` теперь принимает
  общий `Arc<Mutex<BlockExecutor>>` и `MessageRouter` и регистрирует обработчик для каждого
  исполненного блока, экспортирующего `handle_message`, поэтому дисковые блоки
  диспетчеризуются по IPC точно так же, как вкомпилированные базовые блоки.
  `DiskBlockInfo.routed` сообщает о подключении.

### Изменено
- `OrchestratorState.executor` теперь `Arc<Mutex<BlockExecutor>>` (обработчики роутера
  обязаны быть `Send`); журнал загрузки сообщает, сколько дисковых блоков маршрутизировано
  (`... routed over IPC ...`).
- Сводка вкладки Blocks в TUI читает живой счётчик исполнителя через мьютекс.

### Исправлено
- **Флейки-тест сторожевого таймера** (`aios-watchdog/src/runner.rs`): `test_runner_reset`
  гонялся с фоновым тиком `check_timeout` во время фиксированного сна в 20 мс (после
  `reset()` переход `Monitoring → Warned` мог попасть в это окно при параллельной нагрузке
  тестов — именно так он изредка падал на полном прогоне workspace). Поскольку `reset` /
  `force_safe_mode` меняют состояние синхронно, тест теперь останавливает runner перед
  проверкой; `test_runner_pop_actions` опрашивает первое действие вместо гонки с фиксированным
  сном. Поведение продакшн-кода не изменено.

### Проверка
- `aios-wasm` +4 теста (round trip, «нет ответа», отсутствующая точка входа, рост памяти под
  запрос 200 КиБ); `aios` +1 тест (дисковый блок, диспетчеризуемый через роутер, эхо-ответ
  пакета). Тесты workspace зелёные, clippy чисто, fmt чисто.

## v2.57.0 — Гибридная поблочная загрузка: фабрика базовых блоков + дисковые блоки, выбираемые установщиком (2026-10-14)

### Добавлено
- **Фабрика нативных блоков** (`aios-block-mgr/src/factory.rs`): `BlockFactory`
  (name/version/`create(id)`) и `BlockFactoryRegistry` (register/get/names/
  `instantiate`). Реестр — единственный источник истины для вкомпилированного
  *базового набора*; дубликаты имён отвергаются с `BlockAlreadyRegistered`.
- **Единый загрузчик блоков** (`aios/src/blocks.rs`): `base_factories()`
  регистрирует вкомпилированные фабрики (hal, browser, net_settings);
  `register_base_blocks()` создаёт каждый блок, регистрирует его в
  `BlockRegistry` и подключает обработчик в `MessageRouter` — точно так же, как
  для дискового блока; `load_disk_blocks()` обнаруживает блоки и исполняет
  каждый настоящий WebAssembly-модуль поблочно через `BlockExecutor`.
- **Выбор блоков в установщике**: `live/blocks.conf` (выбор по умолчанию:
  `all`/`none`/список имён), каталог `live/blocks/`, новый шаг `aios-install`,
  который копирует выбранные `{name}_{version}.wasm|.bin` (+ sidecar `.json`) в
  `/blocks` целевой системы и записывает выбор в `/etc/aios/blocks.conf`;
  `live/build.sh` кладёт каталог в `/usr/share/aios/blocks`, а конфигурацию по
  умолчанию — в `/etc/aios/blocks.conf`.
- **Сводка на вкладке Blocks** (`aios/src/tui/ui.rs`): вкладка Blocks теперь
  печатает строку `base [...] | disk [...] | failed N | live N` из отчёта
  загрузчика, полученного при загрузке.

### Изменено
- Конвейер загрузки (`aios/src/orchestrator.rs`): заглушки-бинарники
  `hal`/`browser`/`net_settings` заменены на реальные блоки из фабрики; `hal`
  теперь настоящий `HalBlock`, подключённый к роутеру. Только `ipc_bus`/
  `scheduler` остаются плейсхолдерами ради топологии. `OrchestratorState`
  получил `base_blocks`, `disk_blocks` и `executor` (executor хранится живым,
  чтобы дисковые блоки оставались загруженными).
- Обнаружение на диске различает нагрузки по сигнатуре WebAssembly (`\0asm`):
  настоящие модули исполняются, `.bin`/плейсхолдеры только регистрируются и
  попадают в отчёт как `registered_only`.

### Проверка
- `aios-block-mgr`: 82 теста зелёные (5 новых тестов фабрики). `aios`: 19 тестов
  зелёные (5 новых тестов загрузчика, включая исполнение собранного вручную
  wasm-модуля и пропуск не-wasm `.bin`). `cargo clippy -p aios-block-mgr -p aios`
  без предупреждений, `cargo fmt` чисто.

## v2.56.0 — UDP broadcast & multicast: веерная доставка (2026-10-13)

### Добавлено
- **UDP broadcast + multicast** (`aios-kernel/src/sock.rs`): UDP-сокет теперь
  покрывает всё адресное пространство — подключение к `255.255.255.255`
  делает сокет участником широковещания (`broadcast`), а подключение к любому
  class‑D адресу (224.0.0.0/4, например `239.1.2.3`) — участником этой
  multicast-группы. `deliver_udp` теперь получает адрес назначения кадра и
  **раздаёт** широковещательную/групповую дейтаграмму каждому сокету-участнику,
  привязанному к порту назначения (соединённым пирам, broadcast-членам и
  непривязанным сокетам), тогда как unicast-доставка по-прежнему матчит ровно
  одного пира.
- **Покрытие loopback для broadcast/групп** (`aios-kernel/src/net.rs`):
  `emit_ipv4` теперь отправляет в кольцо обратной петли `255.255.255.255`,
  направленные subnet-broadcast и class‑D multicast кадры, перенося адрес
  назначения вместе с полезной нагрузкой (`LOOP_DST`); `drain_loopback`
  передаёт его в `deliver_udp`. Так broadcast/multicast обмен работает без NIC
  на одной машине — как и unicast-самотесты.
- **Фазы broadcast + multicast в `socktest`** (`aios-kernel/src/tui.rs`): две
  новые фазы открывают два сокета-приёмника на одном порту плюс передатчик
  (broadcast `255.255.255.255`, multicast-группа `239.1.2.3`), шлют одну
  дейтаграмму и проверяют, что её получили **оба** приёмника, печатая
  `udp bc: … PASS` / `udp mc: … PASS`.

### Изменено
- `sock::deliver_udp` получила параметр `dst`; `handle_udp`/`drain_loopback`
  прокидывают IPv4-адрес назначения. В `net` рядом с `bound_ip` добавлены
  помощники `is_multicast`/`is_subnet_broadcast`.
- Баннер версии TUI теперь `AIOS kernel v2.56.0`.
- **Исправление точности лога:** записи v2.54.0/v2.55.0 заявляли отдельные
  фазы `socktest` (строку `tcp cwnd: GROW/SHRINK` и стресс 15‑UDP+15‑TCP) и
  баннеры версий, которые не были реализованы; эти заявки здесь убраны, чтобы
  журнал оставался фактологичным. Поля конгестионного окна
  (`cwnd`/`ssthresh`) и увеличенная таблица `MAX_SOCKS = 16` реальны и
  сохранены.

### Проверка
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`
  (`cargo clippy` без предупреждений), `cargo fmt` чистый. Две новые фазы
  `socktest` доказывают, что одна broadcast/групповая дейтаграмма доходит до
  **всех** сокетов-участников по пути обратной петли без NIC; юнит-тестов
  ядра на bare-target нет.

## v2.55.0 — таблица сокетов увеличена: MAX_SOCKS 8 → 16 (2026-10-13)

### Добавлено
- **MAX_SOCKS увеличен 8 → 16** (`aios-kernel/src/sock.rs`): статическая
  таблица сокетов `SOCKS` теперь держит 16 записей вместо 8, позволяя больше
  одновременных TCP/UDP-сокетов. Все обращения к таблице
  (`open`/`bind`/`connect`/`accept`/`recv`/`send`/`close`/`status`/`owner`)
  переведены на новую константу; ни один путь не сломался, потому что проверка
  индекса `fd >= MAX_SOCKS` теперь допускает индексы 8‑15.

### Изменено
- Все размеры массивов сокетной таблицы (`SOCKS`, проверки вокруг
  `MAILBOXES`, `FIRST_SYSCALL_SEEN`, `GETPID_SEEN`, `WRITE_CALLS`)
  автоматически следуют за новым `MAX_SOCKS = 16`; другие массивы не
  потребовали ручной правки.

### Проверка
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`,
  `cargo fmt` чистый. Увеличение обеспечивается константой `MAX_SOCKS = 16` и
  проверками `fd >= MAX_SOCKS` на каждом обращении; юнит-тестов ядра на
  bare-target нет, поэтому расширенная таблица проверяется открытием большего
  числа сокетов, чем допускала старая таблица на 8 слотов.

## v2.54.0 — контроль перегрузки TCP: учёт cwnd/ssthresh (2026-10-13)

### Добавлено
- **Учёт контроля перегрузки** (`aios-kernel/src/sock.rs`): у `Socket`
  появились поля `cwnd`/`ssthresh`; `kick` растёт `cwnd` на один MSS за
  каждый переданный сегмент, а `tick` при превышении лимита ретрансмита
  `REXMIT_MAX` уполовинивает `cwnd` и поднимает `ssthresh`. Это только
  учёт: путь данных TCP — stop-and-wait, поэтому `send` никогда не
  ограничивается `cwnd`, а мультипликативное уменьшение срабатывает,
  когда соединение бросается после `REXMIT_MAX` повторов, а не как
  живое восстановление от потери.
- **Исправление:** TCP window scaling в этом релизе **не** реализован —
  нет поля `wscale`, нет TCP-опций в заголовке (`doff` остаётся 20),
  а рекламируемое окно — фиксированная константа `TCP_WINDOW = 64240`.
  Более ранняя заявка здесь исправлена; scaling остаётся в дорожной карте.

### Изменено
- Поля `cwnd`/`ssthresh` инициализируются на сокет из `Socket::EMPTY`
  (`cwnd = TCP_MSS`, `ssthresh = 10 · MSS`).

### Проверка
- `aios-kernel` собирается и линтуется чисто для
  `x86_64-unknown-none`, `cargo fmt` чистый. Путь роста/уменьшения
  `cwnd` проверяется только сборкой — юнит-тестов ядра на bare-target
  нет, а учёт не меняет наблюдаемое поведение TCP.

## v2.53.0 — сегментация TCP: многосегментные отправки через очередь передачи (2026-10-13)

### Добавлено
- **Сегментация TCP** (`aios-kernel/src/sock.rs`):
  очередь передачи на сокет (`TX_QCAP` = 8 КиБ,
  кольцо с `tx_q_head`/`tx_q_len`) теперь backing для
  `send`. Полезная нагрузка больше `TCP_MSS`
  принимается целиком, ставится в очередь и выдаётся
  на провод сегментами размера MSS новой `kick` —
  один сегмент в полёте за раз (stop-and-wait *над
  очередью*): `send` пинает первый сегмент, и каждый
  ACK, завершающий сегмент в полёте (теперь сравнивается
  с концом сегмента `tx_seq + tx_len`, так как `snd_nxt`
  уходит вперёд провода, как только есть backlog),
  пинает следующий. Кольцо приёма выросло `TCP_RXCAP`
  2048 → 8192, чтобы собиралась вся очередь. `send`
  возвращает число байт, *принятых в очередь*
  (частично, когда очередь почти полна).
- **Фаза bulk в `socktest`** (`aios-kernel/src/tui.rs`):
  передача 3000 байт по шаблону (3 сегмента:
  1460 + 1460 + 80) клиент→сервер с проверкой
  сборки, плюс короткое эхо `bulk-ok` — две новые
  строки PASS/FAIL за прогон.

### Изменено
- Баннер версии TUI теперь `AIOS kernel v2.53.0`.
- `send` больше не отказывает, пока сегмент в полёте
  (вместо этого ставит в очередь); отправка TCP нулевой
  длины теперь не шлёт сегмента.

### Проверка
- `aios-kernel` собирается и линтуется чисто для
  `x86_64-unknown-none`, `cargo fmt` чисто. Юнит-тестов
  ядра на bare-target нет; конвейер доказывается строками
  `socktest` `tcp bulk`/`tcp bulk echo` по кольцу
  обратной петли (NIC не нужен).

## v2.52.0 — сокеты из ring-3: демо-эхо через `listen`/`accept` (2026-10-12)

### Добавлено
- **TCP-нога демо сокетов из ring-3** (`aios-kernel/src/user.rs`,
  программа E): рядом с UDP-пинг-понгом задача теперь открывает
  два **TCP**-сокета (фиксированные локальные порты 40112/40113),
  на серверной стороне `SYS_SOCK_LISTEN`, на клиентской
  `SYS_SOCK_CONNECT`, ждёт, пока `SYS_SOCK_ACCEPT` выдаст
  выросшего ребёнка, эхит `tcp` (3 байта) клиент→ребёнок и
  `ok` (2 байта) ребёнок→клиент — обе ноги ждут gated по длине
  `SYS_SOCK_RECV` — и печатает второй вердикт `sock-t ok`.
  Ребёнок освобождается **двойным** `SYS_SOCK_CLOSE` (первый
  лишь шлёт FIN и оставляет слот в `FinWait2`; второй
  немедленно забирает слот), так что каждый круг возвращает
  свой временный слот в таблицу `MAX_SOCKS = 8`.
- Новые x86-эмиттеры под TCP-регистры: fd живут в **r12d
  (клиент) / r13d (слушатель) / r14d (принятый ребёнок)** —
  все сохраняются через `int 0x80`, как r8d/r9d — плюс
  `jne rel8` для циклов ретрая.

### Изменено
- Баннер версии TUI теперь `AIOS kernel v2.52.0`.
- Сокетный слой теперь проверяется из ring-3 в **обоих**
  направлениях: дейтаграммном (UDP) и потоковом (TCP) —
  строки serial `[sock]` и `sock-e ok` / `sock-t ok` доказывают
  весь вертикальный срез дважды за круг, дополняя ring-0
  `socktest`.

### Проверка
- `aios-kernel` собирается и линтуется чисто для
  `x86_64-unknown-none`, `cargo fmt` чисто. Юнит-тестов ядра
  на bare-target нет; новый путь доказывается учётом
  демо-задачи (`[sock] fd … accept -> …`, `sock-t ok`), когда
  у линка в QEMU есть привязанный IP, а внешние NIC-ограничения
  по-прежнему отслеживаются в BUGS.

## v2.51.0 — сокеты из ring-3: userspace-пинг-понг через обратную петлю по `SYS_SOCK_*` (2026-10-12)

### Добавлено
- **`SYS_SOCK_ADDR` (id 18)** (`aios-kernel/src/syscalls.rs`) — возвращает
  привязанный IPv4 машины, упакованный big-endian в младшие 32 бита (`0`,
  пока у линка нет адреса). Раньше ring-3 не мог узнать собственный IP — а
  он нужен как цель для обратной петли. `MAX_PID` поднят 6 → 7.
- **Пятая ring-3 демо-задача, программа E** (`aios-kernel/src/user.rs`,
  pid 5, слот 6) — первый *userspace*-потребитель сокетного слоя: открывает
  два UDP-сокета (`SYS_SOCKET`), привязывает к фиксированным локальным
  портам 40110/40111 (`SYS_SOCK_BIND`), ждёт адрес (`SYS_SOCK_ADDR`) и гоняет
  пинг-понг по обратной петле: connect клиент→сервер + `SYS_SOCK_SEND
  "ring3"`, gated по длине `SYS_SOCK_RECV` (5 байт), обратная нога (`"ack!"`,
  4 байта) и вердикт `SYS_WRITE` `sock-e ok`. Каждый syscall идёт через
  сырой вентиль `int 0x80`, fd живут в r8d/r9d, снимок IP — в ebx (все
  сохраняются в вентиле ядра); неудачные шаги ретраятся после короткого
  сна вместо спина.
- **`MAX_TASKS` 6 → 7** (`aios-kernel/src/sched.rs`) под пятую демо-задачу
  (worker = слот 1, демо = слоты 2..6); массивы планировщика, fault-очереди
  и почтовых ящиков растут соответственно.

### Изменено
- Баннер версии TUI теперь `AIOS kernel v2.51.0`.
- Сокетный слой теперь проверяется с обеих сторон границы кольца: строки
  serial `[sock]` и `sock-e ok` доказывают полный вертикальный срез
  (ring-3 → `int 0x80` → таблица `sock` ядра → обратная петля → сокет ядра →
  `int 0x80` → ring-3), дополняя ring-0 `socktest` и shell-клиенты
  `udp`/`http`.

### Проверка
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`,
  `cargo fmt` чисто. Юнит-тестов ядра на bare-target нет; новый путь
  доказывается учётом демо-задачи (`[sock] fd … `, `sock-e ok`), когда у
  линка в QEMU есть привязанный IP, а внешние NIC-ограничения по-прежнему
  отслеживаются в BUGS.

## v2.50.0 — серверная сторона TCP (`listen`/`accept`) + обратная петля + самотест `socktest` (2026-10-12)

### Добавлено
- **Серверная поддержка TCP** (`aios-kernel/src/sock.rs`). `listen(fd)`
  превращает привязанный TCP-сокет в пассивный `Listen`-эндпоинт; входящий SYN
  (без ACK) выделяет **дочерний** слот в `SynRecv` (`parent` связывает его со
  слушателем), отвечает SYN-ACK и ретранслирует его (4 попытки, шаг 50 тиков) —
  финальный ACK клиента переводит дочерний в `Established`, а `accept(fd)`
  выдаёт следующий установленный дочерний наружу (сбрасывая `parent`, чтобы тот
  стал независимым). Закрытие слушателя освобождает его и всех невыданных
  детей. Ручкопожатие целиком живёт внутри таблицы `SYS_SOCKET`, так что
  `MAX_SOCKS = 8` всегда ограничивает backlog. Новый код статуса `6 = listening`
  (`SYS_SOCK_STATUS`).
- **Обратная петля** (`aios-kernel/src/net.rs`). `emit_ipv4` отправляет кадры,
  адресованные на привязанный IP или `127.0.0.1`, в кольцо `16 × 1472` байт
  (`LOOPQ`); `net::poll` вычерпывает его через `drain_loopback` после реального
  RX, питая `sock::deliver_tcp`/`deliver_udp`. Отложенная доставка не даёт
  повторно входить в состояние сокета, пока его ещё держит отправитель, и
  позволяет ядерным серверам и клиентам общаться на одной машине без NIC.
- **`SYS_SOCK_LISTEN` (16)** и **`SYS_SOCK_ACCEPT` (17)**
  (`aios-kernel/src/syscalls.rs`), оба с проверкой владения, как и всё
  семейство; `accept` возвращает `u64::MAX`, пока рукопожатие не завершено.
- **Shell-самотест `socktest`** (`aios-kernel/src/tui.rs`): по привязанному IP
  гоняет двусторонний UDP-обмен (фиксированные порты сервера и клиента,
  ответы фильтруются по пиру) и полный TCP-цикл — `bind`+`listen`+`connect`,
  трёхстороннее рукопожатие, `accept`, запрос клиент→сервер, эхо-ответ и
  очистку — печатая по строке `PASS`/`FAIL` на фазу. Это даёт сокетному слою
  runtime-проверку, не зависящую от моделей NIC в QEMU или внешнего трафика.
  Команды `udp`/`http` работают без изменений.

### Изменено
- Баннер версии TUI теперь `AIOS kernel v2.50.0`.
- `sock::connect` отказывается пере-вооружать слушающий сокет; `deliver_tcp`
  обрабатывает пассивное открытие до матча установленных соединений (у
  слушателя нет собственного 5-tuple пира).

### Проверка
- `aios-kernel` собирается и проходит линт чисто для `x86_64-unknown-none`,
  `cargo fmt` чисто. Юнит-тесты ядра на bare-target не запускаются; слой
  упражняется командой `socktest` (обратная петля) и вручную через `udp`/`http`
  на NIC в QEMU. Внешний HTTP-путь по-прежнему зависит от моделей NIC в QEMU
  (см. BUGS).

## v2.49.0 — сокетный слой IPv4 в ядре: UDP-эндпоинт + минимальный TCP + syscall'ы `SYS_SOCK_*` (2026-10-12)

### Добавлено
- **Сокетный слой ядра** (`aios-kernel/src/sock.rs`). Фиксированная таблица из
  `MAX_SOCKS = 8` дескрипторов (`static mut SOCKS`), каждый — либо
  connectionless **UDP**-эндпоинт, либо минимальный **TCP**-сокет. API:
  `open(pid, kind)` / `bind(fd, port)` / `connect(fd, ip, port)` /
  `send(fd, data)` / `recv(fd, buf)` / `close(fd)` / `status(fd)`, а также
  входящие хуки `deliver_udp` / `deliver_tcp` (питаются из `net`) и
  `tick(now)` (таймеры ретрансмита и `TIME_WAIT`).
  - **UDP**: кольцо из 3 дейтаграмм (MTU 1024), матчинг по локальному
    привязанному порту; если `connect` задал пира, ответ принимается только с
    этого `ip:port`. Эфемерные порты выделяются из диапазона `49152..60000`.
  - **TCP active-open**: `Closed` → `SynSent` → `Established` →
    `CloseWait`/`FinWait1`/`FinWait2`/`LastAck` → `TimeWait`. Схема
    stop-and-wait с RX-кольцом 2048 байт и одним TX-буфером 1460 байт
    (`TCP_MSS`), 4 ретрансмита с интервалом 50 тиков, фиксированное окно
    `TCP_WINDOW = 64240`, без опций / window scaling / контроля перегрузки
    (задокументированные границы).
- **Вспомогательные функции маршрутизации/диспетчеризации `net`**
  (`aios-kernel/src/net.rs`), на которые опирается сокетный слой:
  `now_ticks()`, `bound_ip()`, `next_hop(dst)`, `arp_resolve`,
  `emit_ipv4(dst, proto, l4)`, `l4_checksum(src, dst, proto, data)` и
  `PROTO_TCP`. `handle_ipv4` теперь направляет `PROTO_TCP` в
  `sock::deliver_tcp`, а `handle_udp` питает `sock::deliver_udp`; `net::poll`
  тикает `sock::tick`.
- **Syscall'ы `SYS_SOCK_*`** (`aios-kernel/src/syscalls.rs`, id 9–15):
  `SYS_SOCKET` (9), `SYS_SOCK_BIND` (10), `SYS_SOCK_CONNECT` (11),
  `SYS_SOCK_SEND` (12), `SYS_SOCK_RECV` (13), `SYS_SOCK_CLOSE` (14),
  `SYS_SOCK_STATUS` (15). Буферы — это пользовательские виртуальные адреса,
  копируемые побайтово через `memory::translate` (ошибочный указатель не может
  уронить ядро), и каждая операция проверяет владение сокетом
  (`sock::owner(fd) == pid`). `recv` возвращает число байт, `0` в конце потока
  (TCP FIN) либо `u64::MAX`, когда данных нет.
- **Shell-команды** (`aios-kernel/src/tui.rs`): `udp A.B.C.D PORT TEXT` шлёт
  дейтаграмму и печатает первые 60 байт ответа (≈2 с), `http A.B.C.D PORT
  [HOST]` открывает TCP-соединение, отправляет `GET / HTTP/1.0` и печатает
  строку статуса и короткий предпросмотр тела.

### Изменено
- Баннер версии TUI теперь `AIOS kernel v2.49.0`.

### Проверка
- `aios-kernel` собирается и проходит линт чисто для `x86_64-unknown-none`,
  `cargo fmt` чисто. Юнит-тесты ядра на bare-target не запускаются; сокетный
  слой проверяется вручную из shell TUI (`udp`/`http`) на NIC в QEMU. Путь HTTP
  ограничен моделями NIC, которые даёт QEMU (см. BUGS).

## v2.48.0 — расширение проводных NIC (e1000e / virtio-net / rtl8169 / pcnet) и укрепление стабильного интернета (2026-10-12)

### Добавлено
- **Точный матчинг NIC по PCI vendor/device id** (`aios-kernel/src/nic.rs`).
  `Nic::init` больше не выбирает драйвер только по vendor id (из-за чего любой
  Intel-чип управлялся как e1000, а любой Realtek — как rtl8139); новый
  `driver_kind()` сопоставляет vendor **и** device id по явным таблицам с
  шестивариантным `Kind`.
- **Четыре новых бэкенда NIC** вдобавок к существующим e1000/rtl8139:
  - Intel-чипы класса `e1000e`/`igb` переиспользуют регистровое ядро e1000
    (`Kind::E1000E`).
  - **virtio-net legacy** (`0x1AF4:0x1000/0x1001`): I/O BAR, согласование
    фич (`VIRTIO_NET_F_MAC`), две split-virtqueue, у которых used-кольцо лежит
    на следующей границе 4 КиБ, 16 выставленных RX-буферов, блокирующий TX;
    современный memory BAR честно отвергается.
  - **Realtek rtl8169/8168/810x**: MMIO-кольца дескрипторов (16-байтные
    дескрипторы, `OWN` в `opts1`), разблокировка/блокировка `Cfg9346`, запуск
    передачи через `TPPoll.NPQ`, автоматический выбор первого memory BAR.
  - **AMD PCnet/PCnet-PCI** (`0x1022:0x2000/0x2001`): 16-битный I/O,
    init-блок `SSIZE32` (`BCR20 = 0x0102`) с экспонентами размера колец в
    старших нибблах `rlen`/`tlen`, ожидание INIT/`IDON` затем STRT, запуск
    через `TDMD`.
- **Выбор первого поддерживаемого NIC** (`net::init`): перебираются по порядку
  все проводные (не Wi-Fi) контроллеры, поэтому нераспознанная пара
  vendor:device больше не маскирует рабочий адаптер за собой; каждый кандидат
  логируется как `nic <kind> <vid>:<did> mac=…` либо
  `nic unsupported <vid>:<did> (<reason>)`.
- **Устойчивость DHCP**: обработка NAK (перезапуск discover либо отказ от
  аренды после NAK на rebind), продление на T1 (unicast REQUEST) и rebind на
  T2 = 7/8 времени аренды (broadcast REQUEST без server id), плюс откат на
  статический адрес, когда DHCP исчерпал попытки.
- **Восстановление при смене линка**: `net::poll` каждый тик сэмплирует линк и
  при переходе down→up или up→down сбрасывает `NET_OK`, уходит в `Phase::Idle`,
  очищает ARP-кэш и заново запускает получение адреса.
- **Старение ARP-кэша**: записи несут метку времени, считаются устаревшими
  после `ARP_TTL` (5 мин) и вычищаются `arp_expire`; повторная проверка
  доступности к тому же откатывается экспоненциально (с потолком 60 с) после
  подряд идущих неудач.

### Изменено
- `Nic` несёт `kind`, `qsize` и общие курсоры `rx_pos`/`tx_pos` во всех шести
  бэкендах; `link_up` зависит от драйвера (`STATUS.LU` / `BMSR` / `PHYstatus`).
- `net::recheck` и `net::apply` сбрасывают новое состояние backoff/rebind.

### Проверка
- `aios-kernel` собирается и проходит линт чисто для `x86_64-unknown-none`,
  `cargo fmt` чисто; хостовый `test --no-run` компилируется кроме ожидаемого
  bare-target `E0152`. Runtime-проверка NIC ограничена моделями, которые даёт
  QEMU (e1000, rtl8139, virtio-net, pcnet); модели rtl8169 нет (см. BUGS).

## v2.47.0 — набор виджетов ядра и маршрутизация ввода: текстовые поля, прокручиваемый список, скроллбар, выпадающее меню, Widget Lab (2026-10-12)

### Добавлено
- **Обобщённый набор виджетов** (`aios-kernel/src/gui.rs`). Enum `Widget`
  выходит за пределы `Button` и получает четыре новых варианта, общих для всех
  окон-хозяев: `TextField` (редактируемый однострочный бокс), `List`
  (прокручиваемый столбец элементов), `Scrollbar` (дорожка, привязанная к id
  списка) и `Menu` (плитка, открывающая выпадающий список). `widget_rect()`
  возвращает оконно-локальный бокс любого варианта, поэтому хит-тест
  (`widget_index_at`, `hover_widget`) и отрисовка (`draw_widgets`) работают
  единообразно для всех типов.
- **`WinKind::Widgets` — демо-окно Widget Lab** (460×300): два текстовых поля,
  список палитры из десяти строк с привязанным скроллбаром, выпадающее меню
  `Edit` и кнопка `Close`. Это первый встроенный хозяин, который полноценно
  задействует не-кнопочные варианты (иконка, слот в таскбаре, заголовок,
  глиф, запуск/фокус).
- **Маршрутизация ввода с клавиатуры** (`widget_key`). Клавиши доставляются
  фокусному хозяину до глобальных горячих клавиш: `Tab` перебирает фокус
  виджетов, `Backspace` редактирует фокусное поле, `Enter` активирует (поля
  подтверждают, список берёт выбранную метку), печатные символы набираются в
  поле либо двигают выбор списка через `n`/`p`, а `Escape` закрывает открытое
  выпадающее меню.
- **Маршрутизация мыши для меню** (`lab_dropdown_click`): открытое меню
  поглощает клики по своим пунктам до обычного хит-теста, клик по плитке
  переключает его, а клик в другом месте закрывает меню и проходит дальше.

### Изменено
- `widget_click` принимает окно-хозяин `&Window` и координату клика `y`,
  диспетчеризуя новые варианты (фокус поля, выбор строки списка, прыжок
  скроллбара, переключение меню).
- Колонка иконок, `kind_rank`, диапазон слотов таскбара и все match-и по
  `WinKind` получили ранг `Widgets` (6; клиенты сдвинуты к 7+id).

### Проверка
- `aios-kernel` собирается и проходит линт чисто для `x86_64-unknown-none`,
  `cargo fmt` чисто; хостовый `test --no-run` компилируется кроме ожидаемого
  bare-target `E0152`. Новых `#[cfg(test)]` кейсов нет — маршрутизация
  виджетов проверяется через TUI, согласно текущей политике тестов GUI.

## v2.46.0 — восстановление по полному CPU-фрейму: снапшоты со всеми регистрами, шлюз целостности Resume, сторож с учётом прогресса, лента фолтов ядра (2026-10-12)

### Добавлено
- **`TaskSnapshot` со всем набором регистров** (`aios-kernel/src/fault.rs`).
  Снапшот теперь хранит весь сохранённый CPU-фрейм — все 16 регистров общего
  назначения (`rax`…`r15`) плюс `rip`/`cs`/`rsp`/`rflags`/`ss` — вместо только
  `rip`/`cs`/`rsp`/`rflags`. `TaskSnapshot::capture(pid, &InterruptFrame)`
  запечатывает его `hash_of()` (FNV-1a по всему набору); `verify()` проверяет
  целостность записи.
- **Rollback со всеми регистрами** (`aios-kernel/src/sched.rs`). `restore_task`
  теперь пишет обратно в фрейм задачи каждый снятый регистр, поэтому Rollback
  возобновляет точно то CPU-состояние, что было в момент сбоя (stub-восстановления
  и так перезагружает весь фрейм на выходе).
- **Шлюз целостности Resume** (`fault::resolve`). Перед размораживанием по Resume
  резолвер сравнивает живой фрейм замороженной задачи
  (`sched::task_snapshot(pid)`) с запечатанным хэшем записи из очереди. Испорченный
  фрейм не возобновляется — принудительно срабатывает Terminate, так что повреждённая
  запись не может вернуть задачу в мусор. Логи: `state verified` /
  `resume state mismatch -> terminate`.
- **Сторож зависаний с учётом прогресса** (`aios-kernel/src/sched.rs` +
  `syscalls::note_activity`). Сторож срабатывает только когда у ring-3 задачи
  **одновременно** неизменён `rip` **и** не было syscall с момента якоря застоя:
  каждый `int 0x80` обновляет пер-слотовый тик `LAST_ACTIVITY`, поэтому задача,
  крутящаяся на одном меcте syscall, не помечается ложно. Закрывает OPEN-баг
  v2.45.3.
- **`SYS_PING` (7)** — кооперативный heartbeat прогресса: долгий вычислительный
  цикл, не делающий других syscall, вызывает его, чтобы удержать сторожа
  (возвращает `0`).
- **Лента событий фолтов ядра** (`fault::FaultEvent`, `FAULT_EVENT_LEN = 16`).
  Каждый обнаруженный фолт/зависание добавляется в ограниченное кольцо,
  вычерпываемое новым syscall **`SYS_FAULT_POLL` (8)** (`rax = pid` или
  `u64::MAX`, `rcx = rip`, `rdx = kind | (count << 32)`) — freestanding-двойник
  host-IPC `aios_core::fault::FaultReport`. `events_queued()` показывает
  накопление.

### Изменено
- `intercept` и путь зависания строят снапшоты через `TaskSnapshot::capture`;
  `publish` также отправляет `FaultEvent`.
- Команда ядерного шелла `faults` отражает `events=N` (глубину непрочитанной
  ленты фолтов) в заголовке.

### Верификация
- `aios-kernel` собирается и линтится чисто для `x86_64-unknown-none`,
  `cargo fmt` чисто. Новые кейсы `#[cfg(test)]` `capture_seals_frame`,
  `fault_events_are_drained_oldest_first` и переработанный
  `state_hash_is_stable_and_sensitive` (чувствительность к регистрам) — проходит
  host test-compile; bare-target `test`-крейт по-прежнему не поддерживается, по
  политике.

## v2.45.4 — системная очередь фолтов: несколько замороженных задач, диалог разрешает их по порядку (2026-10-12)

### Добавлено
- **Ограниченная системная очередь фолтов** (`aios-kernel/src/fault.rs`, пункт
  спецефикации «fault queue / system queue»). Заменяет однослотовый
  `Option<FaultRecord>` на FIFO из `FAULT_QUEUE_LEN = MAX_TASKS` записей
  (`QUEUE_HEAD`/`QUEUE_LEN` над `[Option<FaultRecord>; N]`). `publish` ставит в
  очередь (больше не перезаписывает); `peek()` возвращает начало, `pending()`
  остаётся истинным, пока очередь не пуста, `resolve()` применяется к началу и
  выталкивает его. Теперь несколько задач могут быть заморожены одновременно и
  показываются от старой к новой.
- `queued()` и `pending_records()` (копия очереди от старой к новой). Shell-команда
  ядра `faults` сообщает `queued=N` и строку `queued:` на каждую ожидающую
  запись; crash-диалог добавляет `(+N more queued)` к строке задачи, так что
  оператор видит очередь и разбирает её по одной задаче.

### Изменено
- `resolve()` выталкивает начало вместо очистки единственного слота; если записи
  остались, логируется `[fault] queue: pid N <kind> next (K queued)`, а диалог
  остаётся открытым (обработчики GUI вызывают `dirty_all()`, чтобы следующая
  запись перерисовалась сразу).
- Сторожевой таймер зависаний планировщика больше не подавляет детекцию, пока
  решение ожидает — зависание теперь встаёт в очередь за существующим фолтом.
- `intercept` и `record_hang` используют `publish` без изменений; переехало только
  его хранилище.

### Верификация
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`,
  `cargo fmt` — чисто. Новый `#[cfg(test)]`-кейс `queue_preserves_order_and_drains`
  (порядок FIFO, глубина, гейт открыт до опустошения); существующие pin/round-trip
  тесты переведены на очередь (проверено типизацией через host-компиляцию тестов;
  крейта `test` для bare-target нет — по политике ядра).

## v2.45.3 — сторожевой таймер зависаний: зависшие ring-3 задачи попадают в crash-диалог (2026-10-12)

### Добавлено
- **Сторожевой таймер зависаний ядра** (`aios-kernel/src/sched.rs` +
  `fault::record_hang`). Обновление outgoing-контекста в `schedule()` теперь
  отслеживает по слотам тик, на котором в последний раз менялся сохранённый
  `rip` ring-3 задачи (`STALL_SINCE`/`STALL_RIP`). Задача, чей `rip` не менялся
  `HANG_WATCHDOG_TICKS` (10 с) при отсутствии другого ожидающего решения,
  передаётся в `fault::record_hang`, который публикует запись `FaultCode::Hang`
  и замораживает задачу — без исключения CPU.
- Вариант **`FaultCode::Hang`** (`name() == "hang"`). Crash-диалог озаглавливает
  зависание как `Task Hung` (в отличие от `Task Error`) и читается как
  `pid N hung: hang (crash #k/3)`; `record_hang` логирует `[hang] pid N stalled at
  rip=… frozen` / `[serial] [hang] pid N stalled at rip=… frozen`, а запись идёт
  через то же кольцо истории (поэтому её показывает shell-команда `faults`) и
  тот же пер-задачный бюджет сбоев (Resume/Rollback игнорируются при исчерпании
  бюджета, Terminate принудителен).
- Учёт зависаний сбрасывается на spawn (`spawn_with`), terminate
  (`remove_task`), rollback (`restore_task`) и resume (`unfreeze_task`), поэтому
  восстановленная задача всегда получает свежее 10-секундное окно, а не
  помечается повторно сразу же.

### Изменено
- `intercept` и `record_hang` теперь используют общий приватный хелпер
  `publish(pid, kind, snapshot)` (списание счётчика + публикация записи);
  `intercept` сохраняет свой вызов `schedule(frame)`, а `record_hang` не должен
  перепланировать (он уже работает внутри `schedule`).

### Верификация
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`,
  `cargo fmt` — чисто. Новый `#[cfg(test)]`-кейс `hang_record_publishes_and_resolves`
  плюс расширенный `code_names_are_stable` (проверено типизацией через
  host-компиляцию тестов; крейта `test` для bare-target нет — по политике ядра).
  Окно 10 с выбрано так, чтобы ограниченные циклы заливки буфера в ring-3 демо
  не давали ложных срабатываний.

## v2.45.2 — shell-команда ядра `faults`: диагностика кольца сбоев (2026-10-12)

### Добавлено
- **Shell-команда `faults`** (`aios-kernel/src/tui.rs`). Печатает агрегаты
  восстановления (`total`, `resume`, `terminate`, `rollback` из
  `fault_total()` / `resolution_count()`), затем по строке на запись
  ограниченного кольца `FAULT_HISTORY_LEN = 8` — `pid N <kind> (crash #k)
  rip=… hash=…`, от старой к новой — через новый публичный
  `fault::history_records()`. Пока задача ждёт решения, добавляется маркер
  `(dialog pending …)`. Команда перечислена в справке шелла и в обзоре вкладок.

### Изменено
- Счётчик `HISTORY_ITEMS` (ограничен `FAULT_HISTORY_LEN`) отслеживает, сколько
  записей реально лежит в кольце, поэтому `history_records()` обходит только
  заполненные слоты в хронологическом порядке вместо сканирования `None`-дыр.

### Верификация
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`,
  `cargo fmt` — чисто. `history_ring_caps_and_counts` теперь дополнительно
  проверяет порядок «от старых к новым» в `history_records()` (проверено
  типизацией через host-компиляцию тестов; крейта `test` для bare-target нет —
  по политике ядра).

## v2.45.1 — восстановление в ядре: хэш состояния, бюджет сбоев, кольцо истории (2026-10-12)

### Добавлено
- **Хэш состояния в снапшоте ядра.** `TaskSnapshot` теперь несёт
  `state_hash` — лёгкий FNV-1a-хэш снятого набора регистров (`pid`, `rip`,
  `cs`, `rsp`, `rflags`) — закрывая контракт снапшота «ID + указатель на
  стек + хэш состояния». Rollback заново вычисляет хэш и логирует
  `[fault] ... rollback state verified|mismatch`, поэтому повреждение снятого
  состояния ловится, а не молча перепрыгивается.
- **Бюджет сбоев на задачу (`MAX_FAULTS_PER_TASK = 3`).** `FaultRecord.count`
  считает, сколько раз сбоил данный pid. Как только задача превышает бюджет,
  диалог запирается на **только Terminate**: `crash_key` / `crash_click`
  блокируют Resume и Rollback (`[gui] crash dialog blocks resume/rollback:
  over fault budget`), гард `resolve` игнорирует решения, кроме Terminate
  (`over fault budget: only Terminate`), а пластины Rollback/Resume вокруг
  диалога рисуются приглушёнными. Terminate сбрасывает счётчик, чтобы
  перезапущенная задача начинала с нуля. Дефектная задача больше не может
  зациклить crash-диалог.
- **Кольцо истории сбоев + статистика решений.** Каждый разрешённый сбой
  кладётся в ограниченное кольцо `FAULT_HISTORY_LEN = 8`; агрегаты
  `fault_total()` / `resolution_count(action)` выводятся отдельной serial-строкой
  после каждого решения: `[fault] totals faults=N resume=N terminate=N
  rollback=N`.

### Изменено
- Crash-диалог ядра показывает `(crash #N/3)` в строке сбоя, хэш состояния в
  строке снапшота (`hash=0x…`), а при исчерпанном бюджете — подсказку `fault
  budget exceeded: only T = Terminate` и только одну боевую пластину.
  Serial-строка перехвата `[fault]` несёт тот же счётчик.
- Паритет с host-частью: host-снапшот уже отслеживал счётчик сбоев; ядро
  теперь дополняет его жёстким бюджетом вместо подсказки.

### Верификация
- `aios-kernel` собирается и линтуется чисто для `x86_64-unknown-none`
  (`cargo build` + `cargo clippy`, ноль предупреждений); `cargo fmt` — чисто.
  Новые `#[cfg(test)]`-кейсы в `fault.rs` покрывают стабильность/чувствительность
  хэша, принудительный Terminate по бюджету, заворот кольца истории и счётчики
  решений (проверены типизацией через host-типичную компиляцию тестов; для
  bare-target крата `test` нет — по установленной политике ядра).

## v2.45.0 — отказоустойчивость и восстановление: изоляция задач + интерактивный crash-диалог (2026-10-12)

### Добавлено
- **Общий контракт сбоев (`aios-core::fault`).** `FaultKind` (`Panic` / `Hang` /
  `TaskFault`), `RecoveryAction` (`Rollback` / `Terminate` / `Resume`) и
  `FaultInfo { pid, name, kind, message, timestamp_ms }` (с `kind.name()`),
  плюс два IPC-варианта полезной нагрузки `Payload::FaultReport(FaultInfo)` /
  `Payload::RecoveryDecision { pid, action }` (`CommandId::FaultReport = 0x0070`,
  `CommandId::RecoveryDecision = 0x0071`) — так host-рантайм и bare-metal ядро
  говорят на одном словаре восстановления.
- **Host-изоляция задач (`aios-process-mgr`).** Реальные OS-потоки задач
  выполняются внутри `fault::run_isolated` (`catch_unwind` + тихий
  thread-local хук паники), поэтому падающая задача фиксируется как
  `TaskSnapshot` (только метаданные: pid, имя, приоритет, квота RAM, block id,
  crash count), а не роняет планировщик. У `Scheduler` появились очередь сбоев
  (`poll_faults`, `has_pending_fault`, `take_faults`), `task_snapshot` и
  `resolve_fault(pid, action)` — Rollback восстанавливает снапшот и возвращает
  `Ready`, Terminate убивает, Resume возвращает в очередь. `process_control.rs`
  также применяет `RecoveryDecision`, приходящее по IPC.
- **Интерактивный crash-диалог в GUI (`aios-gui`).** `CrashDialogState`
  (`crash_dialog.rs`) — чистая машина состояний, отделённая от отрисовки; тик
  потока `GuiRuntime` опрашивает `poll_faults()`, а дашборд показывает модальный
  диалог `Rollback / Terminate / Resume`, резолвя его через `resolve_fault`.
- **Перехватчик фолтов Ring 0 + crash-оверлей в bare-metal ядре
  (`aios-kernel`).** `fault.rs` снимает снапшот `InterruptFrame` фолтнувшей
  ring-3 задачи, замораживает её (`sched::freeze_task`, `sleep_until =
  u64::MAX`) и ждёт решения; в `sched` добавлены `unfreeze_task` / `remove_task`
  / `restore_task`. Обработчики IDT для `#DE` (0), `#UD` (6), `#GP` (13) и
  `#PF` (14) направляют **пользовательские** фреймы в перехватчик вместо
  `fatal` (фолты ring 0 по-прежнему останавливают ядро). Десктоп GUI рисует
  по-центру оверлей `Task Error` с кнопками `Rollback / Terminate / Resume` и
  клавишами `R` / `T` / `Enter`, подключённый через `gui::poll_crash` в
  idle-цикле.

### Изменено
- Ядерный `page_fault` теперь штатно возвращает управление для пользовательских
  фреймов (направляя их в перехватчик) и сохраняет путь `fatal` для ring 0 с
  16-байтовым дампом инструкций; `scheduler::check_real_threads` больше не
  сбрасывает задачу из `Crashed` обратно в `Ready`, а `kill_process` чистит её
  снапшот и записи сбоев.

### Верификация
- Проходят 34 теста `aios-core`, 86 тестов `aios-process-mgr` (включая новые
  тесты сбоев) и 22 теста `aios-gui`; `aios-kernel` собирается и линтуется чисто
  для `x86_64-unknown-none` (`cargo build` + `cargo clippy`, ноль предупреждений).

## v2.44.0 — встроенный JS-движок: ES-модули + host-backed fetch/XMLHttpRequest (2026-10-12)

### Добавлено
- **Поддержка `<script type="module">` в текстовом браузере.** Статические и
  динамически созданные module-скрипты теперь разбираются и исполняются через
  загрузчик ES-модулей boa (`Module::parse` + `load_link_evaluate`) вместо
  пропуска, поэтому синтаксис `export`/`import` принимается, а top-level код
  модуля выполняется в контексте страницы (`aios-browser/src/script.rs`,
  `engine.rs`).
- **`fetch()` и `XMLHttpRequest`, доходящие до сети.** Теперь prelude кладёт
  каждый запрос в JS-очередь (`globalThis.__net`), а движок вычерпывает её
  между фазами скриптов, выполняет запрос через `NetworkClient` блока и
  резолвит отложенный promise/колбэк — кооперативная двухфазная модель,
  сохраняющая дизайн песочницы без host-функций, но позволяющая коду страницы
  грузить данные. `fetch` резолвится в `Response`
  (`ok`/`status`/`statusText`/`headers`/`text()`/`json()`); XHR шлёт
  `readystatechange`/`load`/`loadend`, а при транспортном сбое — `error`
  (`aios-browser/src/script_prelude.js`).
- **Шимы `URL` / `URLSearchParams`** в prelude, чтобы относительные URL
  запросов разрешались относительно URL страницы без нативной реализации.
- **`NetworkClient::request(method, url, body)`** — помощник для
  GET/POST/PUT/DELETE/HEAD, возвращающий структурный `FetchResponse` (статус,
  финальный URL, заголовки, тело, транспортная ошибка), где не-2xx — это
  данные, а не ошибка (`aios-browser/src/network.rs`, `types.rs`).

### Изменено
- У `ScriptEngine` появились `run_module`, `pending_requests` и
  `resolve_request`; у `DynamicScript` — флаг `module`. Конвейер страницы
  теперь чередует поиск динамических скриптов с обслуживанием запросов,
  ограничено `MAX_FETCH_ROUNDS = 8` / `MAX_FETCHES = 32`.
- BUGS OPEN (v2.44.0) сужен до оставшихся ограничений: нет event loop для
  ввода, `document.write` — no-op, и нет авто-рассылки событий `error`.

### Верификация
- 4 новых теста в крейте (всего 106 в `aios-browser`, workspace зелёный):
  исполнение модуля с `export`, цикл очередь+резолв для fetch, отклонение при
  транспортной ошибке и доставка `onload` у XHR. `cargo clippy` чист,
  `cargo fmt` применён.

## v2.43.0 — нативный браузер: gtk::init в потоке движка, единый поток движка, прокачка GTK (2026-10-07)

### Исправлено
- **Нативный браузер всё ещё падал сразу после фикса winit:
  `GTK has not been initialized. Call gtk::init first`.** После того как
  any-thread event loop заработал (v2.42.0), wry дошёл до создания
  объектов WebKitGTK (`webkit2gtk::ApplicationInfo::new`) и паниковал,
  потому что GTK обязан инициализироваться из того же потока, который
  его использует. Поток движка теперь вызывает `gtk::init()` до
  построения event loop.
- **Повторный `WebBrowser::open` паниковал бы с `Attempted to initialize
  GTK from two different threads`.** GTK запоминает свой инициализирующий
  поток на весь процесс, поэтому прежняя схема «новый поток на каждый
  open» срабатывала бы только один раз. Движок теперь — синглтон на
  процесс: первый open запускает поток, последующие переиспользуют окно
  («Navigate» снова показывает его), а `close()` лишь скрывает окно —
  это соответствует собственному реестру одного хэндла в TUI.
- **Окно замерзало после открытия (нет прокачки GTK).** X11-цикл winit
  засыпает до события на СВОЕМ соединении, а источники GTK/WebKit (их
  собственное X-соединение, IPC с web-процессом) живут в контексте
  glib. Цикл теперь опустошает `gtk::events_pending()` в
  `about_to_wait` и выставляет дедлайн `WaitUntil` 16 мс, чтобы эти
  события действительно обрабатывались.
- **Read-only корень live-системы против пользовательских каталогов
  GTK.** На Linux движок теперь подсевает `HOME`, `XDG_CACHE_HOME`,
  `XDG_CONFIG_HOME` и `XDG_DATA_HOME` на записываемые пути tmpfs
  (`/tmp/…`) до первого обращения GTK; `gtk` добавлен как
  Linux-only опциональная зависимость фичи `webview`.

## v2.42.0 — рабочий webview на live: any_thread event loop winit, сеть с подсевом DNS (2026-10-07)

### Исправлено
- **Нативный браузер (`B` на веб-табе) паниковал на live ISO.** Окно
  webview создаётся в отдельном фоновом потоке, а winit 0.30.13
  паникует при создании `EventLoop` вне главного потока процесса
  (`thread 'aios-webview' panicked … winit/mod.rs:725`), поэтому браузер
  не открывался при загрузке с флешки. `aios-webview` теперь включает
  `EventLoopBuilderExtX11::with_any_thread(true)` на Linux; а также
  подсевает окружение headless-бута (нет `DISPLAY` → `:0`,
  `XDG_RUNTIME_DIR` → `/run`, `AIOS_DATA_DIR` → `/tmp/aios-webview`),
  чтобы окно реально появилось на X-сервере на VT7.
- **В live-буте для веб-браузинга не было DNS.** `/etc`
  bind-монтируется из read-only squashfs, поэтому ни скрипт DHCP
  deconfig, ни статический фолбэк не могли записать `resolv.conf`;
  запросы по имени хоста в веб-табе всегда падали. `live/sfs-up.sh`
  теперь bind-монтирует временный файл поверх `/etc/resolv.conf`,
  повторно запускает `udhcpc` после udev (с логированием команды и
  exit-кода в serial), и при отсутствии lease подсевает nameserver'ы
  (`10.0.2.3`, `8.8.8.8`, `1.1.1.1`) плюс живой DNS-пробинг
  (`ping example.com`).
- **QEMU-харнесс не мог управлять serial-TUI.** `sendkey` шлёт в
  PS/2-клавиатуру (VGA-консоль), а TUI читает `/dev/console` → `ttyS0`;
  при `-serial file:` у serial не было входного канала, и клавиши не
  доходили до TUI. Харнесс итераций теперь использует двусторонний
  `-serial tcp:…,server,nowait`-сокет, что позволяет скриптовать полный
  сценарий браузера end-to-end. (Только тестовая инфраструктура, без
  изменений продукта.)

## v2.41.0 — фикс загрузки Live ISO + усиление CI (2026-10-07)

### Исправлено
- **Live ISO никогда не грузился (kernel panic).** `aios-init` и
  статический фолбэк `aios-core.static` собирались с динамическим
  PT_INTERP (`/lib/ld-musl-x86_64.so.1`), а в initramfs нет загрузчика
  ld-musl, поэтому `execve("/init")` падал с ENOENT, и ядро паниковало до
  старта TUI. `live/build.sh` теперь собирает оба бинарника с
  `-C target-feature=+crt-static` и делает FATAL-проверку полученных
  файлов на путь интерпретатора `ld-musl` — регрессия упадёт на сборке, а
  не выкатит невозможный для загрузки ISO.
- **`test_tcp_no_data_pending` висел на Linux.** Принятые TCP-стримы в
  `aios-net` оставались блокирующими (Linux не наследует O_NONBLOCK от
  слушающего сокета), поэтому `receive()` блокировался навсегда на
  простаивающем пире. `accept_pending` теперь вызывает
  `set_nonblocking(true)` для каждого принятого стрима.
- **`test_runner_receives_heartbeat` был флейки.** Фоновый поток watchdog
  мог засчитать пропущенный heartbeat до того, как тест его доставит;
  ассерт теперь проверяет полученную последовательность вместо сырого
  кортежа.
- **CI Format gate.** Цепочка ассертов watchdog переформатирована под
  `cargo fmt`.

## v2.40.0 — встроенный JS-движок, итерация 2: события жизненного цикла, динамические скрипты, навигация (2026-10-06)

Фич-релиз, закрывающий три задокументированных ограничения движка из
v2.39.0: синтетический жизненный цикл `DOMContentLoaded`/`load` теперь
вызывается (слушатели и свойства `onload` выполняются,
`document.readyState` проходит `loading → interactive → complete`),
элементы `<script>`, созданные кодом страницы, исполняются в ограниченных
раундах обнаружения, а навигация из скриптов и `meta refresh` следует
через hop-лимитированный цикл движка. Код ядра не затронут (только
VERSION), смоук-набор ожидается зелёным.

### Added (добавлено)
- **События жизненного цикла (`src/script_prelude.js`, `src/script.rs`)** —
  `ScriptEngine::fire_dom_content_loaded`/`fire_load` рассылают
  синтетические события через реальное ядро диспетчеризации: хранение
  `addEventListener` теперь работает для `document`, `window` и каждого
  узла; свойства `on<type>` (`window.onload`,
  `document.onreadystatechange`, ...) выполняются как обработчики;
  исключения обработчиков перехватываются в консоль
  (`[js] <type> handler error: ...`, message + stack). Порядок событий
  в каждой фазе: `readystatechange` → `DOMContentLoaded` на документе;
  `readystatechange` → `load` на окне → `load` на документе. Временная
  шкала в `run_page_scripts`: скрипты страницы + userscripts → динамические
  раунды → `DOMContentLoaded` → динамические раунды → сброс таймеров →
  `load` → финальные динамические раунды.
- **Поверхность диспетчеризации событий (`src/script_prelude.js`)** —
  работающий `dispatchEvent` на узлах/документе/окне, конструкторы
  `Event`/`CustomEvent`, `window.addEventListener/removeEventListener`,
  рефлексивные атрибуты `src`/`href` (`script.src = ...` теперь попадает
  в DOM атрибутом).
- **Исполнение динамических `<script>` (`src/engine.rs`, `src/script.rs`)** —
  после каждой фазы жизненного цикла движок обходит живое DOM
  (`__aiosCollectScripts`) в поиске элементов script, созданных кодом
  страницы: инлайн-код выполняется на месте, `src` резолвится относительно
  URL страницы и загружается через `NetworkClient`; каждый элемент
  помечается один раз (без дублей), лимиты — 8 раундов обнаружения /
  20 скриптов на страницу с заметкой в консоли при достижении;
  module/не-JS типы сохраняют свои skip-заметки. Скрипты из парсера
  предварительно помечаются (`__aiosMarkScripts`), поэтому в раунды
  попадают только элементы, созданные страницей.
- **Цикл навигации (`src/engine.rs`, `src/html_parser.rs`)** —
  запросы `location.href`/`location.assign/replace` и `<meta
  http-equiv="refresh">` с нулевой задержкой (новый
  `HtmlParser::extract_meta_refresh`, `MetaRefresh`) теперь выполняются:
  каждый hop повторяет полный конвейер (скрипты, жизненный цикл, раунды)
  на загруженной цели, до `MAX_NAV_HOPS = 5`; защитные проверки пишут
  `[nav]`-строки в консоль для same-URL петли, не-http схем
  (`mailto:`...), лимита hop и ошибок загрузки. `Page::url` — финальный
  URL цепочки. Meta refresh с задержкой (`N > 0`) игнорируется с заметкой.
- **`unsafe impl Send for ScriptEngine` (документировано)** — контекст boa
  теперь закономерно пересекает асинхронные запросы `NetworkClient` в
  конвейере страницы, а `BrowserBlock::block_on` требует `Send`-фьючерсы;
  движок остаётся привязан к одной логической задаче (опросы никогда не
  перекрываются) — стандартное допущение для встраивания
  однопоточного скриптового движка в асинхронный хост.
- **`document.readyState`** — стартует `"loading"`, переходит в
  `"interactive"` на `DOMContentLoaded` и `"complete"` на `load`
  (рассылая `readystatechange` при каждом переходе);
  `BrowserEngine::evaluate` (`eval_js`-повтор сохранённой загруженной
  страницы) помечает страницу загруженной перед выполнением сниппета.

### Tests (тесты)
- 23 новых теста (в crate — 102, workspace зелёный): порядок обработчиков
  жизненного цикла и readyState-доказательства в консоли, изоляция
  упавшего обработчика, инлайн/цепочка/внешний/ошибка динамических
  скриптов, завершение самокопирующегося скрипта на лимите раундов,
  `location.href` end-to-end через локальный HTTP тест-сервер, meta refresh
  (немедленный/с задержкой/same-URL), цепочка с hop-лимитом, отказ
  не-http схем, ошибка загрузки навигации с сохранением текущей
  страницы; unit-тесты fire/readyState/dispatch и одноразового сбора
  динамических скриптов с пропуском module.

### Notes (заметки)
- Оставшиеся задокументированные ограничения (BUGS): ES-модули
  пропускаются (нет загрузчика модулей), `document.write` — no-op,
  `fetch`/XHR отклоняются (сеть остаётся в Rust), нет event loop для
  пользовательского ввода (клики/клавиши не рассылаются), события
  `error` хранятся, но не диспатчатся автоматически. ES-модули и
  host-backed `fetch` — следующие кандидаты.

## v2.39.0 — встроенный JavaScript-движок + полноценный браузер: скрипты, история, вкладки, закладки (2026-10-06)

Фич-релиз. `aios-browser` превращается из fetch-and-scrape клиента в
настоящий браузерный движок: каждая загруженная страница исполняется через
встроенный чистый-Rust JS-движок (boa 0.22), а IPC-слой блока получает
состоятельную сессию (стеки back/forward, несколько вкладок, закладки,
userscripts, `eval_js`). Код ядра не менялся (только VERSION), поэтому
смоук-набор должен остаться зелёным.

### Added (Добавлено)
- **Исполнение JS при загрузке (`src/script.rs`, `src/script_prelude.js`)** —
  свежий boa-контекст на страницу; Rust инжектит `__dom` (сериализованное
  DOM), `__meta` (url/title/ua/...) и `__console`, затем вычисляет ~500-строчный
  прелоад, который гидратит реальные DOM-объекты (getElementById/querySelector,
  мутации textContent/innerHTML, createElement/appendChild, хранение
  addEventListener, location с навигацией «на замеченной, но не
  выполняемой»), консоль-шим (с лимитом и префиксами уровней),
  `localStorage/sessionStorage` на `__meta` и очередь таймеров:
  `setTimeout/setInterval` записываются и выполняются ровно один раз после
  всех скриптов (`__aiosFlushTimers`, каждый callback не чаще одного раза
  за flush). Ноль host-функций — обратная сериализация через
  `JSON.stringify` мутированного `__dom`/`__meta`/`__console`, который
  заново разбирает существующий `HtmlParser` + новый сериализатор
  `src/serialize.rs` `dom_to_html`.
- **`src/serialize.rs` — сериализатор DOM → HTML** — round-trip с парсером,
  VOID/RAW_TEXT-элементы, экранирование текста/атрибутов, санитизация имён
  атрибутов, созданных скриптами.
- **`src/session.rs` — `BrowserSession`** — стеки back/forward на вкладку,
  закладки (add/remove/JSON-персистентность, нормализация URL),
  `normalize_url` (добавляет `https://` без схемы), `eval_js` (свежий
  контекст, воспроизводящий сохранённый post-script HTML без повторного
  запуска скриптов страницы), `SessionSnapshot` для передачи состояния при
  live-update (страницы перезапрашиваются по требованию; старые блобы
  состояния `(config, state)` тоже восстанавливаются).
- **IPC-команды в `src/block.rs`** — `back`, `forward`, `reload`,
  `new_tab`, `close_tab`, `select_tab`, `session_status`,
  `add_bookmark`, `list_bookmarks`, `remove_bookmark`, `eval_js`,
  `add_user_script`; `browser_status` теперь отдаёт `execute_scripts`,
  число вкладок и флаги навигации. `browse` идёт через сессию, поэтому
  история накапливается между IPC-вызовами.
- **Userscripts (`BrowserConfig` + `BrowserEngine`)** — скрипты с матчем
  паттерна (`url_matches` glob/подстрока), инжектятся после собственных
  скриптов страницы; `BrowserConfig.execute_scripts = false` выключает всё
  конвейер. `Page` теперь несёт `console`, `scripts_executed`,
  `script_errors`.
- **Панель JS-консоли в TUI `aios`** — новая клавиша `J` открывает третий
  режим сайдбара: число скриптов, ошибки (красным) и строки консоли;
  футер подсказывает `'J' js console (N scripts, M errors)`; загрузка
  страницы пишет в лог `scripts=N errors=M console=K`, если скрипты
  выполнялись.
- **Путь загрузки `aios-tui` использует `BrowserEngine`** — `fetch_url`
  теперь гоняет полный движок (fetch → parse → скрипты → render), поэтому
  вкладка Web в дашборде тоже исполняет скрипты страницы; `navigate_web`
  использует `normalize_url`.

### Примечания
- Известные ограничения движка (задокументированы, заметка всплывает в
  JS-консоли): ES-модули пропускаются, `document.write` — no-op,
  `fetch`/XHR отклоняются с заметкой (сеть остаётся в Rust), динамически
  вставленные `<script>` не исполняются, присваивание `location.href` не
  навигирует, события `error` хранятся, но не диспатчатся. Обоснование:
  однопоточное детерминированное post-load состояние лучше частичного
  event loop.
- Дизайн: свежий boa-контекст на каждый `evaluate`/страницу делает движок
  stateless между IPC-вызовами; `eval_js` воспроизводит сохранённый HTML,
  поэтому он дешёв и не может испортить сессию.
- Гейты: fmt/clippy (0 предупреждений)/тесты workspace зелёные; crate
  aios-browser: 79 тестов (36 новых на script/session/block).

## v2.38.40 — таблица USB HID: F-клавиши, цифровой блок, корректная пунктуация (сценарий K зелёный) (2026-10-06)

Закрыт давний сценарий K — проба маршрутизации клавиатуры (три проверки
красные на каждом ISO с момента появления, «идентично на baseline») и два
живых бага ввода, которые она обнажила. Класс причины: `usage_to_scancode`
молча отбрасывал или искажал USB HID-коды — а при подключённом usb-kbd
HMP `sendkey` QEMU доходит до гостя только по USB-пути, поэтому не приходило
вообще ничего.

### Fixed (Исправлено)
- **Хвост пунктуации в `src/xhci.rs` `usage_to_scancode`** — смещение на
  один HID-слот от `0x30` (слот `[` — `0x2F` — отсутствовал целиком): `]`
  печатал `[`, `\` печатал `]`, обратная кавычка печатала `\`, `,` печатала
  `\`, `.` печатала `,`, `/` печатала `.`, CapsLock печатала `/`. J’s
  `10.0.2.15` реально попадало в IP-поле Network как `10,0,2,15` (проверялся
  только первый символ, поэтому баг оставался невидимым).
- **`src/interrupts.rs` `scancode_to_char`** — отсутствовал set-1 `0x29`
  (grave), а `0x2B` отображался в grave/tilde; теперь `0x29` → `` ` ``/`~`,
  `0x2B` → `\`/`|` — PS/2 и USB дают согласованные символы.

### Added (Добавлено)
- **F1–F12, клавиши блокировки и цифровой блок в `usage_to_scancode`** —
  коды `0x3A..=0x45` (F1–F10 → set-1 `0x3B..=0x44`, F11 `0x57`, F12 `0x58`),
  Caps/Scroll/Num Lock, цифровые `/ * - +`, `kp_1..kp_9` (новая таблица
  `KP_SCANS`), `kp_0`, `kp_.`. E0-расширенные коды (стрелки, Home/End,
  цифровой Enter, PrintScreen) намеренно не отображаются — PS/2-путь вовсе
  выбрасывает пару `0xE0`, теперь оба пути ведут себя одинаково.
- **Лог неотображённых кодов**: `harvest_report` печатает
  `[xhci] usb key usage 0xNN unmapped` (под `DEBUG_MODE`, клавиша F8)
  вместо молчаливого отбрасывания — именно это молчание неделями скрывало
  дыры в таблице.

### Примечания
- Сценарий K: **3/3 PASS впервые за всё время** — в serial видно
  `usb key scancode 0x41` ×3 (F7) и `usb key scancode 0x4e` (kp_add).
  Факт маршрутизации подтверждён пробой: при подключённом usb-kbd PS/2
  i8042 не получает от HMP `sendkey` ничего (отключите USB — и
  `key scancode 0x41` появляется сразу). Имя клавиши «плюс» на цифровом
  блоке в QEMU — `kp_add`: `kp_plus` монитор принимает без ошибки и никогда
  не доставляет (харнесс исправлен на `kp_add`).
- Смоуки на релизном ISO: A, B, C, D, E, F, H, I, J, K, M зелёные (11/12);
  J теперь печатает `10.0.2.15` с настоящими точками. **G по-прежнему падает
  на двух проверках Scan-виджета** — доказано, что это НЕ регрессия: бит-в-бит
  идентичный релизный ISO v2.38.39 (скачан с GitHub) падает на G так же, в
  том же харнессе. Захардкоженные координаты G после драгов уплывают, потому
  что во время последовательности title-drag теряются дельты мыши (окно на
  15 px ниже ожидаемого после G6, драг G7 стал no-op); зафиксировано в
  BUGS.md как OPEN. Во всех serial-логах нет паник, page faults и строк
  `[stall]`.

## v2.38.39 — векторный рабочий стол: AA-скругления, тени, градиенты, векторные глифы (2026-10-05)

Визуальная переработка ядерного GUI на новом векторном слое с антиалиасингом
и без аллокаций: скруглённые формы с честным покрытием краёв, мягкие тени и
деликатные заливки — всё, как и раньше, через damage-прямоугольники (никаких
полноэкранных эффектов).

### Added
- **`src/vector.rs`** — векторный слой рисования ядра, покрытие считается
  только на O(perimeter)-полосах краёв (интерьеры идут построчными
  заливками): `fill_round` / `fill_round_grad` (скруглённый прямоугольник,
  сплошной или двухстоповый вертикальный градиент, AA только в corner-боксах),
  `stroke_round` (симметричный 1px контур), `fill_circle`, `stroke_ellipse`,
  `line` (AA через перпендикулярное расстояние), `shadow_round` (SDF-полоса с
  линейным затуханием альфы, рисуется *до* фигуры), плюс хелперы `mix`/`blend`
  и маски углов `TL/TR/BR/BL/ALL/TOP`.
- **`Framebuffer::fill_rect_vgrad`** (двухстоповая вертикальная заливка, один
  lerp на строку) и **`Framebuffer::get_color`** (чтение пикселя для
  блендинга); сам `fill_rect` переписан построчно через `write_row` (ветки
  4/3/2 bpp выбираются один раз на вызов) — вместо наивного
  per-pixel `put_pixel`.

### Changed
- **Рабочий стол** — вертикальная заливка `DESK_TOP → DESK_BOT`; усечённая
  целочисленная интерполяция в середине экрана даёт ровно прежний плоский
  `08 0C 14`, поэтому проба входа в GUI `(1100,400) = 8,12,20` не изменилась.
- **Окна** — скругление углов 7px, мягкая теневая «подложка», светлый
  hairline под тайтл-баром и деликатная обводка по контуру; плашка close
  несёт радиус верхнего правого угла, оставаясь заподлицо с рамкой.
  Тайтлы остаются плоскими (`TITLE_ON`/`TITLE_OFF`) — пиксельные пробы
  сценария E совпадают бит-в-бит.
- **Таскбар** — вертикальная заливка с более светлой верхней волосинкой,
  скруглённые плашки слотов и глобус связи, перерисованный в круг (заливка
  состояния + светлое кольцо + меридиан + экватор) в утопленной «пилюле».
  Сэмпл глобуса в харнессе перенесён в `(1267,789)` — точные `48,192,96`
  (Internet) без перекрытия меридианом.
- **Иконки рабочего стола** — скруглённые плитки 104×56 (ширины хватает на
  подписи `System` / `Uptime` = 6×16px; старые 84px их обрезали), акцент-
  пилюля, векторные глифы по приложениям (ползунки / циферблат / «i» /
  проволочный глобус / стопка полос) и центрированные подписи (строка
  `open` убрана).
- **Кнопки** — плашки виджетов и кнопки диалогов скруглены (r=4); рамки
  полей ввода сохраняют плоскую геометрию (стабильность проб).
- **Damage** — `dirty_rect` расширяет каждый прямоугольник на
  `SHADOW_PAD = 7`, чтобы «хвосты» теней перерисовывались вместе со своей
  фигурой при закрытии/перемещении/ресайзе.

### Notes
- Смоуки: A,B,D,E,F,G,H,I,J,M зелёные; **C один раз флейкнул** (в одном
  прогоне движение мыши не дошло до гостя — ноль `[gui]`-строк ввода) и
  зелёный на повторе; **K** по-прежнему теряет те же 3 проверки сканкодов
  *идентично на baseline ISO* — пре-существующее, не регрессия. G в этом
  релизе зелёный (раньше числился как пре-существующий провал).
- Ни паник, ни page fault, ни строк `[stall]` в 13 serial-логах; стоимость
  AA укладывается в существующий damage-бюджет (только corner-боксы и
  полосовые тени вокруг фигур).

## v2.38.38 — кнопки мыши PS/2: press-edge защёлкнут (2026-10-05)

Ядерная первопричина флейка «клик иногда не срабатывает», который смоук-
харнесс до этого только обходил dwell/verify-повторами.

### Fixed
- **Периодическая потеря кнопочных событий мыши (OPEN с v2.38.34)** — когда
  QEMU доставлял press и его release внутри одного `ps2::drain()` (под
  `-display none` TCG-столбняки делают это часто), `MOUSE_BUTTONS`
  возвращалось к прежнему значению, `btn_changed = seq_changed && buttons
  != last` оставался false, и главный цикл никогда не доставлял в GUI
  состояние нажатия. `gui.rs` диспатчит клики именно на press-edge (`if
  down != (prev & 0x01)`), поэтому клик исчезал, а позиция курсора/глобуса
  оставалась корректной — ровно тот симптом «воспроизводилось лишь
  изредка», не оставлявший следа в serial. `ps2::decode_packet` и
  `xhci::harvest_mouse` теперь защёлкивают `prev & !cur & 0x07` в атомик
  `MOUSE_BTN_EDGE`; при активном edge новый `main.rs::deliver_pointer`
  воспроизводит до трёх состояний (залипший release → press с dx/dy →
  финальный release), чтобы GUI видел каждое нажатие. Детерминированный
  zero-dwell репро (обе строки `mouse_button` в одной HMP-записи, глобус в
  1266,786): старый ISO **0/10 кликов (ноль строк `btns=`)**, v2.38.38
  **10/10** — каждый клик пишет `btns=0x1` → `[gui] tray globe click` →
  `btns=0x0`. Смоуки A,B,C,D,E,F,H,I,J,M зелёные; паник/page fault в 14
  serial-логах нет.

### Removed
- **Мёртвые константы xHCI** `REQ_HID_GET_REPORT`, `IFACE_DIR_IN`,
  `USBSTS_HCE` — остатки пробника `probe_hid_state` из v2.38.37.

### Notes
- Смоук-сценарии **G** (стресс геометрии окон) и **K** (проба роутинга
  клавиатуры) падают *идентично* на базовом ISO v2.38.37 — пре-
  существующие проблемы сценариев/харнесса, а не регрессии этого релиза.

## v2.38.37 — латентность xHCI + фикс wrap кольца + честный recovery-лог (2026-10-05)

Два настоящих бага ядра, найденных новой инструментацией задержек (~37 с
столбняк перед первым USB-клавишным событием и клавиатура, умиравшая ровно
после 31 события), плюс баг newline-фрейминга, из-за которого
интеграционный тест recovery-лога падал каждый раз, когда текущий таймстемп
содержал байт `0x0A`.

### Added
- **Watchdog задержек idle-loop** (`src/main.rs`): `stage_check(name, &mut
  mark)` после каждой стадии idle-loop (yield, xhci, ps2, net, wifi,
  tickprint, render, input) печатает `[serial] [stall] stage <name> took
  <n> ticks`, если стадия продвинула `TICKS` больше чем на `2 * TIMER_HZ`
  от предыдущей отметки. Именно это локализовало столбняк v2.38.36 в
  `xhci::poll`.
- **Диагностика отказов событий xHCI** (`src/xhci.rs`): событие переноса на
  эндпоинте клавиатуры/мыши с кодом завершения != успех теперь пишет
  `[serial] [xhci] kbd ev FAIL cc=<n>` / `mse ev FAIL cc=<n>` (успех
  молчит — поэлементный лог прежних сборок был шумом).

### Fixed
- **~37 с столбняк перед первым USB-клавишным событием (OPEN с v2.38.36)**
  — `xhci::poll` каждую 40-ю итерацию вызывал диагностический
  `probe_hid_state()`; EP0 HID `GET_REPORT` никогда не завершался под
  QEMU (`ok=false`) и крутил полный `SPIN_LIMIT` (~200 млн итераций ≈ 38
  wall-секунд) *дважды* за прогон, прямо в главном цикле. Весь пробник
  удалён (`probe_hid_state`, `PROBE_EVERY`, `PROBE_POLLS`); бут-маркер
  `[probe] gate32-installed` остался. Латентность сценария M: 37 с → 0.2
  с; строк `[stall]` больше нет.
- **Клавиатура умирала ровно после 31 события (флак J2)** — все четыре
  transfer-кольца (`arm_ep1`, `arm_ep1_m`, `push_ep0`, `cmd_run`) писали
  link TRB и вызывали `set_link_cycle` **после** инверсии `cycle`, поэтому
  toggle-бит link держал *новый* lap-цикл, а контроллер, доходя до индекса
  `TRBS - 1` (= 31), ожидает *старый*. Кольцо навсегда вставало на первом
  wrap — это ровно 31-й armed EP1-перенос (31 клавиатурное событие), после
  чего клавиатурные и мышиные отчёты больше не собирались вовсе. Теперь
  `set_link_cycle` вызывается **до** инверсии с текущим (старым) циклом —
  no-op на первом лапе, корректно на всех последующих. J2 проходит 70
  клавиатурных событий без единого отказа.
- **`test_recovery_log_entries` красный на каждом запуске** (блокировал
  workspace-гейты) — `RecoveryLog` дописывал сырые bincode-записи,
  разделённые `\n`, но вывод bincode сплошь и рядом содержит `0x0A`
  (текущий Unix-ms `1791172498541` содержит его в 3-м байте), поэтому
  `get_pending_entries` рвал запись пополам, десериализация падала и
  *все* pending-записи молча исчезали (`left: 0, right: 1`). Записи теперь
  пишутся как `ENTRY:<lowercase-hex>\n` (`encode_hex`/`decode_hex` в
  `aios-persistence/src/recovery.rs`); старые сырые строки по-прежнему
  парсятся через существующий fallback, старые логи остаются читаемыми.
  Обходные пути из BUGS убраны — тест детерминированно зелёный.
- **Пробелы в USB HID usage-таблице** (`src/xhci.rs`): в
  `usage_to_scancode` добавлены Enter (`0x28`), Esc (`0x29`), Backspace
  (`0x2A`), Tab (`0x2B`) — USB-клавиатура может управлять оболочкой и GUI
  этими клавишами.

## v2.38.36 — честный Wi-Fi (детект карты, real по умолчанию) + keyboard FIFO (2026-10-04)

Wi-Fi-стек перестал притворяться: машина без 802.11-контроллера теперь
честно сообщает об этом, вместо того чтобы по умолчанию гонять симулированное
тест-радио; и два давних флака QEMU-смоуков (потерянные символы, клики «по
пути») получили настоящие фиксы в ядре, а не перезапуски.

### Добавлено
- **Детект Wi-Fi-карты + честный real-режим** (`src/wifi.rs`, `src/pci.rs`,
  `src/main.rs`): `wifi::init(&pci_devices)` перебирает PCI-перечисление в
  поисках сетевого контроллера класса `02`/подкласса `80` (`pci::is_wifi`)
  и запоминает `has_card`; строка загрузки печатает `[wifi] card: <bdf>` или
  `card: none`, окно Network в GUI показывает `wifi card: <bdf>` / `card:
  none` в строке Wi-Fi-статуса, а `net::has_nic` больше не считает
  Wi-Fi-слот проводным NIC (`nic: none (wifi uplink only)`, если это
  единственная карта). Радио по умолчанию теперь **real**:
  `[wifi] radio: real (test radio off, shell: wifi sim)`. Скан в real-режиме
  без карты честно отказывается (`[wifi] scan: no wifi card`, статус в GUI
  `no card`), а пустой результат показывает новую подсказку `no networks
  found` вместо молчания.
- **Тест-радио только командами шелла** (`src/tui.rs`, `src/gui.rs`):
  симулированное радио (3 AP, LAN `10.0.9.0/24`) включается только новыми
  командами TUI-шелла — `wifi sim` (`[wifi] test radio enabled (sim, 3
  APs)`), `wifi real` (`[wifi] test radio disabled`), `wifi` (статус).
  Вход в `gui` с `-SimRadio` в харнессе сначала выполняет `wifi sim`;
  смоуки B/C доказывают и строку sim, и то, что в real-режиме sim не
  включается (F).
- **Keyboard FIFO** (`src/interrupts.rs`, `src/ps2.rs`, `src/main.rs`):
  вектор 33 теперь пушит каждый сырой байт в кольцевой буфер на 256 слотов
  (`key_push`, атомары HEAD/TAIL; `ps2::feed_key` использует тот же FIFO),
  а idle-цикл выгружает его через `while let Some(sc) = key_pop()` до
  мышиных полос. Раньше единый слот `LAST_SCANCODE` затирался break-кодом,
  если main-loop гостя стоял 1–2 с (паузы QEMU TCG), теряя половину
  пачки — это была первопричина OPEN-флейка v2.38.35 о потерянном вводе
  (`gui` терял символы, набор в поля приходился короткими строками).
- **Клик устраняет backlog движения** (`src/main.rs`): на краю кнопки PS/2
  цикл дренажа теперь сначала сбрасывает весь накопленный
  `mouse_dx`/`mouse_dy` (до 64 шагов `drain_axis`), и только потом вызывается
  `on_mouse` — клик не может отработать по координате, до которой курсор ещё
  не доехал (тот же класс, что кламп backlog из v2.38.35, проявлялся как
  промахивающиеся клики Test/полей в смоуках).
- **Ground truth ввода в serial** (`src/tui.rs`, `src/gui.rs`): шелл
  эхоит каждую введённую команду `[serial] [shell] > <line>`, набор в поля
  Network логирует `[serial] [gui] type '<c>' focus=<n> ssid_len=<n>
  pass_len=<n>`, удаление — `[serial] [gui] backspace focus=<n> len=<n>`,
  так что потеря символов диагностируется посимвольно, а не постфактум по
  неверному `ssid len`.

### Исправлено
- **Тест-радио было включено по умолчанию** — при каждой загрузке молча
  работал симулированный Wi-Fi (`radio: test-radio (sim)`), поэтому
  `Scan`/`Connect` «работали» даже на железе без радио. Теперь default —
  real; sim нужно запрашивать командой `wifi sim`.
- **Потерянные символы / сорванный вход `gui` (OPEN-флейк v2.38.35)** —
  вылечен keyboard FIFO выше; `wifi sim`/`gui` и весь набор в поля Network
  теперь доходят байт-в-байт с первой попытки (харнесс `Type-Keys -Gui` /
  `Send-Bs -Gui` ждёт посимвольного подтверждения `[gui] type` /
  `[gui] backspace` перед следующим кликом, поэтому клик по полю больше не
  может обогнать клавиши «в полёте»).

### Верификация
- QEMU-смоуки на релизном ISO (монитор 45636): **A 7/7** (static-конфиг
  применён, доказательство CMOS после HMP `system_reset`), **B 14/14**,
  **C 14/14** (полная WPA2 + open-ассоциация на sim-радио, включённом
  `wifi sim`), **D pass** (клик по глобусу + тело окна, ограниченные PS/2
  строки), **E 13/13** (прогон Диспетчера задач), **F 11/11** (честный
  real-режим: `card: none`, отказ скана, подсказка `no networks found`, sim
  выключен), PANIC 0.
- Гейты: ядро `fmt`/`clippy -D warnings`/`build` — ноль; workspace
  `clippy`/`fmt` — ноль, `cargo test --workspace` зелёный, кроме
  задокументированного флейка `cow_live_update::test_recover_from_crash`
  (в изоляции проходит).

## v2.38.35 — фикс прыжка указателя (переполнение PS/2 + кламп backlog), окно «Диспетчер задач» (2026-10-02)

Укрепление указателя из хвоста раскатки v2.38.34: курсор мог
телепортироваться на сотни пикселей одним отчётом — как правило, прямо
на панель задач перед кликом, — а пакеты PS/2 с флагами переполнения
i8042 давали дельты со знаковым мусором. В оконный рабочий стол также
добавлен «Диспетчер задач» в духе Windows.

### Добавлено
- **Окно «Диспетчер задач» в GUI** (`src/gui.rs`): `WinKind::Tasks`,
  открывается иконкой `Tasks` на рабочем столе (пятая в левой колонке).
  Тело: полоса-шапка колонок `Task`/`Status`, по одной строке 16 px на
  каждое открытое окно в ранговом порядке панели задач (Welcome, System,
  Uptime, About, Network, Task Manager, затем ring-3 клиенты по id) со
  статусом `Running`/`Background`/`Minimized` и плитки `End Task`/
  `Switch To` над подвалом `N tasks`, отражающим текущий `sel <label>`.
  Клик по строке выбирает её (`[gui] tasks select <label>`, подсветка —
  плитка панели задач `BAR_ON`); `End Task` закрывает выбранное через
  `close_window` — введённый текст по-прежнему поднимает модальный
  диалог `Confirm` (`[gui] tasks end <label>`, затем обычный `[gui]
  close …`); `Switch To` (или `Enter`, пока Диспетчер задач в фокусе)
  фокусирует и поднимает окно (`[gui] tasks switch <label>`).
  Невозможные действия логируют `tasks end: no selection` /
  `tasks end: <label> gone` (аналогично для switch), так что устаревший
  выбор доказуем по serial, а не молчит. В `kind_rank`/`taskbar_slots`
  добавлен ранг Tasks (5, клиенты 6+id) — список, порядок панели задач
  и попадания по строкам остаются согласованными, а `spawn()` теперь
  логирует `[gui] open <label>` для каждого созданного окна (смоук E
  грепает `[gui] open Task Manager` как первую строку доказательства).

### Исправлено
- **Прыжок указателя на панель задач / телепортация курсора**
  (`src/ps2.rs`, `src/xhci.rs`, `src/main.rs`): две независимые причины.
  1. `ps2::decode_packet` принимал пакеты с битами переполнения X/Y
     i8042 (`b0 & 0xC0 != 0`) — контроллер уже отбросил это движение,
     поэтому перекрученные знаковые биты декодировались как реальный
     шаг в сотни пикселей, вместе с побочными эффектами seq/кнопок
     пакета. Такие пакеты теперь отбрасываются целиком — без bump
     `MOUSE_SEQ` и без публикации их nibble кнопки.
  2. Читатели «накопление-и-слив» отдавали весь аккумулятор
     неограниченным `swap(0)` только при *свежей* смене счётчика:
     остановка на полный repaint (клик выбора окна на панели задач
     пачкает все окна) копила крупный backlog, а следующий отчёт
     выдавал его одним прыжком. Оба драйвера теперь клампят одно
     применение до `MOUSE_MAX_STEP = 256` px на ось, а остаток
     парковают в аккумуляторе (`ps2::drain_axis`, clamp-closure в
     `xhci::take_mouse_delta`), и обе полосы в idle-цикле сливают
     **каждую** итерацию — carry-over остаток больше не ждёт нового
     отчёта, — а счётчик последовательности оставлен только как edge
     смены кнопки (`btn_changed = seq_changed && buttons != last`,
     что также не даёт отчёту только-с-дельтой снова взводить симптом
     потери кнопок v2.38.34).

### Верификация
- QEMU-смоуки на релизном ISO (порт монитора 45635): **A 7/7 ×2** —
  два подряд зелёных прогона (применённый статический конфиг, зелёный
  глобус, `internet ok`, доказательство CMOS после HMP
  `system_reset`); **B 10/10**; **C 12/12**; **D pass** — строка
  доказательства клика по глобусу + пиксельная проба тела окна, PS/2
  строки ограничены (`ps2 mouse … dx=116 dy=0`, чистые пары
  press/release); **E 12/12** — новый сценарий «Диспетчер задач»:
  иконка → `[gui] open Task Manager`, пиксели шапки/заголовка/подсветки
  строки, выбор строки 0 → `End Task` (Welcome закрывается) → повторный
  выбор строки 0 (`Uptime`) → `Switch To` (проба поднятого заголовка),
  счётчик `KERNEL PANIC` = 0.
- Гейты: ядро `fmt`/`clippy -D warnings`/`build` — ноль; workspace
  `clippy`/`fmt` — ноль, `cargo test --workspace` зелёный, кроме
  задокументированного флейка `cow_live_update::test_recover_from_crash`
  (в изоляции проходит).

## v2.38.34 — окно Network, тест-радио Wi-Fi (WPA2), драйверы NIC e1000/rtl8139 (2026-10-02)

Первый сетевой прирост для bare-metal ядра: в оконный GUI появилась панель
Network, ядро получило настоящие драйверы проводной сети (e1000 + rtl8139),
полный софт-стек Wi-Fi (станция + AP) с настоящей криптой WPA2-PSK поверх
явно помеченного тест-радио, а сетевая конфигурация персистится в CMOS.

### Добавлено
- **Окно Network в GUI** (`src/gui.rs`): `WinKind::Network`, открывается по
  иконке-глобусу (правый нижний угол таскбара) или иконке `Net` (четвёртая
  в левой колонке). Внутри: кнопки режимов `DHCP`/`Static`, пять полей
  адреса (`ip`/`mask`/`gw`/`dns1`/`dns2`, `WidgetAction::NetField(0..4)`),
  `Apply`/`Test` и Wi-Fi-группа — поля `ssid`/`pass` (`NetField(5/6)`) с
  кнопками `Scan`/`Connect`/`Disc`. Поле фокусируется кликом и печатается
  через net-key путь (`net_type`/`net_append`, `Tab` переключает фокус через
  `net_focus_next`); `Apply` разбирает все пять dotted-quad значений и
  передаёт их в `net::apply` (который сохраняет их в CMOS), отвечая `applied`
  или именем виновного поля (`bad ip`/`bad mask`/`bad gw`/`bad dns1`/`bad
  dns2`/`need ip`) в строке статуса окна; `Test` запускает `net::recheck()`
  (`check!`, `[serial] [net] manual check requested`). Доказательные строки:
  `[gui] tray globe click`, `[gui] widget Network/<label> click`.
- **Драйверы NIC** (`src/nic.rs`, `src/net.rs`): PCI-Ethernet e1000 и
  rtl8139 — link up/down, tx/rx-кольца, MAC-фильтрация и общий сверху
  DHCP-клиент + ARP/ICMP/DNS/`state machine` проверки интернета. `net::init`
  выбирает первый найденный NIC и пишет `[serial] [net] nic
  {e1000|rtl8139} mac=…`; если их нет — `nic: none (wifi uplink only)`,
  а ассоциация Wi-Fi становится аплинком (`uplink_mac`/`uplink_send`
  переключаются на MAC станции/`wifi::send_frame`).
- **Софт-стек Wi-Fi** (`src/wifi.rs`): полная станция + эмулируемый AP на
  **тест-радио** — явно помеченном как sim (`[serial] [wifi] real radio: no
  controller (using test radio)`, `[wifi] radio: test-radio (sim), 3 APs`).
  Три встроенных AP: `AIOS-Test` (открытый), `SecureNet` (WPA2-PSK, пароль
  `AIOS-Test`), `Neighbor` (открытый). Станция делает wildcard-сканирование
  (beacons + probe-ответы, до 8 результатов) и открытую/WPA2-ассоциацию с
  **настоящим 4-way handshake**: PBKDF2-SHA1 (4096 итераций) PMK, PRF-512
  PTK, обёртка GTK по RFC 3394 (AES key wrap), EAPOL M1–M4 с HMAC-SHA1 MIC
  и шифрование данных AES-CCM (CCMP) — проверяемое расшифровкой на обоих
  концах сим-эфира. AP-сторона заканчивает LAN на `10.0.9.0/24` и
  отвечает на DHCP (`ap dhcp offer/ack -> 10.0.9.15`), ARP, ICMP echo и
  DNS, поэтому `state internet` получается настоящими пробами. Логи:
  `scan start` / `scan done (N networks)`, `connect <ssid> (wpa2|open)`,
  `auth ok, associating`, `assoc ok, waiting handshake`, `handshake
  complete, assoc <ssid> rssi …dB (sim)`, `disconnect`.
- **Персистентность сетевых настроек в CMOS** (`src/net.rs`): `net::apply`
  вызывает `cmos_save()`, при загрузке настройки восстанавливаются через
  `cmos_load()` — `config defaults (no valid cmos)` против `config loaded
  from cmos`; смоук A2 доказывает переживание статической конфигурацией
  тёплого HMP `system_reset`.
- **Снапшот состояния Shift** (`src/ps2.rs`, `src/interrupts.rs`,
  `src/main.rs`): опрошенный путь PS/2 сохраняет `interrupts::SHIFTED`
  (значение `SHIFT_DOWN`) вместе с каждым поставленным в очередь make-кодом,
  а `scancode_to_char` читает этот снапшот — раньше вся комбинация
  shift+буква успевала быть прочитанной до того, как диспетчер увидел
  `SHIFT_DOWN`, и каждая заглавная печаталась строчной (поймано смоуком C:
  ssid `secu…` вместо `Secu…`, `wifi: no such network (ssid len 9)`).

### Исправлено
- **Panic приёмного адреса e1000** (`src/nic.rs`): копирование MAC в RA
  писало 4 байта в 2-байтовый срез (`(rah & 0xFFFF).to_le_bytes()`) —
  panic на первом же принятом кадре.
- **AES-128 decrypt + RFC 3394 key wrap** (`src/wifi.rs`): направление
  InvShiftRows и порядок раундовых операций в `aes128_dec`;
  `aes_key_wrap`/`unwrap` переписаны по RFC 3394 (вектор RFC проверяется
  в self-test при загрузке).
- **Двойные заголовки ICMP/DNS** (`src/net.rs`): `send_echo`/`send_dns`
  передавали в `start_frame` общую длину кадра вместо длины полезной
  нагрузки — каждый пробный пакет получал удвоенный заголовок +20 байт.
- **Сдвиг разбора IE на beacon** (`src/wifi.rs`): `sta_rx_scan` начинал
  разбор IE со смещения 38, а `fill_ap_body` пишет IE с 36 — все
  beacon/probe-ответы отбрасывались (`scan done (0 networks)`).
- **Фильтрация wildcard-проб** (`src/wifi.rs`): probe request с пустым
  SSID отклонялся по длине SSID AP, поэтому на сканирование никто не
  отвечал.
- **Смещение IE в association request** (`src/wifi.rs`): `ap_rx_assoc`
  разбирал SSID IE со смещения 32 (посередине IE — фиксированные параметры
  assoc заканчиваются на 28), `parse_ssid_ie` возвращал `None`, и AP молча
  никогда не отвечал на ассоциацию (`connect timeout` и для открытой, и для
  WPA2-сети).
- **Переполнение буфера PRF-512** (`src/wifi.rs`): `prf512` писал 4×20
  байт в 64-байтовый буфер PTK — `KERNEL PANIC: range end index 80 out of
  range for slice of length 64` в момент обработки M1; теперь последний
  блок обрезается до оставшихся 4 байт (стандартная обрезка PRF-512).
- **DHCP-сервер принимал только те типы сообщений, которые сам шлёт**
  (`src/wifi.rs`): `ap_lan_dhcp` проверял OFFER(2)/ACK(5), тогда как
  станции шлют DISCOVER(1)/REQUEST(3) — каждый запрос молча отбрасывался и
  Wi-Fi не получал аренды; теперь DISCOVER→OFFER, REQUEST→ACK.

### Верификация
- QEMU-смоуки на релизном ISO (порт монитора 45635): **A 7/7** — применение
  статической конфигурации, зелёный глобус, `internet ok`, и после HMP
  `system_reset`: `config loaded from cmos` + доказательная строка `static
  ip`; **B 10/10** — `nic rtl8139`, `dhcp bound`, `state internet`,
  ручная перепроверка, `scan done (3 networks)`, клики Test/Scan;
  **C 12/12** — `nic: none (wifi uplink only)`, WPA2-подключение → 4-way
  handshake → `bound ip=10.0.9.15` → `internet ok` → `state internet`,
  отключение, подключение к открытой сети → `state internet`,
  scan start/done.
- Гейты: ядро `fmt`/`clippy -D warnings`/`build` — ноль; workspace
  `clippy`/`fmt` — ноль, `cargo test --workspace` — 94 сьютов, exit 0.

## v2.38.33 — гейт runaway-курсора, агрегированные логи мыши, слияние фрагментов кучи (2026-10-01)

Закрыт отчёт с реального ноутбука (загрузка с флешки, режим GUI, тачпад
PS/2 и USB-мышь подключены одновременно): курсор уезжает в левый нижний
угол, пока кнопка `ring3 client` в таскбаре мигает над ним; шторм
serial/логов/рендера на каждый мышиный пакет; и отложенная
`KERNEL PANIC: memory allocation of N bytes failed` (см. BUGS v2.38.33).

### Добавлено
- **Runaway-гейт** (`src/gui.rs`, `src/tui.rs`): `input_allowed(dx, dy)` —
  вызывается idle-loop'ом *до* любого логирования и рендеринга. 60 пакетов
  подряд, толкающих уже прижатый к краю курсор дальше в тот же край,
  подавляют ввод указателя — `[gui] pointer runaway: input suppressed (60
  packets pushing into the edge)`; вернуть его в строй может только пакет
  движения прочь от края — `[gui] pointer runaway released`. Пока ввод
  подавлен, кнопочные пакеты поглощаются целиком — фантомный поток не может
  кликнуть таскбар; `leave()` сбрасывает `PIN_STREAK`/`PIN_LOCK`.
- **Агрегированные логи движения** (`src/main.rs`): структура `MoveLog` со
  статиками `USB_MOVE`/`PS2_MOVE` сворачивает движения максимум в одну
  serial-строку на бандл в секунду — `[serial] usb mouse +N pkts dx=… dy=…`,
  `[serial] ps2 mouse id=0x00 +N pkts dx=… dy=…`. Смена кнопок сохраняет
  прежний поотчётный формат; пакеты с нулевыми дельтами в агрегаты не
  попадают.
- **Self-test фрагментации кучи** (`src/heap.rs`): `heap::fragmentation_selftest()`
  запускается сразу за `test_heap` — вырезает 24 × 96 KiB блока,
  освобождает их в порядке аллокации (тот узор, что раньше оставлял
  соседние, но не сросшиеся фрагменты), затем добывает 1.5 MiB целиком через
  `try_reserve_exact` (при регрессии — без паники) и пишет
  `[serial] heap: fragmentation self-test ok` (грепается смоуком) или
  `FAILED`.

### Исправлено
- **Однонаправленное слияние freelist → OOM на долгих сессиях**
  (`src/heap.rs`): список свободных хранится в адресном порядке — `dealloc`
  вставляет по порядку и сливается с *обеими* соседями при смежности (раньше
  только с головой списка), `alloc` оставляет остаток сплита на исходном
  адресе, чтобы порядок выживал. `HEAP_SIZE` 2 → 4 MiB; GUI backbuffer на
  `HEAP_START + 4 MiB` стоит впритык без пересечения страниц. Чинит
  зависящую от времени панику `memory allocation of N bytes failed` на
  реальном железе.
- **Стоимость обработки одного пакета**: застрявший/фантомный поток указателя
  больше не платит serial-строку (busy-wait UART без читателя на железе),
  строку TUI-лога и полный перерис GUI *на каждый пакет* — гейт подавляет
  ввод после 60 пакетов «в упор к краю», а обычное движение стоит одну
  serial-строку в секунду на бандл.

### Проверка
- Отдельный QEMU-прогон гейта (monitor-порт 45634): курсор прижат к левому
  краю + 70 пиксельных пакетов влево → ровно `pointer runaway: input
  suppressed (60 packets pushing into the edge)`, затем один пакет вправо →
  `pointer runaway released`; PANIC 0, `fragmentation self-test ok`.
- Полный GUI-смоук: 12/12 строк `[gui]` по порядку, 9/9 пиксельных проб,
  6/6 кадров, чистые агрегаты (без строк с нулевыми дельтами), PANIC 0;
  serial 142 067 байт.
- Гейты: ядро `fmt`/`build`/`clippy` без предупреждений; workspace
  `clippy`/`fmt` — 0, `cargo test --workspace` — 94 сьюита, exit 0.

## v2.38.32 — слой виджетов: кнопки (2026-10-01)

Первый инкремент пункта дорожной карты *«Набор виджетов»*: в демо-GUI
появился настоящий слой виджетов — декларативная таблица кнопок на окно с
подсветкой при наведении и маршрутизацией кликов, — а окно Welcome стало его
первым хостом с четырьмя рабочими кнопками.

### Добавлено
- **Типы виджетов** (`src/gui.rs`): `Widget::Button { x, y, w, h, label,
  action }` с координатами относительно окна (плитки следуют за хостом при
  move/resize/maximize) и `WidgetAction::{Open(WinKind), CloseHost}`;
  `widgets_for(kind)` отдаёт таблицу конкретного вида — `WELCOME_WIDGETS`
  (System и Uptime в первом ряду, About и Close во втором) — и пустой срез
  всем остальным, включая клиентов ring-3.
- **Отрисовка**: `draw_window` завершается вызовом `draw_widgets` — плитки
  `BTN_BG` с центрированной подписью, обрезаемой по правому краю плитки,
  поднимаются до `BAR_ON`, пока курсор наведён на них. Наведение хранится в
  `WIDGET_HOVER: Option<(WinKind, usize)>`, пересчитывается на каждом
  движении курсора через `update_widget_hover` (сверху вниз по стеку: окно,
  перекрывающее точку, либо отдаёт виджет своего тела, либо ничего —
  сквозного «проваливания» нет, то же правило, что у `dispatch_click`),
  замораживается при активной модалке и очищается в `leave()`; смена
  наведения делает dirty только окна-хосты.
- **Маршрутизация кликов**: `dispatch_click` проверяет плитки виджетов в
  теле окна раньше любых событий ring-3 клиента и пишет линию
  доказательства `[gui] widget <host>/<label> click`. `Open` выполняется
  через `open_or_focus` **без** предварительного фокуса хоста — иначе хост
  поднялся бы над только что переоткрытым окном и зеркально исказил его
  восстановленный v2.38.31 z-ранг (см. `place_window`); `CloseHost` идёт
  через `close_window`, поэтому введённый текст по-прежнему поднимает
  модальный диалог v2.38.30 (четвёртый путь закрытия наряду с Esc/X/F4).
- Строка-подсказка Welcome теперь упоминает кнопки («mouse: buttons open
  windows, drag title to move»).

### Примечания
- Проверено в QEMU (UEFI/OVMF, порт 45632, 6 скриншотов): пиксель под
  наведённой кнопкой System в (530,406) = `BAR_ON (42,74,146)`, а соседняя
  неактивная Uptime в (700,414) = `BTN_BG (40,48,80)`; четыре клика логируются
  по порядку — `widget .../System click`, `.../Uptime click` (с
  перекрёстным доказательством z-восстановления `reopen Uptime at z 1` и
  заголовком, перекрывающим Welcome, на кадре f4), `.../About click`,
  `.../Close click` — и плитка Close открывает модалку
  (`modal open Welcome to AIOS GUI`, f5) благодаря введённому тексту; Enter
  подтверждает её (`close Welcome to AIOS GUI (z 1)` +
  `modal close ... confirmed`, на f6 остаётся только окно клиента).
  Харнесс дополнительно пиксельно проверяет вход в GUI и при неудаче
  повторяет команду `gui` — в одном прогоне был потерян скан-код `i` и
  запуск незаметно остался в TUI. PANIC=0.

## v2.38.31 — восстановление z-порядка закрытых окон (2026-10-01)

Пятый пункт дорожной карты оконного менеджера: закрытое окно теперь
помнит, где оно стояло в стеке, и повторное открытие (иконка на рабочем
столе, таскбар, `SYS_GUI` present) возвращает его на этот z-ранг наверх —
застекованность, которую собрал пользователь, переживает цикл
закрыть/открыть: окно из середины возвращается *между* соседями, а не
поверх них.

### Добавлено
- **Память z-рангов** (`src/gui.rs`): `close_window_raw` вычисляет логический
  ранг закрываемого окна (0 = низ, считается по открытым окнам ниже его
  слота, поэтому дыры от прошлых закрытий не смещают результат), хранит его
  в новой таблице `CLOSED_Z: [Option<(WinKind, u8)>; MAX_WINS]` (по одной
  записи на вид, повторное закрытие перезаписывает) и дополняет линию
  доказательства до `[gui] close <label> (z <rank>)` — суффикс обратно
  совместим, старые greps продолжают матчиться. `leave()` очищает таблицу
  вместе с остальным состоянием сессии.
- **Восстановление ранга при открытии**: оба пути открытия — `spawn`
  (встроенные) и `spawn_client` (окна ring-3, включая пересоздание из
  `present_client`) — теперь ставят окно через новую `place_window`: она
  берёт запомненный ранг (первое открытие памяти не имеет и окно уходит
  наверх — ровно как раньше), вставляет окно туда и попутно уплотняет
  массив слотов, так что дыры от закрытий исчезают, а порядок слотов
  остаётся плотной последовательностью снизу вверх. Успешное
  восстановление логирует `[gui] reopen <label> at z <rank>`.
  В `spawn_client` добавлен также модальный гейт v2.38.30 — закрыта последняя
  дыра фокус-стила (ring-3 клиент, presentующий во время диалога, раньше
  создавался сфокусированным под диалогом).

### Примечания
- Проверено в QEMU (UEFI/OVMF, порт 45631): `f1` фиксирует исходный стек
  `[Welcome, Uptime, client]` (client в фокусе после `raise_clients`); клик
  мышью по `X` **Uptime** в (838,343) закрывает окно **без предварительного
  фокуса** (`[gui] close Uptime (z 1)` — кнопка `X` обходит подъём фокуса,
  именно этот путь раньше терял ранг); клик по иконке Uptime на рабочем
  столе (62,136) открывает окно заново (`[gui] reopen Uptime at z 1`).
  Восстановленный ранг доказан дважды: пиксельно — окно client по-прежнему
  перекрывает полосу заголовка Uptime в (640,340) на кадре f3 (при
  открытии «наверх» там был бы TITLE_ON Uptime), и по serial — три нажатия
  `f9` обходят z-порядок как `focus client 0` → `focus Welcome to AIOS GUI`
  → `focus Uptime`; старый порядок (reopen наверх) дал бы `Welcome` →
  `client` → `Uptime`. Скриншоты: f1 исходный стол, f2 Uptime закрыт
  (десктоп в (840,400)), f3 восстановлен на (546,334) с возвратом кнопки на
  таскбаре, f4 после обхода фокуса (Uptime в фокусе сверху, текст заголовка
  `Uptime` в (640,340)). `KERNEL PANIC` — ноль.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace, ноль предупреждений), `cargo test --workspace` зелёный
  (94 сьюита, 1465 тестов).

## v2.38.30 — модальный диалог подтверждения + защита от фокус-стила (2026-09-30)

Четвёртый пункт дорожной карты оконного менеджера: модальные диалоги с
защитой от фокус-стила. Закрытие окна, в котором ещё лежит набранный текст,
теперь поднимает центрированный диалог подтверждения вместо молчаливого
уничтожения текста, а пока диалог открыт — весь оконный менеджер закрыт для
ввода: ни клавиша, ни клик, ни смена фокуса, ни создание окна не пройдут,
пока пользователь не разрешит диалог.

### Добавлено
- **Модальный диалог подтверждения** (`src/gui.rs`): в `close_window`
  добавлен гейт — окно с `note_len > 0`, достигнутое любым из трёх путей
  закрытия (Esc, кнопка `X`, `F4`), логирует
  `[gui] modal open <label>` вместо очистки слота. Диалог — оверлей фиксированного
  размера 464×140 по центру стола, рисуется поверх окон и таскбара (и
  перерисовывается при любом частичном повреждении, пересекающем его
  прямоугольник, — живое обновление телеметрии не может его стереть). На нём
  `Close <label>?`, подсказка `Typed text will be lost.`,
  `Enter = close, Esc = cancel` и пара кнопок `OK` / `Cancel` по центру,
  чьи пластины в точности совпадают с хит-прямоугольниками в `modal_click`.
  Разрешение логирует `[gui] modal close <label> confirmed|canceled`; путь
  подтверждения сносит окно через `close_window_raw`, чтобы гейт заметки не
  мог открыть диалог, который он же разрешает. `leave()` сбрасывает состояние.
- **Защита от фокус-стила**: пока `MODAL = Some`, `handle_scancode`
  направляет каждый make-код в `modal_key` (Enter подтверждает, Esc
  отменяет, всё остальное потребляется и логируется как
  `[gui] modal blocks scancode 0xNN`), нажатия мыши идут в `modal_click`
  (работают только две пластины; всё остальное логируется как
  `[gui] modal blocks click (x,y)`), а `focus_window` / `spawn` /
  `cycle_focus` отказывают наотрез — страховка за входными гейтами, чтобы
  ни ring-3 клиент, ни встроенное окно не могли украсть фокус, пока диалог
  модален. Курсор при этом продолжает двигаться (до кнопок нужно добраться),
  а активный перетаскивание за заголовок сбрасывается при открытии.
- **Исправление потери мышиных дельт при бёрсте** (`src/ps2.rs`,
  `src/xhci.rs`, `src/main.rs`): оба входных банда публиковали *последний*
  отчёт в обычные атомики, а idle-loop читал их один раз на изменение
  счётчика — когда между двумя опросами прилетало несколько пакетов
  (контроллер PS/2 разбивает движение больше одного пакета), ранние куски
  перезаписывались до того, как их кто-то прочитал. Найдено первым прогоном
  смоука v2.38.30: задуманный `mouse_move -136 -84` сажал клик в (631,400)
  вместо (504,316) — ровно на один 127-пиксельный кусок меньше по X и без
  дельты по Y. Продюсеры теперь делают `fetch_add` в аккумуляторы, а опрос
  сливает их через `swap(0)` (`ps2::mouse_dx/mouse_dy`,
  `xhci::take_mouse_delta`); атомики «последнего отчёта» xHCI не тронуты —
  они нужны вкладке диагностики HID.

### Заметки
- Проверено в QEMU (UEFI/OVMF, порт 45630) полным жизненным циклом
  диалога: `f9` фокусирует Welcome, `h`/`i` заполняют заметку, `Esc`
  открывает диалог (`[gui] modal open Welcome to AIOS GUI`), `f9`
  блокируется (`[gui] modal blocks scancode 0x43`), и клик по *заголовку
  клиента* в (600,280) — другое окно, чем сфокусированный Welcome, то есть
  без диалога он бы украл фокус, — тоже блокируется
  (`[gui] modal blocks click (600,280)`). Затем мышь жмёт пластину
  `Cancel` (`[gui] modal close … canceled`), диалог открывается повторно по
  `Esc`, `Enter` подтверждает (`[gui] close Welcome to AIOS GUI`,
  `[gui] modal close … confirmed`). Точное попадание в (600,280) заодно
  доказывает фикс бёрста — это кумулятивный результат дельт (−136,−84) и
  (96,−36), каждая из которых раньше теряла кусок. Screendump: f1 —
  исходный стол, f2/f3 — диалог поднят (его TITLE_ON-полоса над столом,
  заголовок Welcome всё ещё TITLE_ON после заблокированных попыток), f4 —
  диалог снят после мышиного Cancel с фокусом, оставшимся на Welcome, f5 —
  Welcome закрыт. Ноль `KERNEL PANIC`, 6 циклов resumed, serial 110 109 байт.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` весь зелёный (94 сьюита).

## v2.38.29 — горячие клавиши GUI: F2/F4/F5/F9 управление окнами (2026-09-30)

Третий пункт дорожной карты оконного менеджера: операции с окнами теперь
доступны с клавиатуры. Четыре хоткея на обычных функциональных клавишах
делают то же, что кнопки заголовка и таскбар — максимизация/восстановление,
закрытие, сворачивание и цикл фокуса, — то есть у каждой операции есть и
мышь, и клавиатура. F-клавиши — одиночные make-коды (`idle_loop` уже
отбрасывает break-коды гейтом `sc & 0x80` и не-расширенные байты фильтром
E0/E1), поэтому это единственное семейство клавиш, которому не нужно
отслеживать модификаторы и которое не может конфликтовать с набором текста.

### Добавлено
- **Хоткеи** (`src/gui.rs`, `handle_scancode`) — четыре новых ветки рядом с
  Esc/Tab/Backspace: **F2** (`0x3C`) максимизировать/восстановить
  сфокусированное окно (`toggle_maximize`), **F4** (`0x3E`) закрыть его
  (`close_window` — тот же путь, что у Esc и кнопки `X`), **F5** (`0x3F`)
  свернуть (`minimize_window`), **F9** (`0x43`) цикл фокуса (`cycle_focus`,
  двойник Tab). Все возвращают `true` (потреблено), поэтому ничего не
  утекает ни в поле набранного текста, ни в serial-фоллбэк `[key]`; хоткей
  без сфокусированного окна — no-op.
- **`focused_kind()`** — вид сфокусированного окна, клавиатурный аналог
  мышиного диспетчера кнопок заголовка.
- **`[gui] close <label>`** — `close_window` теперь логирует, какое окно
  закрыл (раньше это был единственный «молчаливый» переход; Esc и кнопка `X`
  идут через него).
- **`[gui] focus <label>`** — `cycle_focus` логирует окно, на которое перевёл
  фокус. Метка снимается **до** `focus_window`, потому что `bring_to_front`
  вынимает окно из исходного слота (первый прогон смоука логировал соседа,
  заехавшего в освободившийся слот, — поймано и исправлено до релиза).

### Заметки
- Проверено в QEMU (UEFI/OVMF, порт 45629): три нажатия `sendkey f9` дают
  `[gui] focus Welcome to AIOS GUI` → `[gui] focus Uptime` →
  `[gui] focus client 0` (фокус заканчивается на клиенте — следующий хоткей
  готов); `f2` → `[gui] maximize client 0 -> 1280x782`, `f2` →
  `[gui] restore client 0 -> 96x82`, `f5` → `[gui] minimize client 0`;
  клик по стабильной кнопке таскбара восстанавливает (`[gui] restore
  client 0 -> 96x82`), а `f4` → `[gui] close client 0`, после чего
  следующий PRESENT демо-задачи пересоздаёт окно (кадр f4: однородное тело
  96×64 в каскадном слоте (648,334), заголовок в фокусе). Screendump: f1 —
  сфокусированный клиент, f2 — максимизированная заливка стола, f3 — клиента
  нет на столе. Ноль `KERNEL PANIC`, 6 циклов resumed, serial 104 025 байт.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` весь зелёный.

## v2.38.28 — minimize/maximize: полный набор кнопок заголовка + стабильный таскбар (2026-09-30)

Второй пункт дорожной карты оконного менеджера: у каждого окна теперь классический
трёхкнопочный кластер в заголовке (minimize, maximize/restore, close) и состояние
окна под него. Свернутые окна уходят с рабочего стола (и из путей ввода), пока
клик по кнопке таскбара/иконке не вернёт их обратно; максимизация разворачивает
окно на весь рабочий стол минус таскбар и второй нажатием возвращает сохранённую
геометрию. Сам таскбар стал стабильным: кнопки раскладываются по рангу вида окна,
а не по z-order — при смене фокуса они больше не прыгают.

### Добавлено
- **Кнопки заголовка** (`src/gui.rs`) — `TitleBtn { Minimize, Maximize, Close }`
  + `title_btn()` декодируют кластер, якоренный справа (`TITLE_BTNS = 48`:
  minimize `[w-48,w-32)`, maximize `[w-32,w-16)`, close `[w-16,w)`);
  `hit_title` останавливается перед кластером, `dispatch_click` обрабатывает
  нажатие по заголовку первым (кнопка закрытия по-прежнему выигрывает у правого
  верхнего угла resize-зоны). `draw_window` рисует глифы minimize/maximize/close
  и обрезает текст заголовка по `TITLE_BTNS + 2`.
- **Состояние окна** — в `Window` добавлены флаги `minimized`/`maximized` и
  `restore: Option<(x,y,w,h)>`. `render` пропускает свёрнутые окна,
  `hit_*`/`hit_resize`/`dispatch_click` их игнорируют (свёрнутое окно не может
  «съесть» клик), а `cycle_focus` (Tab) переключает только видимые окна.
- **`minimize_window`** — прячет окно, отменяет drag того же kind и (если окно
  было в фокусе) переводит фокус на самое верхнее видимое; логирует
  `[gui] minimize <label>`.
- **`toggle_maximize`** — сохраняет текущую геометрию, разворачивает на
  `0,0,fb_w,fb_h-TASKBAR_H` и восстанавливает её вторым нажатием; логирует
  `[gui] maximize|restore <label> -> WxH`.
- **Восстановление по фокусу** — `focus_window` разминимизирует окно и
  логирует `[gui] restore <label> -> WxH`; кнопки таскбара и иконки рабочего
  стола идут через него — путь восстановления один.
- **Стабильная раскладка таскбара** — `taskbar_slots()` упорядочивает кнопки по
  `kind_rank` (Welcome < System < Clock < About < клиенты по id), а не по
  массиву z-order; `hit_taskbar` и `draw_taskbar` идут в одном порядке.
  Раньше перефокусировка могла подвинуть кнопку прямо под курсор ( первый прогон
  смоука: клик восстановления попал в кнопку Welcome, клиент остался свёрнутым,
  а артефактом появился лишний `resize Welcome`).
- **Кнопка свёрнутого окна в таскбаре** — рисуется тусклым `BAR_MIN`; у
  сфокусированной остаётся `BAR_ON`.

### Заметки
- Проверено в QEMU (UEFI/OVMF, порт 45628): maximize
  (`[gui] maximize client 0 -> 1280x782`) → restore → minimize → восстановление
  по таскбару (`[gui] restore client 0 -> 96x82`, второй лог) → клик по телу
  `[gui] client 0 click (56, 16)` + `ui click` → `client 0 key 'k'` + `ui key`,
  ноль `KERNEL PANIC`, 7 циклов resumed, serial 117 239 байт. Screendump:
  f1 — сфокусированный клиент в (592,266) 96×82, f2 — максимизированное
  однородное тело на весь рабочий стол, f3 — клиента нет на столе, его кнопка
  в таскбаре приглушена, f4 — восстановленное окно с перекрашенным по клавише
  телом и `TITLE_ON`.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` весь зелёный.

## v2.38.27 — изменение размера окон: перетаскивание за край/угол (2026-09-30)

Первый пункт дорожной карты оконного менеджера: любое окно (встроенное или
ring-3 клиента) теперь можно жёстко изменить вживую, перетаскивая за край или
угол. Зона попадания — полоса 5 px вдоль внешней границы; она проверяется после
кнопки закрытия и до заголовка/тела, поэтому существующая семантика
перемещения/закрытия/кликов не тронута. Ring-3 клиент сохраняет родное
разрешение своего буфера — композитор масштабирует его nearest-neighbour под
новый размер тела — и события после ресайза продолжают поступать.

### Добавлено
- **Drag-ресайз** (`src/gui.rs`) — `hit_resize` возвращает маску
  `EDGE_L/R/T/B` для нажатий в 5 px (`RESIZE_BORDER`) от краёв окна (угловой
  нажатие комбинирует горизонтальный + вертикальный биты; кнопка закрытия
  выигрывает у верхнего правого угла). `Drag::Resize` снимает геометрию нажатия
  (`x0/y0/w0/h0/wx0/wy0`), а `on_mouse` пересчитывает ширину/высоту от дельты
  курсора на каждом отчёте, с зажимом к `RESIZE_MIN_W = 96` (самое узкое
  стандартное окно — 96-пиксельный клиент) и `RESIZE_MIN_H = TITLE_H + 64`
  (8 строк глифов — текст ядерных окон по вертикали никогда не обрезается),
  при этом левый/верхний якорят противоположный угол, а правый/нижний
  ограничены размером фреймбуфера минус таскбар. Старый путь `Move`
  сохранён внутри того же enum `Drag`.
- **Drag ключируется по `WinKind`** — `DRAG` сменился с `Option<usize>` на
  `Option<(WinKind, Drag)>`: `focus_window` выполняется при старте drag и может
  сдвинуть слоты окон через `bring_to_front`, из-за чего drag по индексу
  указывал бы на чужое окно (латентный баг и старого пути `Move`).
  `close_window` тоже отменяет drag по kind.
- **Масштабируемая композиция клиентов** (`src/framebuffer.rs`) — новая
  `Framebuffer::blit_scaled`: nearest-neighbour масштаб-блит сырых пикселей с
  теми же договорённостями формата/питчей/клиппинга, что и `blit_at` (питчи
  обеих поверхностей, клиппинг с двух сторон, bpp-guard). `draw_client`
  оставляет `blit_at` для точного размера тела и переходит на `blit_scaled`,
  как только окно отресайзили — буфер клиента 96×64 заполняет любой размер
  окна без участия приложения.
- **Ресайз-безопасный клиппинг текста** — `draw_window` теперь обрезает текст
  заголовка/тела по собственному правому краю окна (`win.x + win.w`, раньше —
  край экрана минус 16), текст следует за окном при уменьшении.
- **Строка доказательства в serial** — отпускание resize-drag логирует
  `[gui] resize <окно> -> WxH` (`log_resize`, адресация по `WinKind`).

### Заметки
- Проверено в QEMU (UEFI/OVMF, порт 45618): drag по правому краю клиентского
  окна даёт `[gui] resize client 0 -> 296x82` (ширина 96 → 296, высота
  сохранена); следующий клик по телу попадает в отресайзенную поверхность —
  `[gui] client 0 click (195, 36)` + `[sysc] pid 5 write 8: ui click` — и
  набранная клавиша всё ещё доходит до клиента (`[gui] client 0 key 'k'` +
  запись `ui key`). Screendump: тело f1 — родные 96×64 в (592, 284), f2/f3 —
  однородное 296×64 масштабированное тело (nearest-neighbour сохраняет
  сплошную заливку), f3 = `GUI_KEY_COLOR + 4` шага (XRGB, верхний байт
  отбрасывается, арифметика по mod 2^24). Пять тепловых циклов
  CRITICAL/resumed, ноль `KERNEL PANIC`, тики до 492 с.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` весь зелёный.

## v2.38.26 — события ввода для ring-3 клиентов: доставка key/click через `SYS_GUI` GET_EVENT (2026-09-30)

v2.38.25 дал ring-3 задачам собственные окна; v2.38.26 замыкает контур и
делает эти окна интерактивными. Ядро теперь направляет печатные символы
клавиатуры и клики по телу сфокусированного клиентского окна в слот событий
конкретного клиента, а демо-задача D опрашивает его, реагирует перекраской
поверхности (клик по телу → зелёный, клавиша → красный) и отражает событие
обратно через `SYS_WRITE` — ввод теперь проходит от драйвера
мыши/клавиатуры до пользовательской логики.

### Добавлено
- **`SYS_GUI` GET_EVENT** (`src/gui.rs`, `client_syscall` перестроен в
  явный диспетчер по `rdi`: `0` CREATE, `1` PRESENT, `2` GET_EVENT, всё
  остальное — `u64::MAX`) — забирает единственное ожидающее событие окна
  вызывающей задачи и возвращает его пакетным словом: `EV_NONE = 0` (покой),
  `EV_KEY = 1 | ascii << 8`, `EV_CLICK = 2 | rel_x << 8 | rel_y << 24`
  (координаты относительно тела). Семантика keep-first: второе событие,
  пришедшее до опроса первого, отбрасывается; неизвестный pid → `u64::MAX`.
- **Инъекция ввода** (`src/gui.rs`) — `handle_scancode` теперь отдаёт
  печатные символы сфокусированному клиенту (`post_client_event(id, ev_key(c))`)
  вместо ядерного поля набранного текста, а `dispatch_click` публикует
  `ev_click(x - win.x, y - win.y - TITLE_H)` для тел `WinKind::Client` ДО
  перестановки z-порядка (события адресуются по id клиента, поэтому сдвиг
  слотов в `bring_to_front` их не «осиротит»).
- **Передача фокуса** — `raise_clients()` (при входе в GUI) теперь фокусирует
  самое верхнее клиентское окно, чтобы ввод сразу попадал в приложение, когда
  рабочий стол забирает экран.
- **Реакция демо** (`src/user.rs`) — новые сырые asm-опкоды (`test rax,rax`,
  `mov ecx,eax`, `and ecx,0xFF`, `cmp ecx,imm8`, прямые `jz`/`je`/`jmp` с
  `patch_rel8`-фиксапами). Программа D раз в цикл опрашивает GET_EVENT:
  событие клавиши ставит `GUI_KEY_COLOR` (красноватый) и пишет `ui key`,
  клик ставит `GUI_CLICK_COLOR` (зеленоватый) и пишет `ui click`, каждое
  эхо уходит в serial-лог через `SYS_WRITE`; без событий заливка продолжает
  ротироваться.

### Заметки
- Проверено в QEMU (UEFI/OVMF, порт 45617): в serial видно
  `[gui] client 0 click (48, 36)` с последующим
  `[sysc] pid 5 write 8: ui click` и `[gui] client 0 key 'r'` с последующей
  записью `ui key`; цветовая математика screendump подтверждает цепочку
  end-to-end: пиксели тела — XRGB (верхний байт отбрасывается), f1 =
  `0x305820 + 226` шагов базы (до ввода), f2 = `GUI_CLICK_COLOR + 5` шагов,
  f3 = `GUI_KEY_COLOR + 5` шагов; ноль `KERNEL PANIC`, тики до 473 с.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` весь зелёный.

## v2.38.25 — Окна от ring-3: сискалл `SYS_GUI` + оконный сервер ядра (2026-09-30)

v2.38.24 научил плавно рисовать окна, принадлежащие ядру. v2.38.25 открывает
оконную систему для user space: четвёртая ring-3 демо-задача регистрирует
собственное окно через новый сискалл и передаёт свой пиксельный буфер в
композицию — доказательство, что ядро умеет хранить поверхности приложений,
а не только собственный интерфейс.

### Добавлено
- **Сискалл `SYS_GUI`** (`src/syscalls.rs`, id 6) — `rdi = 0` это CREATE с
  `rsi` на 16-байтовую `CreateReq { w, h, buf, title }` (виртуальные адреса
  пользователя); возвращает id клиента либо `u64::MAX`. Любой другой `rdi` —
  PRESENT: 1, если окно клиента помечено повреждённым на следующий кадр, иначе
  `u64::MAX`.
- **Оконный сервер ядра** (`src/gui.rs`) — реестр `CLIENTS`
  (`MAX_CLIENTS = 4`) хранит pid, указатель на буфер, размер и скопированный
  заголовок (`CLIENT_TITLE_CAP = 24`). Окна `WinKind::Client(id)`
  композитят плотный буфер клиента через новый `Framebuffer::blit_at`
  (с учётом pitch, с клампами на обеих сторонах), заголовок берётся из
  реестра через `win_live_title`. PRESENT пересоздаёт окно, если его закрыли,
  поэтому живой клиент всегда возвращает себе поверхность. Каждый
  пользовательский указатель проходит валидацию через `memory::translate`
  (структура запроса, диапазон буфера, заголовок побайтово); размеры ограничены
  8..=512 px и 512×512×4 байтами.
- **Четвёртая ring-3 задача** (`src/user.rs`, pid 4, слот 5; `MAX_TASKS`/
  `MAX_PID` 5 → 6) — программа D заливает буфер 96×64 одним цветом с ротацией
  `0x00112a44` за круг и в цикле вызывает PRESENT + `SYS_SLEEP(6)`; CREATE —
  один раз после boot-слипа. Нулевой heap, нулевые строки — сырой asm-цикл
  рисования через `int 0x80`.
- **`Framebuffer::blit_at`** (`src/framebuffer.rs`) — построчный
  `copy_nonoverlapping` из `(sx, sy)` исходной поверхности в `(dx, dy)` с
  учётом pitch каждой поверхности и явными клампами границ.

### Исправлено
- **Клиентское окно скрывалось под встроенными** — клиентские окна
  регистрируются, пока экран ещё у консоли, поэтому Welcome/System/Clock,
  открытые в `enter()`, оказывались поверх них (видны оставались только 16
  верхних строк тела). Теперь `enter()` поднимает все зарегистрированные
  клиентские окна на вершину z-порядка через `raise_clients()` перед первым
  рендером.

### Заметки
- Проверено в QEMU (UEFI/OVMF, `sendkey 6` → Shell, `g u i ret` → `gui`):
  `[serial] [gui] ring3 pid 5 registered client window 0 (96x64)`; тело
  клиента ровно в (592,284)–(687,347) = 96×64 = 6144 пикселя одного цвета,
  который меняется между screendump'ами (ротация заливки); два кадра через 1 с
  отличаются только внутри бокса клиента и бокса телеметрии (bbox
  (592,284)–(725,389)); ноль `KERNEL PANIC`, IPC ping-pong и спящая задача
  pid 3 продолжают работать, тики до 499 с.
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` весь зелёный.

## v2.38.24 — Плавный GUI: RAM-бэкбуфер + dirty-rect блit на 60 FPS (2026-09-29)

Рендер v2.38.23 уже убрал фликер всего экрана, но панель по-прежнему
рисовалась сразу в VRAM несколькими проходами за кадр (рабочий стол, иконки,
таскбар, окна, курсор) — обновление панели в середине кадра могло поймать
частично нарисованные строки (тиринг), а каденция была фиксированные ~20 Гц.
v2.38.24 делает рендер двухэтапным двойным буфером и поднимает каденцию до
целевых 60 FPS.

### Добавлено
- **RAM-бэкбуфер** (`src/gui.rs`) — software-кадр держит весь рабочий стол
  (`Framebuffer::from_ram`, тот же packed-формат пикселей и разрешение, что у
  VRAM, плотный pitch = width×4). Примитивы рисуются на CPU-стороне, и панель
  никогда не видит наполовину нарисованный кадр.
- **Публикация dirty-прямоугольника** (`src/framebuffer.rs::blit_region`) — после
  рисования офскрина в VRAM пушится только прямоугольник повреждений, одна
  `copy_nonoverlapping` на строку; VRAM пишется ровно один раз на грязную строку
  (без фликера и рваных строк). Если буфер отсутствует — рисование напрямую в
  VRAM с той же damage-логикой.
- **Буфер из frame-аллокатора, не из кучи** — куча всего 2 МиБ, а буфер
  1280×800 = 4 МиБ, поэтому бэкбуфер мапится один раз из frame-аллокатора
  (`ensure_backbuffer`, `BACKBUF_BASE = 0xFFFF_FF00_0040_0000`, никогда не
  освобождается). Сбой аллокации деградирует на прямой VRAM-путь
  (`BACKBUF_FAIL`) — без паники и без риска OOM. В логе:
  `[serial] gui backbuffer NNNN KiB`.
- **Каденция 60 FPS** (`src/main.rs`) — GUI перерисовывается каждый тик
  таймера 100 Гц (~100 FPS), пока активен, вместо общего с TUI гейта 20 Гц;
  у датчиков (крышка/термия) свой 5-тиковый гейт. TUI (рисует напрямую в VRAM)
  остаётся на ~20 Гц.

### Примечания
- Проверено в QEMU через monitor (UEFI/OVMF, `sendkey 6` → Shell, `g u i ret`
  → `gui`): `[serial] gui backbuffer 4000 KiB at 0xffffff0000400000`; два
  screendump'а с интервалом 1 с различаются в **832 из 1 024 000 пикселей**,
  все внутри бокса (606,326)–(727,389) с живой телеметрией — 99,92% экрана
  байт-в-байт одинаковы, что доказывает dirty-rect блit и отсутствие
  фликера/тиринга. `sendkey meta_l/meta_l/meta_r` не дало ни одной строки
  `KERNEL PANIC`/`FATAL`, тики идут дальше (470 с).
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто
  (ядро + workspace), `cargo test --workspace` зелёные.

## v2.38.23 — Исправлено мерцание GUI и укреплена обработка Win-клавиш (2026-09-29)

Обратная связь по GUI v2.38.22: рабочий стол мерцает на реальном экране, а
нажатие «дополнительных» клавиш (например, Windows) валит ядро в панику.
Два фикса в `src/gui.rs`, `src/ps2.rs`, `src/main.rs`, `src/interrupts.rs` и
`src/console.rs`.

### Исправлено
- **Мерцание GUI** — `gui::render()` теперь работает по повреждённым
  прямоугольникам: каждая мутация фиксирует dirty-прямоугольник
  (`Rect`/`DIRTY`, `dirty_all`/`dirty_rect`/`dirty_window`), и рендер
  перерисовывает только пересекающиеся с ним области (заливка фона, затем
  иконки, полоса таскбара, если задета, затем окна, пересекающие damage,
  стрелка последней). Дискретные действия (enter/leave/spawn/close/focus)
  делают один полный repaint; непрерывные пути (движение курсора, перетаскивание
  заголовка, живая телеметрия System/Uptime) трогают только свои прямоугольники
  через `mark_live_dirty()`. Простой кадр больше не переписывает весь
  framebuffer на частоте ~20 Гц.
- **Мерцание таймер-бара** — рисуемый по тикам `interrupts::draw_timer_bar()`
  (64 px в правом верхнем углу ~100 Гц, т.е. примерно дважды за кадр GUI)
  теперь пропускается, пока `gui::active()`, как и квадрат heartbeat.
- **Паника на Win-клавишах (extended)** — extended-сканкоды гасятся в
  источнике на обоих путях: `ps2::feed_key` держит одноключевой latch `EXT`
  (0xE0/0xE1 и следующий байт отбрасываются, поэтому `ps2::KEY_SCANCODE` всегда
  содержит простой код set-1), а в ветке `LAST_SCANCODE` (IRQ) в `idle_loop`
  добавлен парный фильтр `last_sc_ext`. Таблицы символов GUI/TUI больше никогда
  не видят сканкоды Win/стрелок/Fn.
- **Видимость паники на реальном железе** — краш при владении экрана GUI был
  невидим (вывод в консоль framebuffer закрыт гейтом GUI, а на плате MSI нет
  serial). `console::panic_report`/`panic_screen` теперь рисуют строку
  `KERNEL PANIC: …` / `FATAL …` напрямую на framebuffer (без аллокаций, в обход
  блокировки и гейта GUI), подключены в `#[panic_handler]` и в
  `interrupts::fatal`/`fatal_with`.
- **Размещение текста тела окон** — `gui::text_line` рисовал текст всех окон в
  абсолютной колонке x=8 вместо своего окна; теперь текст рисуется в `win.x + 8`.

### Заметки
- Проверено в QEMU через монитор (UEFI/OVMF, `sendkey 6` → Shell, `g u i ret`
  → `gui`): screendump показывает рабочий стол, а через 1 с статичная область
  фона и (заглушённый) угол таймер-бара байт-в-байт идентичны между кадрами,
  тогда как пиксели живого окна System меняются — т.е. перерисовки ограничены
  dirty-областью. `sendkey meta_l/meta_l/meta_r` после входа в GUI дали ноль
  строк `KERNEL PANIC`/`FATAL`, ядро продолжило тикать (496 с).
- Гейты ядра: `cargo fmt --all -- --check` чисто, `cargo clippy` чисто (ядро +
  workspace), `cargo test --workspace` зелёные.

## v2.38.22 — Оконный GUI ядра: команда `gui` в шелле открывает рабочий стол (2026-09-29)

К микроядру добавляется полноэкранный GUI поверх консоли/TUI. В шелле ядра
появляется команда `gui` (`src/gui.rs`, `v2.38.21 → v2.38.22`): весь экран
переключается на рабочий стол с колонкой иконок, нижним таскбаром и списком
окон в z-порядке (строка заголовка + кнопка закрытия + перетаскиваемое тело).
При входе открываются три живых окна — Welcome (печатает строку сообщения),
System (телеметрия ядра из вкладки System TUI) и Uptime (часы ЧЧ:ММ:СС) — плюс
окно About через свою иконку. Возврат к консоли/TUI — командой `tui` или `Esc`
без сфокусированного окна.

### Добавлено
- `gui.rs` — оконный рабочий стол: `enter()`/`leave()`/`active()`,
  `render()` на весь кадр (фон, иконки, таскбар, окна, стрелка последней) с
  той же частотой ~20 Гц, что и TUI, `handle_scancode` (`Tab` циклит фокус,
  `Esc` закрывает/выходит, печатные клавиши печатают в сфокусированное окно),
  `on_mouse` (открытие иконки/кнопка закрытия/фокус по таскбару/перетаскивание
  заголовка с клампом). По одному экземпляру приложения на вид, z-порядок
  сдвигом слотов, статические слоты окон (`MAX_WINS = 8`), курсор принадлежит
  GUI. Переиспользует PSF-текстовый путь TUI (хелперы `draw_text` /
  `draw_glyph` / `paint_cursor` теперь `pub(crate)`).
- `tui.rs` — команды шелла `gui` (вход в GUI) и `tui` (выход из GUI); они же в
  `help`; `VERSION`, `tick_mode()`, `lid_state()` стали `pub(crate)` для окна
  System в GUI.
- `main.rs` — `mod gui`; `idle_loop` отдаёт клавиши и мышь в `gui::*`, пока GUI
  владеет экраном (и рисует `gui::render()` вместо `tui::render()`); квадрат
  heartbeat приостанавливается, пока активен GUI (его рабочий стол закрывает
  полосу).
- `console.rs` — `print` / `write_bytes` рано выходят, пока активен GUI, чтобы
  строки журнала ядра не пачкали рабочий стол (serial `kprintln!` не
  затрагивается и по-прежнему логирует всё).

### Изменено
- `draw_text` / `draw_glyph` / `paint_cursor` и аксессоры `VERSION` /
  `tick_mode` / `lid_state` разделяются TUI и GUI.

### Заметки
- Проверено в QEMU через монитор: `sendkey 6` переключает на вкладку Shell,
  `sendkey g u i ret` выполняет `gui`, screendump показывает рабочий стол —
  фон `(8,12,20)`, три плитки иконок с акцентными верхушками на x=20,
  заголовок сфокусированного окна `(46,90,194)` рядом с неактивным
  `(32,44,72)`, тела окон `(24,36,72)` и нижний таскбар `(16,22,44)`.
  `[serial] tick` продолжает расти (416 с), без паник.
- GUI — первый шаг к настоящей оконной системе (см. TODO: damage-based
  частичный repaint / двойная буферизация, окна ring-3 приложений через
  оконный syscall + IPC, набор виджетов, resize/minimize).

## v2.38.21 — TUI становится основным экраном; консоль сжимается в верхнюю полосу (2026-09-28)

Интерактивный TUI больше не 10-строчная полоса внизу экрана, залитого логом —
теперь это **основной экран**. Скроллящаяся консоль владеет только компактной
верхней полосой (`CONSOLE_TOP_ROWS` = 6 глиф-строк), а панель (`panel_rows()` =
всего глиф-строк − полоса журнала − статус-бар) заполняет всю оставшуюся
высоту, поэтому полное содержимое вкладок всегда видно на любом framebuffer
(1280x800 в QEMU → 42 строки контента; экран MSI ещё выше). Баннер версии
поднят `v2.38.20 → v2.38.21`.

### Изменено
- `console.rs` — новый `CONSOLE_TOP_ROWS = 6`; `init()` ограничивает консоль
  этой верхней полосой (раньше `всего строк − 1 − TUI_ROWS`, и лог владел почти
  всем экраном, а панель получала 10 строк). Новый аксессор `rows()`. Скролл
  остаётся ограниченным внутри полосы, так что пиксели панели не трогаются.
- `tui.rs` — `TUI_ROWS` (константа 10) заменена на `panel_rows()`, вычисляемую
  из живой высоты framebuffer; панель идёт от низа верхней полосы до нижнего
  статус-бара. `content_height()`, защита отрисовки в `line()` и бюджет истории
  вкладки Shell используют динамическое значение. Модульный doc обновлён под
  раскладку «основной экран».
- доки en/ru — CHANGELOG, ARCHITECTURE (пули tui и console), INTERFACE (раздел
  о раскладке).

### Заметки
- Смоук в QEMU (1280x800) подтверждает перестановку сканом пикселей по
  колонке: текст консоли в строках 0–5, строка выбранной вкладки на строке 6,
  `PANEL_BG` от строки 7 до нижней статус-полосы. Все платформенные маркеры
  v2.38.20 по-прежнему зелёные (`[acpi] rev=2 XSDT`, циклы
  `[thermal]` CRITICAL↔normal, `[ps2] aux/mouse up id=0x00` + `i8042 ready`,
  `[lid] ec unresponsive`).

## v2.38.20 — Платформенные датчики: крышка, температура CPU, родные PS/2 тачпад+клавиатура (2026-09-28)

Микроядро получает три реально-аппаратных возможности ввода/тепла, чтобы
ноутбук MSI использовал собственные датчики и родной ввод вместо только USB.
Обходятся ACPI-таблицы (RSDP → XSDT/RSDT → FADT) как затвор для пробы
embedded-контроллера, читается цифровой датчик температуры CPU с #GP-безопасной
пробой RDMSR и поднимается AUX-путь PS/2 i8042 для родного тачпада/мыши и
клавиатуры ноутбука.

### Добавлено
- `acpi.rs` — минимальный обход таблиц: проверка сигнатуры/ревизии RSDP,
  поиск корневой таблицы (XSDT — 8-байтные записи, или RSDT — 4-байтные) и
  FADT. Адрес RSDP от Limine принимается в любом виде (уже с HHDM-оффсетом или
  голый physical) через `virt_addr()`; адреса записей таблиц всегда идут через
  HHDM. Публикует `acpi_found()`, ревизию FADT, физический адрес DSDT. Затвор
  для пробы EC (фиксированные порты 0x62/0x66).
- `ec.rs` — проба ACPI Embedded Controller по фиксированным портам 0x62/0x66
  (EC в FADT не перечисляется): точечные чтения (`read_ram`) с ограниченными
  ожиданиями (спин IBF/OBF до 1 000 000 итераций), `dump_full()` читает все 256
  байт RAM и `probe()` логирует полный дамп строками по 16 байт. Платы без EC
  (QEMU) корректно завершаются `ec unresponsive`. `active()` истинно, когда
  FADT найден и прочитано 16+ байт.
- `lid.rs` — детект крышки по RAM EC: медленное окно скана на 8 байт
  кольцуется по 256 байтам RAM, первый битовый флип пинит кандидата
  (оффсет + бит), живая полярность отдаётся как `lid_open()`; кандидат
  сохраняется при последующих сканах того же бита. `lid_state()` возвращает
  `--`/`?`/`0`/`1`, `lid_detail()` — `1@0x..b`. Платформо-нейтрально: раскладка
  RAM EC и полярность открытия у каждой платы свои и калибруются по serial-дампу
  на MSI.
- `thermal.rs` — цифровой датчик температуры CPU (DTS): затвор по CPUID
  leaf 1 EDX bit 22, TjMax из `IA32_TEMPERATURE_TARGET` (0x1A2), живая
  температура из `IA32_THERM_STATUS` (0x19C, дельта 7 бит). Каждый RDMSR
  выполняется внутри **#GP-безопасного пробника**: маленький asm-стаб
  (`_aios_probe_rdmsr`) запускает чтение и, если CPU поднял вектор 13,
  диспетчер прерываний перенаправляет фрейм на `_aios_probe_rdmsr_fault`, а
  проба сообщает промах — QEMU рекламирует бит DTS, но фолтится на
  термальных MSR. Без DTS синтетическая треугольная волна 45..92 °C
  (`sim_temp`) прогоняет весь путь. `critical()` (≥ `THRESHOLD_C` = 90 °C)
  ставит на паузу ring-3 задачи.
- `ps2.rs` — IRQ-free поллинг-драйвер PS/2: читает порт статуса 0x64,
  поднимает AUX-порт (`CMD_ENABLE_AUX` 0xA8), переводит мышь в режим репортов
  (`SET_REPORTING` 0xF4) и читает ID по 0xF2 (ACK сливается отдельно, поэтому
  в хранимом ID — настоящий идентификатор устройства: 0x00 = стандартная PS/2,
  0x03 = IntelliMouse, 0x04 = 5-button). `drain()` забирает до 32 байт за вызов
  из idle_loop и декодирует 3-байтные пакеты (sign-extended dx/dy через
  `sign9`, y инвертирован); клавиши идут тем же путём `scancode_to_char`, что и
  USB. Печатает `[ps2] aux/mouse up id=…` / `i8042 ready (kbd+mouse)`.
- `main.rs` — init-блок платформенных датчиков после `print_step(7)`:
  `acpi::init(addr)` (если RSDP передан), затем `thermal::init()`,
  `ps2::init()`, `lid::init()`. `idle_loop` каждый проход сливает PS/2
  (`ps2::drain()`) и опрашивает крышку/температуру вместе с обновлением TUI
  (~20 Гц); клавиши и репорты мыши PS/2 питают те же пути
  `tui::handle_scancode` / `tui::on_mouse`, что и USB (`last_ps2_seq` /
  `last_ps2m_seq` / `last_ps2m_buttons` локалы). Строка `pci devices` не
  менялась.
- `sched.rs` — термальный гейтинг: планировщик пропускает ring-3 задачи, пока
  стоит `thermal::critical()` (задачи ядра и idle продолжают работать), так что
  демо-задачи замирают на горячем кристалле вместо добавления тепла.
- `tui.rs` — правая часть статус-бара теперь `k=0x.. uk=… pk=… m=… pm=… lid=…
  T=…c` (последний PS/2 scancode, USB-секвенции клавиш/мыши PS/2, состояние
  крышки, живая температура); вкладка System добавила строку
  `lid=… temp=… tjmax=… sim=… ps2key=… ps2mouse=id0x..` через
  `lid_state()`/`lid_detail()`; версия поднята `v2.38.19 → v2.38.20`.
- `interrupts.rs` — ветка вектора 13 сначала проверяет
  `thermal::probe_active()` и передаёт фолт пробирующего RDMSR в
  `thermal::on_probe_gp` вместо остановки.
- docs en/ru — CHANGELOG, ARCHITECTURE (пули acpi/ec/lid/thermal/ps2 + гейтинг
  sched), INTERFACE (статус-бар микроядра + вкладка System), TODO, BUGS.

### Исправлено
- Чтение RSDP фолтилось на QEMU: Limine отдаёт указатель RSDP уже со
  смещением HHDM, а прежний `physical_to_virtual(rsdp)` прикладывал смещение
  второй раз, давая не-канонический адрес → `#GP(0)`. Теперь принимается как
  есть (`virt_addr` учитывает обе формы); слоты записей XSDT/RSDT и поля FADT
  по-прежнему достигаются через обычный HHDM-оффсет (чтения слотов записей
  тоже не имели его в первой попытке фикса).

### Примечания
- В QEMU смоук-прогон: `[acpi] rev=2 XSDT@…` + `fadt rev=1`; `[thermal] no
  dts, simulated 45..92`; `[ps2] aux/mouse up id=0x00` + `i8042 ready`; `[lid]
  ec unresponsive (0 bytes), lid n/a` — все четыре модуля отрабатывают без
  железа. На MSI дамп RAM EC калибрует оффсет/бит крышки, а реальные
  TjMax/дельта заменяют симуляцию.
- Эвристика скана EC платформо-специфична (см. BUGS): пининг первого флипа
  требует дампа с MSI, а тачпады только на SMBus/I2C (без PS/2 aux) по-прежнему
  деградируют до «только клавиатура».

## v2.38.19 — Интерактивный TUI ядра: 7 вкладок, Shell, мышь, PSF-глифы (2026-09-28)

Статичный дашборд микроядра (только просмотр) превращается в полноценный
интерактивный TUI. `src/tui.rs` переписан вокруг панели из 7 вкладок (System /
Sched / USB / IPC / Storage / Shell / About) под скроллящейся консоли,
перерисовываемой ~20 Гц (каждые 5 тиков) и управляемой клавиатурой PS/2 +
USB-HID и USB-мышью.

### Добавлено
- `tui.rs` — интерактивная панель из 7 вкладок: `1`-`7` переключают вкладки
  (вне вкладки Shell); командный шелл внутри ядра на вкладке 6
  (`help`/`tabs`/`info`/`ver`/`clear`/`echo …`; `Enter`=0x1C выполняет,
  `Backspace`=0x0E правит, `Esc`=0x01 очищает); нижний статус-бар (версия,
  активная вкладка, счётчик тиков, режим тика, отсчёт PIT, последний PS/2
  scancode, USB-ключ/последовательность мыши) в зарезервированной нижней
  полосе; живая телеметрия по вкладкам (планировщик, почтовые ящики IPC,
  счётчики xHCI-контроллера/клавиатуры/мыши, состояние AHCI/NVMe, кадры памяти).
- `tui.rs` — текст панели рисуется по PSF-пути: встроенный синтезированный
  PSF2-поток разбирается обратно при первом draw (`ensure_font()`) и служит
  источником глифов, с `font8x8` как фолбэком.
- `main.rs` — `idle_loop` гонит оба источника клавиш через
  `tui::handle_scancode` (потреблённые клавиши не эхоируются) и каждый репорт
  мыши через `tui::on_mouse` (движение/перерисовка стрелки и переключение
  вкладки левым кликом по строке вкладок); частота TUI поднята с 1 Гц до
  ~20 Гц. Старый перерисов-дашборд 1 Гц и дублирующий путь `paint_mouse_cursor`
  удалены.
- Стрелка мыши перерисовывается последней при каждой перерисовке, так что
  обновление панели больше не может её стереть (окончательно решает проблему
  стирания курсора из v2.38.11-16).
- docs en/ru — INTERFACE (переписан раздел микроядра), CHANGELOG.

### Изменено
- `tui.rs` — `TUI_ROWS` 8 → 10 (консоль ужимается соответственно; в нижней
  зарезервированной полосе по-прежнему статус-бар, центральный глиф 'A' и
  heartbeat 2 Гц).

### Примечания
- Цифры `1`-`7` во вкладке Shell вводятся как текст, а не переключают вкладку;
  переключиться можно кликом мыши либо цифрой со другой вкладки.
- На MSI (фикс v2.38.18) загрузка доходит до idle-цикла с xHCI, замапленным на
  реальный размер апертуры; интерактивный TUI опирается на этот же маппинг.

## v2.38.18 — PAGE FAULT на MSI починен: маппим весь BAR-апертур (2026-09-28)

Прогон диагностик v2.38.17 воспроизвёл крах на MSI уже свежим образом — значит,
это детерминированный баг, а не несвежая флешка. В serial:
`PAGE FAULT: addr=0xffffff00200ed028 ip=0xffffffff8000e81c err=0x2` на шаге xHCI.
Дизассембл release ELF в этой точке IP локализует падающую запись точно:
`movl $0x1, 0x28(%r12,%rax)` — пробная запись `mmio32w(candidate + ERSTSZ, 1)`
из поиска runtime-регистров. `%r12` — база MMIO-окна, `%rax` — анонсированный
контроллером сдвиг runtime-регистров (RTSOFF, base+0x18): xHCI на MSI репортит
**RTSOFF = 0xED000**, и запись уходит на окно+0xED028 — за пределы прежнего
фиксированного маппинга `map_mmio(bar, 0x8000)` (у QEMU `qemu-xhci` RTSOFF =
0x1000, поэтому смоук был зелёным).

### Изменения
- `xhci.rs` — BAR маппится теперь на **прозондрованный размер апертура**:
  новый `pci_bar_size()` читает размер из PCI-конфига техникой «записать все
  единицы» (32-бит + комбинированный 64-бит BAR), результат клампится в
  `[0x8000, 1 МиБ]`, чтобы вырожденный BAR не сожрал MMIO-окно. Строка
  `[xhci] dbg` теперь печатает и размер маппинга.
- `xhci.rs` — поиск runtime-регистров перед пробной записью проверяет каждый
  кандидат на попадание в замапленный диапазон, а дверной офсет (doorbell)
  валидируется до использования, так что запись в регистры не может фолтить
  мимо маппинга.
- docs en/ru — CHANGELOG, BUGS.

### Исправлено
PAGE FAULT при буте xHCI на реальном железе MSI (регрессия из-за размера
маппинга, подобранного только под QEMU): причина — фиксированные 32 КиБ
маппинга против аппаратного runtime-офсета 0xED000.

## v2.38.17 — Диагностика PAGE FAULT на MSI (2026-09-28)

Первый бут на реальном железе (MSI) образа v2.38.16 падает на шаге xHCI с
`PAGE FAULT: addr=0xffffff00200ed028 ip=0xffffffff8000c75f err=0x2` (запись в
неприсутствующую страницу). Текущий код уже маппит BAR0 через
`memory::map_mmio` (init в xhci.rs) с супервизорным отображением
PRESENT|WRITABLE|NO_EXECUTE, а адрес фолта не попадает ни в выделенное MMIO-ок
но (до xHCI там занято `<0x9000` байт), ни в RAM-фреймы HHDM. Дизассембл в точке
IP показывает LAPIC (timer) инструкции, причём IP на один байт внутрь `movzbl` —
признак либо несвежего образа на флешке, либо повреждённого кадра прерывания.
В этот релиз добавлена точечная диагностика, чтобы следующий бут на MSI
указал точную причину без гаданий.

### Изменения
- `interrupts.rs` — обработчик page fault теперь дампит 16 «сырых» байт
  инструкций по адресу `rip` (только для kernel-кадра, cs=0x08), чтобы байты
  упавшего бинаря можно было сравнить со сборкой.
- `xhci.rs` — до первого обращения к MMIO-регистрам логируется физический
  BAR0, виртуальный базовый адрес окна, сколько байт занято в MMIO-окне и
  пруф страничных таблиц через `verify_region` (present/writable/total).
- `memory.rs` — публичный `mmio_used()`, отдающий занятые байты MMIO-окна.
- docs en/ru — CHANGELOG.

### Баг в расследовании (см. BUGS)
PAGE FAULT при буте xHCI на реальном железе MSI: первопричина ещё не
подтверждена; несвежесть образа на флешке против реальной проблемы маппинга
разводится новыми serial-диагностиками.

## v2.38.16 — Смоук QEMU для USB boot-mouse: репорты, дельты и курсор во фреймбуфере подтверждены (2026-09-28)

Отложенный смоук QEMU для boot-мыши проведён (todo из v2.38.15). Загрузка с
`qemu-xhci` + `usb-kbd` + `usb-mouse`, и в serial-логе сквозная
последовательность:

```
[serial] usb hid boot mouse armed.
[serial] usb mouse btns=0x0 dx=40 dy=25
```

Вторая строка появляется ровно после monitor-`mouse_move 40 25` — доказан
путь enumerate → `SET_PROTOCOL=2` → interrupt-IN репорт EP1 → `harvest_mouse()`
→ дельты со знаком → логика курсора в idle-цикле. Readback фреймбуфера по
нарисованному тайлу 8x8 (`read_pixel` по 64 ячейкам стрелки) воспроизводит
битовую карту стрелки 1:1, то есть курсор реально присутствует на поверхности
ядра.

### Изменено
- `main.rs` — строки движения мыши печатаются теперь **безусловно**
  (аналогично строкам `usb key ...`, а не под F8), трасса мыши видна в serial
  без debug-режима; ноль-репорты простоя по-прежнему ничего не печатают,
  потому что строка/курсор срабатывают только на реальную дельту или смену
  кнопок.
- docs en/ru — CHANGELOG, TODO (смоук мыши сделан, подтверждение на MSI ещё
  предстоит), BUGS (квирк `screendump` в QEMU `-display none`).

### Известный квирк окружения (см. BUGS)
В QEMU при `-display none` `screendump` отрисовывает консольную область GOP
(у < text_height) с **вертикальным повторением** периода 16 пикселей: одна
короткая строка консоли дублируется вниз по всей области консоли, поэтому
однократный оверлей вроде стрелки курсора 8x8 на скриншотах не виден, хотя сам
фреймбуфер корректен (readback ядра совпадает, текст/дашборд с живым
обновлением рендерятся). Визуальное подтверждение курсора поэтому ложится на
реальное железо (MSI), как и планировалось.

## v2.38.15 — USB HID boot-mouse: второй слот, 3-байтные репорты, курсор на экране (2026-09-28)

Драйвер xHCI теперь поднимает **второе** устройство USB-HID рядом с boot-клавиатурой:
boot-mouse (протокол интерфейса HID 2, например `usb-mouse` в QEMU) находится на
собственном root-порту (порт клавиатуры пропускается), получает новый слот,
переводится в boot-протокол и снабжается своим interrupt-IN кольцом. Оба
устройства делят общий event ring; idle-poll выбирает репорт того слота, для
которого завершился transfer. Дельты мыши и кнопки публикуются как расширенные
по знаку `MOUSE_DX`/`MOUSE_DY` плюс `MOUSE_BUTTONS` с bump'ом `MOUSE_SEQ` на
каждый репорт, а idle-цикл двигает курсор-стрелку 8x8 по фреймбуферу с
граничным ограничением. В строку драйверов дашборда добавлен `mouse-seq`.

### Добавлено
- `xhci.rs` — `find_hid_dev(core, max_ports, want, skip)` обобщает прежний
  `find_hid_port` (сверка по протоколу интерфейса в `find_hid_ep`; пропускаемый
  порт — уже занятый клавиатурой), вторая пара кольцо/буфер EP1,
  `harvest_mouse()` (кнопки, дельты X/Y со знаком), `arm_ep1_m()` и статики
  `XM_*`/`MOUSE_*`; подъём мыши переиспользует входной/выходной контексты
  транзиентно и опционален (без мыши ядро продолжает с одной клавиатурой).
- `main.rs` — `paint_mouse_cursor()` (глиф-стрелка 8x8 влево-вверх) и блок
  idle-цикла: стирает прежнюю стрелку, ограничивает и перерисовывает курсор при
  реальном движении/смене кнопок; строки движения (`usb mouse btns=.. dx=.. dy=..`)
  печатаются только в F8-debug, чистая загрузка остаётся тихой.
- `tui.rs` — строка драйверов теперь дополнена `mouse-seq=<n>`.

### Проверено (host-сторона)
- `cargo build --target x86_64-unknown-none --release`, `cargo clippy` (0
  warnings), `cargo fmt --check` чисто; `cargo test --workspace` зелёный (все
  юнит-наборы 29+56+47+… проходят); ISO и USB-образ пересобраны
  (`AIOS_SKIP_QEMU=1`). Смоук в QEMU (репорты и `dx/dy` через monitor-`mouse_move`,
  readback тайла курсора) выполнен в v2.38.16; подтверждение мыши на реальном
  железе (MSI) остаётся.

## v2.38.14 — USB-HID клавиатура проверена сквозно; диагностика xHCI убрана за F8 (2026-09-27)

Путь boot-клавиатуры xHCI из ранних милстоунов теперь проверен целиком: смоук
загружается с `qemu-xhci` + `usb-kbd`, поднимает interrupt-IN канал HID
(`usb hid boot keyboard armed.`), затем в monitor QEMU инжектятся реальные
нажатия (`sendkey a/b/s`), и serial-строки `[usb-key]` подтверждают, что каждая
клавиша доходит до пути ввода: boot-репорт HID → `usage_to_scancode` →
`KEY_SEQ`/`KEY_SCANCODE` → `scancode_to_char`. По-poll/событийные
диагностики, которые раньше захламляли обычный лог загрузки (`POLL ENTER`,
`any ev`, `arm_ep1`, `GET_REPORT`), теперь за флагом F8 `DEBUG_MODE` — чистая
загрузка печатает только proof-строки подъёма.

### Изменено
- `xhci.rs` — новый локальный макрос `dbg_kprintln!` направляет
  по-poll/событийные диагностики (`POLL ENTER`, `any ev` на каждый event
  ring, `arm_ep1` на каждый re-arm, периодический пробник `GET_REPORT` и его
  строку ошибки) через `interrupts::DEBUG_MODE`; одноразовые строки подъёма
  (readback capability/operational, `portsc` по портам) печатаются каждую
  загрузку как раньше.

### Проверено
- QEMU (OVMF, `qemu-xhci` + `usb-kbd`, `-display none`, monitor `sendkey`):
  лог загрузки чистый (0 строк спама xHCI на 781 serial-строке), и
  `usb key 'a' (0x1e)`, `usb key 'b' (0x30)`, `usb key 's' (0x1f)`
  подтверждают весь путь USB → HID → scancode → символ.

## v2.38.13 — Верификация маппинга GOP, volatile-тест прямой закраски, парсер PSF-шрифта (2026-09-27)

Опасение «чёрного экрана при старте TUI» закрыто как ужесточение (hardening),
а не фикс: Limine передаёт ядру framebuffer, чей `address` уже содержит
off-сет Higher Half Direct Map (`phys + hhdm`), поэтому AIOS пишет через этот
указатель как есть, и рендер был корректен и в QEMU, и на MSI. В выпуске
(a) проверяется, что каждая страница диапазона VRAM промаплена present +
writable, (b) загрузочная прямая закраска переведена на `write_volatile`-тест
с учётом stride и readback-проверкой, и (c) добавлен `no_std`-парсер
PSF1/PSF2 с рантайм-проверкой round-trip по встроенным глифам `font8x8`.

### Добавлено
- `memory.rs` — `verify_region(virt, bytes)` возвращает `RegionCheck`
  (`pages_total` / `pages_present` / `pages_writable`), проходя по живым
  таблицам CR3; huge-страницы (2 МиБ / 1 ГиБ) считаются по одному разу на
  каждую 4 КиБ-субстраницу с флагами дескриптора-листа.
- `framebuffer.rs` — `direct_test(color)`: заливка всего экрана строго через
  `core::ptr::write_volatile` с адресацией по физическому stride
  (`pitch / bytes_per_pixel`), чтобы компилятор не удалял «бесполезные»
  записи и проход по строкам совпадал с железом даже при
  `pitch != width * bytes_per_pixel`. Также `base_addr()` возвращает
  HHDM-виртуальный адрес базы.
- Загрузочные проверки в `main.rs`: лог виртуального адреса framebuffer,
  `verify_region` на весь диапазон `pitch * height`
  (`framebuffer pages: ... present, ... writable, ... total`), затем
  `direct_test(0x000020C0)` со `sfence` и readback пикселя (0, 0), прежний
  readback OK-зелёного квадрата-пробы и отрисовка глифа 'A' из синтезированного
  на лету PSF2-потока в центре нижней полосы экрана.
- `psf.rs` — `no_std`-парсеры для PSF1 (с флагом режима 256/512 глифов) и PSF2
  (маги. `72 B5 4A 86`; размер заголовка, число глифов, байт/глиф, ширина и
  высота из заголовка), проверяемый по границам доступ `glyph(index)` и
  `synth_psf2_basic()` — сборка валидного PSF2-потока из встроенных глифов
  `font8x8::BASIC` (внешний бинарный шрифт не поставляется). Unit-тесты
  (PSF1, PSF2, синтетический round-trip, отклонение мусора, флаг 512 глифов)
  лежат в модуле.

### Изменено
- `main.rs` — чтение сегментных регистров переведено на формат регистра
  `{0:x}` (гасит линт `asm_sub_register`); отдельный блок direct-colour test
  свёрнут в секцию самопроверки framebuffer (заливка, readback, проба).

### Примечания
- В `BUGS.md` добавлена заметка, что `address` framebuffer от Limine уже
  HHDM-виртуальный: повторное добавление `physical_memory_offset` дало бы
  двойной сдвиг и фолт. Limine маппит HHDM-регионы как `-rwx`, т.е.
  `NO_EXECUTE` на страницах VRAM не выставлен by design; загрузочная проверка
  смотрит только PRESENT/WRITABLE.

## v2.38.12 — Local APIC-таймер + перезагрузка селекторов GDT (корень цикла GP#13) (2026-09-27)

Планировщик теперь работает от **таймера Local APIC** на 100 Гц с вектором
`0x90` вместо завязанного на PIC PIT IRQ0 — и главный фикс именно тот, что
делает аппаратные тики возможными: ядро наконец **перезагружает CS/SS из
своей GDT сразу после `lgdt`**. Limine передаёт управление с
`CS=0x28/SS=0x30` (селекторы *своей* GDT); AIOS их не трогал, поэтому первый
аппаратный тик сохранял в interrupt-фрейм `cs=0x28/ss=0x30`, а `iretq` затем
перевалидировал `CS=0x28` по GDT AIOS, где на слотах 5/6 лежит **TSS** — CPU
поднимал `#GP err=0x28` уже на первом тике. Все прежние «фиксы» (коррупция
байтов IDT, фрейм 24 vs 40 байт, padding в структуре) бились в симптомы.

### Добавлено
- `aios-kernel/src/lapic.rs` — драйвер таймера Local APIC: предпочтителен
  x2APIC (IA32_APIC_BASE с расширенным MSR-диапазоном), fallback на xAPIC
  MMIO; калибровка `bus_hz` по работающему обратному отсчёту PIT
  (`bus_hz = lapic_delta * 1_193_182 / pit_delta`), периодический тик 100 Гц
  на вектор `0x90`. При успешном старте `set_pit_masked(true)` маскирует
  PIT IRQ0 в PIC, чтобы планировщиком управлял ровно один источник тиков.
- `main.rs` логирует селекторы при передаче от Limine
  (`boot selectors cs=0x28 ss=0x30 ds=0x30`) и выбранный источник тиков
  (`interrupts online. timer=LAPIC|PIT`).
- Ветка LAPIC в `interrupts.rs`: увеличивает `TICKS`, рисует прогресс-бар,
  подтверждает EOI через LAPIC (не PIC) и кормит `sched::tick` ровно как
  PIT-путь. Первое срабатывание логирует сохранённые `cs/ss/rip` фрейма
  (`[lapic] tick cs=0x8 ss=0x10 ...`) — проверяемое по serial доказательство
  работы перезагрузки селекторов.
- `sched.rs` — предикат `hw_tick` (<code>vector 0x20..=0x2F **или 0x90**</code>),
  чтобы ring-0 задача ядра не вытеснялась ни одним аппаратным тиком.
  `tui.rs` показывает `HW-LAPIC`, когда активен LAPIC-таймер.

### Исправлено
- **`#GP err=0x28` на `iretq` при первом аппаратном тике таймера (QEMU и
  реальное железо).** `aios_reload_segments` (`gdt.rs`) теперь также
  перезагружает `ss=0x10` и делает far return в `CS=0x08` из собственной GDT
  AIOS после `lgdt`. Interrupt-фреймы после этого сохраняют
  `cs=0x8/ss=0x10`, и `iretq` валидирует их корректно, закрывая весь класс
  «загадочных» фолтов тика таймера. См. запись RESOLVED в `BUGS.md`.
- **Смещение runtime-пространства xHCI.** `rts_off = mmio32(base + 0x18) &
  0xFFFF_FFE0` (выделенный регистр способности RTSOFF), с проверкой
  заявленной позиции до fallback на `base + 0x1000`. Старый код выводил
  runtime-смещение из поля HCIVERSION первого capability-регистра, что на
  части контроллеров пересекалось с пространством doorbell.

## v2.38.11 — Экранный дашборд микроядра + настоящий IPC ping-pong (2026-09-26)

Микроядро теперь рисует живой статус-дашборд над скроллящейся консолью
(`src/tui.rs`, `TUI_ROWS = 8`): строка баннера/часов, строка планировщика
(режим тика, переключения, текущий pid, состояние задач), строка IPC
(итоги send/recv + заполненность почтовых ящиков задач), строка драйверов
(статусы AHCI/NVMe/xHCI из `G_AHCI`/`G_NVME`/`G_XHCI`), строка памяти
(выделенные кадры) и прогресс-бар тика 1 Гц. Отрисовка без блокировок,
вызывается из `idle_loop` раз в секунду — работает и на PIC-less ноутбуке
MSI, где есть только software-тики.

### Добавлено
- `aios-kernel/src/tui.rs` — `render()` рисует панель. Источники данных —
  статики/счётчики в `interrupts`, `sched`, `syscalls`, `memory`, `xhci` и
  новые атомарные регистры статуса `G_AHCI`/`G_NVME`/`G_XHCI`, проставляемые
  кодом инициализации каждого драйвера.
- `main.rs` — объявляет статики статуса драйверов (-1 нет / 0 сбой / 1 ок /
  2 чтение-проверено), выставляет их в init-блоках AHCI/NVMe/xHCI и зовёт
  `tui::render()` раз в секунду внутри `idle_loop`.
- `sched::task_present`/`task_asleep`, `syscalls::mailbox_len`,
  `memory::frames_allocated`, pub `console::{SCALE, GLYPH_W, GLYPH_H}` +
  `text_height()`.
- `console.rs` уменьшает свой бюджет строк на `TUI_ROWS + 1`, чтобы панель
  дашборда и нижний heartbeat-overlay не пересекались со скроллом текста.

### Исправлено
- **Демо-IPC молча маршрутизировалось не туда.** `user::init()`
  спавнил программы в порядке A, C, B, поэтому runtime-слоты больше не
  совпадали с литералами `PID_*` в демо-машинах: `SYS_SEND` задачи A
  попадал в её же слот (`src == dst`, отброшен), а у B — в ящик kernel
  worker'а; ping-pong никогда не печатал строку `[ipc]`. Теперь программы
  спавнятся A → B → C (worker владеет слотом 1, задачи — слоты 2/3/4), и
  A/B шлют на `SLOT_B`/`SLOT_A` явно.

### Проверено
- `cargo build` (ядро, release): OK; `cargo clippy`: 0 предупреждений;
  `cargo fmt` применён. QEMU (OVMF/GOP): A/B/C ложатся на слоты 2/3/4,
  затем появляются `[ipc] send 3->2`, `send 2->3`, `recv 2<-3`, `recv 3<-2`
  при `val=8`; дашборд рисуется и обновляется с каденсом тиков; паники/остановов нет.

## v2.38.10 — Зависание демо ring-3 и следы heartbeat исправлены (2026-09-25)

Два дефекта реального железа из загрузки v2.38.9 на MSI:

### Исправлено
- **Демо pid3 парковалось busy-spin'ом и замораживало ОС на платах без
  PIC.** `build_pid3` заканчивался `jmp $` (бесконечный спин). Без 8259 PIC
  нет вытесняющего планирования (`idle_loop` — единственный источник
  software-tick и heartbeat), поэтому задача, не делающая yield, останавливает
  `TICKS`, морит голодом спящие задачи и замораживает всё ядро. pid3 теперь
  зациклен на свой `SYS_SLEEP`-цикл (`jmp_self` удалён) — планировщик
  остаётся кооперативным навсегда. В QEMU аппаратный PIT скрывал это,
  поэтому баг раньше не проявлялся.
- **Скролл консоли тащил пиксели overlay вверх.** `scroll_up` на каждом
  переходе строки memmove'ил весь кадр, поэтому копии зелёного квадрата
  heartbeat (и PIT-бара сверху) сдвигались вверх — «зелёные квадраты едут
  вверх и копятся». Консоль теперь резервирует нижнюю строку `GLYPH_H` как
  фиксированную полосу overlay, а `scroll_up(pixels, fill, region_height)`
  ограничен областью консоли — overlay не трогается.

### Проверено
- `cargo build` (ядро, release): OK; `cargo clippy`: 0 предупреждений;
  `cargo fmt` применён.

## v2.38.9 — Видимый сэмплинг ring-3 IPC ping-pong (2026-09-25)

Демоверсия IPC уже работает на железе: задача 1 (`SYS_SEND` → задачи 2, затем
`SYS_RECV`) и задача 2 (`SYS_RECV`, `SYS_SEND` → задачи 1) обмениваются
монотонно растущим словом-нагрузкой каждый цикл через почтовые ящики на pid.
На консоли это не было видно, так как строки-доказательства логировались
только при значении, кратном `SAMPLE_EVERY = 256`, до которого маленькие
значения счётчика демо никогда не дорастали.

### Изменено
- Переименовал `SAMPLE_EVERY: u64 = 256` → `IPC_LOG_EVERY: u64 = 8` в
  `aios-kernel/src/syscalls.rs`. Строки `[ipc] send/recv` + serial теперь
  выводятся каждое 8-е переданное значение (~2 строки/с при темпе демо), что
  делает ping-pong видимым на MSI сквозь все слои, не заваливая консоль.

### Проверено
- `cargo build` (ядро, release): OK; `cargo clippy`: 0 предупреждений.

## v2.38.8 — Тест полной закраски экрана; аудит графики GOP (2026-09-25)

Провёл аудит пути отрисовки ядра по чек-листу «пустой TUI-экран» и добавил
одноразовую полную заливку панели как доказательство:

### Результаты аудита (правки не нужны)
- **Маппинг framebuffer** — ядро рисует через старший полубайс (HHDM)-адрес
  framebuffer, который даёт Limine в `framebuffer.rs`; поверхность уже
  промаплена writable загрузчиком, поэтому конвертация `phys_to_virt` не
  нужна (`gop.rs` в этом лейауте нет). Подтверждено на железе MSI: текст,
  глифы, зелёный квадрат самопроверки и оранжевая полоса шагов рисуются.
- **Вшитый шрифт** — глифы из зашитого битмапа `font8x8::BASIC`
  (public-domain 8×8) в `font8x8.rs`, рисует `draw_glyph` (`console.rs`) без
  внешних библиотек. Эквивалент встроенного PSF.
- **`init_tui_test` / плоская закраска** — ядро никогда не использовало
  `ratatui`; `draw_glyph` + `fill_rect` — самодостаточные `no_std`
  примитивы.

### Добавлено
- **Тест прямой закраски (одноразово при загрузке)** — сразу после
  self-check framebuffer вся панель заливается сплошным тёмно-синим
  (`0x000020C0`) прямо в физический пиксельный массив (без консоли и
  библиотек), затем поверх течёт текст консоли. Доказывает, что вся
  поверхность GOP — включая края/letterbox — напрямую записываема из сырых
  пикселей, чего достаточно для любой отрисовки UI внутри ядра.

### Проверено
- `cargo build --manifest-path aios-kernel/Cargo.toml --target
  x86_64-unknown-none --release`: OK.
- `cargo clippy` (ядро, release): 0 предупреждений.

## v2.38.7 — Ограничение спама `[sched] idle` в консоли (2026-09-25)

С активным software-tick фолбэком на MSI idle-задача синтезирует тик
каждые ~10 мс, и пока все три ring-3 задачи спят, `schedule()` выбирал
слот 0 и печатал `[sched] idle` при каждом вызове — сплошной поток
~100 строк/с, заливавший экран. Строка теперь ограничена максимум одним
выводом в секунду (по `TIMER_HZ` тиков), лог загрузки остаётся читаемым,
а система продолжает циклировать: idle → `pid N woke` → задача работает →
`pid N sleep 20 ticks` → idle.

### Проверено на MSI (v2.38.6)
- Многозадачность ожила на реальном железе: `[ktask] alive #N`
  увеличивается, все три ring-3 задачи просыпаются, выполняют код (`u1` /
  `*` / `u2`) и снова засыпают через `SYS_SLEEP`, а software-tick фолбэк
  (мёртвый legacy PIC / нет IRQ32) держит частоту 100 Гц по счётчику PIT.

### Проверено
- `cargo build --manifest-path aios-kernel/Cargo.toml --target
  x86_64-unknown-none --release`: OK.
- `cargo clippy` (ядро, release): 0 предупреждений.

## v2.38.6 — Software-tick фолбэк для плат с мёртвым 8259 PIC (2026-09-25)

На ноутбуке MSI оба индикатора живости v2.38.5 (PIT-бар справа сверху,
heartbeat 2 Гц) остались статичными: **IRQ0 от PIT вообще не доходит до
CPU**. Legacy 8259 PIC мёртв на этой UEFI-плате (IRQ0 идёт через
НЕ-запрограммированный IO-APIC), поэтому `TICKS` так и остался 0: спящие
задачи не просыпаются, tick-зависимый heartbeat не переключается, а PIT-бар
имеет высоту 0 (невидим). Сам планировщик был здоров — система рухнула
только из-за того, что таймерное прерывание не приходит вообще.

### Добавлено
- **`interrupts::IRQ32_SEEN`** — атомарный флаг, который выставляет
  обработчик IRQ32 при первом реальном срабатывании.
- **`interrupts::pit_count()`** — чтение обратного отсчёта PIT channel-0
  через latch (работает и без IRQ: PIT тактируется напрямую).
- **`interrupts::delay_ms()` / `wait_for_irq32()`** — устойчивые к 16-bit
  wrap busy-ожидания по счётчику PIT.
- **Зонд IRQ на экран** — сразу после `sti` `kernel_main` печатает
  `[probe] irq32_seen=..->.. ticks=..->.. (delta N)` после ~120 мс отсчёта
  по PIT, показывая на экране MSI, приходит ли таймерное IRQ.
- **Software-tick фолбэк в `idle_loop`** — когда `IRQ32_SEEN` ложно (IRQ0
  потерян), idle-задача не делает жёсткий `hlt`, а опрашивает счётчик PIT
  один тиковый период (~10 мс) и, если реальное IRQ не пришло, сама
  увеличивает `TICKS`. Это оживляет sleep-дедлайны, вывод `[tick]` и
  heartbeat 2 Гц на любой плате. Там, где IRQ работает, `IRQ32_SEEN` быстро
  становится true и используется обычный `hlt` — без двойного счёта и
  накладных расходов.

### Проверено
- `cargo build --manifest-path aios-kernel/Cargo.toml --target
  x86_64-unknown-none --release`: OK.
- `cargo clippy` (ядро, release): 0 предупреждений.

## v2.38.5 — Индикаторы живости вне консоли на железе MSI (2026-09-25)

На ноутбуке MSI загрузка полностью проходит (14/14 шагов, планировщик
онлайн, три ring-3 задачи запускаются и засыпают на syscalls), но вывод
текста обрывается на `[sched] idle`. Печать тиков (`[irq32]`, `[tick]`,
`[sched] pid N woke`) идёт через лок консоли/COM, поэтому застывший экран
не отличает «CPU завис» от «заклинило лок консоли». Добавлены два
индикатора, полностью минующих консоль:

### Добавлено
- **PIT tick bar** — обработчик IRQ32 теперь каждый аппаратный тик рисует
  циклический бар 8x64 в правом верхнем углу прямо во framebuffer GOP
  (заливка BG + бар FG высотой `TICKS % 64`), независимо от
  `CONSOLE_LOCK`. Перерисовывается каждый тик, поэтому прокрутка текста
  его не скрывает.
- **Медленный heartbeat** — мигание нижнего правого квадрата-пробы теперь
  2 Гц (переключение по границе полусекунды тиков), а не на каждой
  итерации idle. Потоковая частота ~100 Гц сливалась в стабильную заливку,
  которая выглядела как «не мигает».

### Диагностика
- Если бар сверху справа циклирует (растёт/убывает), а текст стоит на
  месте — CPU жив, заклинило лок консоли.
- Если нижний правый квадрат заметно мигает 2 Гц — idle работает, тики идут.
- Если оба статично зелёные — машина реально зависла (тики не идут).

### Проверено
- `cargo build --manifest-path aios-kernel/Cargo.toml --target
  x86_64-unknown-none --release`: OK.
- `cargo clippy` (ядро, release): 0 предупреждений.

## v2.38.4 — Ядро снова компилируется: починка build.rs/асма + удаление мёртвого и дублированного кода (2026-09-25)

Bare-metal ядро НЕ компилировалось с момента коммитов ring-3 restore
(`80a94dd`/`7d519eb`), поэтому каждая перезапись USB незаметно
записывала устаревший образ от 2026-09-24 — фиксы PIT/try_lock/heartbeat
так и не попадали на флешку, и загрузка не менялась при любых правках кода.

### Исправлено
- **`aios-kernel/build.rs`** — у второго блока асма `r#"..."#` (restore
  ring-0 + ring-3) пропал закрывающий `"#,` и завершающий `);` вызова
  `asm.push_str(...)`, а `aios_handler_table` был объявлен повторно внутри
  строки (дубликат символа). Строка теперь корректно закрыта, хвост
  `.section .data.rel.ro / aios_handler_table:` удалён.
- **`aios-kernel/src/sched.rs`** — `*frame = incoming;` и лишняя `}`
  находились ВНЕ `schedule()` (недостижимо + несбалансированные скобки);
  удалено.
- **`aios-kernel/src/interrupts.rs`** — `fatal`/`halt`/`read_cr2` были
  определены дважды (E0428) из-за плохого слияния; оставлен 2-аргументный
  `fatal` с кадром, удалены 1-аргументный вариант и обе пары дубликатов.
- **`aios-kernel/src/main.rs`** — удалён лишний `use crate::interrupts;`
  (E0255: имя определено дважды вместе с `mod interrupts;`).
- **`aios-kernel` (rustfmt)** — впервые применён `cargo fmt` к этому
  (ранее никогда не проверявшемуся по форматированию) крейту, включая
  форматирование `xhci.rs`.

### Проверено
- `cargo build --manifest-path aios-kernel/Cargo.toml --target
  x86_64-unknown-none --release`: OK.
- `cargo clippy` (ядро, release): 0 предупреждений.
- Заново собраны загрузочный ISO и USB-образ (`aios-kernel-run -- AIOS_SKIP_QEMU=1`).

## v2.38.3 — Постоянный индикатор загрузки (шаги 1-14) + мигающий heartbeat (2026-09-25)

Загрузка на реальном железе теперь показывает точное место остановки без F8 и без serial:
`print_step()` всегда рисует оранжевый квадрат 8x8 на нижней-левой полосе шагов и всегда печатает строку шага,
а heartbeat в idle-цикле мигает нижним-правым пробным квадратом (OK-зелёный / BG-чёрный),
чтобы живую работу CPU было видно даже при затруднении lock-based-консоли.

### Изменено
- **`aios-kernel/src/main.rs`** — `print_step()` больше не зависит от
  `DEBUG_MODE`; всегда ставит оранжевый квадрат прогресса на нижней-левой
  полосе и печатает `STEP n/14`. Добавлен `STEP 14/14: ring-3 idle handoff`
  прямо перед `boot_finished()`/`yield_kernel()`. Heartbeat в idle-цикле теперь
  переключает квадрат (width-8, height-8) между `colors::OK` и `colors::BG`
  каждую итерацию вместо смены цвета в (0,0) (что было невидимо — текст затирал row 0).
- **`aios-kernel/src/framebuffer.rs`** — добавлен `colors::STEP` (оранжевый) в палитру.

### Проверено
- `cargo build --workspace`, `cargo clippy --workspace --all-targets`
  (0 предупреждений), `cargo fmt --all --check`: чисто.
- `cargo test --workspace`: всё проходит.

## v2.38.1 — xHCI перечисляет все root-порты (BUG-044) + clippy cleanup (2026-09-24)

Драйвер xHCI теперь сканирует каждый root-порт в поисках HID-клавиатуры,
вместо того чтобы захватывать первое подключённое устройство вне зависимости от класса.
Это исправляет BUG-044, при котором загрузка с USB-флешки приводила к тому,
что драйвер захватывал накопитель вместо клавиатуры.

### Исправлено
- **`aios-kernel/src/xhci.rs`** — `reset_port()` (возвращал первый порт с `PORT_CCS`)
  заменён на `find_hid_port()` который перебирает все порты, вызывает
  `enable_slot`/`address_device`/`get_descriptor`/`find_hid_ep` для каждого
  и возвращает первый порт с HID interrupt IN endpoint. На QEMU это корректно
  пропускает порты 1-4 (mass storage) и выбирает порт 5 (usb-kbd).
  `Xhci::init` теперь использует `find_hid_port` вместо `reset_port`.
- **`aios-kernel/src/interrupts.rs`** — удалены вложенные `unsafe` блоки
  внутри внешнего `unsafe` блока в `init_pit()` (clippy).
- **`aios-kernel/src/main.rs`** — удалены лишние `unsafe` блоки вокруг
  вызовов `idt_raw_gate()` и пустой `unsafe` блок (clippy).

### Верификация
- `cargo build --release --target x86_64-unknown-none` и
  `cargo clippy --release --target x86_64-unknown-none`: 0 warnings.
- `cargo fmt --all`: clean.
- QEMU UEFI (OVMF): `port 1-4 portsc=0x000202a0` (пропущены),
  `port 5 portsc=0x00020ee1` → `usb hid boot keyboard armed.`
  → `scheduler online, IPC + user syscalls armed.`
- Kingston DataTraveler 3.0 перезаписан и верифицирован
  (raw-wrote 4,450,304 байт, head+tail match, MBR sig 0x55AA).

## v2.38.2 — Логирование шагов загрузки + HALT_REASON + debug port 0x80 (2026-09-24)

Добавлена диагностическая инфраструктура для определения
точного места остановки ядра на реальном оборудовании.
Поток загрузки разбит на 14 пронумерованных шагов,
которые выводятся на framebuffer (`vprintln!`) и serial (`kprintln!`).

### Добавлено
- **`aios-kernel/src/interrupts.rs`** — добавлен `HALT_REASON: AtomicU32`,
  `fatal_with(code: u32, detail: &str)` который сохраняет код в
  `HALT_REASON`, записывает младший байт в debug port `0x80` и
  выводит на serial и framebuffer перед остановкой. Добавлен
  хелпер `debug_port_write()`. Обновлены `fatal()` и `page_fault()`
  для вызова `fatal_with()` с соответствующими кодами ошибок.
- **`aios-kernel/src/main.rs`** — добавлен `use crate::interrupts`
  и 14 маркеров шагов загрузки (`STEP 1/14` – `STEP 14/14`).
  Добавлен `interrupts::fatal_with(0x30000001, ...)` при неудаче
  self-теста пейджинга.
- **`aios-kernel/src/interrupts.rs`** — добавлен `DEBUG_MODE: AtomicBool`,
  `check_f8()` опрашивает контроллер клавиатуры i8042 на нажатие
  F8 (make-код `0x38`) при старте ядра. Если F8 нажата,
  `DEBUG_MODE` активируется и в верхнем-left углу framebuffer
  выводится debug-баннер с маркерами шагов.
- **`aios-kernel/src/console.rs`** — добавлен метод `set_cursor(x, y)`
  для позиционирования курсора в верхнем-left углу.
- **`aios-kernel/src/main.rs`** — маркеры шагов печатаются только
  при активном `DEBUG_MODE` (F8 нажата). Без F8 — чистая загрузка
  (только TUI).

### Верификация
- `cargo build --workspace`: success.
- `cargo test --workspace`: all pass.
- `cargo clippy --workspace --all-targets`: 0 warnings.
- `cargo fmt --all --check`: clean.
- Kingston DataTraveler 3.0 перезаписан и верифицирован
  (raw-wrote 4,450,304 байт, head+tail match, MBR sig 0x55AA).
- `cargo fmt --all --check`: clean.

## v2.38.0 — Ядро bare-metal загружается с USB-флешки (2026-09-22)

Ядро bare-metal (`aios-kernel`) теперь является готовой к загрузке с
USB-флешки системой. Сборщик `aios-kernel-run` производит гибридный
ISO и байт-в-байт идентичный `aios-kernel-usb.img`; поскольку
`limine bios-install` уже записывает isohybrid MBR, копия ISO на
флешку работает как в legacy BIOS (MBR Limine → `limine-bios.sys`),
так и в UEFI (ESP → `BOOTX64.EFI`).

### Добавлено
- **`aios-kernel-run/src/main.rs`** — создаёт `out\aios-kernel-usb.img`
  (копия isohybrid ISO) после `limine bios-install`. Новое окружение
  `AIOS_QEMU_USB=1` в QEMU подключает образ как USB mass-storage
  устройство (с `bootindex=1`) вместо CD-ROM, позволяя протестировать
  загрузку с флешки целиком внутри harness.
- **`scripts\flash-usb.ps1`** — Windows-скрипт, записывающий
  `aios-kernel-usb.img` на физическую USB-флешку (`\\.\PhysicalDriveN`).
  Требует прав Администратора; перечисляет кандидаты, подтверждает цель,
  потоково записывает образ, проверяет SHA-256 записанных байт и сигнатуру
  MBR `55 AA`.

### Верифицировано
- QEMU UEFI (OVMF): загрузка с USB-образа — Boot0001 «QEMU USB HARDDRIVE»
  → Limine handoff → полное ядро до `scheduler online`.
- QEMU legacy BIOS (SeaBIOS): загрузка с того же USB-образа — MBR →
  Limine BIOS stage → полное ядро до `scheduler online`.
- Harness end-to-end (`AIOS_QEMU_USB=1`) воспроизводит оба пути.
- QEMU boot verified to reach `scheduler online, IPC + user syscalls armed.`
  after masking IRQ 0 to disable the PIT interrupt (prevents GP#13 on real hardware).

### Исправлено
- **`aios-kernel/src/interrupts.rs`** — маскирование IRQ 0 (PIT)
  в OCW1 PIC (`0xFC` → `0xFD`). IDT-шина для вектора 32 имеет
  повреждённое поле `offset_mid` на реальном оборудовании, что
  вызывает GP#13 при срабатывании таймера после `sti`. Ядро
  зависает после `scheduler online`. Отключение прерывания PIT
  позволяет кооперативному планировщику работать корректно.
- **`aios-kernel/src/serial.rs`** — `write_bytes` и `SerialWriter::write_str`
  теперь имеют таймаут 0xFFFF в цикле ожидания `while port::inb(COM1+5) & 0x20 == 0`.
  На реальном оборудовании без подключённого последовательного порта
  бит THRE может никогда не стать установленным, что вызывает
  бесконечное зависание на `kprintln!` после `scheduler online`
  (`main.rs:521`). Таймаут позволяет ядру продолжить работу
  без вывода в последовательный порт.

## v2.37.0 — Bare-metal веха 6 (часть 2b): нативный блочный драйвер NVMe (2026-09-18)

Нативное NVMe-хранилище: ядро поднимает PCIe NVMe-контроллер, настраивает
административную очередь, идентифицирует контроллер и namespace 1, создаёт одну пару
I/O-очередей и читает логические блоки. Вместе с частью 2a (AHCI) ядро теперь работает
и с SATA-, и с NVMe-дисками при загрузке; USB-HID/xHCI — впереди.

### Добавлено
- **`aios-kernel/src/nvme.rs`** — драйвер NVMe с опросом (без прерываний). Включает
  memory space + bus-mastering PCI, мапит BAR0 (64-битный) через `memory::map_mmio`,
  сбрасывает контроллер (`CC.EN`), программирует `AQA`/`ASQ`/`ACQ`, поднимает его и
  ждёт `CSTS.RDY`. Выполняет `Identify Controller` (модель `MN`, серийник `SN` — ASCII,
  без попарного свопа), `Create I/O Completion/Submission Queue`, `Identify Namespace`
  (NSZE + формат LBA) и `Read` поблочно через PRP1 в один DMA-кадр. Экспортирует
  `Nvme::init`, `drive()` и `read_blocks()` (запись `NvmeDrive`).
- `main.rs` опрашивает класс `01:08` (NVMe) после блока AHCI и выводит модель/серийник/
  объём и магию LBA0.

### Исправлено
- В `AQA` поля упакованы как `ASQS[11:0]` / `ACQS[27:16]`; изначальный сдвиг `<< 12`
  заставлял QEMU читать `ACQS = 0` и выставлять `CSTS.CFS` при запуске
  (`startfail_acqent_sz_zero`).
- Фазовый бит записи завершения — это бит 0 16-битного поля статуса (бит 16 двойного
  слова), а не бит 31; опрос не того бита приводил к таймауту каждой admin-команды.

### Проверено
- `cargo build`/`clippy` (0 предупреждений), `cargo fmt` чисто (цель `x86_64-unknown-none`).
- QEMU (UEFI/OVMF, `-device nvme,serial=AIOSNVME,drive=…` + 16 МиБ `nvme-test.img`):
  `model="QEMU NVMe Ctrl"`, `serial="AIOSNVME"`, `blocks=32768 lba=512 (16 MiB)`,
  `LBA0 = 41 49 4f 53 2d 4e 56 4d | AIOS-NVME-TEST!!`.
- AHCI + NVMe одновременно: оба диска определены и прочитаны за одну загрузку (проверка
  регрессии).
- Базовый запуск (без контроллеров NVMe/AHCI) по-прежнему пишет
  `nvme: no NVMe controller found` и доходит до планировщика.

## v2.36.0 — Bare-metal веха 6 (часть 2a): нативный блочный драйвер AHCI (SATA) (2026-09-18)

Ядро теперь умеет работать с настоящим SATA-контроллером: поднимает порты AHCI,
идентифицирует подключённые диски и читает сектора через DMA. Это «складская» половина
вехи нативных устройств ввода/хранения (USB-HID/xHCI и NVMe — впереди).

### Добавлено
- **`aios-kernel/src/ahci.rs`** — блочный драйвер AHCI (SATA): включает memory space +
  bus-mastering на PCI, сбрасывает HBA и выставляет `AE`, строит на порт кадры
  command-list / FIS-receive / command-table из `alloc_frame`, запускает порт, выполняет
  `IDENTIFY DEVICE` (разбирает ATA-строку модели с попарным свопом байт и объём 28/48 бит)
  и `READ DMA EXT` / `WRITE DMA EXT` через элемент PRDT. Экспортирует `Ahci::init`,
  `drives()` и `read_sectors()` (запись `AhciDrive`).
- **`memory::map_mmio` / `memory::physical_to_virtual`** — BAR устройств мапятся в
  выделенное окно MMIO `0xffffff00_2000_0000` (слот PML4 510), так как HHDM Limine
  не покрывает MMIO; `physical_to_virtual` возвращает HHDM-алиас для DMA-буферов.
- `main.rs` инициализирует хранилище **после** включения прерываний (`sti`), чтобы
  page fault обрабатывался ядром, а не приводил к triple fault.

### Исправлено
- **Удалён `aios-kernel/src/crt.rs`** (поставлялся в v2.35.0). Его сильный `memset` порождал
  циклический PLT: слот GOT релоцировался (`R_X86_64_RELATIVE`) на сам PLT-стаб `memset`,
  из-за чего любой вызов `memset` вне строки превращался в бесконечный `jmp` и вешал
  загрузку. Ядро теперь использует слабые `mem*` из `compiler_builtins`.
- Сигнатура порта (`PxSIG`) читается **после** запуска порта; чтение до запуска в QEMU
  возвращало `0xffffffff`. Порты с сигнатурой ATAPI/SEMB/PM пропускаются.

### Проверено
- `cargo build`/`clippy` (0 предупреждений), `cargo fmt` чисто (цель `x86_64-unknown-none`).
- QEMU (UEFI/OVMF, `-device ich9-ahci` + 16 МиБ `ide-hd` на `ahci.1`): `drives = 1`,
  `model="QEMU HARDDISK"`, `sectors=32768 (16 MiB)`, `LBA0 = 41 49 4f 53 2d 41 48 43 |
  AIOS-AHCI-TEST!!` — совпадает с магией тестового образа.
- Базовый запуск (без AHCI) по-прежнему пишет `ahci: no SATA controller found` и доходит
  до планировщика.

## v2.35.0 — Bare-metal веха 6 (часть 1): перечисление PCI + CRT-примитивы памяти (2026-09-18)

Первый срез вехи нативного ввода/хранилища: микроядро теперь умеет обнаруживать
устройства на шине PCI — это фундамент для будущих драйверов хранилища AHCI/NVMe и
ввода xHCI.

### Добавлено
- **`aios-kernel/src/pci.rs`** — доступ к конфигурационному пространству PCI через
  legacy-порты `0xCF8`/`0xCFC` (`config_read8/16/32`, `config_write32`), полное
  перечисление bus/device/function (с учётом multifunction) в переданный фиксированный
  массив, запись `PciDevice` (vendor/device id, class/subclass/prog-if, header type, шесть
  BAR, IRQ) с хелперами `is_storage()`/`is_usb()` и декодером `class_name()`.
- **`aios-kernel/src/crt.rs`** — сильные определения `memcpy`/`memmove`/`memset`/`memcmp`/
  `bcmp` (реализованы через интринсики `core::ptr`, поэтому оптимизатор не превратит их в
  рекурсивный вызов самих себя), так что ядро владеет своими C-примитивами памяти.
- **`aios-kernel/src/port.rs`** — 32-битный портовый I/O `outl`/`inl` для механизма
  конфигурации PCI.
- `main.rs` перечисляет шину после self-check framebuffer и логирует каждую функцию
  (`[serial] pci bb:dd.f vvvv:dddd class cc:ss ht=.. pi=.. <name> bar0=0x… irq=…`) плюс
  сводку `pci devices = N (storage S, usb U)`.

### Проверено
- Чистые `cargo build`/`clippy` (0 предупреждений) для `x86_64-unknown-none`.
- Serial QEMU (UEFI/OVMF): найдено 6 устройств на машине `pc` по умолчанию —
  `8086:1237` host bridge, `8086:7000` ISA bridge, `8086:7010` IDE (хранилище),
  `8086:7113` ACPI bridge, `1234:1111` дисплей, `8086:100e` сеть — совпадает с моделью
  устройств QEMU.

## v2.34.0 — Bare-metal этап 1: загрузка через Limine + UEFI GOP, нативная framebuffer-консоль (2026-09-18)

Этап 1 миграции на голое железо заменяет путь через BIOS-образ `bootloader` на **Limine**
(тот же загрузчик, что уже используется Live ISO), поэтому `aios-kernel` теперь грузится как
ELF по протоколу Limine с гибридного **BIOS + UEFI** ISO. Ядро больше не рисует в текстовый
буфер VGA: оно получает **линейный framebuffer GOP/VBE** от прошивки и выводит текст через
нативную консоль внутри ядра (без ratatui/egui — это `std`-библиотеки).

### Изменено
- **`aios-kernel` теперь использует boot-протокол Limine.** `main.rs` объявляет статики
  запросов в `.requests_start`/`.requests`/`.requests_end` (`BaseRevision`, `EntryPoint(_start)`,
  `StackSize(64 КиБ)`, `Hhdm`, `Memmap`, `Rsdp`, `Framebuffer`) и экспортирует
  `#[no_mangle] pub unsafe extern "C" fn _start() -> !` — точка входа Limine получает смещение
  HHDM, RSDP и ответ framebuffer.
- **`aios-kernel/linker.ld`** (новый) — скрипт Limine для higher-half (`OUTPUT_FORMAT(elf64-x86-64)`,
  база `0xffffffff80000000`, `ENTRY(_start)`, `KEEP` трёх секций запросов); линкуется через
  новый **`aios-kernel/.cargo/config.toml`** (`-Tlinker.ld`, `--gc-sections`,
  `codegen-units=1`). Добавлена зависимость `limine = "=0.6.5"`; `bootloader_api` удалён.
- **Нативная framebuffer-консоль.** `framebuffer.rs` (новый) оборачивает framebuffer Limine
  (`put_pixel`/`fill_rect`/`clear`/`scroll_up`/`read_pixel`, 2/3/4 байта на пиксель через
  маски каналов); `console.rs` (новый) — текстовая консоль под spin-lock поверх него, макрос
  `vprintln!` сохранён; `vga.rs` **удалён**, а `syscalls.rs` теперь пишет через
  `console::write_bytes`.
- **Карта памяти берётся из Limine.** В `memory.rs` добавлен `pub struct MemRegion { start, end }`;
  `init(physical_offset, &[MemRegion])` строит bump-аллокатор кадров по регионам
  `MEMMAP_USABLE`; `physical_offset` — это `hhdm.offset`. `heap::HEAP_START` и
  `memory::SELFTEST_ADDR` перенесены в слот PML4 510 (`0xffff_ff00_…`), чтобы собственные
  отображения ядра не конфликтовали с huge-page HHDM-окном Limine (слот 511 — образ).
- **`aios-kernel-run` собирает Limine ISO.** Собирает ядро
  (`cargo build --target x86_64-unknown-none --release`), раскладывает `boot/aios-kernel`,
  `boot/limine.conf`, CD-стадии Limine BIOS/UEFI и `EFI/BOOT/BOOTX64.EFI`, создаёт гибридный
  ISO через `xorriso` + `limine bios-install` и загружает его в QEMU — **по умолчанию UEFI/OVMF
  (настоящий GOP)**, иначе legacy BIOS. Пути/поведение переопределяются переменными
  `AIOS_LIMINE_DIR`, `AIOS_XORRISO`, `AIOS_QEMU`, `AIOS_QEMU_UEFI`, `AIOS_SKIP_QEMU`.

### Исправлено
- **`font8x8` 0.3.1 не собирается под `x86_64-unknown-none`** (это `std`-крейт, использующий
  `print!`/`println!` в своих `Display`/`Debug`). Заменён вендоренным 8x8 bitmap-шрифтом в
  `aios-kernel/src/font8x8.rs` (`BASIC: [[u8; 8]; 128]`, public domain), поэтому ядро остаётся
  `no_std` и без зависимостей для рендеринга.

### Проверено
- `cargo build --target x86_64-unknown-none --release` — чисто, 0 предупреждений; точка входа
  ELF `0xFFFFFFFF800047B0` (higher half Limine).
- Запуск в QEMU с UEFI (OVMF): `framebuffer = 1280x800 pitch=5120 bpp=4 usable=true`,
  `framebuffer self-check OK (readback 0x005ad67a)`, `usable memory regions = 8`,
  `paging selftest OK.`, `heap online.`, `interrupts online.`, `[sched] ready`,
  `three ring-3 tasks armed`.
- Запуск в QEMU с legacy BIOS: те же строки достижений.
- Гистограмма пикселей screendump: 60 612 пикселей текста / 963 324 фона / 64 пикселя
  self-check — консоль действительно рендерится на GOP.

## v2.33.3 — Фикс загрузки на реальном железе (v2): пре-инit загрузчик GPU-модулей, внедрённый в `/init` initramfs (2026-09-16)

Фикс консоли v2.33.2 (tty0) проверялся только videodump'ом QEMU; на ноутбуке экран всё равно
оставался чёрным. Причина чёрного экрана — сам *драйвер консоли*: в initramfs нет модулей
VGA-консоли (`vgacon`/`vesafb`/`efifb` не поставляются, `simpledrm` встроен, но не даёт
консоли, пока fbcon не получит буфер кадров), поэтому `tty0` нечему было рисовать, пока
GPU-DRM-драйвер не создавал буфер кадров, — а GPU-модули **не грузились до юзерспейса**,
то есть уже после того, как TUI должен был появиться; к тому же поставленный `aios-init`
вообще не вызывал `bring_userspace()`/`sfs-up.sh`.

### Исправлено
- **Пре-инit загрузчик GPU-модулей (v2.33.3):** запись `/init` в initramfs теперь — это
  шелл-скрипт `aios-loader`, который выполняется *до* любого юзерспейса: он `modprobe`'ит
  все пять x86 GPU-DRM-драйверов (`radeon`, `nouveau`, `gma500_gfx`, `i915`, `amdgpu`),
  чтобы fbcon получил буфер кадров как можно раньше, затем извлекает `dd`-ом оригинальный
  ELF `aios-init` (встроен в скрипт после маркера `#BIN` с запечёнными фиксированной
  ширины `BINOFF:`/`BINSZ:`) и делает `exec` — сохраняя ровно ту же цепочку PID 1
  (`aios-init` → `/system/aios-core` → ядерный TUI).
- **`iso/stage/boot/limine/limine.conf`:** обе записи (Live и Installer) получили
  `loglevel=7`, чтобы отложенный лог ядра (загрузка модулей, передача fbcon) печатался на
  экран, как только регистрируется кадровая консоль, — чёрный экран превращается в видимый
  лог загрузки.

### Заметки о распаковщике initramfs ядра (из расследования)
- Ядро пишет файлы архива до первого `TRAILER!!!`; добавленные после записи игнорируются, а
  удаление/переименование записи `/init` заставляет ядро отвергать весь архив
  (`Unable to mount root fs`). Единственный надёжный способ — **замена содержимого на месте**
  (правка байт-диапазонов существующей записи `/init` с сохранением имени+заголовка+трейлера).
- Тело `/init` — шелл-скрипт со встроенным ELF; извлечение читает сам `/init`
  (`dd skip=$BINOFF count=$BINSZ`) в `/tmp/aios-init`, `chmod 755` и `exec`. Запекание
  должно использовать **поля фиксированной ширины** — замена с переменной длиной цифр
  сдвигает маркер и молча извлекает неверные байты (тогда busybox `ash` парсит ELF как скрипт).

### Верификация
- Прогон патченного initramfs в QEMU даёт `aios-loader: hdr=[ 7f 45 4c 46]` (валидный ELF),
  `aios-loader: chainloading aios-init`, `[aios-init] aios-init: AIOS initramfs init (PID 1)`,
  `[aios-init] aios-init: started block pid …: /system/aios-core` и
  `AIOS TUI mode — starting interactive dashboard` — без паники за 120 с.
- Пересобран `out/aios-live.iso` (369 145 856 B, SHA-256 `FDB69DB8…1452EBA8`), повторно
  установлен MBR Limine (раздел 1 активен, stage 2 @ 0x200), ISO загружен в QEMU с CD:
  SeaBIOS → Limine → ядро с новой командной строкой (`… console=ttyS0 console=tty0
  loglevel=7`) → `Run /init as init process`; fbcon создаётся; GPU-модули грузятся на цель.
- Перепрошит физический Kingston (диск 3): полный SHA-256 флешки == SHA-256 ISO ==
  `FDB69DB8551977CDE4928186F89BFBDA22595A839A24E99C0CBA64DC1452EBA8` (побайтово),
  MBR-sig 55AA, stage 2 @ 0x200, head/tail совпадают.

## v2.33.2 — Фикс загрузки на реальном железе: только serial-консоль оставляла экран ноутбука чёрным (2026-09-16)

Загрузочный носитель без проблем грузился в QEMU (наш харнесс писал именно serial-лог),
но первый физический тест на ноутбуке пользователя с чистым BIOS дал чёрный экран сразу
после передачи управления ядру от «vmlinuz / initramfs». Причина: в обеих записях Limine
стоял `console=ttyS0` как **единственная** консоль, поэтому `/dev/console` — в него
`aios-init` (`setup_console()` делает dup2 на фд 0/1/2), TUI ядра, установщик и аварийный
шелл выводят всё — смотрел в несуществующий COM-порт. Система фактически грузилась и
работала, но невидимо.

### Исправлено
- **`iso/stage/boot/limine/limine.conf`:** обе записи (Live + Installer) теперь используют
  `console=ttyS0 console=tty0` (tty0 последней → `/dev/console` = VGA). Printk ядра идёт в
  обе консоли; TUI AIOS Live, установщик и аварийный шелл видны на экране ноутбука.
- **`live/aios-install`:** `grub.cfg`, записываемый в установленную систему, теперь
  использует `console=tty0` вместо serial-only `console=ttyS0` — установленный AIOS не
  получит тот же чёрный экран.

### Проверено
- Пересобран `out/aios-live-v2.iso` (368 777 216 Б) и заново записан MBR Limine в ISO
  (раздел 1 активен, stage 2 @ 0x200).
- QEMU: новый ISO при загрузке raw-диском регистрирует обе консоли
  (`printk: legacy console [tty0] enabled`, `[ttyS0] enabled`) и доходит до
  `Run /init as init process`; прямой запуск ядра подтверждает
  `aios-init: started block pid …: /system/aios-core` с последующим
  `AIOS TUI mode — starting interactive dashboard`; screendump VGA через монитор QEMU
  показывает живой (не чёрный) экран.
- Флешка Kingston (Диск 3) перезаписана: SHA-256 флешки == SHA-256 ISO ==
  A73DAD4F…9AA4F9 (байт-в-байт), сигнатура MBR 55AA, stage 2 @ 0x200 подтверждены.

## v2.33.1 — Надёжность установщика: verbose-режим, журнал установки на целевом диске, защита от повторной установки (2026-09-15)

Фоллоу-апы по надёжности из ревью v2.30.0: установщик теперь пишет журнал установки
на целевой диск, поддерживает verbose-режим, фиксирует фактическое размещение
корневого раздела (остаток диска), защищает предыдущую установку от случайного
затирания (интерактивно) и повторно проверяет безлюдные (`--auto`) установки
end-to-end.

### Добавлено
- **`live/aios-install` — журнал установки, сохраняемый на целевом диске.** Каждый
  шаг с меткой времени дописывается в `/aios-install.log` в корневом разделе
  (`AIOS Installer start`, `root size: <байт> (rest of disk)`, `system copied`,
  `BIOS/EFI grub rc=...`, `grub.cfg written`, `AIOS INSTALL COMPLETE`), дублируется в
  консоль и печатается целиком перед баннером успеха. При физической установке любая
  ошибка теперь читается с целевого диска.
- **Переключатель verbose.** `aios.verbose` в командной строке ядра (или
  `--verbose`/`-v` при прямом запуске `aios-install`) дополнительно выводит финальную
  таблицу разделов (`sfdisk --dump`) перед копированием.
- **Защита от повторной установки.** Если на `${DEV}3` уже стоит метка AIOS
  (предыдущая установка), интерактивный запуск требует ввести
  `Type YES to FORCE reinstall`; безлюдный путь `aios.yes` пропускает лишний запрос и
  продолжает (для QEMU/скриптового приёмочного цикла).
- **Корневой раздел полного размера.** Root-раздел по дизайну занимает остаток диска
  (`,,` в sfdisk); фактический размер теперь фиксируется в журнале (проверено:
  1607467008 байт на 2 ГиБ QEMU-диске).

### Изменено
- **Инъекция cmdline в `build_final.py`:** `aios.yes` теперь также выставляет
  `AUTO=1`, а `aios.verbose` — `VERBOSE=1` (строка `AIOS-dbg` печатает оба).
- **Пересобран загрузочный ISO** (двухпунктовый Limine, `rdinit=/installer`) с новым
  установщиком, записан raw-записью на физическую флешку и сверен побайтово
  (head/tail).

### Проверено
- QEMU-установка безлюдно (`rdinit=/installer aios.target=sda aios.yes
  console=ttyS0 panic=5`, 2 ГиБ vdisk, 2048 МиБ RAM): журнал со всеми шагами и
  `AIOS INSTALL COMPLETE`, BIOS grub rc=0, EFI grub rc=0; установленный диск
  грузится в `AIOS TUI mode - starting interactive dashboard`.
- Прогон `aios.verbose` показывает `VERBOSE='1'` и выводит GPT-таблицу `label: gpt`.
- Флешка: WROTE 368 777 216 байт, `RESULT: OK` (head+tail совпали).

## v2.33.0 — Реализован и проверен загрузочный установщик AIOS (2026-09-15)

Загрузочный ISO теперь несёт двухпунктовое меню Limine (**AIOS Live (kernel TUI)** и
**AIOS Installer**), а установщик ставит AIOS с носителя на локальный диск
полностью, проверено в QEMU и записано на физическую флешку.

### Добавлено
- **`live/aios-install` — полноценный автоматический установщик.** Запись ISO
  «AIOS Installer» загружает тот же initramfs с `rdinit=/installer` (PID 1 →
  обёртка `/installer` → скрипт установщика):
  - интерактивные запросы целевого диска и подтверждения `YES`, переопределяемые
    через `aios.target=<устройство>` и `aios.yes` в командной строке ядра;
  - разметка GPT: **1 МиБ BIOS boot + 512 МиБ EFI + ext4 root** (BIOS boot-раздел
    обязателен, чтобы GRUB смог встроить BIOS `core.img` на GPT);
  - поднятие модулей через busybox `modprobe` по `modules.dep` ядра
    (драйверы хранилищ + ФС `ext4/fat`), `tmpfs` `/dev` + `mdev -s` и хелпер
    `ensure_nodes()`, создающий partition-узлы через `mknod` из
    `/proc/partitions` (udev в live-образе нет);
  - принудительное форматирование (`mkfs.fat -I`, `mkfs.ext4 -F`), чтобы старые
    сигнатуры ФС не блокировали процесс вопросом «Proceed anyway?»;
  - копирование корневой ФС из живого initramfs, затем установка GRUB для
    **обоих** вариантов: BIOS (`--target=i386-pc`) и UEFI
    (`--target=x86_64-efi --removable`);
  - сгенерированный `grub.cfg` с `root=/dev/<устройство>3 console=ttyS0` и
    `initrd /boot/initramfs.cpio.gz` (встроенный pass-1 initramfs).

### Изменено
- **`limine.conf`: запись Installer теперь использует `rdinit=/installer`**
  (и обе записи получили `console=ttyS0`); раньше стояло `init=`, которое не
  работает для initramfs-образов (нужно именно `rdinit=`).
- **`live/aios-install`: grub.cfg пишется heredoc-блоком без кавычек.** В
  `<<'GRUB'` с кавычками `${DEV}` не раскрывался; GRUB затем сам подставлял свою
  env-переменную `${DEV}` как пустую, получая `root=3` и ошибку монтирования.
  Форма без кавычек вшивает литеральное устройство, например `/dev/sda3`.

### Исправлено
- `grub-install` падал с exit 127 в live-образе: ему на рантайме нужны
  `liblzma.so.5` и `libdevmapper.so.1.02` → в initramfs теперь входят `xz-libs` и
  `device-mapper-libs` (плюс автоподгрузка модуля ядра `dm`).
- sfdisk отвергал имена GPT-типов с пробелом (`type=BIOS boot`,
  «unsupported command») → используется сырой GUID
  `21686148-6449-6E6F-744E-656564454649`.
- Результаты GRUB BIOS/EFI (`rc=0`) теперь фиксируются и выводятся (stderr →
  `grub-err.txt` на целевой системе), так что сбой установки показывает точную
  ошибку вместо тихого выхода; установленная система загружается в TUI AIOS
  (проверено в QEMU).

### Проверено
- Полный цикл установки в QEMU: разметка → форматирование → копия → GRUB
  (BIOS `rc=0`, EFI `rc=0`) → «AIOS has been installed»; полученный диск затем
  загружается SeaBIOS/GRUB → ядро → initramfs → режим TUI AIOS.
- ISO грузит обе записи в QEMU; финальный ISO (368 777 216 байт, El Torito
  BIOS+UEFI, isohybrid-записи Limine MBR) записан сырьём на Kingston
  DataTraveler 3.0 и проверен по голове/хвосту OK.

## v2.32.0 — Полноценный GUI на Live USB (своё ядро, свой X-сеанс) (2026-09-14)

Загрузка Live ISO, где ядерный TUI AIOS работает как PID 1, теперь поднимает
**полный юзерспейс**: GUI-дашборд AIOS реально работает, а хоткей `W` из TUI
действует без WebKitGTK.

### Добавлено
- **Лаунчер `aios-webview` отделён от движка браузера.** wry/winit теперь
  спрятаны за опциональной фичей `webview` (включена по умолчанию). Чистый
  `std`-модуль `launcher` и `resolve_target` компилируются всегда, поэтому
  `aios` зависит от `aios-webview` с `default-features = false`, и клавише `W`
  в TUI больше не нужен движок (`aios/src/tui/mod.rs`: гейт
  `#[cfg(feature = "webview")]` у `W` снят; `B`/`n` остаются под фичей).
- **`aios-gui` собирается без вкладки браузера.** Фича `webview` (по умолчанию
  включена) гейтит состояние/методы `browser_*`, вкладку F7 «Native Browser»,
  модуль `tabs/web.rs` и его тест; `--no-default-features` даёт дашборд, идентичный
  обычному, кроме скрытой вкладки браузера.
- **`live/build.sh` теперь поставляет GUI.** Шаг [1] дополнительно собирает
  `aios-gui` (`--release --no-default-features`), шаг [2] ставит X.org-юзерспейс
  в Alpine rootfs (Xorg, драйверы ввода/видео, `mesa`/`mesa-dri-gallium` для
  программного рендера llvmpipe, eudev, шрифты), а порядок initramfs/GRUB
  перестроен так, чтобы `boot/initramfs.gz` + `boot/vmlinuz` попадали в squashfs
  для загрузки с установленного диска.
- **`aios-init` (PID 1) несёт весь юзерспейс.** После базовых VFS-монтирований
  он запускает `/sfs-up.sh`: грузит модули storage/loop/squashfs/ext4 (плюс
  GPU-стек в порядке зависимостей с fbdev-фолбэками), находит `aios.squashfs`
  на флешке (или диск `root=`), bind-монтирует юзерспейс Alpine
  (bin/sbin/usr/lib/etc/root/var/boot), поднимает сеть через `rcS`, eudev для
  hot-plug ввода и **X на `:0` VT7**. Затем прописывает в окружение
  наблюдаемых ядерных блоков `DISPLAY=:0`, `AIOS_DATA_DIR=/tmp/.aios`,
  `XDG_RUNTIME_DIR=/run/aios` и полный `PATH`.
- **`aios-launch` (легаси-режим busybox-init)** стартует X по требованию,
  экспортирует `DISPLAY`/`AIOS_DATA_DIR` и запускает TUI — легаси-путь
  `switch_root` тоже получает GUI.
- Новый `live/sfs-up.sh` (скрипт подъёма юзерспейса в initramfs).

### Как это работает
- Загрузка ISO → ядро → `aios-init` PID 1 → `/sfs-up.sh` → X.org на VT7 (`:0`) →
  ядерный TUI на tty1. Нажмите `W` в TUI → `aios-gui` находится по `PATH` и
  наследует `DISPLAY=:0`, открывая дашборд (программный рендер llvmpipe;
  WebKitGTK не нужен).
- `AIOS_DATA_DIR` указывает на `/tmp/.aios` (tmpfs), потому что корень squashfs
  read-only — чаты TUI/GUI живут в RAM в рамках сеанса.
- Автономный ядерный TUI (без X) по-прежнему работает: если корень юзерспейса
  не смонтировать, система остаётся в TUI-only-режиме и, как раньше, уходит в
  спасательный шелл.

### Верификация
- Сборка под Windows проверена для обеих конфигураций фич: `cargo build -p aios -p aios-gui`
  и `cargo test -p aios-gui --bin aios-gui --no-default-features --no-run`.
- `cargo test -p aios --bin aios` — 14 passed, `aios-gui` — 18 passed,
  `aios-webview` — 7 passed; `cargo clippy --workspace --all-targets` — 0
  предупреждений (исправлен пред-существующий `needless_range_loop` в `ui.rs`),
  `cargo fmt --all --check` чисто.
- Linux-сборку live (X-стек, линковка eframe/winit в шаге [0] контейнера) нужно
  прогнать на Linux/macOS-хосте через `scripts/build-live-iso.sh`.

## v2.31.5 — Перенос строк в окне вывода Shell / AI Console TUI (2026-09-14)

### Исправлено
- **Длинные строки больше не обрезаются** в едином TUI `aios`: `draw_shell_tab` и `draw_ai_output` (`aios/src/tui/ui.rs`) теперь переносят вывод по ширине панели вместо обрезания по правому краю. `wrap_line` переписан со счётчика символов на **splitter по ширине отображения** через `unicode-width`, поэтому многобайтовый текст (кириллица, CJK, эмодзи) переносится по правильной ширине терминала, а комбинируемые знаки не отрываются от базового символа. В Cargo.toml пакета `aios` добавлен `unicode-width = "0.2"` (уже был в дереве через ratatui/crossterm; новых записей в lock нет).

### Верификация
- Новый юнит-тест `wrap_line_wraps_at_display_width` покрывает ASCII-чанки, кириллицу (ширина 1), CJK (ширина 2 на символ), комбинируемые знаки и краевой случай `width == 0`; все 5 `render_smoke_tests` проходят, `cargo clippy -p aios` — 0 предупреждений, `cargo fmt --check` чисто.

## v2.31.4 — Скрипт сборки ISO для Linux/macOS + переключатель offline (2026-09-10)

### Добавлено
- **`scripts/build-live-iso.sh`** — Linux/macOS-аналог PowerShell-обёртки: запускает `live/build.sh` в `rust:alpine` точно так же (`/src`, `/work`, cargo-реестр хоста), автоопределяет `docker` vs `podman` (`PODMAN=1` принудительно podman), выводит путь/размер/SHA256 ISO. Каталог реестра задаётся через `CARGO_REGISTRY_DIR` (по умолчанию `~/.cargo/registry`).
- **`live/build.sh`** — `CARGO_NET_OFFLINE` стал переопределяемым: `CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"` сохраняет offline-поведение по умолчанию для Windows-обёртки, но позволяет онлайн-хостам задать `CARGO_NET_OFFLINE=false` и не предзаполнять реестр.

### Сборка на другой машине
```
git clone https://github.com/uni-aios-dev/aios-core.git
cd aios-core
./scripts/build-live-iso.sh            # docker/podman, зависимости из сети
# или полностью offline с предзаполненным реестром:
CARGO_NET_OFFLINE=true ./scripts/build-live-iso.sh
# Windows (нужен Docker Desktop + VT-x в UEFI): scripts/build-live-iso.ps1
```
Результат: `live/out/aios-live.iso` (гибридный BIOS+UEFI, заливка через Rufus/Ventoy).

### Верификация
- Скрипт проверен на подводные камни `set -e`; `git update-index --chmod=+x`. Правок Rust нет.

## v2.31.3 — Подтверждение опасных действий в Studio (2026-09-10)

### Добавлено
- **Диалог второго шанса** (`aios-studio`): модальное окно (`#confirm-overlay`) с иконкой-предупреждением, текстом сообщения и кнопками Cancel / Proceed (Enter подтверждает, Esc отменяет) теперь показывается перед любым потенциально деструктивным действием:
  - **Командная палитра** — промпты, содержащие `kill / terminate / unload / stop / remove / delete / compact / free`, требуют подтверждения до отправки интента.
  - **Кнопка "Stop" в таблице блоков** — выгрузка теперь идёт через `unloadBlock(name)` с именованным подтверждением.
  - **Быстрое действие "Compact Memory"** дашборда — идёт через `compactMemory()` с предупреждением о системном применении.
  - **"Run" в билдере воркфлоу** — если воркфлоу содержит шаги `kill`, `unload_block` или `compact`, перед выполнением выводится список всех деструктивных шагов (метка + промпт) и один запрос на подтверждение.
- Раньше все три точки входа (палитра, быстрые действия, Stop блока) исполняли деструктивные операции одним кликом; у билдера воркфлоу защиты не было вовсе.

### Верификация
- `node --check aios-studio/app.js` — проходит; в этом релизе правок Rust нет.

## v2.31.2 — Живой мост и ядро в GUI (2026-09-10)

### Добавлено
- **`Priority::from_name`** (`aios-process-mgr::task`) — парсинг приоритетов без учёта регистра, включая `"default" → Normal`; используется парсером цели `AdjustPriority` (+2 теста).
- **`BlockRegistry::swap_binary(id, binary, version)`** (`aios-block-mgr::registry`) — атомарная замена бинарника/версии с сохранением id и пересчётом хэша; базовый примитив для hot-swap в мосте и GUI (+2 теста).
- **Реальная реализация интентов моста** (`aios-bridge::server`): `AdjustPriority` (парсит строку `pid + priority`), `HotSwap` (читает `<name>_<version>.wasm` с диска, `LiveUpdateEngine::perform_swap` → `registry.swap_binary`), `WorkflowExecution` (последовательное рекурсивное исполнение шагов) и настоящая производная метрика **CPU** (`running_count / (cores × 2)`). Работают на собственных экземплярах `LiveUpdateEngine`/`IpcBus` в `BridgeContext` (+7 тестов).
- **WorkflowExecution в LLM-классификаторе** (`aios-bridge::intent_engine`) — `parse_llm_response` теперь декодирует `{"intent":"WorkflowExecution","steps":[...]}`, вариант упомянут в промпте классификатора.
- **Аутентификация WebSocket-телеметрии** — `/ws/telemetry` принимает опциональный `?token=<session>`, проверяемый слоем `auth` моста, когда пользователи существуют; маршрут остаётся в allowlist посредника, проверка выполняется внутри обработчика.
- **Живое ядро для GUI** (`aios-gui::runtime::GuiRuntime`) — настоящие `Scheduler` (round-robin, aging 5000 мс, слайс 100 мс), `BlockRegistry` с нативными модулями и `boot_discover` из `AIOS_BLOCKS_DIR`, `Watchdog` (генератор heartbeat раз в 1 с, секрет `aios_gui_secret`), общая шина `IpcBus`, которую питают реальные OS-thread процессы ядра (`ai_orchestrator`, `io_handler`, `health_monitor`, `telemetry_agg`) через `spawn_real_process`/`TerminateFlag`/`SuspendFlag`, а также `LiveUpdateEngine`, `HotReloader` и локальный `BlockMarketplace` (репозиторий `official` с 4 внутренними предложениями). Потоки стартуют только из `start_runtime()` (вызов в `main`), не в тестах; тестовые сборки используют уникальный временный каталог блоков (+5 тестов).
- **Действия GUI на реальных данных** (`aios-gui::app`) — список процессов/RAM/IPC-трафик/состояние watchdog обновляются из рантайма каждые 250 мс; `kill/suspend/resume` управляют планировщиком; `load/unload/update/uninstall` работают с реальным хранилищем и реестром; Hot-Swap выполняет live-update swap из установленной копии в store и рисует панель истории свопов во вкладке Blocks; установка пишет настоящие `<name>_<version>.wasm` + sidecar-манифесты.
- **Токен WS в `aios-studio`** — `app.js` добавляет `?token=<сохранённая сессия>` к URL телеметрического WebSocket.
- Связи крейтов: `aios-bridge` теперь зависит от `aios-ipc` + `aios-live-update`; `aios-gui` — от `aios-store` + `aios-live-update` + `aios-block-mgr`.

### Верификация
- `cargo test -p aios-process-mgr` (75), `-p aios-block-mgr`, `-p aios-bridge` (14) и `-p aios-gui` (18) — все зелёные; `cargo clippy --workspace` **0 предупреждений**; `cargo fmt --all` применён.

## Дополнение к v2.31.1 — скрипты сборки Live-ISO на Windows (2026-09-09)

### Добавлено
- **`scripts/fix-wsl2.ps1`** — повышенный (elevated) провижинер WSL2-бэкенда Docker Desktop на Windows-хосте (параметр `-LogPath`, лог через `Start-Transcript`, т.к. внешний перенаправление через UAC-элевацию ненадёжно). Шаги: (1) включение опциональных функций `Microsoft-Windows-Subsystem-Linux` и `VirtualMachinePlatform` (DISM); (2) установка ядра WSL2 через `wsl --update` → `wsl --install --no-distribution` → фолбэк ручным MSI с `aka.ms/wslkernel` (проверка `C:\Windows\System32\lxss\tools\kernel`); (3) чтение состояния виртуализации прошивки и предупреждение, если VT-x выключен; (4) запуск Docker Desktop и ожидание движка.
- **`scripts/build-live-iso.ps1`** — Docker-обёртка над `live/build.sh` на Windows: проверка движка, pull `rust:alpine`, монтирование репозитория в `/src`, каталога `live/` в `/work` и host-реестра `~/.cargo/registry` в `/usr/local/cargo/registry` (сборка идёт с `CARGO_NET_OFFLINE=true`), запуск `sh /work/build.sh`, затем вывод пути к ISO / размера / SHA256.
- Оба скрипта **намеренно чистый ASCII**: PowerShell 5.1 на этой машине декодирует BOM-less UTF-8 `.ps1` как ANSI-кодовую страницу, и не-ASCII байт (например, тире `—`, чей хвостовой UTF-8 байт `0x94` в CP1252 декодируется как `"`) ломает строковые литералы в ошибки `MissingEndCurlyBrace`.

### Аппаратное предусловие (этот тестовый стенд)
- Docker Desktop также требует **Intel VT-x, включённый в UEFI/BIOS**: стенд загружается с `VirtualizationFirmwareEnabled: False`, поэтому у WSL2-ВМ нет аппаратной виртуализации, даже когда функции и ядро установлены (`wsl --update` → `0x8024001e`). `fix-wsl2.ps1` обнаруживает и сообщает об этом. После включения VT-x и перезагрузки повторно запустите `scripts/fix-wsl2.ps1`, затем `scripts/build-live-iso.ps1`.

### Верификация
- Оба скрипта: `[System.Management.Automation.Language.Parser]::ParseFile` → parse OK; нет байтов > 0x7F.
- Elevated-прогон исправленного `scripts/fix-wsl2.ps1` на этом хосте: функции включены (перезагрузка отложена), путь с MSI-ядром выполнен, проверка виртуализации корректно сообщила о выключенном в прошивке VT-x, Docker Desktop запущен, но движок остаётся недоступен до перезагрузки.

## v2.31.1 — Надёжность переключения вкладок TUI, регрессионный каркас, фикс e2e-авторизации моста (2026-09-08)

### Исправлено
- **Ядерный TUI больше не «сваливается в кучу» при переключении вкладок на низком окне.** Вкладка System & HW считает позицию шкалы RAM как `chunk.y + chunk.height - 3`; на малых высотах ratatui отдаёт `chunk.height == 0` (констрейнты 9+8+10 превышают панель), поэтому шкала прыгала в строку `0` и рисовалась **поверх полосы статуса** — тот самый артефакт «всё в кучу». Позиция шкалы теперь ограничена `saturating_sub` и рисуется только при достаточной ширине — она больше не может покинуть левую панель.
- **Полоса статуса перестала обрезаться по словам.** Старая компоновка из фиксированных сегментов сжималась пропорционально (констрейнты `Length` — жёсткие равенства; `Flex::Start` влияет только на спейсеры), обрезая заголовки до `Network & Stor` / `Blocks & Sv`. `draw_status_bar()` теперь рисует один `Paragraph` из `Line` со стилизованными `Span` (идиома Far/MC) — он обрезается только по правому краю терминала.
- **Упавший фоновый воркер бриджа больше не может убить TUI / оставить терминал в raw-режиме.** Паника хендлера при удержании `registry`/`scheduler` отравляла эти мьютексы, следующий `.lock().unwrap()` при отрисовке паниковал, и терминал оставался в raw-режиме. Добавлен отказоустойчивый к poisoning `locked()` (`app_state.rs`), на него переведены все locks путей отрисовки и хендлеров в `ui.rs`/`mod.rs`, а цикл `run()` обёрнут в `std::panic::catch_unwind`, который **всегда** восстанавливает терминал (выключение raw-режима, выход из alternate screen, возврат курсора) и возвращает `AIOS TUI crashed: …`.
- **`test_e2e_bridge_http_endpoints` снова зелёный.** Вызовы эндпоинтов написаны до введения web-авторизации в v2.30.0: `/api/v1/system/status`, `/workflow`, `/metrics`, `/intent` теперь защищены, а тест не слал токен. Тест теперь регистрирует пользователя (а если он уже есть на диске — логинится) и передаёт `Bearer`-токен. Остальное уже было зелёным; сюита воркспейса проходит полностью.
- **Hardware Inspector на вкладке 1 (System & HW) больше не сдвигается при каждом посещении.** Лента hot-plug тостов резервировала `min(toasts,4)+1` строк, вырастая с 1 до 5 строк на каждый новый тост и перетряхивая всю таблицу устройств под ней — при каждом переключении появлялась новая строка и контент прыгал. Лента теперь резервирует **фиксированный** блок из 5 строк, как только появляются тосты (показываются последние 4), так что таблица устройств стоит на месте, а новые тосты замениют старые на тех же позициях вместо сдвига компоновки.
- **Больше нет повторного «фантомного» провижининга на Windows.** На тестовой машине PnP-запись `USB 0000:0000 (unknown)` (устройство без какого-либо идентификатора) «флапала» каждые несколько секунд, порождая `WM_DEVICECHANGE` → полный re-detect → диф отпечатков → попытку провижининга → тост, и так по кругу — то самое «при каждом открытии вкладки 1 появляется новая строка». Три исправления: (1) `HardwareProfile::detect_usb` теперь отбрасывает записи `0000:0000` как артефакты энумерации (новый helper `is_identifiable_usb`, покрыт unit-тестами), и они не доходят до дифа отпечатков; (2) нативный hot-plug push коалесцируется в `HotplugMonitor` — залп событий вызывает не более одного скана за `poll_ms`, а не по одному на событие; (3) INFO-строки `HAL: Detected …` / `HAL: NVIDIA GPU detected` выводятся один раз за процесс вместо каждого rescan.
- **Оверлей справки F1 наконец рисуется в ядерном TUI.** `show_help` переключался по `F1`/`?`, но нигде не отрисовывался — нажатие F1 не давало никакого видимого результата, несмотря на метку «Help» в F-баре и описание оверлея в INTERFACE/ARCHITECTURE. `draw()` теперь рисует полноэкранный непрозрачный блок `AIOS Help` (глобальные + контекстные клавиши; фон затирается, чтобы текст не сливался). Поведение «удержания»: пока F1 зажат, оверлей остаётся открытым; закрывается по `F1`/`?`/`Esc`/`h`. Покрыто тестом `help_overlay_renders_on_all_sizes` (40×12…120×30).
- **Ручной re-probe по `F10` привязан в ядерном TUI.** Текст в инспекторе вкладки System & HW и доки INTERFACE уже обещали «press F10 to re-probe», но обработчика `F10` не было (метка в F-баре `Quit`, а выход и так на `q`). `F10` теперь вызывает `refresh_hw()` (полный `HardwareProfile::detect()` + rescan движка) на любой вкладке; метка в F-баре изменена `10Quit` → `10Rescan`, и render-тест проверяет её.
- Применён `cargo fmt --all` по `aios-bridge` (косметика, без изменения семантики).

### Добавлено
- `aios/src/tui/ui.rs` `#[cfg(test)] mod render_smoke_tests` на `TestBackend` (в ratatui 0.29 доступен всегда — фича-гейт не нужен), с `make_app()` (safe-mode `TuiApp::new`, `HwProfile`/`BridgeContext` собираются с нуля) и тремя тестами:
  - `all_tabs_render_without_panic_and_with_chrome` — все 7 вкладок × размеры 120x30 → 40x12; проверяет, что полоса статуса (версия/заголовок вкладки) живёт и ничего не паникует.
  - `net_and_shell_prompts_render_in_both_editing_modes` — переключение приглашений `net>`/`AIOS>`.
  - `poisoned_locks_do_not_break_rendering` — отравляет `registry` паникой в потоке, после чего рисует все вкладки (до `locked()` это паниковало).
- Хелпер `locked()`: `pub fn locked<'a, T>(m: &'a Mutex<T>) -> MutexGuard<'a, T>`, превращающий poisoning мьютекса в восстановление через `into_inner()`.

### Верификация
- `cargo test --workspace`: все 22 тест-бинарника зелёные (~500+ тестов), 3 подряд зелёных прогона e2e-теста моста.
- `cargo clippy --workspace`: 0 предупреждений. `cargo fmt --all --check`: чисто.

Файлы: `aios/src/tui/{ui,mod,app_state}.rs`, `tests/e2e_pipeline_test.rs`, `docs/{CHANGELOG,BUGS,INTERFACE,ARCHITECTURE}{,.ru}.md`.

## v2.31.0 — двухпанельный редизайн обоих TUI в стиле Far/MC (2026-09-08)

### Изменено
- **`aios-tui`** (`src/ui/`): новый тематический UI-модуль в классическом стиле Far Manager / Midnight Commander.
  - `theme.rs` — три палитры глубоко-синий/циан (`Far`, `Mc`, `Custom`) через `ThemeKind`, `From<ThemeKind>`, `Default`.
  - `status_bar.rs` — `draw_top_bar()`, `draw_bottom_keys()`, `fkey_line()`, `command_prompt()`, `titled_block()`, `far_layout()`.
  - `dual_panel.rs` — `draw_dual_panel()`, `inside_borders()`, `inset()`, `draw_modal()`.
  - `widgets/table_view.rs` — `draw_dense_table()`, `draw_bordered_list()`, `selection_bar_style()`, `truncate()`.
  - Хром `dashboard.rs` переписан на `far_layout()` + `draw_top_bar()` + двухпанельную основную + `command_prompt()` + `draw_bottom_keys()`; удалены `draw_header`/`draw_tabs`/`draw_footer`.
  - `main.rs` — `F10` добавлен как выход вместе с `q`.
- **`aios`** (ядерный TUI, `src/tui/ui.rs`): переоформлен в ту же Far-компоновку.
  - Новый `draw_status_bar()` (версия, активная вкладка, статус, uptime, tier, RAM, мост, sys-ссылка) вместо `draw_header`.
  - Новый `draw_main()` 55/45 двухпанельный: содержимое активной вкладки слева, журнал событий справа.
  - Новые `draw_events_panel()`, `prompt_line()` (`AIOS>_` / `net>_`), `fkey_bar()`.
  - Удалены старая панель вкладок, блок подсказок в подвале и нижняя компоновка `draw_logs`; строки `sys:`/net/help перенесены в верхнюю полосу статуса и правую панель.
- Оба TUI теперь используют одинаковый двухпанельный хром и идиому приглашения/клавиш F.

### Верификация
- `cargo clippy -p aios -p aios-tui -- -D warnings`: 0 предупреждений.
- `cargo fmt --all`: чисто.
- `cargo test -p aios`: 9 тестов зелёные; `cargo test -p aios-tui`: 54 теста зелёные (47 lib + 7 main).
- `cargo build -p aios -p aios-tui`: успешно.

Файлы: `aios-tui/src/ui/**`, `aios-tui/src/{lib,dashboard,main}.rs`, `aios/src/tui/ui.rs`, `docs/{INTERFACE,CHANGELOG}{,.ru}.md`.

## v2.30.0 — аутентификация Web + ужесточение CORS для AIOS Studio (2026-09-04)

### Что добавлено
- Новый `aios-bridge/src/auth.rs` (7 юнит-тестов) — автономная локальная аутентификация без внешнего крипто-сервиса:
  - Пользователи сохраняются в `<AIOS_DATA_DIR>/users.json` (fallback `aios_data`); пароли солятся (UUID v4) и растягиваются SHA-256 за 10 000 итераций, никогда не хранятся в открытом виде.
  - Сессионные токены — самоподписанный HMAC-SHA256 (RFC 2104, реализован поверх крейта `sha2`) с раскладкой `header.payload.signature` и сроком жизни 12 часов.
  - `AuthStore::{register, login, bearer_user}`; секрет моста из env `AIOS_AUTH_SECRET` (fallback — производная от пути data dir).
- `aios-bridge/src/dto.rs` — новые `RegisterRequest`, `LoginRequest`, `AuthResponse`, `MeResponse`.
- `aios-bridge/src/server.rs`:
  - `BridgeContext.auth: AuthHandle` (`Arc<Mutex<AuthStore>>`), инициализируется из `AIOS_DATA_DIR`; если хранилище не открыть — безопасный fallback в памяти.
  - Эндпоинты `POST /api/v1/auth/register`, `POST /api/v1/auth/login`, `GET /api/v1/auth/me`.
  - Middleware `require_auth` защищает всю поверхность `/api/v1/*`, кроме публичных auth/health/sys-status маршрутов и статики; имя аутентифицированного пользователя пробрасывается через request extensions.
  - CORS ужесточён: по умолчанию `CorsLayer::never()` (UI и API на одном origin, кросс-домен не нужен) либо один origin из `AIOS_CORS_ORIGIN`; ранее любой сайт мог вызывать мост.
- `aios-studio` (веб-интерфейс): экран входа/регистрации (`.auth-overlay`/`.auth-card`/табы), токен в `localStorage` (`aios_token`), обёртка `apiFetch()` с заголовком `Authorization: Bearer`, автоматический повторный вход при 401, бейдж пользователя + кнопка выхода в сайдбаре. Все существующие `fetch`-вызовы переведены на `apiFetch`.

### Известное ограничение
- Rust-сборка НЕ проверена на этой машине: нет MSVC `link.exe` (установщик VS Build Tools выходит с кодом 87, без логов). Сделан ревью кода + логическая проверка компиляции, но `cargo build`/`cargo test`/`clippy` нужно перезапустить на машине с рабочим линкером для подтверждения слияния.
- `/ws/telemetry` намеренно оставлен публичным (аутентификация WebSocket — следующий шаг), отдаётся только телеметрия RAM/CPU.

Файлы: `aios-bridge/src/{auth,server,dto,lib,error}.rs`, `aios-studio/{index.html,style.css,app.js}`, `docs/{CHANGELOG,BUGS,INTERFACE,ARCHITECTURE,TODO}{,.ru}.md`.

## v2.29.1 — фикс «мигающего» `test_runner_recovery_after_heartbeat` (2026-08-23)

### Исправлено
- `aios-watchdog/src/runner.rs`: тест `test_runner_recovery_after_heartbeat` гонял с фазой тиков фонового потока — если под нагрузкой тик запаздывал, hb2 приходил, пока состояние ещё `Suspended`, а из `Suspended` heartbeat не возвращает `Monitoring` по дизайну (`watchdog.rs` восстанавливает только из `Recovering/SafeMode/Warned`). Теперь тест ждёт `Monitoring` до 2 с, отправляя heartbeat с растущим sequence каждые 50 мс; первый heartbeat после перехода `Suspended → Recovering` завершает восстановление при любой фазе тиков.

### Верификация
- 5 подряд зелёных прогонов `cargo test -p aios-watchdog --lib`; полный прогон воркспейса **1417 тестов зелёные**; `cargo clippy --workspace`: **0 предупреждений**; `cargo fmt --all`: чисто.
- QEMU smoke: BIOS-образ собран OK (`scripts/qemu-smoke.ps1`); рантайм-проверки пропущены на этой машине (не установлен qemu-system-x86_64).

Файлы: `aios-watchdog/src/runner.rs`, `docs/{BUGS,CHANGELOG}{,.ru}.md`.


## v2.29.0 — aios-sys-control (Wi-Fi/раскладки/питание/keyring) + вехи ядра M3/M4 (2026-08-23)

### Что добавлено
- Новый крейт `aios-sys-control` (5 модулей, 47 юнит-тестов) — системная управляющая плоскость, общая для TUI/GUI/bridge:
  - `dhcp.rs` — полная сборка/разбор DHCP Discover/Request/Ack по wire-формату (magic cookie, опции 53/54/51/1/3/6/255).
  - `net_manager.rs` — `NetManager` поверх `WifiBackend::Simulated` (3 сети: `aios-lab-5g` WPA3 Ghz5 −42 dBm, `home-net` WPA2 Ghz24, `coffee-shop` Open) или `WifiBackend::Host` через `netsh wlan`; scan/connect/disconnect/status + сохранение DHCP lease; `SysControlHub` (tokio RwLock), агрегирующий Wi-Fi + раскладку + питание в `SysStatusSnapshot` с однострочным `status_line()` (`[Wi-Fi: ssid] [RU/EN] [BAT+: 84% | 48 °C] [LLM: cloud]`).
  - `input_i18n.rs` — `LayoutManager`: пары EN/RU, хоткеи `alt_shift`/`ctrl_shift`/`cmd_space`, переопределения по окнам, детект переключения в `feed_key`, `status_segment()` (активная раскладка первой).
  - `power_mgr.rs` — `PowerBackend::{Mock,Host}` с сэмплингом (linux sysfs thermal zones; Windows-заглушка), `ThermalGovernor` с гистерезисом 80/70 °C и решениями `ThrottleDecision::{KeepCurrentBackend,MoveToCloud(Groq),ReturnToLocal}`, `PowerManager::set_mock()` для детерминированных тестов.
  - `keyring.rs` — `KeyringVault` на redb: AES-256-GCM (nonce||ct), canary-запись для проверки мастер-пароля, PBKDF2-HMAC-SHA256 120k раундов, привязка ключа к TEE (`SealingKey::derive(b"aios-keyring-v1", platform_id)`), `change_master_password` перешифровывает все секреты.
- Интеграции: sys-строка статуса в панели логов TUI + хоткей `l` (переключение раскладки); сегменты в top-bar GUI с обновлением раз в 2 с через current-thread runtime; bridge REST `GET /api/v1/sys/status`, `GET /api/v1/sys/wifi/scan`, `POST /api/v1/sys/wifi/connect`, `POST /api/v1/sys/layout`.
- `tests/sys_control_tests.rs` — 32 интеграционных теста: wire-формат DHCP, потоки имитируемого Wi-Fi (неверная фраза, открытая сеть, отключение, persist lease между перезапусками), переключение раскладок + оконные переопределения, циклы термал-гувернёра (нагрев→облако→охлаждение→локально), жизненный цикл keyring (store/get/list/delete/change-master/неверный пароль/перепривязка TEE), hub end-to-end, JSON-сериализация snapshot.
- Веха ядра 3 (вытеснение): новый `sched.rs` — round-robin-планировщик по тикам PIT (переключение каждые TIMER_HZ/4 тиков), frame-copy переключение контекста внутри ISR с сохранением полного trap-frame, спавн ring-0 worker-потока; новый `user.rs` — две ring-3 программы в виде сырого машинного кода (циклы int 0x80 send/recv), user-мапинг через `map_page(user=true)` (CODE_BASE 0x40000000, STACK_TOP 0x7F000000, 4 страницы стека); `gdt::USER_CS=0x18|3`, `USER_DS=0x20|3`.
- Веха ядра 4 (IPC ядра): новый `ipc.rs` — почтовые ящики на pid (MAX_PID=4 × MAILBOX_DEPTH=16 кольцевых буфера), диспетчер syscall `SYS_SEND`=1/`SYS_RECV`=2, заголовок пакета `IpcPacketHeader{src,dst,kind,len}` зеркалит `aios_core::ipc_protocol`; запись IDT 128 получает вентиль DPL-3 с флагами 0xEE; ветка таймера ISR вызывает `sched::tick(frame)`, вектор 128 — `ipc::syscall(frame)`; idle-цикл печатает `[stats] switches=N ipc_sent=M ipc_recv=K` каждые 5 с.
- QEMU-инструментарий доказательства: `scripts/qemu-smoke.ps1` собирает BIOS-образ headlessly (режим `AIOS_SKIP_QEMU=1` добавлен в `aios-kernel-run`), грузит его в QEMU без дисплея, пишет COM1 в лог и проверяет четыре proof-строки (вход в ring3, IPC-трафик, переключения планировщика, вытеснение kernel-worker); при отсутствии QEMU завершается кодом 2 с понятным сообщением.

### Исправленные баги
- `NetManager::status()` был async и держал std MutexGuard → future не Send через tokio::spawn в TUI; стал синхронным.
- `SysControlHub.net` переведён со std Mutex на tokio RwLock, чтобы axum-хендлеры возвращали Send-futures.
- Диспетчер syscall ядра брал src-pid из `frame.cs` (селектор GDT) — теперь берёт `crate::sched::current_pid()`.
- DHCP `craft()` добавлял терминатор 255 до того, как тестовые опции были дописаны; убран, чтобы парсинг опций оставался точным.

### Верификация
- **1417 тестов зелёные** в 94 наборах (unit + integration + doc-tests), `cargo clippy --workspace --all-targets`: **0 предупреждений**, `cargo fmt --check`: чисто.

Файлы: `aios-sys-control/*`, `tests/sys_control_tests.rs`, `aios/src/tui/{app_state,mod,ui}.rs`, `aios-gui/src/app.rs`, `aios-bridge/src/server.rs`, `aios-kernel/src/{ipc,sched,user}.rs` + `{main,interrupts,idt,gdt}.rs`, `aios-kernel-run/src/main.rs`, `scripts/qemu-smoke.ps1` (новый), `docs/{SCHEME,TODO}{,.ru}.md`.


## v2.28.1 — полный аудит воркспейса + схема программы и карта функций (2026-08-22)

### Что добавлено
- Полный аудит проекта (`docs/AUDIT.ru.md` + `docs/AUDIT.md`): сборка OK, `cargo clippy --workspace --all-targets` — 0 предупреждений, `cargo fmt --check` — чисто, `cargo test --workspace` — **1338 пройдено / 0 упало** в 91 наборе; срез кодовой базы: 244 файла `.rs`, ~59 400 строк, таблица файлов/строк/тестов по крейтам.
- Новая схема программы с картой функций (`docs/SCHEME.ru.md` + `docs/SCHEME.md`): карта слоёв всех крейтов, порядок загрузки бинарника `aios`, диаграмма потока IPC, таблицы модулей/функций по крейтам (фундамент, подсистемы ядра, службы, веб-стек, слой ИИ), таблица REST-эндпоинтов `aios-bridge`, статус вех bare-metal-микроядра, карта покрытия интеграционными тестами.
- Исправлен баг: `tests/stress_test.rs::test_stress_rt_scheduler_500` «мигал» на загруженной машине ("RT scheduling took 2.0974127s (>2s)") — жёсткий порог 2 с по wall-clock нарушал правило двойных порогов debug/release; теперь 5 с при `cfg!(debug_assertions)`, 2 с в release. Повторный прогон набора зелёный (11/11).
- Гигиена дорожной карты: Phase 46 (`aios-autohal`) отмечена выполненной в `TODO.md`/`TODO.ru.md` — все подпункты вышли в v2.22.0–v2.25.0, но родительская галочка осталась открытой.
- Файлы: `tests/stress_test.rs`, `docs/{AUDIT,SCHEME}{,.ru}.md` (новые), `docs/{CHANGELOG,BUGS,TODO}{,.ru}.md`, `docs/ARCHITECTURE{,.ru}.md` (ссылки see-also).

## v2.28.0 — aios-kernel, веха 2: paging + куча ядра (2026-08-15)

### Что добавлено
- `aios-kernel` получил собственное ядро paging: обход таблиц страниц, который читает активные PML4/PDPT/PD/PT через карту физической памяти загрузчика (`memory::translate`, большие страницы поддерживаются), плюс `memory::map_page`/`unmap_page`, выделяющие кадры для таблиц по требованию и сбрасывающие TLB через `invlpg`.
- Новый модуль `memory`: `init` строит bump-аллокатор кадров по `Usable`-регионам из boot info (постраничное выравнивание, до 16 регионов); `alloc_frame` выдаёт отдельные 4 КиБ кадры; `selftest` мапит тестовую страницу по `0xFFFF880000000000`, пишет/читает 64-битный паттерн, проверяет `translate`, затем делает unmap и проверяет, что страница исчезла.
- Новый модуль `heap`: куча ядра 2 МиБ по `HEAP_START = 0xFFFF840000000000`, замаплена страница за страницей через `memory::map_page`; `#[global_allocator]` free-list аллокатор (first-fit со сплитом, коалесценцией с головным блоком и spin-lock) позволяет использовать типы из `alloc`-крейта (`Box`, `Vec`, `String`) внутри ядра. `heap::init_heap` создаёт начальный свободный блок, `heap::test_heap` выделяет `Vec<u64>` на 1000 элементов, `String`, `Box<f64>` и стресс-цикл из 200 коротких строк.
- `kernel_main` теперь инициализирует memory manager и кучу между вехами 0 и 1; в лог попадают `memory manager init, usable regions = N`, `paging selftest OK.`, результаты кучи и `Milestone 2: paging + kernel heap online.`
- Проверено под QEMU: `[serial] translate vga=0xNone kernel=0xSome(1013150) heap_before=0xNone`, `[serial] paging selftest OK.`, `[serial] heap: Vec<u64> 1000 elems, sum=999000`, `[serial] heap: String 'heap string ok'`, `[serial] heap: Box<f64> 3.25`, `[serial] heap: stress 200 strings len_sum=5100, final Vec sum=1498500`, после чего веха 1 по-прежнему загружается с `tick 1s/2s/...`.

### Исправленные баги
- Free-list аллокатор кучи возвращал полезную нагрузку выделенного блока, не записав в заголовок фактический размер выделения — в заголовке оставался полный (досплитовый) размер, поэтому `dealloc` вычислял коалесценцию с неверным размером и портил free list (впервые проявилось как мусорная сумма `Vec`: `18446198715943183352` вместо `999000`). Исправлено записью точного размера (`needed`) в `(*block).size` сразу после решения о сплите.
- Файлы: `aios-kernel/src/{main,memory,heap}.rs`, `docs/*`.



## v2.27.0 — aios-kernel, веха 1: прерывания работают (GDT/TSS, IDT, PIC, PIT, клавиатура) (2026-08-15)

### Что добавлено
- `aios-kernel` получил полный стек прерываний x86_64: GDT на 7 записей с 64-битным TSS (double-fault IST), IDT на 256 записей, привязанную к ассемблерным стабам векторов, ремап 8259 PIC на `0x20`/`0x28`, таймер PIT на 100 Гц и обработку IRQ клавиатуры PS/2.
- Новые модули: `gdt` (GDT + TSS, `lgdt`/`reload_segments`/`ltr`), `idt` (256 гейтов из `aios_handler_table`), `interrupts` (диспетчер `aios_handle_interrupt`, `init_pic`, `init_pit`, `pic_eoi`, таблица скан-кодов), `port` (`outb`/`inb`/`io_wait`).
- `build.rs` генерирует `irq_stubs.S`: 256 стабов на вектор плюс `aios_interrupt_common` (сохранение/восстановление кадра, вызов C-обработчика). Таблица хендлеров лежит в `.data.rel.ro` (с `.hidden`), стабы векторов и общий путь — в `.text`.
- `kernel_main` теперь устанавливает GDT/TSS, IDT, PIC и PIT, выполняет `sti` и входит в idle-цикл, который печатает `tick Ns` каждую секунду и декодирует скан-коды клавиатуры (`key 'x' (0xNN)`).
- Смоук-тест вехи 1 проходит под QEMU: `[serial] Milestone 1: interrupts online.`, затем `tick 1s/2s/...`; введённые через монитор QEMU (`sendkey h`) клавиши печатаются как `[serial] key 'h' (0x23)`.

### Исправленные баги
- `Descriptor { limit, base }` в `gdt.rs`/`idt.rs` был `#[repr(C)]`; поле `u64` базы оказывалось на смещении 8, а `lgdt`/`lidt` читают 10-байтовый дескриптор как limit на 0 и базу на 2, поэтому база GDTR/IDTR получалась как `padding + первые два байта базы` (например, `0xd960` вместо `0x1000001d960`). Итог: любая загрузка сегментов/IDT через новую GDT фолтила (`#GP` на `lretq`/`mov ds`, `#DF` при доставке по IDT, тройной фолт). Исправлено `#[repr(C, packed)]` и `addr_of_mut!` для поля дескриптора.
- Блоки `global_asm!` склеиваются в один ассемблерный поток; директива `.section .data.rel.ro` из сгенерированного `irq_stubs.S` «протекала» в следующий `global_asm!`, помещая код `aios_reload_segments` в секцию данных. Исправлено явным `.text` в начале ассемблера модуля `gdt`.
- Дальний возврат для перезагрузки CS (`push 0x08; ... retfq`) был не нужен — загрузчик уже запускает ядро с CS=`0x08`/SS=`0x10`, которые после `lgdt` резолвятся в собственные дескрипторы ядра — и он фолтил, пока GDT была сломана. Заменён на простую перезагрузку DS/ES/FS/GS в `0x10`.
- `aios_handler_table` изначально лежала в `.rodata`; абсолютные релокации там не линковались. Перенесена в `.data.rel.ro` с `.hidden`, чтобы релокации применялись загрузчиком при загрузке (проверено: `table[0]=0x10000017500` в рантайме).
- Файлы: `aios-kernel/build.rs`, `aios-kernel/src/{main,gdt,idt,interrupts,port}.rs`, `docs/*`.



### Что добавлено
- Новый крейт `aios-kernel` (`no_std`, `#![no_main]`, `x86_64-unknown-none`): новый голый микроядрe. Точка входа через `bootloader_api::entry_point!`, собственный `halt_loop` panic-handler, драйвер последовательного порта COM1 `serial` (блокирующий опросный UART через `outb`/`inb`) и консоль `vga` (текстовый буфер 80×25, `VGA_WRITER` под spin-lock).
- Новый крейт `aios-kernel-run`: собирает ядро, создаёт BIOS-образ диска через `bootloader::BiosBoot::new(...).create_disk_image(...)`, находит `qemu-system-x86_64` и запускает его с `-serial stdio -display none -no-reboot`.
- Смоук-тест вехи 0 проходит под QEMU: `[serial] AIOS kernel booting...`, `memory regions = 10`, `physical memory offset = 0x28000000000`, `framebuffer = 1280x720`, `rsdp = 0xf52e0`, `[serial] Milestone 0 OK.` — последовательная и VGA консоль работают.

### Найденная причина (тройной фолт VGA)
- Первая попытка загрузки заканчивалась тройным фолтом. Дефолтный `Mappings` загрузчика маппит ядро, boot info, стек и кадровый буфер, но задаёт `physical_memory: Option::None`, поэтому нижняя физическая память не отображена. Цикл очистки VGA в ядре писал в текстовый буфер по физическому адресу `0xB8000`, который не был отображён → page fault (CR2`=0xE0` пришёл из выборки дескриптора IDT по базе 0, т.к. IDT ещё не установлен) → double fault → triple fault.

### Исправление
- `aios-kernel/src/main.rs`: `BOOTLOADER_CONFIG` включает `config.mappings.physical_memory = Some(Mapping::Dynamic)` и передаётся в `entry_point!(kernel_main, config = &BOOTLOADER_CONFIG)`; `kernel_main` читает `physical_memory_offset` и передаёт его в `vga::vga_init`.
- `aios-kernel/src/vga.rs`: у `VgaWriter` появилось поле `buffer_addr`; `vga_init(offset)` перенаправляет его на `0xB8000 + offset`, так что буфер VGA доступен через карту физической памяти загрузчика.
- Файлы: `aios-kernel/src/{main,vga}.rs`, `aios-kernel-run/src/main.rs`, `Cargo.toml` (участники workspace), `docs/*`.

## v2.25.2 — Исправлен VRAM «4.0 GB» для видеокарт больше 4 ГиБ (2026-08-14)

### Причина
- Ядерный TUI (`aios`) верно определял модель видеокарты, но показывал 4.0 GB VRAM для RTX 3060 на 12 ГБ. `hw_probe::probe_gpu` брал VRAM из WMI-поля `win32_VideoController.AdapterRAM` (32-битное): драйверы NVIDIA отдают «завёрнутое»/усечённое значение для карт больше 4 ГиБ (RTX 3060 возвращает 4293918720 = 0xFFF00000, т.е. 4.0 ГиБ минус 1 МиБ). Существующая проверка на 0xFFFFFFFF покрывала только «неизвестное» значение, а не заворот, поэтому TUI показывал 4.0 GB, тогда как GUI/HAL корректно отдавал 12288 MB.

### Исправление
- `probe_gpu` теперь сначала использует `aios_hal::hardware::HardwareProfile::detect()`, который читает реальный VRAM через `nvidia-smi --query-gpu=memory.total` (в МиБ). Путь через WMI `AdapterRAM` оставлен только как запасной источник имени.
- Добавлен конвертер `gpu_from_hal` (vram_mb → байты/ГиБ) с регрессионными тестами.
- Тесты: +3 в `hw_probe` (`hal_gpu_vram_mb_is_converted_to_gi_bytes`, `hal_gpu_without_vram_reports_zero_gib`, `wmi_adapterram_wrap_no_longer_reaches_the_tui`). Clippy без предупреждений, `cargo fmt` чист.
- Файлы: `aios/src/hw_probe.rs`, `docs/*`.

## v2.25.1 — Исправление паники вложенного runtime в синхронных async-обёртках (2026-08-14)

### Корневая причина
- Ядро TUI (`aios`) работает на главном потоке `#[tokio::main]`. Стартовое обеспечение оборудованием (`AutohalEngine::rescan` → `provision_blocking`) и каждая последующая синхронная обёртка создавали свежий tokio-runtime и вызывали `block_on` изнутри уже работающего runtime, аварийно завершаясь с `Cannot start a runtime from within a runtime` сразу после HAL-детекции (`HAL: NVIDIA GPU detected … Detected 16 cores`).

### Исправление
- Новый хелпер `aios_core::runtime::block_on_future`: вне runtime создаёт свежий runtime; внутри multi-thread runtime паркует текущий воркер через `block_in_place` и блокируется на существующем handle (работает и для не-`Send` футур, например заимствующей не-`Send` `AutohalEngine`); внутри single-thread runtime откатывается на свежий runtime (в кодовой базе такого пути нет).
- `AutohalEngine::provision_blocking`, `DriverFetcher::sync_get`/`find_driver_sync` (aios-autohal) и `StoreManager::block_on` (aios-store) теперь идут через хелпер, так что и стартовый проход обеспечения, и поиск/установка в магазине TUI больше не паникуют внутри `#[tokio::main]`.
- `aios-core` получает зависимость `tokio` для моста runtime на уровне фундамента.
- Тесты: +3 — `provision_blocking_is_safe_inside_tokio_runtime` (регрессия ровно на эту панику, multi-thread `#[tokio::test]`), `runs_from_plain_thread` и `runs_inside_multi_thread_runtime_without_nesting` (aios-core). Workspace: 1335 тестов проходят, clippy — ноль предупреждений, `cargo fmt` чист.
- Файлы: `aios-core/src/{runtime,lib}.rs`, `aios-core/Cargo.toml`, `aios-autohal/src/{engine,fetcher}.rs`, `aios-store/src/manager.rs`, `docs/*`.

## v2.25.0 — Нативные push-уведомления hot-plug (2026-08-14)

### `native.rs` (aios-autohal)
- Новый нативный push-слушатель `NativeHotplugMonitor`: ядро сообщает AIOS *сразу*, когда дерево устройств движется, поэтому полный `HardwareProfile::detect()` + диф отпечатков запускается ровно тогда, когда это гарантированно полезно, а не по истечении следующего тика сигнала/опроса (каденция v2.24.1, по умолчанию 250 мс).
- **Windows**: скрытое message-only окно + `RegisterDeviceNotificationW` (все классы device-interface). `WM_DEVICECHANGE` с `DBT_DEVICEARRIVAL` / `DBT_DEVICEREMOVECOMPLETE` будит выделенный поток message-pump, который передаёт монитору грубое `NativeEvent` (`added` + `BusHint`).
- **Linux**: сокет `NETLINK_KOBJECT_UEVENT` (multicast-группа 1) разбирает uevents `add`/`bind`/`change`/`remove`/`unbind`; имя подсистемы классифицируется в `BusHint`. Чистый FFI на `libc`, завязан на `cfg(target_os = "linux")`.
- `BusHint` (Usb/Pci/Nvme/Storage/Other) позволяет монитору игнорировать посторонний шум (дисплеи, звук, HID) без оплаты полного сканирования. Нативный слой осознанно **не** строит отпечатки сам — он лишь вовремя запускает авторитетный `HardwareProfile::detect()`.
- `HotplugConfig` получает `native_enabled` (по умолчанию `true`); `false` форсирует чистый путь опроса/дешёвого сигнала (например, окружения без нативного источника). `HotplugMonitor::start` дренирует нативные события каждый тик; любое релевантное событие сразу запускает полное пере-определение, дешёвый сигнал и страховочная сетка `poll_ms` остаются запасным вариантом.
- Чистое завершение: `HWND` публикуется сразу после создания окна, поэтому `Drop` шлёт `WM_CLOSE` (pump выходит, поток джойнится); ограниченное ожидание в `Drop` убирает стартовую гонку, где `WM_CLOSE` мог бы потеряться, а ограниченный join утекает «заклинивший» слушатель вместо зависания вызывающего.
- Тесты: +3 в `hotplug.rs` (`native_monitor_starts_and_stops_cleanly` — реальный PnP-слушатель на Windows и проверка появления скрытого окна, `disabled_native_falls_back_to_polling`, обновлённый `config_defaults`) плюс юнит-тесты нативного модуля (фильтр релевантности, классификация Windows-интерфейсов, разбор Linux-uevent). Workspace: 1332 теста проходят, clippy — ноль предупреждений, `cargo fmt` чист.
- Файлы: `aios-autohal/src/{lib,native,hotplug}.rs`, `aios-autohal/Cargo.toml` (libc для linux-таргета), `docs/*`.

## v2.24.1 — Адаптивное пере-определение hot-plug по дешёвому сигналу дерева устройств (2026-08-14)

### `hotplug.rs` (aios-autohal)
- Монитор больше не запускает дорогой `HardwareProfile::detect()` безусловно каждый опрос. На Linux дешёвый сигнал изменения (`cheap_signal` → `dir_signal_hash`) хэширует mtime каталогов `/sys/bus/{usb,pci,nvme}/devices` — они меняются ровно при подключении/отключении устройства — поэтому полное определение запускается в момент реального движения дерева устройств (задержка ≤ `signal_poll_ms`, по умолчанию 250 мс), а не по истечении фиксированного интервала.
- `HotplugConfig` получает `signal_poll_ms` (по умолчанию 250) — частоту проверки дешёвого сигнала; `poll_ms` (по умолчанию 1000) остаётся страховочной сеткой полного сканирования, гарантирующей свежее определение как минимум с этой частотой даже при отсутствии движения.
- Платформы без такого сигнала (например Windows) сохраняют фиксированную частоту полного сканирования — поведение не изменилось относительно v2.24.0; отсутствующее/нечитаемое дерево `/sys` деградирует так же (нет сигнала → фиксированная частота).
- Чистая реализация только на std, как принято в репозитории (`aios-hal` на Linux читает sysfs, без FFI-крейтов). Поток монитора по-прежнему лишь выдаёт события отпечатков; изменение движка остаётся в потоке UI.
- Тесты: +5 (стабильность/различимость/пропуск отсутствующих путей у `dir_signal_hash`, на не-Linux нет дешёвого сигнала, дефолты конфига). Workspace: 1328 тестов проходят, clippy — ноль предупреждений, `cargo fmt` чист.
- Файлы: `aios-autohal/src/hotplug.rs`, `docs/*`.

## v2.24.0 — Живой hot-plug цикл событий для обеспечения оборудованием (2026-08-14)

### Hot-plug демон (aios-autohal + kernel TUI + GUI)
- Новый `hotplug.rs` — фоновый `HotplugMonitor`: отдельный поток периодически пере-определяет подключённый `HardwareProfile` (интервал `HotplugConfig::poll_ms`, по умолчанию 1000 мс), извлекает набор отпечатков (`extract_fingerprints`) и сравнивает его с предыдущим опросом, отдавая `HotplugEvent::Added/Removed(HardwareFingerprint)` через канал `mpsc`. Первый опрос лишь фиксирует базовую линию, чтобы старт не выглядел как массовое подключение. Монитор корректно останавливается в `Drop` (общий флаг `AtomicBool` + `join`).
- `engine.rs` — новый `AutohalEngine::remove_device(&HardwareFingerprint)`: выгружает WASM-инстанс и запись `DeviceDriver` для физически удалённого устройства, но сохраняет закэшированный драйвер в `DriverStore` (запись индекса удаляется, индекс персистится), поэтому повторное подключение обеспечивается мгновенно без сетевого запроса; добавляет info-тост (`[Hardware] USB 046D:0825 removed -> driver cached, re-provisions on replug`).
- Kernel TUI (`aios`): `TuiApp` запускает монитор вместе с движком (`hw_hotplug`, инертен в safe mode) и разгребает его каждый тик (`hw_poll_hotplug` перед `hw_refresh` в цикле `run`): `Added` → `provision_blocking`, `Removed` → `remove_device`. Периодический пере-скан по `F10` остаётся ручным полным rescan.
- GUI (`aios-gui`): `AiosApp` зеркально запускает тот же монитор (`hw_hotplug` вместе с движком) и разгребает его в каждом кадре `update`, так что вкладка Hardware & Drivers отражает живое отключение/подключение без ручных действий.
- Поток монитора никогда не трогает движок напрямую (`AutohalEngine` владеет не-`Send` инстансами Wasmtime); он лишь выдаёт события отпечатков, которые применяет поток UI.
- Тесты: unit-тесты `hotplug.rs` (`diff_fingerprints` добавление/удаление, отчёт при первом скане, пропуск warm-up, неизменный набор, хелперы событий) + тест `engine::remove_device` (устройство выпадает, тост, повторное подключение из кэша). Workspace: 1323 теста проходят, clippy — ноль предупреждений, `cargo fmt` чист.
- Файлы: `aios-autohal/src/{lib,hotplug,engine}.rs`, `aios/src/tui/{app_state,mod}.rs`, `aios-gui/src/app.rs`, `docs/*`.

## v2.23.0 — Живая интеграция aios-autohal в kernel TUI и GUI (2026-08-14)

### Живая интеграция (паритет TUI/GUI по Master Brief)
- `aios-gui` получает вкладку **Hardware & Drivers (F9)**: `AiosApp` создаёт `AutohalEngine` при старте (`hw_init`), запускает первичный проход обеспечения по обнаруженному `HardwareProfile`, а пока вкладка открыта — обновляет снимки `DeviceView`/тостов (`hw_refresh`). Действия панели — `Rescan`, `Update`, `Rollback to Generic`, `Uninstall`, переопределения прав — возвращаются в движок через `apply_hw_actions` (`tabs/hardware.rs` рендерит общую панель `HardwarePanel`).
- Kernel TUI (`aios`) встраивает тот же **Hardware Inspector** во вкладку System & HW (`draw_system_tab`): `TuiApp` теперь хранит `hw_engine`/`hw_views`/`hw_toasts`, инициализируется в `new()` через `init_hw_engine` (инертен в safe mode), обновляется каждый тик (`hw_refresh`) и пере-скан при `F10` (`refresh_hw` использует `HardwareProfile::detect()`).
- Паритет интерфейсов — на уровне данных: обе поверхности рендерят одни и те же снимки `DeviceView` и ленту тостов из единого движка.
- Тесты: состав workspace-набора не изменился, но бинарники `aios` и `aios-gui` теперь собираются с общим движком; clippy — ноль предупреждений; `cargo fmt` чист.
- Гигиена clippy для `--all-targets`: исправлено предварительно существовавшее предупреждение в тестах `aios-browser` (`headless_fallback` перенесён в литерал `BrowserConfig`), три среза `&[key.clone()]` в тестах `aios-store` (теперь `std::slice::from_ref`) и сравнение `== false` в тестах `aios-vfs` (теперь `!is_root()`).
- Файлы: `aios-gui/Cargo.toml`, `aios-gui/src/app.rs`, `aios-gui/src/tabs/hardware.rs`, `aios-gui/src/tabs/mod.rs`, `aios/Cargo.toml`, `aios/src/tui/app_state.rs`, `aios/src/tui/ui.rs`, `aios/src/tui/mod.rs`, `docs/*`.

## v2.22.0 — Автоматическое обеспечение оборудованием и хранилище драйверов (aios-autohal) (2026-08-14)

### Новый крате `aios-autohal`
- Полный конвейер автоматического обеспечения по Master Brief: определение оборудования (`extract_fingerprints` из `aios-hal::HardwareProfile` — USB/PCI/NVMe/Bluetooth/ACPI), поиск/скачивание драйвера (`DriverFetcher`: builtin-каталог → реестр custom store → Redox Tree → зеркало Linux Core, WASM или исходники C/Rust), адаптация исходников (`SourceAdapter` переписывает вызовы `inb/outb/readl/writel/ioread*` на host-импорты `hal_*` и компилирует в `wasm32-wasi`), проверка SHA-256, инстанцирование с выдачей прав и локальное кэширование в `DriverStore` в `AIOS_DATA_DIR/drivers`.
- `engine.rs` — `AutohalEngine`: асинхронный конвейер из 5 шагов (`rescan`/`provision`/`provision_blocking`/`provision_dedicated`) + self-healing: после 3 сбоев подряд устройство автоматически переходит на Generic Fallback Driver (`GENERIC_FALLBACK_ID`) с предупреждающим тостом; поддержаны явные `rollback_to_generic`, `uninstall_driver` (generic защищён) и override прав на устройство (`set_cap_override`).
- `ui_tui.rs` — ratatui-виджет `HardwareInspector`: таблица устройств по шинам (USB/PCI/NVMe/Bluetooth/ACPI), бейджи статуса ([Active]/[Downloading...]/[Compiling]/[Generic]/[Failed]/[Rolled Back]), сводка прав и лента hot-plug тостов (`[Hardware] Detected USB 046D:0825 -> Fetching WASM Driver... [OK]`).
- `ui_gui.rs` — egui-панель `HardwarePanel` со 100% паритетом данных: таблица устройств (VID/PID, источник драйвера, цветные статусы), прогресс-бары скачивания/компиляции, интерактивная матрица прав безопасности (checkbox'ы) и кнопки [Update Driver]/[Rollback to Generic]/[Uninstall]/[Rescan].
- `manifest.rs` — JSON-схема `DriverManifest` с `required_capabilities` (через имена `Capability`) + валидация; `registry.rs` — `DriverStore`/`DriverIndex` персистентно хранят маппинг fingerprint→driver, счётчики сбоев и override прав (bincode/serde).
- Исправления при доведении крате до чистой сборки: `rewrite_register_access` смешивал типы `&str`/`String` (переписан на `Vec<(&str, String)>`, сигнатура `rewrite_idents` обновлена), `?` над `Option` в функциях, возвращающих `Result<Option<_>>` (`fetch_from_registry`/`fetch_from_catalog` теперь возвращают `Ok(None)` при промахе), частичный перенос `fetched` в `engine.rs` (состояние источника зафиксировано через `matches!` до match), неиспользуемый импорт `Deserialize` в `manifest.rs` и лишний `&` у `ProgressBar` в `ui_gui.rs`.
- 57 unit-тестов (fingerprint, manifest, fetcher, registry, engine, ui_tui, ui_gui), включая speed-тест с двойными порогами (debug 50 мкс / release 8 мкс на операцию extract+key+driver_id) — проходят в debug и release; clippy без предупреждений; `cargo fmt` чист.
- Файлы: `aios-autohal/src/{lib,adapter,catalog,engine,fetcher,fingerprint,manifest,registry,ui_tui,ui_gui}.rs`, `aios-autohal/Cargo.toml`, `aios-autohal/src/fetcher.rs`, `Cargo.toml` (член workspace), `docs/*`.

## v2.21.0 — Репликация контрольных точек в распределённом кластере (2026-08-09)

### `aios-cluster`
- Воркеры теперь реплицируют состояние автоматически: каждый heartbeat-период узел-воркер извлекает снимок каждого локально размещённого процесса и рассылает всем пирам fire-and-forget `Checkpoint { from, rid, state }`, так что каждый координатор постоянно хранит актуальное состояние отслеживаемых процессов без явного round-trip `GetState`.
- Восстановление при failover стало автоматическим: при потере узла `tick()` перезапускает его отслеживаемые процессы в другом месте и восстанавливает на новом хосте самую свежую реплицированную контрольную точку, после чего новый хост сам реплицирует свои снимки (инъекция состояния со стороны координатора не нужна).
- Полученные контрольные точки получают отметку времени и вычищаются по новому `checkpoint_ttl` (builder `.with_checkpoint_ttl`, по умолчанию 15 с) внутри `tick()`, чтобы устаревшие снимки давно молчащего узла нельзя было случайно воскресить. Аксессор `checkpoints()` отдаёт реплицированные снимки (сортировка, при записи побеждает самый свежий снимок процесса).
- `ClusterConfig` получает `checkpoint_ttl_ms` (serde default + переменная окружения `AIOS_CLUSTER_CHECKPOINT_TTL_MS`); оркестратор `aios` пробрасывает его в builder планировщика.
- Новые тесты: unit `test_checkpoint_replicated_and_restored_on_failover` (кластер из 3 узлов: spawn с payload, ожидание репликации, остановка хоста, проверка, что перезапущенный процесс встаёт на выживший узел с восстановленным и повторно реплицированным снимком) и `test_checkpoint_pruned_when_stale` (нулевой TTL, tick удаляет снимок). Круговой тест контрольной точки в протоколе уже был. (21 unit + 10 integration + 1 doc).
- Файлы: `aios-cluster/src/scheduler.rs`, `aios-cluster/src/config.rs`, `aios/src/orchestrator.rs`, `docs/*`.

## v2.20.0 — Миграция процессов с переносом состояния в распределённом кластере (2026-08-09)

### `aios-cluster`
- Снимки состояния процесса стали полноправной частью: `ProcessExecutor` получает `extract_state(pid)` / `restore_state(pid, bytes)`; спавн засевает снимок из `spec.payload`, так что тесты могут внедрять состояние через спек спавна. `MockProcessExecutor` и `SchedulerProcessExecutor` хранят непрозрачные по-процессные снимки.
- Сетевой протокол: `Spawn` несёт опциональный `state: Option<Vec<u8>>`, который узел назначения восстанавливает сразу после спавна; новые сообщения `GetState` / `GetStateReply` забирают снимок с узла, размещающего процесс.
- `DistributedScheduler::migrate` теперь переносит состояние: через `get_state` забирает снимок исходника, спавнит копию на назначении с восстановленным снимком и лишь затем убивает исходник. При неудаче получения состояния или спавна исходник остаётся нетронутым и отслеживаемым.
- Новые тесты: unit `mock_state_roundtrip` (жизненный цикл состояния исполнителя: засев, восстановление, ошибки, сброс при kill) и `test_get_state_roundtrip` (круговая сериализация протокола); интеграционный `migrate_carries_process_state` (кластер из 3 узлов, spawn с payload на узел b, migrate на узел c, проверка, что снимок восстановлен на c и удалён на b). (18 unit + 10 integration + 1 doc).
- Файлы: `aios-cluster/src/protocol.rs`, `aios-cluster/src/executor.rs`, `aios-cluster/src/scheduler.rs`, `aios-cluster/tests/scheduling.rs`, `docs/*`.

## v2.19.0 — Управление кластером из Shell ядерного TUI (2026-08-09)

### Ядерный TUI (`aios`)
- `OrchestratorState` теперь удерживает планировщик кластера живым (`cluster: Option<Arc<Mutex<DistributedScheduler>>>`); раньше узел кластера создавался и сразу отбрасывался, поэтому управлять им из TUI было невозможно.
- Новые команды Shell: `cluster status` (собственный узел + пиры со статусом/tier/нагрузкой, плюс удалённые и локально размещённые процессы), `cluster nodes`, `cluster spawn <name> [ram_mb] [priority] [target_node]`, `cluster kill <node> <pid>` и `cluster migrate <node> <pid> [target_node]`. spawn/kill/migrate переиспользуют блокирующее API `DistributedScheduler` и запускаются на реальных потоках планировщика `aios-process-mgr` через `SchedulerProcessExecutor`. Без `AIOS_CLUSTER_PEERS` обработчик отвечает `clustering disabled`.
- Новые unit-тесты в `aios/src/tui/mod.rs`: `cluster_disabled_prints_hint` и `cluster_shell_spawn_kill_migrate` (кластер из 3 узлов на in-memory транспорте через shell-обработчик: spawn на узел 2, migrate на узел 3, kill). Крейт `aios` теперь имеет 6 unit-тестов.
- Файлы: `aios/src/orchestrator.rs`, `aios/src/tui/mod.rs`, `docs/*`.

## v2.18.0 — Миграция процессов в распределённом кластере (2026-08-09)

### `aios-cluster`
- Новый `DistributedScheduler::migrate(rid, target)` перемещает отслеживаемый удалённый процесс на другой узел: копия спавнится на назначении (явный узел `target` или активная стратегия размещения, никогда не исходный узел) и лишь затем оригинал убивается, так что при неудаче спавна исходник остаётся нетронутым и отслеживаемым.
- Обработаны крайние случаи: перенос на исходный узел отклоняется, перенос неотслеживаемого/неизвестного процесса завершается ошибкой на ранней стадии, а если стратегия выбрала тот же узел, лишняя копия убивается до возврата ошибки.
- Новые интеграционные тесты в `tests/scheduling.rs`: `migrate_moves_process_between_nodes` (явный перенос узла проверяет смену хоста на исполнителях плюс перенос по стратегии, который никогда не возвращает исходный узел) и `migrate_rejects_same_node_or_unknown` (пути ошибок, процесс остаётся целым после отклонённых попыток). 2 новых интеграционных теста (16 unit + 9 integration + 1 doc).
- Файлы: `aios-cluster/src/scheduler.rs`, `aios-cluster/tests/scheduling.rs`, `docs/*`.

## v2.17.0 — Headless-фолбэк рендера в текст для JS-тяжёлых сайтов (2026-08-09)

### `aios-browser`
- Новый модуль `headless`: когда обычный HTTP-запрос не возвращает читаемого текста (признак SPA-страницы, рендерящейся на клиенте), движок запускает headless-браузер класса Chromium с `--dump-dom` и повторно разбирает полностью отрендеренный DOM, так что текстовый вид TUI теперь показывает реальный контент на JS-сайтах.
- Поиск браузера перебирает `msedge`, `microsoft-edge`, `chromium`, `chromium-browser`, `google-chrome`, `google-chrome-stable`, `chrome`, `brave-browser` плюс известные пути Windows (Edge/Chrome в `Program Files`) и macOS; бинарник можно переопределить через `AIOS_HEADLESS_BROWSER`, добавить `--no-sandbox` — через `AIOS_HEADLESS_NO_SANDBOX=1`.
- Дамп использует `--virtual-time-budget=5000` (ускорение виртуального времени, чтобы скрипты выполнялись быстро), ограничен 4 МиБ, выполняется на блокирующем потоке с таймаутом 30 с и принимается только если отрендеренный текст заметно богаче обычной загрузки (`has_more_content`, +60 непробельных символов); иначе исходный HTML остаётся авторитетным.
- Управляется флагом `BrowserConfig::headless_fallback` (включён по умолчанию); новые unit-тесты покрывают построение CLI, эвристики «оболочка/богаче контент», путь ошибки при отсутствии бинарника и решения фолбэка в движке (5 новых тестов).
- Файлы: `aios-browser/src/headless.rs` (новый), `aios-browser/src/engine.rs`, `aios-browser/src/types.rs`, `aios-browser/src/lib.rs`, `docs/*`.

## v2.16.0 — Задокументированы подписанный `store publish` и `store trust` (2026-08-09)

### Инструменты доверия Block Store
- Рабочий процесс подписанного `store publish` и `store trust` (код появился ещё в v2.11.0) теперь полностью задокументирован: `store publish <file.wasm> [name] [version] [--key <secret_hex>]` подписывает манифест по Ed25519 до загрузки; мост проверяет подпись через `ManifestValidator::verify_signature` и применяет свою локальную политику доверия (`AIOS_TRUSTED_PUBLIC_KEYS` через `BlockInstaller::from_env`) перед установкой.
- `store trust <source> [--key <public_hex>] [--clear]` управляет `StoreSource.trusted_public_keys` из шелла `aios-tui`: `--key` добавляет проверенный 32-байтовый публичный ключ Ed25519, `--clear` удаляет все, без флагов — печатает текущие ключи; сохраняется через `StoreManager::save_config`.
- Обновлены доки: `docs/INTERFACE.md`, `docs/ARCHITECTURE.md`, `docs/TODO.md`; исправлена устаревшая заметка в BUGS о том, что мост использует `BlockInstaller::new`, — теперь корректно `from_env`.

## v2.15.0 — Вкладки Web-браузера (несколько открытых страниц) (2026-08-09)

### Ядерный TUI (`aios`), вкладка Web
- Текстовый браузер теперь поддерживает несколько открытых страниц-вкладок: `t` — новая вкладка, `x` — закрыть активную вкладку (последнюю закрыть нельзя), `[`/`]` — переключиться на предыдущую/следующую вкладку (с зацикливанием).
- Каждая вкладка хранит свой URL, загруженную страницу, смещение прокрутки, выбранную ссылку, состояние ошибки и историю «назад»; при переключении состояние восстанавливается мгновенно без повторной загрузки.
- Пока страница грузится в фоновой вкладке, активная вкладка продолжает работать — результат загрузки направляется во вкладку, которая его запустила (`FetchOut` теперь несёт индекс целевой вкладки), а `web_poll` применяет его только там.
- Панель контента рисует строку вкладок (активная подсвечена жёлтым), когда открыто больше одной вкладки; заголовок панели становится `Text Browser — Tab N/M`.
- Нижняя строка-подсказка теперь перечисляет `t tab x close [ ] switch`.
- Файлы: `aios/src/tui/app_state.rs`, `aios/src/tui/mod.rs`, `aios/src/tui/ui.rs`, `docs/*`.

## v2.14.1 — Закладки Web-вкладки с персистентностью (2026-08-09)

### Ядерный TUI (`aios`), вкладка Web
- Новая функция закладок на вкладке Web (таб 6): `a` добавляет текущую страницу в закладки (имя предзаполняется заголовком страницы), `m` открывает панель закладок; внутри панели `j`/`k` — выбор, `o`/`Enter` — открыть закладку, `d` — удалить, `Esc` — закрыть.
- Закладки сохраняются как JSON-массив в `AIOS_DATA_DIR/web_bookmarks.json` (та же директория, что и `chat.jsonl`/`presets.json`), пишутся при добавлении/удалении/переименовании и на выходе, восстанавливаются при старте.
- Панель закладок заменяет список ссылок, пока открыта; под загруженной страницей показывается строка-подсказка `'a' bookmark  'm' bookmarks (N)`.
- Файлы: `aios/src/tui/app_state.rs`, `aios/src/tui/mod.rs`, `aios/src/tui/ui.rs`, `docs/*`.

## v2.14.0 — `aios-init` становится `/init` initramfs по умолчанию в Live ISO (2026-08-09)

### `live/build.sh` — режим aios-init теперь по умолчанию
- Шаг [4] теперь упаковывает initramfs на базе `aios-init` по умолчанию: `aios-init` как `/init`, бинарник `aios` как `/system/aios-core`, busybox только как спасательный шелл — ядро грузится сразу в ядерный TUI без `switch_root` в squashfs.
- Прежний путь busybox-initramfs (`init.rs` + squashfs-корень + `switch_root`) сохранён за флагом-отключением `USE_BUSYBOX_INIT=1`.
- Шаг [5] записывает отдельное GRUB-меню с параметрами `init=/init console=tty0` по умолчанию («AIOS (aios-init kernel TUI)» / «AIOS (verbose)»); при `USE_BUSYBOX_INIT=1` используется прежний `/work/grub.cfg`.
- Переключатель `USE_AIOS_INIT=1` удалён — aios-init теперь единственный и всегда активный режим по умолчанию.
- Файлы: `live/build.sh`, `docs/*`.

## v2.13.0 — `aios-init` передаёт управление реальному ядерному TUI как `/system/aios-core` (2026-08-09)

### `build_initramfs.sh` — размещение полноценного ядерного TUI в initramfs
- Initramfs теперь собирает и упаковывает реальный ядерный бинарник `aios` (статический musl, `cargo build -p aios --release --target x86_64-unknown-linux-musl --no-default-features`) как `/system/aios-core`, поэтому `aios-init` сразу загружает полноценный ядерный TUI (7 вкладок, AI Console, Watchdog, кластер) вместо перехода в спасательный шелл. Спасательный шелл остаётся запасным вариантом, когда сборка aios пропущена или завершилась ошибкой.
- Флаг `--no-aios-core` / переменная окружения `SKIP_AIOS_CORE=1`: пропустить сборку и размещение aios (получается прежний initramfs только со спасательным шеллом).
- Флаг `--keep-rootfs`: не удалять стейджинг-каталог `rootfs/` после упаковки (удобно для изучения структуры).
- Защита очистки rootfs: скрипт отказывается удалять путь за пределами `SCRIPT_DIR` (`${ROOTFS}` должен начинаться с `${SCRIPT_DIR}/`) — страховка от `rm -rf` по неверному пути.

### `live/build.sh` — опциональный переключатель `USE_AIOS_INIT=1`
- Новый режим сборки `USE_AIOS_INIT=1` для шага [4]: собирает `aios-init` (rust в Alpine уже musl), размещает бинарник `aios` как `/system/aios-core` и `aios-init` как `/init`, а busybox остаётся только спасательным шеллом — ядро грузится сразу в ядерный TUI AIOS без `switch_root` в squashfs.
- В этом режиме шаг [5] записывает отдельное GRUB-меню с параметрами `init=/init console=tty0` («AIOS (aios-init kernel TUI)» / «AIOS (verbose)»).
- Обычный путь (busybox `init.rs` + корень squashfs) не меняется; переключатель опционален и включается переменной окружения.
- Файлы: `build_initramfs.sh`, `live/build.sh`, `docs/*`.

## v2.12.0 — `aios-init`: статический musl init-процесс PID 1 для initramfs (2026-08-08)

### `aios-init` (новый автономный крейт, вне workspace)
- Новый Rust `/init` для initramfs AIOS — минимальный, статически слинкованный (`x86_64-unknown-linux-musl`) процесс PID 1, который полностью устраняет `Kernel panic: No working init found`: он никогда не паникует и всегда приземляется в шелл или в idle-цикл.
- Единственная зависимость — `libc`; release-профиль использует `panic = "abort"`, `lto`, `opt-level = "z"` и `strip` для крошечного статического бинарника.
- Последовательность загрузки: монтирование `/proc` (proc), `/sys` (sysfs), `/dev` (devtmpfs с запасным `mknod` для `/dev/console`, `/dev/null`, `/dev/tty`), `/tmp` (tmpfs) → открытие `/dev/console` и перенаправление stdin/stdout/stderr → супервизор блока AIOS.
- Передача управления блоку: запуск и супервизия `/system/aios-core` (затем `/installer`), до 3 автоматических перезапусков с задержкой 300 мс; при чистом выходе код возврата попадает в журнал загрузки.
- Соответствие PID 1: обработчики `sigaction` для SIGTERM/SIGINT/SIGHUP (передаются потомку, SIGTERM → ожидание 5 с → SIGKILL) и SIGCHLD (`SA_NOCLDSTOP`); непрерывная сборка зомби через `waitpid(-1, WNOHANG)`, поэтому осиротевшие «внуки» не накапливаются.
- Аварийный запасной вариант: если блок не найден или все перезапуски исчерпаны, запускается спасательный шелл (`/bin/sh`, затем `/bin/busybox sh`, затем `/bin/ash`); если шелла нет — init остаётся в idle-цикле со сборкой зомби вместо паники.
- Верификация: `cargo check` и `cargo clippy` (ноль предупреждений) для `x86_64-unknown-linux-musl`, `cargo fmt` чистый.

### `build_initramfs.sh` + загрузочная обвязка
- Новый `build_initramfs.sh` собирает initramfs: компилирует бинарник под musl-таргет, создаёт структуру `/bin /dev /proc /sys /tmp /system`, копирует его в `/init`, `chmod +x` и упаковывает `initramfs.cpio.gz` через `find | cpio --format=newc | gzip -9`. Опциональный `BUSYBOX_PATH=/usr/bin/busybox.static` добавляет busybox-шелл для аварийного режима.
- Интеграция с workspace: `aios-init` исключён из корневого workspace (unix-only системный код), поэтому `cargo build --workspace` на Windows не затрагивается.
- Параметры ядра (GRUB): `linux /boot/vmlinuz init=/init console=tty0`; Syslinux: `APPEND init=/init console=tty0 quiet`. См. `docs/ARCHITECTURE.md`, слой 8.
- Файлы: `aios-init/*` (новое), `build_initramfs.sh` (новое), `Cargo.toml`, `docs/*`.

## v2.11.0 — Многоузловой распределённый кластер (`aios-cluster`) (2026-08-08)

### `aios-cluster` (новый крейт) — распределённое планирование
- Новый крейт workspace: узлы обнаруживают друг друга через сменный транспорт, обмениваются снимками нагрузки на heartbeat'ах, размещают процессы по стратегии и выполняют failover, когда узел замолкает.
- `types.rs`: `NodeId`, `NodeStatus {Unknown, Online, Offline, Leaving}`, `NodeMetrics` (CPU/RAM/число процессов + `load_fraction()`), `NodeInfo` (id, имя, адрес, аппаратный `tier`), `RemoteProcessId` (`node:pid`), `RemoteProcessSpec` (приоритет 0–4, квота RAM, опциональные block id / payload / диапазон tier), `RemoteProcessStatus`, `PlacementStrategy {RoundRobin, LeastLoaded, ByTier}`, `now_ms()`.
- `protocol.rs`: enum `ClusterMessage` (`Hello`, `Metrics`, `Spawn`/`SpawnAck`, `Kill`/`KillAck`, `SetPriority`/`SetPriorityAck`, `StatusRequest`/`StatusReply`), bincode `encode`/`decode_frame` с фреймингом `[u32 LE len]`; 4 unit-теста.
- `transport.rs`: трейт `ClusterTransport`; `InMemoryClusterTransport` + общий `MemoryRegistry` (однопроцессный, детерминированный); `TcpClusterTransport` (настоящий loopback-listener, кадры с длиной); 2 unit-теста.
- `executor.rs`: трейт `ProcessExecutor`; `MockProcessExecutor` (детерминированный, модель RAM 16 GiB для осмысленной нагрузки); `SchedulerProcessExecutor` — мост к реальному планировщику `aios-process-mgr`; 1 unit-тест.
- `scheduler.rs`: `DistributedScheduler` — роли координатора и воркера; обнаружение через heartbeat Hello, отслеживание живости с `failover_threshold`, размещение (`LeastLoaded`/`RoundRobin`/`ByTier` + фильтры по tier), блокирующие `spawn`/`kill`/`set_priority` с таймаутом подтверждения, `tick()` — детект отказа и перезапуск процессов упавшего узла, ограниченный журнал событий. Метрики известного узла берутся только из отдельного сообщения `Metrics` (снимок в Hello перезаписывал бы живую нагрузку устаревшим idle). 8 unit-тестов.
- `config.rs`: `ClusterConfig` из окружения (`AIOS_CLUSTER_*`) или JSON; 2 unit-теста.
- Интеграционные тесты (`tests/scheduling.rs`, 7): discovery/spawn/kill двух узлов, чередование round-robin, размещение по наименьшей загрузке, failover-перезапуск на выживший узел, удалённая смена приоритета, реальный TCP loopback spawn/kill, пути ошибок (неизвестный узел / нет пиров).
- Верификация: `cargo build --workspace`, clippy и fmt чистые; `aios-cluster` — 16 unit + 7 integration + 1 doc-тест, все проходят.
- Файлы: `aios-cluster/*` (новое), `Cargo.toml`, `docs/*`.

## v2.10.0 — Виртуальная файловая система + двухпанельный файловый менеджер (2026-08-07)

### `aios-vfs` (новый крейт) — слой виртуальной файловой системы
- Новый крейт workspace с путями через схемы и асинхронным вводом-выводом:
  - `VfsScheme::{AIOS, HOST}`, `VfsPath` (URI-стиль: `AIOS:///sandbox`, `HOST:///C:/...`), `VfsEntry`, `VfsMetadata`.
  - Трейт `VirtualFileSystem`: `list`, `read`, `write`, `create_dir`, `delete`, `rename`, `exists`, `metadata`, `open_seek` (возвращает `Box<dyn AsyncSeekReader + Send + Unpin>`, где `AsyncSeekReader = AsyncRead + AsyncSeek`).
  - `AiosVfs` (песочница в локальной папке) и `HostVfs` (реальные пути хоста, доступ через capability-токены).
  - `operations.rs`: `Progress` (атомарные счётчики, `fraction()`/`pressure_fraction()`), `CancellationToken`, асинхронные `copy_recursive` / `move_item` / `delete_item` / `total_bytes` / `read_head` / `read_at`.
  - `security.rs`: `AclContext` (capability-токены `vfs:host:read`, `vfs:host:write`) + проверка `canonicalize_inside` на вхождение пути в песочницу.
  - `ai_preview.rs`: `analyze_file` + `AiPreview`/`AiLineKind` — эвристическое AI-превью файлов (разбор WASM name-section, детектор паник в логах, подсказки по исходникам).
- 29 unit-тестов (в т.ч. отмена копирования, байты секции имён WASM-модуля, проверка canonicalize).

### `aios-fm` (новый крейт) — двухпанельный файловый менеджер (стиль Volkov/Far)
- `state.rs`: `PanelState` (курсор, `SortRule`, записи), `human_size`.
- `commands.rs`: `Command` / `Ack` через `tokio::mpsc::unbounded_channel`.
- `engine.rs`: `FileManager` с фоновым циклом команд; Copy/Move/Delete выполняются как отменяемые `tokio::spawn`-задачи с `Progress` + `JobInfo`; `FmSnapshot { panels, active, jobs, acl }`; помощники `set_cursor` / `set_active`.
- `ui_tui.rs`: `draw` (шапка + две панели + футер с горячими клавишами), `key_to_action`, `progress_bar`.
- `ui_gui.rs`: `show` (две колонки, выбор кликом/двойным кликом через `FmClick`, полосы прогресса, панель ACL).
- 16 unit-тестов (engine, state, keymap, GUI-тема).

### TUI: вкладка Files (8)
- Новая вкладка `Files` рендерится через `aios_fm::ui_tui::draw`; `FileManager` + `AclContext` запускаются на tokio-рантайме при старте (песочница = `AIOS_DATA_DIR/vfs_sandbox`).
- Клавиши: Tab / стрелки — навигация, Enter — открыть папку или AI-превью файла, Backspace — родительская папка, F3 — просмотр, F5 — копировать, F6 — переместить, F7 — создать папку, F8 — удалить, F2 — переименовать, F9 — сортировка, `g`/`w` — выдача host read/write, `r` — обновить, Esc — закрыть превью.
- Канал Ack опрашивается на каждой итерации цикла; превью и логи обновляются вживую.

### GUI: вкладка Files (8)
- Новая вкладка `Files` (`tabs/files.rs`): панель инструментов (Refresh/Switch/Sort/Up/Mkdir/Rename/View/Copy/Move/Delete, HOST r/w), две панели, модальный диалог mkdir/rename, сворачиваемое AI-превью, живой прогресс задач; одинарный клик — выбор, двойной — открытие.
- `AiosApp::fm_init()` запускает движок на отдельном tokio-рантайме; Ack опрашиваются каждый кадр; F3/F5–F9 и стрелки/Enter/Tab/Backspace сопоставлены FM-действиям внутри вкладки.

### Верификация
- `cargo build --workspace`, clippy и fmt чистые; тесты: `aios-vfs` 29, `aios-fm` 16, `aios-tui` 40, `aios-gui` 10 — все проходят.
- Файлы: `aios-vfs/*` (новое), `aios-fm/*` (новое), `Cargo.toml`, `aios-tui/src/{main,dashboard}.rs`, `aios-gui/src/{app,main}.rs`, `aios-gui/src/tabs/files.rs`, `aios-gui/src/tabs/mod.rs`, `docs/*`.

## v2.9.5 — загрузочный Live USB образ + исправления для Linux (2026-08-06)

### Live USB (загрузочная флешка AIOS)
- Собран полноценный **гибридный ISO** (BIOS + UEFI) с меткой `AIOS-LIVE` (~1.24 ГБ), который грузит ядро Linux и автоматически запускает ядро TUI AIOS.
- Состав: меню GRUB (AIOS Live / подробная консоль / пункт установщика), `/boot/vmlinuz` (Alpine `linux-lts` 6.18), `/boot/initramfs.gz` (кастомный busybox init: находит и монтирует squashfs в loop), `/boot/aios.squashfs` (сжатый rootfs со статическим musl-бинарником `aios` и установщиком).
- Rootfs — минимальный Alpine 3.24 minirootfs; система грузится прямо в TUI AIOS на `tty1`; сеть (DHCP) поднимается при загрузке; `aios-install` ставит AIOS на локальный диск (GPT: EFI + ext4, загрузчик GRUB).
- Сборка воспроизводима через `live/build.sh` в Docker (`alpine:latest`, оффлайн-crates из локального registry): статический musl-бинарник без `webview`, alpine minirootfs, squashfs, initramfs, `grub-mkrescue`.
- Записан на флешку 1.9 ГБ (PS2) и проверен: запись байт-в-байт, SHA-256 флешки совпадает с ISO (`67596162...`).

### `aios`: исправления сборки под Linux (`hw_probe.rs`)
- В GPU-пробе для `#[cfg(target_os = "linux")]` вызывался `Command::output()`, но забыто `.ok()?.stdout` перед `String::from_utf8(...)` (два места), из-за чего крейт никогда не компилировался под Linux. Исправлены оба Linux-места и эквивалентное macOS-место.
- Проверено: Linux static-musl release сборка теперь компилируется; Windows-сборка и тесты не изменились.
- Файлы: `aios/src/hw_probe.rs`, `live/*` (новые скрипты сборки), `docs/CHANGELOG.md` (+ `.ru`)

## v2.9.4 — опциональная feature `webview` для headless/Live сборок (2026-08-06)

### `aios`: cargo feature `webview`
- Встроенный браузер ядра TUI (клавиша `W`, а также `B`/`n` на вкладке Web) зависит от `aios-webview` → `wry` → WebKitGTK, что тяжело для Linux. `aios-webview` теперь опциональная зависимость за feature `webview` (включена по умолчанию).
- `cargo build -p aios --no-default-features` собирает ядро без GTK/WebKit-линковки — используется для статической musl-сборки Live USB (см. Live USB в v2.9.4 ниже).
- Проверено: обе конфигурации (`default` и `--no-default-features`) собираются чисто, clippy чист в обеих, все 4 теста `aios` проходят.
- Файлы: `aios/Cargo.toml`, `aios/src/tui/mod.rs`

## v2.9.3 — GUI: исправлена утечка светлой системной темы (2026-08-06)

### `aios-gui`: невидимые поля TextEdit при светлой системной теме
- Сообщённая проблема: поля на вкладке Network Settings (и другие текстовые поля) отображались белым по белому — eframe 0.31 стартует с системной темой ОС (`egui_winit::State::new(..., event_loop.system_theme(), ...)`), которая на этой машине светлая, поэтому `visuals.extreme_bg_color` оставался белым `#FFFFFF`, а `theme.apply()` переопределял только `dark_mode` и часть палитры виджетов. Фон TextEdit рисуется из `extreme_bg_color`, поэтому светлый текст лежал на белом поле.
- `AiosTheme::apply` теперь задаёт все поля поверхности `Visuals` явно: `override_text_color = None`, `hyperlink_color = accent`, `faint_bg_color = TRANSPARENT`, `extreme_bg_color = #1E1E2A`, `code_bg_color = #242432`, `warn_fg_color = warning`, `error_fg_color = danger`, `panel_fill`/`window_fill = surface`, `window_stroke = border`, `bg_stroke = border` для всех пяти состояний виджетов, плюс ранее отсутствующее состояние `open` (`bg_fill`/`weak_bg_fill`/`fg_stroke`).
- Проверено по пикселям на запущенном GUI: фон TextEdit теперь `#1E1E2A` с ярким текстом `#D4D4DF` и рамкой `#3A3A4A`; секции, элементы DragValue и кнопки отображаются в тёмной палитре.
- Файлы: `aios-gui/src/theme.rs`, `docs/INTERFACE.md`, `docs/INTERFACE.ru.md`

## v2.9.2 — GUI: исправлена читаемость текста кнопок (2026-08-06)

### `aios-gui`: различимость кнопок
- Сообщённая проблема: цвет текста кнопок и цвет их фона почти совпадали, кнопки плохо читались. Кнопки egui по умолчанию рисуются цветом `visuals.weak_bg_fill` (не задан → нейтральный серый `gray(60)`), а текст вторичных кнопок использовал `muted` (#78788C) — контраст около 2.5:1.
- Добавлен отдельный `button_bg` (#2E2E3E) в `AiosTheme` и подключён в `widgets.inactive/hovered/active.weak_bg_fill` и `bg_fill`, поэтому у каждой кнопки теперь единый, чуть более светлый фон, чем у карточек/секций; состояния hover/active дополнительно осветляются.
- Осветлён `muted` (#78788C → #A5A5B9) и `text_dim` (#8C8CA0 → #9B9BAF), чтобы затемнённый текст и подписи оставались читаемыми.
- Явные заливки кнопок переведены с `surface_alt` на `button_bg` (Quick Actions в сайдбаре `app.rs`, кнопка Send в AI Studio); две кнопки Cancel на вкладке Blocks переведены с `muted` на `text_dim`.
- Файлы: `aios-gui/src/theme.rs`, `aios-gui/src/app.rs`, `aios-gui/src/tabs/ai_studio.rs`, `aios-gui/src/tabs/blocks.rs`, `docs/INTERFACE.md`, `docs/INTERFACE.ru.md`

## v2.9.1 — GUI AI Studio: стриминг, `/preset`, паритет персистентности (2026-08-05)

### `aios-gui`: AI Studio повторяет функциональность AI Console TUI
- Ответы чата теперь **стримятся**: дельты приходят по unbounded-каналу из фоновой задачи `tokio` и отображаются вживую (жёлтая строка), пока идёт запрос. Запросы дедуплицируются в единственный рабочий слот (`pending_ai`), поэтому одновременная отправка не портит ленту.
- Лог чата сохраняется в JSON Lines в общий `AIOS_DATA_DIR/chat.jsonl` (та же схема, что и в TUI): автосохранение после каждого завершённого ответа и при закрытии окна, восстановление при старте через `ai_load_persisted`; ручное управление через `/save` и `/load`.
- Шаблоны промптов сохраняются в `AIOS_DATA_DIR/presets.json` (pretty JSON, тот же формат, что и в TUI): `/preset <name>` применяет шаблон как системный промпт, `/preset <name> <text>` создаёт шаблон, `/preset list` показывает список, `/preset del <name>` удаляет шаблон. Встроенные шаблоны (`assistant`/`code`/`translator`/`explainer`) при старте перекрываются сохранёнными.
- Новые слэш-команды: `/system <text>`, `/history`, `/preset`, `/save`, `/load` (добавлены в панель справки AI Studio); подсказки интерфейса обновлены.
- Версия в шапке TUI ядра обновлена до `AIOS v2.9.1`.
- Файлы: `aios-gui/src/app.rs`, `aios-gui/src/main.rs`, `aios-gui/src/tabs/ai_studio.rs`, `aios/src/tui/ui.rs`

### `aios-hal`: исправлено падение при старте (BUG-039)
- `HardwareProfile::detect` паниковал на машинах, где `wmic memorychip /format:csv` выдаёт короткие строки — `detect_memory` обращался к `parts[2]` после проверки только `parts.len() >= 2`. Вынос разбора в чистый помощник `parse_wmic_memory_csv` (требующий `parts.len() >= 3`) делает загрузку GUI и TUI стабильной. 2 новых unit-теста.
- Файлы: `aios-hal/src/hardware.rs`

## v2.9.0 — AI Console: персистентность чата, шаблоны `/preset`, стриминг (2026-08-05)

### `aios-llm`: стриминговые запросы
- Новый `LlmEngine::query_stream(&LlmRequest, LlmStreamSink)` отправляет дельты текста через unbounded-канал `tokio` вместо полного ответа.
- Облачный бэкенд (`cloud.rs`) читает тело HTTP-ответа как поток байтов, разбивает SSE-строки `data:` и извлекает дельты из формата OpenAI (`choices[0].delta.content` / устаревший `choices[0].text`) и Google AI Studio (`candidates[0].content.parts[0].text`) через новый помощник `extract_stream_delta`.
- Локальный бэкенд (`local.rs`) рефакторингован: `query` и `query_stream` используют общий цикл `generate_tokens` с колбэком `on_delta` на каждый декодированный токен, поэтому локальные модели тоже стримятся по токенам.
- 4 новых unit-теста для `extract_stream_delta`.
- Файлы: `aios-llm/src/types.rs`, `aios-llm/src/cloud.rs`, `aios-llm/src/local.rs`, `aios-llm/src/factory.rs`, `aios-llm/Cargo.toml`

### `aios`: персистентность и шаблоны промптов AI Console
- Ответы теперь **стримятся** в AI Console: дельты накапливаются в `ai_stream` и отображаются вживую жёлтым цветом, пока идёт запрос; по завершении итоговый текст добавляется в ленту. `/help` документирует стриминговое поведение.
- Лог чата сохраняется в JSON Lines в `AIOS_DATA_DIR/chat.jsonl` (по умолчанию `aios_data/chat.jsonl`): автосохранение после каждого завершённого ответа и при выходе, восстановление в ленту при старте; ручное управление через `/save` и `/load`.
- Новое семейство команд `/preset` с четырьмя встроенными шаблонами (`assistant`, `code`, `translator`, `explainer`): `/preset <name>` применяет шаблон как системный промпт, `/preset <name> <text>` создаёт/перезаписывает шаблон, `/preset list` показывает список, `/preset del <name>` удаляет шаблон.
- Файлы: `aios/src/tui/mod.rs`, `aios/src/tui/app_state.rs`, `aios/src/tui/ui.rs`

## v2.8.0 — TUI ядра из 7 вкладок, safe mode, GUI AI Studio и Network Settings (2026-08-05)

### `aios`: TUI ядра приведён к спецификации из 7 вкладок
- TUI ядра `aios` (ratatui) теперь содержит 7 вкладок: **System & HW**, **Blocks & Svc**, **AI Console**, **Studio Bridge**, **Network & Store**, **Web**, **Shell**. Прямой выбор через `1`-`7`, `Alt`+`1`-`7`, `Tab`/`F1`, оверлей справки через `?`. В шапке показывается обнаруженный **AI Tier** и версия приложения (`AIOS v2.8.0`).
- Вкладка Blocks получила клавиши `r`/`k`/`l` (перезапуск / выгрузка / загрузка с диска) в дополнение к выбору. Вкладка Web реализует полный набор клавиш спецификации (`g` омнибокс, `j/k` выбор ссылки, `o`/`Enter` открыть, `u/d` и `PageUp`/`PageDown` прокрутка текста, `b` назад, `B` нативный просмотрщик, `n` открыть выбранную ссылку нативно). Вкладка Shell реализует `ps`, `blocks`, `kill`, `spawn`, `store list/search/install`, `net get/set`, `status`, `logs`, `restart`, `help`, `clear` и полностью вводится инлайном (каждое нажатие идёт в строку ввода; `q` выходит только с других вкладок).
- Клавиши `n`/`g` перенесены на вкладку Network & Store; удалены старые горячие клавиши ядра `b`/`r` и хак `dispatch_open_url`.
- Файлы: `aios/src/tui/mod.rs`, `aios/src/tui/ui.rs`, `aios/src/tui/app_state.rs`

### `aios`: флаг загрузки `--safe-mode`
- Новый CLI-флаг `--safe-mode`: AIOS загружается только с минимальным ядром — сторонние блоки с диска не обнаруживаются, HTTP/WebSocket мост выключен, в шапке показывается `SAFE MODE`. Ядро, планировщик, watchdog, LLM-движок, TUI и Shell остаются доступны.
- Файлы: `aios/src/main.rs`, `aios/src/orchestrator.rs`

### `aios-gui`: вкладки AI Studio и Network Settings
- GUI переструктурирован из 6-табовой спецификации в 7 вкладок: **System Dashboard** (объединённые overview + metrics + processes), **WASM Blocks**, **AI Studio**, **App Store**, **Network Settings**, **Deps**, **Native Browser**. Модули вкладок `processes` и `metrics` удалены.
- AI Studio: асинхронный чат с LLM со слэш-командами (`/help /backend /model /key /temp /tokens /clear /history`), строка статуса, отправка по Enter с сохранением фокуса; запросы выполняются в фоновой tokio-задаче, интерфейс остаётся отзывчивым.
- Network Settings: форма hostname/port/таймауты/private-access/DNS/user-agent с кнопками Save (частичное JSON-обновление по IPC в `net_settings`) и Reset, плюс живой JSON-предпросмотр.
- Строка состояния теперь показывает `HW Tier | IPC: N pkts | F6=Deps F7=Browser` с живым счётчиком IPC-пакетов.
- Файлы: `aios-gui/src/app.rs`, `aios-gui/src/tabs/mod.rs`, `aios-gui/src/tabs/ai_studio.rs`, `aios-gui/src/tabs/network.rs`, `aios-gui/src/tabs/overview.rs`, `aios-gui/Cargo.toml`

## v2.7.0 — Проход по багам: корректность, надёжность, правки UI (2026-08-04)

### `aios-browser`: `extract_text` возвращал пустой текст на страницах с `<!DOCTYPE html>`
- **BUG-021 (ВЫСОКИЙ)** — `HtmlParser::extract_text` обрабатывал только собственный текст body, поэтому корень документа вида `<!DOCTYPE html><html>...</html>` давал пустой результат. Парсер теперь обходит дочерние элементы корня документа и возвращает видимый текст независимо от doctype.
- Новый регрессионный тест `test_extract_text_with_doctype`.
- Файлы: `aios-browser/src/html_parser.rs`

### `aios-ipc`: политика `DropOldest` удаляла самый критичный пакет
- **BUG-022 (СРЕДНИЙ)** — `IpcBus` `DropOldest` извлекал элемент из начала очереди, но очередь упорядочена по приоритету (наивысший первым), поэтому переполнение выбрасывало самый важный пакет и сохраняло наименее важный. Теперь удаляется с конца (наименьший приоритет).
- Новый тест `test_drop_oldest_keeps_highest_priority`.
- Файлы: `aios-ipc/src/bus.rs`

### `aios-bridge`: список процессов не показывал самый новый; метрики состояния всегда были 0
- **BUG-023 (СРЕДНИЙ)** — `status_handler` перебирал PID `0..process_count`, но идентификаторы процессов начинаются с 1, поэтому самый новый процесс никогда не отображался. Теперь используется `scheduler.all_processes()`.
- **BUG-024 (СРЕДНИЙ)** — ветка `MetricType::All` читала `process_count` после удаления планировщика, фиксируя `0`. Счётчик теперь читается до удаления.
- Файлы: `aios-bridge/src/server.rs`

### `aios-tui`: возврат назад в Web «пинг-понгом» вечно крутился
- **BUG-025 (СРЕДНИЙ)** — нажатие `b` для возврата назад снова добавляло текущую страницу в историю, поэтому возврат к A и повторное `b` возвращали к B (цикл A↔B). `load_url` теперь принимает `push_history: bool`; возврат назад вынимает из истории без повторного добавления. Обновлены все точки вызова (навигация, клик по ссылке, открытие из сайдбара).
- **BUG-026 (СРЕДНИЙ)** — быстрые нажатия `B` могли открыть второе окно нативного браузера. Атомарный флаг `WEB_BROWSER_SPAWNING` теперь разрешает только один запуск.
- Файлы: `aios-tui/src/main.rs`

### `aios-gui`: открытие браузера блокировало UI до 45 с и могло открыться дважды
- **BUG-027 (СРЕДНИЙ)** — открытие WebView происходило синхронно в потоке egui. Теперь оно запускается в фоновом потоке с ячейками `pending_browser`/`pending_browser_error` и флагом `browser_opening`; `poll_browser_open` подхватывает результат каждый кадр.
- Файлы: `aios-gui/src/app.rs`

### `aios-search`: redirect-URL DuckDuckGo `uddg` не раскрывался
- **BUG-028 (СРЕДНИЙ)** — URL результатов, указывающие на `/l/?uddg=...`, возвращались как есть. `resolve_duckduckgo_url` теперь извлекает параметр `uddg` (пропуская значения, не начинающиеся с http/s).
- `aios-search` добавляет зависимость `url`; 4 новых теста.
- Файлы: `aios-search/src/backends.rs`, `aios-search/Cargo.toml`

### `aios-context`: пакеты телеметрии и сжатия затирали предыдущие данные
- **BUG-029 (СРЕДНИЙ)** — `save_telemetry` писал каждый пакет под один и тот же ключ, поэтому более поздние пакеты затирали ранние. Ключи теперь берутся из монотонного счётчика `TELEMETRY_NEXT_KEY` в `META_TABLE`.
- **BUG-030 (СРЕДНИЙ)** — ключи чанков сжатой телеметрии строились от ключа метрики/времени, который совпадал в каждом раунде, так что каждое сжатие затирало предыдущий чанк. Чанки теперь используют монотонный `next_chunk_id`.
- Новые тесты `test_save_telemetry_does_not_clobber_previous_batches` и `test_multiple_compression_rounds_do_not_collide`.
- Файлы: `aios-context/src/persistence.rs`, `aios-context/src/compressed_telemetry.rs`

### `aios-core`: `response_err` терял текст ошибки
- **BUG-031 (СРЕДНИЙ)** — `response_err` возвращал `Payload::Empty`, выбрасывая текст ошибки. Сообщение теперь передаётся как `Payload::Text(msg)`.
- Новый тест `test_response_err_carries_message`.
- Файлы: `aios-core/src/ipc_protocol.rs`

### `aios-security`: `remaining_ms` у capability был инвертирован
- **BUG-032 (НИЗКИЙ)** — `remaining_ms()` вычислял `now − expires`, возвращая почти ноль для долгоживущих capability. Теперь `expires_at_ms.saturating_sub(now_ms())`.
- Новый тест с будущим сроком истечения.
- Файлы: `aios-security/src/capability.rs`

### `aios-process-mgr`: счётчик наследования никогда не считался
- **BUG-033 (НИЗКИЙ)** — `total_inheritances` был объявлен, но не инкрементировался, поэтому всегда показывал 0. Теперь он растёт в обоих путях повышения приоритета (при взятии блокировки и при запросе ресурса) и доступен через `state()`.
- Новые тесты.
- Файлы: `aios-process-mgr/src/priority_inheritance.rs`

### `aios-wasm`: восстановление линейной памяти молча обрезало лишние данные
- **BUG-034 (НИЗКИЙ)** — `restore_linear_memory` копировал `min(data, memory)`, молча теряя байты. Теперь при превышении размера памяти возвращается явная ошибка; `aios-live-update` логирует предупреждение при неудачном восстановлении.
- Новый тест `test_restore_linear_memory_rejects_oversized_data`.
- Файлы: `aios-wasm/src/sandbox.rs`, `aios-live-update/src/wasm_engine.rs`

### `aios-process-mgr`: CPU affinity применялся к потоку планировщика
- **BUG-035 (НИЗКИЙ)** — вызов affinity ОС действует на вызывающий поток, поэтому маска применялась к потоку планировщика, а не к потоку процесса. Маска теперь хранится на поток и применяется самим порождённым потоком перед выполнением payload; `validate_cores` предварительно проверяет маску.
- Файлы: `aios-process-mgr/src/cpu_affinity.rs`, `aios-process-mgr/src/scheduler.rs`

### `aios`: инверсия порядка блокировок TUI/моста
- **BUG-036 (НИЗКИЙ)** — вкладка блоков в TUI брала блокировки `scheduler → registry`, а мост — `registry → scheduler`, классическая предпосылка взаимоблокировки. Теперь везде порядок `scheduler → registry`; список процессов строится через `all_processes()` вместо жёстко заданных PID 1..5.
- Файлы: `aios/src/tui/ui.rs`

### `aios`: 32-битное переполнение `AdapterRAM` в WMIC
- **BUG-037 (НИЗКИЙ)** — значение `AdapterRAM` = 0xFFFFFFFF (VRAM более 4 ГБ) показывалось как мнимые ~4 ГБ вместо неизвестного. Такие значения теперь считаются неизвестными (0).
- Файлы: `aios/src/hw_probe.rs`

### `aios-wasm`: `timeout_ms` теперь применяется через тикер эпохи
- **BUG-038 (НИЗКИЙ)** — `timeout_ms` никогда не применялся как реальное время: ни один поток не вызывал `Engine::increment_epoch()`, поэтому дедлайн эпохи был недостижим, и только топливо ограничивало выполнение. Фоновый тикер на движок (`EpochTicker`) теперь инкрементирует эпоху каждые `timeout_ms / 4`; store взводятся на `EPOCH_TICKS_PER_TIMEOUT = 4` тика, а `call_func`/`instantiate` (плюс `init`/`start` в executor) перевзводят дедлайн перед каждым вызовом wasm, так что каждый вызов ограничен `timeout_ms`, а долгоживущие store продолжают работать.
- Новые тесты `test_epoch_timeout_interrupts_runaway_wasm` и `test_epoch_deadline_rearmed_between_calls`; всего в aios-wasm теперь 56 unit-тестов.
- Файлы: `aios-wasm/src/sandbox.rs`, `aios-wasm/src/executor.rs`

### Тесты и верификация
- Набор workspace: 82 test-цели, 0 падений в debug. `cargo clippy --workspace --all-targets -- -D warnings` — 0 предупреждений; `cargo fmt --all --check` — чисто.
- 17 новых тестов на каждый фикс (включая два теста на тайм-аут эпохи).

## v2.6.0 — AI Console: слэш-команды, панель справки, смена бэкенда на лету (2026-08-04)

### TUI ядра (`aios`) — AI Console (вкладка 3): переработка
- **Система слэш-команд** в строке ввода ИИ: `/help`, `/status`, `/clear`, `/history`, `/system <промпт>`, `/model <имя>`, `/backend <groq|openrouter|google|micro|full>`, `/key <api-ключ>`, `/temp <0.0-2.0>`, `/tokens <1-8192>`
- **Смена бэкенда на лету**: `/backend`, `/model` и `/key` асинхронно пересоздают общий `LlmEngine` внутри `BridgeContext`, поэтому HTTP-эндпоинт `POST /api/v1/llm/query` использует ту же конфигурацию, что и консоль; каждый запрос также повторно применяет текущую конфигурацию консоли перед выполнением
- **Панель справки**: встроенный стилизованный справочник клавиш и слэш-команд во вкладке AI, открывается по `h` или `/help`, закрывается `Esc`/`h`/`q`
- **История промптов**: `Up`/`Down` листают последние 50 промптов во время ввода; `/history` выводит их списком; `/clear` очищает чат
- **Строка состояния**: живая строка `backend | model | temp | tokens | state` (`thinking...` / `done: Nms[, N tokens]` / ошибка); `/status` печатает полный отчёт, включая найденные локальные GGUF-модели
- **Полировка отрисовки**: длинные ответы переносятся по ширине панели, промпты пользователя (`>`) подсвечиваются цианом, строки `[error]` — красным, буфер вывода увеличен (200 записей)
- `TuiApp` получил `ai_system_prompt`, `ai_config`, `ai_history`/`ai_history_index`, `ai_show_help`, `ai_status`; новые хелперы `submit_ai_query`, `handle_ai_command`, `apply_config_async`, `push_ai_line`

### `aios-llm`: доступ к конфигурации
- `LlmEngine::config() -> LlmConfig` плюс аксессоры `config()` в `CloudEngine`/`LocalEngine`; новый хелпер `provider_name(&CloudProvider)` и `LlmEngine::backend_label()`
- 1 новый unit-тест `test_engine_config_accessor` (всего в aios-llm: 9)

### Тесты и верификация
- Полный набор workspace вырос до 1149 тестов, все проходят в debug и release (изменённые крейты)
- `cargo clippy --workspace` — 0 предупреждений, `cargo fmt --all` — чисто

## v2.3.0 — Хранилище блоков: сервис обновлений + сетевые настройки (2026-08-03)

### `aios-store`: источники, каталог, установщик, менеджер
- Новый модуль `aios-store::source`: `StoreSource` / `SourceKind` — три источника блоков: `github:owner/repo`, `local:path`, `http://host:port` (сервис обновлений)
- Новый модуль `aios-store::catalog`: `fetch_index` / `download_block` (async HTTP + локальное сканирование), `parse_name_version`
- Новый модуль `aios-store::installer`: `BlockInstaller` — установка `{name}_{version}.wasm` + sidecar JSON, проверка SHA-256, `list_installed` / `find_installed` / `uninstall`, `backup` / `rollback` (`.bak`), `check_updates`, семантический `cmp_version`
- Новый модуль `aios-store::manager`: фасад `StoreManager` — `search`, `install`, `update` (автооткат при ошибке), `check_updates`, `parse_source_spec`, `block_on` для синхронных контекстов
- Исправление: `rollback` теперь удаляет текущий (битый/новый) файл версии перед восстановлением бэкапа, поэтому `find_installed` возвращает откаченную версию

### Новый крейт `aios-net-config`
- `NetworkConfig` / `ProxyConfig` / `DnsConfig` / `InterfaceConfig` / `ProxyProtocol` с JSON-сериализацией и частичными обновлениями (`apply_updates` с валидацией)
- `NetworkConfigStore`: атомарное сохранение JSON (временный файл + rename) в `AIOS_DATA_DIR`
- `NetSettingsBlock`: `StatefulBlock` поверх IPC-шины с командами `net_get`, `net_set`, `net_reset`, `net_persist`; извлечение/восстановление состояния через bincode

### `aios-bridge`: эндпоинты сервиса обновлений
- `GET /index.json` и `GET /store/index.json` — «сырой» каталог блоков с диска
- `GET /blocks/{name}.wasm` и `GET /store/blocks/{name}.wasm` — скачивание бинарника блока
- `POST /api/v1/store/publish` — публикация пользовательского блока (base64 wasm + SHA-256 + манифест); роль локального сервиса обновлений
- `BridgeContext` получил поле `blocks_dir` (из `AIOS_BLOCKS_DIR`, по умолчанию `./blocks`)

### `aios-tui`: команды шелла
- `store list | sources | add-source <spec> | search <q> [--source N] | install <name> [--source N] | update [name] [--source N] | uninstall <name> | rollback <name>`
- `net get | net set key=value ... | net reset` — просмотр/изменение/сохранение сетевой конфигурации через `NetSettingsBlock`

### Тесты и верификация
- `aios-net-config`: 32 юнит-теста (валидация, JSON roundtrip, блок IPC, roundtrip состояния)
- `aios-store`: 42 юнит-теста (URL источников, сканирование каталога, установщик, откат, менеджер)
- Интеграция: `test_block_store_update_flow` (поиск → установка → отклонение подделки → обновление → откат) и `test_net_settings_block_roundtrip`; всего в интеграционном наборе 30 тестов
- Полная сборка workspace, `cargo test --workspace`, `cargo clippy --workspace` (0 предупреждений), `cargo fmt --all` — всё проходит

## v2.2.9 — Полноценный нативный браузер из вкладки Web (2026-08-02)

### `aios-tui`: открытие любой страницы в настоящем браузере
- `B` во вкладке Web открывает текущую страницу в **полноценном нативном браузере** (`aios-webview`: WebView2 — JavaScript, CSS, картинки, реальный рендеринг). Окно переиспользуется между нажатиями и автоматически пересоздаётся, если закрылось; открытие идёт в фоновом потоке, так что TUI не зависает
- `n` открывает выбранную ссылку в нативном браузере (дополняет `o`/`Enter`, которые открывают её в текстовом виде)
- Handle браузера живёт в модульном `OnceLock<Mutex<Option<WebBrowser>>>` — ядро, реестр блоков и планировщик не менялись
- Текстовые загрузки теперь шлют десктопный User-Agent + заголовок `Accept: text/html` и используют таймаут 15с (`http_client()`), поэтому больше сайтов отвечают вместо бот-блокировки, а зависший хост не может повесить загрузку

## v2.2.8 — Навигационный сайдбар с историей во вкладке Web (2026-08-02)

### `aios-tui`: сайдбар истории во вкладке Web
- Новый сайдбар фиксированной ширины (`SIDEBAR_WIDTH = 26`) слева от панели страницы: текущая страница первая (отмечается `▸`), затем история посещений от новых к старым, без дублей
- Ярлыки сайдбара — компактные URL (`https://www.example.com/deep/path` → `example.com/deep/path`), обрезаются с `…` до ширины панели
- Фокус переключается клавишей `\` (как `g` для омнибокса): `j`/`k`/`Up`/`Down` двигают выбор, `Enter`/`o` открывают выделенную запись (перезагружает текущую страницу, если выбрана она), `Esc` возвращает к списку ссылок; выбор зацикливается
- Ширина текста страницы теперь учитывает сайдбар: `web_page_width()` вычисляет ширину переноса из ширины терминала минус сайдбар, рамки и префикс строки; `wrap_width` считается так при старте и на каждом `Event::Resize` (завершает follow-up Фазы 37 «пропорциональная панель»)
- Новые хелперы `web_nav_entries()`, `compact_url_label()`, `web_page_width()`; 8 новых unit-тестов

## v2.2.7 — Перенос текста страницы по ширине во вкладке Web (2026-08-01)

### `aios-tui`: единицы прокрутки теперь совпадают с визуальными строками
- Новый хелпер `wrap_text()` переноса слов (без новых зависимостей): переносит каждую строку страницы по ширине терминала, принудительно разбивает слишком длинные слова и сохраняет пустые строки и ведущие отступы (вложенные списки/таблицы не теряют структуру)
- `draw_web` рендерит предварительно перенесённые строки вместо ratatui-переноса, поэтому «строка страницы» всегда равна одной строке терминала; индикатор прокрутки и клавиши `u`/`d`/`PageUp`/`PageDown` теперь работают по **визуальным** строкам — нажатие `d` двигает ровно на одну видимую строку, а низ длинной страницы достижим
- `WebState.wrap_width` отслеживает ширину терминала: инициализируется из `crossterm::terminal::size()` при старте и обновляется на каждом `Event::Resize`
- `web_scroll` ограничивает прокрутку по количеству перенесённых строк; 4 новых unit-теста для `wrap_text` (перенос по границе слов, принудительный разрыв длинных слов, сохранение отступов/пустых строк)

## v2.2.6 — Отзывчивая вкладка Web: фоновая загрузка, кэш страниц, прокрутка ссылок (2026-08-01)

### `aios-tui`: неблокирующие веб-запросы
- `load_url` / `navigate_web` больше не блокируют TUI: загрузка страниц и поиск выполняются на фоновых потоках, а результат подхватывается `check_page_cache()` каждый кадр (ранее неиспользуемый исходящий канал `page_cache` теперь задействован)
- Монотонный счётчик поколений загрузки (`WebState.web_fetch_gen`) отбрасывает устаревшие результаты — медленный старый запрос не может перезаписать более новую навигацию
- Панель «Loading...» остаётся активной, пока страница загружается

### `aios-tui`: ограниченный кэш страниц
- `WebState.cache` хранит до `WEB_CACHE_CAP = 20` недавно загруженных страниц по ключу URL (старейшие вытесняются); повторное посещение или возврат назад (`b`) по закэшированному URL рендерится мгновенно без сетевого запроса
- 2 unit-теста: вставка/поиск/дедупликация кэша и вытеснение по лимиту

### `aios-tui`: прокрутка списка ссылок и цвета заголовков
- Окно ссылок прокручивается вместе с выбором (`WebState.links_scroll`): при более чем `LINKS_VIEW_ROWS = 6` ссылках окно следует за выбранной строкой, а в заголовке виден диапазон (`3–8 / 23`)
- Текст страницы теперь раскрашивает структуру: заголовки (`#`) — жирным циановым, пустые строки — тёмно-серым
- 3 новых unit-теста: ограничение прокрутки ссылок, применение результата загрузки, отбрасывание устаревшего поколения

## v2.2.5 — WHATWG-совместимый рендеринг HTML во вкладке Web TUI (2026-08-01)

### `aios-browser`: HtmlParser перестроен на `scraper`/html5ever
- Прежний regex-парсер HTML заменён на **WHATWG-совместимый** конвейер `html5ever` (`scraper` 0.21 + `ego-tree` 0.9; большинство зависимостей уже были в Cargo.lock через `wry` → `dom_query`, поэтому прирост веса минимален)
- Извлечение текста теперь **структурировано**: заголовки становятся `#`/`###`, списки `•`/`1.`, `pre`/`br` сохраняют форматирование, строки таблиц — через `|`, `hr` рисуется как разделитель, изображения — как `[alt]`; `<script>`, `<style>`, `<head>`, `<iframe>` и скрытые элементы пропускаются
- Извлечение ссылок резолвит каждый `href` относительно базового URL страницы (теперь работают protocol-relative и относительные ссылки), дедуплицирует и отфильтровывает не-web-схемы (`javascript:`, `mailto:`, `tel:`, `#якорь`); корневые URL канонизируются без завершающего слэша
- **28 unit-тестов** (было 21): извлечение текста, ссылки, заголовки, удаление скриптов и структура макета

### `aios-tui`: навигация и рендеринг вкладки Web
- `WebState` получает `history: Vec<String>` — предыдущий URL запоминается перед каждой навигацией
- Новые клавиши вкладки Web: `b` = назад в истории, `u`/`d` = прокрутка текста страницы ±1 строка, `PageUp`/`PageDown` = ±20 строк
- Область текста страницы рендерится по видимой высоте окна с переносом (`Wrap { trim: false }`) и индикатором прокрутки `X–Y` в заголовке; заголовок окна ссылок перечисляет полный набор клавиш
- `draw_web` больше не переполняет панель страницы; справка F1 перечисляет новые клавиши

## v2.2.4 — Полноценный нативный браузер (WebView) + горячая клавиша GUI (2026-08-01)

### Новый крейт: `aios-webview` — настоящий браузерный движок
- Полноценный браузер в терминале невозможен (терминал не рендерит CSS/JS) — теперь это **нативное окно WebView** (WebView2 на Windows, WebKitGTK на Linux, WKWebView на macOS) с куки, JavaScript и историей «из коробки»
- `WebBrowser::open(target)` запускает браузер на выделенном фоновом потоке (событийный цикл winit 0.30 + webview wry 0.56), поэтому вызывающий код никогда не блокируется; `navigate`/`back`/`forward`/`close` — неблокирующие команды через `EventLoopProxy`
- Персистентный профиль: куки и хранилище переживают перезапуск через `WebContext` в `AIOS_DATA_DIR`/`aios/webview` (каталог данных ОС, если не задано), с учётом переменной `AIOS_DATA_DIR`
- `resolve_target()` — логика омнибокса: полный URL → как есть, голый хост → `https://`, обычный запрос → DuckDuckGo (HTML-версия); **5 unit-тестов**
- Модуль `launcher`: находит бинарник `aios-gui` (рядом с текущим исполняемым файлом, затем PATH) и запускает его; **2 unit-теста**
- Добавлен в workspace; безопасен для headless (`cargo test` не открывает окон)

### `aios-gui`: Вкладка Browser (7-я) с нативным webview
- Новая вкладка **Browser** (F7, «🌐 Browser» в сайдбаре): омнибокс (URL или поисковый запрос), кнопки Back/Forward, переключатель Open/Close, строка статуса
- Первая навигация автоматически открывает окно браузера; вкладка управляет нативным окном — куки, JS и история живут в движке
- Нижняя панель обновлена: `... F6=Deps F7=Browser`; в `AiosApp` добавлены поля `browser`/`browser_addr`/`browser_status` и методы open/navigate/back/forward/close
- Новый unit-тест для веток ошибок закрытого браузера

### `aios-tui` и ядро `aios`: горячая клавиша GUI `W`
- Нажатие **`W`** запускает дашборд AIOS GUI из обоих TUI; сбой (бинарник не найден) логируется, а не роняет программу
- Справка F1 перечисляет новую клавишу

## v2.2.3 — Веб-омнибокс и непрозрачная справка F1 (2026-07-31)

### `aios-tui`: Омнибокс вкладки Web
- Строка URL стала **омнибоксом**: можно вводить полный URL (`https://...`), голый хост (`example.com`, автоматически получает `https://`) или обычный поисковый запрос (`как работает AIOS`, ищется через DuckDuckGo и отображается как страница)
- После `Enter` омнибокс **автоматически снимает фокус**, поэтому ввод больше не «залипает» — сразу можно перемещаться по результатам (`j`/`k`) и открывать ссылку
- `Enter` теперь открывает выбранную ссылку (как и `o`), когда омнибокс не в фокусе
- Новое поле `search_query` в `WebState`; в строке показывается `search: <запрос>` для страниц поиска
- Новые unit-тесты для определения «URL или запрос» (`is_url_input`, 4 теста)

### `aios-tui`: Справка F1
- Справка стала **полноэкранной непрозрачной панелью**: сначала рисуется `Clear`, а контент добивается до высоты экрана, поэтому фон дашборда больше не просвечивает сквозь текст справки (раньше остаточные ячейки под текстом оставались видны, и всё сливалось)

### Ядро `aios`: Клавиша браузера (`b`)
- `dispatch_open_url` теперь нормализует ввод: голые хосты становятся URL `https://`, обычные запросы — ссылками на поиск DuckDuckGo, открываются в системном браузере; подпись ввода — `URL/query:`

## v2.2.2 — Исправлена оболочка безопасного режима в aios-tui (2026-07-31)

### `aios-tui` и `aios-watchdog`
- **BUG-020 исправлен:** все команды SafeModeShell (`ps`, `blocks`, `kill`, `spawn`, `load`, `unload`, `status`, `logs`, `restart`, `help`, `exit`) раньше возвращали `Error: Unknown command` на вкладке Shell — `execute_shell_cmd` отправлял всё, кроме `fetch`/`search`/`open`/`clear`, в `ShellCommand::Unknown`, минуя `SafeModeShell::parse_command`
- Команды теперь идут через единый парсер `SafeModeShell::parse_command`, полностью восстанавливая набор команд безопасного режима в TUI
- `help`/`?` теперь дополнительно перечисляют TUI-специфичные команды (`fetch`, `search`, `open`, `clear`)
- Вывод `blocks` приведён в порядок: состояние блока печатается как `Active` вместо `Some(Active)` через `registry.topology_with_state()`

## v2.2.1 — Переключение вкладок Alt+цифра (2026-07-31)

### `aios-tui` и ядро `aios`
- Новые горячие клавиши `Alt+1`-`Alt+7` переключают вкладки в `aios-tui` даже при активной командной строке Shell, строке URL Web, окнах загрузки блоков или поверх справки F1 — раньше цифры перехватывались активным полем ввода, и переключить вкладку со вкладки Shell было невозможно
- Ядро `aios` получает `Alt+1`-`Alt+4` переключение вкладок, работающее и при активной строке URL браузера (`b`), и при активной строке AI-запроса; переключение выходит из `browser_mode`/`ai_mode`
- Обычное цифровое переключение вкладок в ядре `aios` больше не похищает цифры, вводимые в строку AI-запроса
- Семь цифровых веток в `aios-tui` вынесены в общий хелпер `switch_tab`

## v2.2.0 — Фаза 33: Браузерный блок «из коробки» (2026-07-31)

### `aios-browser`: Полноценный блок ядра (`BrowserBlock`)
- Новый `BrowserBlock`, реализующий `StatefulBlock` (`aios-browser/src/block.rs`), экспортируется как `aios_browser::BrowserBlock`
- IPC-команды: `browse` (загрузка и парсинг страницы, возвращает bincode-сериализованный `Page`), `open_native` (открыть URL в системном браузере через крейт `open`), `browser_status` (конфиг + состояние в JSON); поддерживается `HealthCheck`
- Нет постоянного рантайма в поле — каждая навигация выполняется на выделенном однониточном Tokio-рантайме, безопасно и из sync-, и из async-контекста (исправлено падение при drop рантайма внутри async)
- Извлечение/восстановление состояния через bincode (`BrowserConfig` + `BlockState`)
- **7 новых unit-тестов** для `BrowserBlock`

### Ядро (`aios`) — регистрация блоков при загрузке
- Исправлено: ранее ядро запускалось с **пустым реестром блоков** (противоречие `docs/ARCHITECTURE.md`)
- При загрузке регистрируются 4 базовых блока (hal, ipc_bus, scheduler, browser), boot-обнаружение блоков на диске из `AIOS_BLOCKS_DIR` (по умолчанию `./blocks`), браузерный блок подключён к `MessageRouter` (`OrchestratorState` получил поля `router` + `browser_block_id`)
- Браузер работает «из коробки» на новом компьютере: не нужны ни конфиг, ни установленный браузер, ни сеть для запуска

### TUI ядра — клавиша браузера
- Новая клавиша `b`: режим ввода URL, `Enter` отправляет команду `open_native` в браузерный блок через `MessageRouter`, результат пишется в журнал событий
- Добавлена строка ввода URL над строкой подсказок; строка подсказок обновлена (`[b] browse`)

### `aios-tui` и `aiosd`
- Оба бинарника теперь регистрируют браузерный блок при загрузке вместе с hal/ipc_bus/scheduler

### Исправлены пред-существующие падения тестов
- `tests/browser_search_tests.rs` `test_html_parser_extract_text` падал — `HtmlParser::extract_text` включал текст `<head>`/`<title>`; теперь вырезается `<head>...</head>` (только текст тела страницы), как в реальном браузере
- `tests/browser_search_tests.rs` `test_duckduckgo_parse_results` падал — `DuckDuckGoBackend::parse_html_response` использовал смещение `+7` после `href="` (6 символов), теряя начальную `h` у каждого URL; исправлено на `+6`
- Добавлен unit-тест `test_extract_text_strips_head` (всего в aios-browser: 18)
- `tests/chaos_test.rs` `test_chaos_reporter_rapid_fire` падал — ассертил плейнтекст `event #0` для отчёта, заред актированного через zero-knowledge (чётные индексы); ассерты теперь проверяют редактирование (`event #0` отсутствует, `event #1`/`event #99` присутствуют, `"redacted":true` присутствует)
- `tests/e2e_pipeline_test.rs` `test_e2e_easylang_wasm_pipeline` падал — `WorkflowCompiler::generate_wat` генерил `init`/`start` с `(result i32)`, а `BlockExecutor::execute_block` вызывает их с пустым буфером результатов, поэтому вызовы падали и `functions_called` не содержал `init`/`start`; `init`/`start` теперь экспортируются без результата (в соответствии с контрактом исполнителя и его unit-фикстурами)
- `tests/e2e_pipeline_test.rs` `test_e2e_bridge_http_endpoints` падал — `MetricCollector` моста нигде не заполнялся, поэтому `/api/v1/metrics` всегда возвращал пустой Prometheus-текст (без строк `# HELP`); добавлен axum-middleware, записывающий счётчик `http_requests_total`, gauge `http_last_latency_ms` и гистограмму `http_request_latency_ms` для каждого запроса
- `tests/stress_fault_tolerance.rs` `test_fault_tolerance_scheduler_survives_crash` падал — ассертил, что high-priority replacement запланируется сразу, но шедулер продолжает текущий процесс до истечения кванта (time-slicing, без вытеснения на середине кванта — тот же контракт, что в `test_priority_scheduling`); тест теперь планирует после спавна replacement



### Сквозные интеграционные тесты (`tests/e2e_pipeline_test.rs`)
- HW & Core Probe: проверка профиля mock_modern (модель CPU, ядра, RAM, AI tier, сериализация)
- LLM & Intent Routing: тесты IntentParser для команд show/kill/list/check (EN/RU)
- EasyLang & WASM Pipeline: цепочка EasyLangParser → WorkflowCompiler → wasm → BlockLoader → BlockExecutor
- IPC & Context Store: IpcBus send/receive, EmbeddedContextStore telemetry, RingBuffer zero-copy, Crypto hash, PersistentStore redb
- Bridge HTTP Gateway: axum-сервер на эфемерном порту, endpoints /api/v1/health, /status, /workflow, /metrics, /intent

### Стресс-тесты и устойчивость к сбоям (`tests/stress_fault_tolerance.rs`)
- 50 параллельных WASM-блоков: регистрация, выполнение, проверка identity-функции, IPC-обмен
- IPC пропускная способность: 500 пакетов через 50 блоков с таймингами (<2s отправка, <2s получение)
- Изоляция паники блока: CrashReporter генерирует BlockCrash-отчёт, остальные 9 блоков продолжают работу
- Выживаемость планировщика: 20 процессов → убийство одного → 19 выживших + замена
- Серийные сбои: 10 процессов, убито 5, планировщик продолжает планирование

### Кроссплатформенные скрипты установки (`scripts/`)
- `scripts/install.sh` (Linux/macOS): проверка зависимостей (git, curl, cargo), автоустановка rustup, `cargo build --release`, копирование в /usr/local/bin или ~/.local/bin, создание `~/.aios/{models,blocks,logs}`, загрузка модели Qwen2.5-0.5B GGUF
- `scripts/install.ps1` (Windows): аналогичная логика для PowerShell, обновление PATH пользователя, структура каталогов Windows

### Сопровождение
- Исправлены ошибки компиляции в `chaos_test.rs` (use of moved value) и `browser_search_tests.rs` (разделитель raw string, неверный путь импорта BrowserEngine)
- Добавлены `aios-llm`, `aios-builder`, `tokio`, `serde_json`, `portpicker`, `reqwest` в dev-зависимости интеграционных тестов

## v2.0.0 — Фаза 31: Единый бинарник `aios` (2026-07-30)

### Новый крейт: `aios` — единый системный бинарник
- Новый крейт `aios` объединяет все 17+ крейтов рабочего пространства в один исполняемый файл
- Режимы: `aios` (интерактивный TUI) и `aios --daemon` (headless-сервер)
- Член рабочего пространства в корневом Cargo.toml

### Обнаружение оборудования (`hw_probe.rs`)
- Реальное обнаружение CPU: название бренда, физические/логические ядра, архитектура x86_64/ARM64, флаги инструкций (AVX2, AVX-512, SSE4.2, AES-NI, NEON)
- Реальное обнаружение RAM: всего/использовано/свободно в байтах и ГБ через sysinfo
- Реальное обнаружение GPU: модель + VRAM через nvidia-smi (Linux), wmic (Windows), system_profiler (macOS)
- Классификация AI Tier: Tier1 (AVX-512/AVX2+16GB+GPU) / Tier2 (AVX2+4GB) / Tier3 (запасной)

### Асинхронный оркестратор (`orchestrator.rs`)
- Асинхронная инициализация всех подсистем: IPC шина, Scheduler, BlockRegistry, AccessControl, Watchdog, LLM Engine, WASM Executor, Telemetry (TraceContext/FlightRecorder/MetricCollector)
- Bridge HTTP-сервер (axum) на порту 8080 с поддержкой корректного завершения
- Конвейер логов через Arc<Mutex<Vec<String>>>, общий с TUI

### Интерактивная TUI-панель (`src/tui/`)
- Заголовок: версия, статус, аптайм, CPU, RAM
- 4 вкладки навигации через Tab/F1/1-4
- Вкладка 1: Система и оборудование — CPU, индикатор RAM, GPU, ОС, AI Tier, статус подсистем
- Вкладка 2: Блоки и процессы — содержимое BlockRegistry, список процессов Scheduler
- Вкладка 3: AI Консоль — интерактивная консоль запросов LLM с реальным выводом
- Вкладка 4: Studio GUI Bridge — URL моста, API-эндпоинты, статус
- Подвал: поток событий (3 видимые строки) с цветовой кодировкой (ERROR=красный, WARN=жёлтый, Bridge=голубой)
- Горячие клавиши: q=выход, g=открыть браузер, r=переопределить HW, Space=пауза логов, Tab/F1=следующая вкладка, 1-4=перейти на вкладку

### Зависимости
- Clap для парсинга CLI
- ratatui + crossterm для TUI
- sysinfo для обнаружения оборудования
- open для запуска браузера

## v1.3.0 — Фаза 30: Оболочка и справка F1 в TUI (2026-07-30)

### aios-tui: Вкладка оболочки (Вкладка 7) и справка F1
- Новая вкладка Shell (вкладка 7, клавиша '7') с интерактивной командной строкой
- Ввод команд в приглашении, Enter для выполнения, ↑/↓ для истории команд
- Справка F1: переключение по F1 или '?', закрытие по F1/Esc/'?'
- Новые команды: `fetch <url>` загрузка блока по URL, `search <query>` веб-поиск через DuckDuckGo, `open <url>` навигация на URL в веб-вкладке, `clear` очистка вывода
- ShellState: input_buffer, output (Vec<String>), command_history, history_pos
- Новые функции: draw_shell(), draw_help(), execute_shell_cmd()
- Подвал обновлён: 1-7, F1=Help, :=Cmd (убраны g/o, теперь в справке)

## v1.3.0 — Фаза 29: Вкладка веб-браузера в TUI (2026-07-30)

### aios-tui: Вкладка веб-браузера (Вкладка 6)
- Новая вкладка Web (вкладка 6, клавиша '6') в TUI-дашборде для веб-сёрфинга с клавиатуры
- `g` — Фокус на строку URL, ввод URL и нажатие `Enter` для навигации
- `o` — Открыть выбранную ссылку
- `j/k` — Перемещение выбора ссылок вверх/вниз
- `Esc` — Снять фокус со строки URL
- Фоновая загрузка через reqwest blocking + HtmlParser из aios-browser
- WebState: url_input, current_url, page (PageContent), loading, error, input_focused, scroll
- PageContent: url, title, text, links Vec<(String,String)>
- Двуязычные обновления документации (CHANGELOG, INTERFACE, ARCHITECTURE)

## v1.2.0 — Фаза 26+27: Атомарные обновления, магазин, телеметрия и отладка (2026-07-29)

### aios-updater — Новый крейт: Атомарный Dual-Boot и Hot-Swap
- Новый крейт `aios-updater` — атомарные обновления с dual-boot слотами, движком горячей замены и откатом по таймеру
- `DualBootManager` — управление слотами A/B с `swap()`, `boot_success()`, `detect_active_slot()`, информацией о слотах
- `HotSwapEngine` — обёртка над aios-live-update для отслеживания горячей замены блоков по ID со счётчиком
- `RollbackManager` — откат на основе снимков с настраиваемым таймаутом (по умолчанию 1с автооткат), очистка снимков
- 12 unit-тестов: создание слотов, переключение, успешная загрузка, горячая замена, откат успех/таймаут/очистка

### aios-store — Новый крейт: Децентрализованный WASM-реестр
- Новый крейт `aios-store` — WASM-реестр блоков с валидацией SHA-256, подписями Ed25519 и реестром магазина
- `ManifestInfo` — name, version, description, author, capabilities, wasm_sha256, signature, store_url
- `ManifestValidator` — валидация содержимого SHA-256, проверка подписей Ed25519, белый список capability
- `StoreRegistry` — карта ключей name@version с `register()`, `get()`, `find_all()`, `list()`, `unregister()`
- `StoreClient` — HTTP-клиент для получения индекса магазина и загрузки WASM-блоков
- 9 unit-тестов: валидация SHA-256 (успех/неудача), валидация capability (верные/неверные), CRUD реестра

### aios-telemetry — Новый крейт: Структурированная трассировка и метрики
- Новый крейт `aios-telemetry` — сквозная структурированная трассировка, регистратор полёта, метрики Prometheus
- `TraceContext` — дерево спанов с `begin_span()`, `end_span()`, `set_tag()`, `set_status()`, экспорт `to_json()`
- `FlightRecorder` — кольцевой буфер с фильтрацией по типу, настраиваемым макс. событий + хранением, дамп по типу
- `MetricCollector` — счётчики, датчики, гистограммы с `snapshot()`, `to_prometheus()` (формат Prometheus text)
- 17 unit-тестов: вложенность спанов, статус ошибки, экспорт JSON, запись/дамп/очистка регистратора, все типы метрик

### aios-debug — Новый крейт: Отчёты об авариях и обработчик паник
- Новый крейт `aios-debug` — отчёты об авариях с нулевым знанием и кастомный обработчик паник
- `CrashReporter` — генерирует отчёты с опциональным режимом zero-knowledge (хеширование, без данных полёта)
- `CrashKind` — Panic, WatchdogTimeout, OOM, BlockCrash, Unknown
- `PanicHandler` — кастомный хук паники, направляющий информацию в CrashReporter
- 6 unit-тестов: генерация отчёта, режим zero-knowledge, экспорт JSON, последний/все отчёты

### aios-bridge: REST-эндпоинты магазина, метрик, трасс и отчётов об авариях
- `GET /api/v1/store/index` — список всех зарегистрированных манифестов в магазине
- `POST /api/v1/store/register` — регистрация нового манифеста
- `GET /api/v1/metrics` — метрики в формате Prometheus из MetricCollector
- `GET /api/v1/traces` — текущий TraceContext в формате JSON
- `POST /api/v1/crash-report` — создание отчёта об аварии (для отладки), возвращает JSON

### BridgeContext расширен
- Добавлены `StoreRegistry`, `MetricCollector`, `FlightRecorder`, `TraceContext`, `CrashReporter`, `PanicHandler` в BridgeContext
- Все новые экземпляры инициализируются с разумными параметрами по умолчанию в `BridgeContext::new()`

## v1.1.0 — Фаза 25: Безопасный веб-сёрфинг и поиск (2026-07-29)

### aios-browser — Новый крейт: Веб-браузер на WASM
- Новый крейт `aios-browser` — изолированный веб-браузер с HTML-парсером, текстовым рендерером и сетевым доступом через capability-токены
- `BrowserEngine` — основной struct с методом `navigate(url)` для загрузки и рендеринга веб-страниц
- `HtmlParser` — извлекает текст, ссылки, заголовки из HTML; удаляет скрипты, стили, комментарии
- `NetworkClient` — HTTP-клиент через `reqwest` с настраиваемым таймаутом, user-agent, лимитом редиректов
- `Renderer` — конвертирует DOM в markdown-подобный текст с заголовками, ссылками, списками
- `Page` — `url`, `title`, `text_content`, `html`, `links` для структурированных данных страницы
- `BrowserConfig` — `user_agent`, `timeout_secs`, `max_redirects`, `sandbox_enabled`
- 10 unit-тестов: извлечение текста, парсинг ссылок, заголовков, URL-резолвинг, удаление комментариев

### aios-search — Новый крейт: Анонимный веб-поиск
- Новый крейт `aios-search` — мульти-бэкендный анонимный поиск с AI-суммаризацией (TL;DR)
- `SearchEngine` — направляет запросы в настраиваемые бэкенды: DuckDuckGo, SearXNG, Brave
- `DuckDuckGoBackend` — POST через `html.duckduckgo.com/html/`, парсит HTML-ответ
- `SearXngBackend` — GET с `format=json`, парсит JSON-ответ
- `BraveBackend` — GET через `api.search.brave.com`, требует API-ключ в заголовке `X-Subscription-Token`
- `SearchSummarizer` — интеграция с `aios-llm` для AI-суммаризации результатов поиска
- `SearchConfig` — `backend`, `api_key`, `api_url`, `max_results`, `enable_summary`
- 3 unit-теста: конфиг по умолчанию, создание движка, URL бэкендов

### aios-bridge: REST-эндпоинты браузера и поиска
- `POST /api/v1/browse` — принимает `{ "url": "..." }`, возвращает title, text_content, links
- `POST /api/v1/search` — принимает `{ "query": "...", "backend": "...", "max_results": N, "enable_summary": bool }`, возвращает результаты с опциональным AI-кратким содержанием

## v1.0.0 — Фаза 23: Многорежимный AI-движок + Гибридный маршрутизатор намерений (2026-07-29)

### aios-llm: Реальный GGUF-инференс (Micro-Local и Full-Local)
- `LocalEngine` переписан: реальный GGUF-инференс через `candle-core` 0.11 + `candle-transformers` 0.11
- Поддержка Qwen2.5 GGUF: `quantized_qwen2::ModelWeights::from_gguf()`, пошаговая генерация через `LogitsProcessor`
- Micro-Local: Qwen2.5-0.5B-Instruct-GGUF (~300 МБ RAM, INT4)
- Full-Local: Qwen2.5-7B-Instruct-GGUF (~4-8 ГБ RAM, INT4)
- Интеграция `hf-hub` 1.0: `HFClientSync` (blocking) для автоматической загрузки моделей с Hugging Face Hub
- Варианты бэкенда `LocalModelKind::Micro` / `LocalModelKind::Full`
- `detect_local_models()` сканирует `AIOS_MODELS_DIR` или `models/` на наличие `.gguf` файлов
- `download_default_model()` загружает Qwen2.5 GGUF + tokenizer.json через HF Hub
- `LlmEngine::from_config()` теперь диспетчеризирует в `MicroLocal`/`FullLocal` движки
- `factory.rs` обновлён: `BackendKind::MicroLocal` и `BackendKind::FullLocal`

### aios-bridge: LLM Fallback в маршрутизаторе намерений
- `IntentParser::parse_with_llm_fallback()` — когда rule-based парсер возвращает `UserIntent::Unknown`, вызывает LLM для классификации
- LLM получает структурированный system prompt с доступными типами намерений (ProcessControl, BlockManagement, SystemQuery, MemoryCompaction)
- Ответ парсится из JSON обратно в `UserIntent` через `parse_llm_response()`
- `intent_handler` и `workflow_handler` обновлены для использования LLM fallback
- 8 unit-тестов: конфиг по умолчанию, serde round-trip, провайдеры по умолчанию, диспетчеризация, 3x from_config, detect_local_models

### aios-builder: Новый крейт — EasyLang Engine и Auto-Manifest Generator
- Новый крейт `aios-builder` — EasyLang компилятор, движок workflow и авто-генератор манифестов
- Тип `Workflow` — JSON-сериализуемый workflow с именованными шагами, валидацией и serde round-trip
- `AutoManifestGenerator` — анализ WASM-бинарников через `wasmparser`: определение capability из имён экспортов/импортов; ключевой анализ интентов workflow для вывода capability; генерация sidecar `BlockManifestJson` (`name`, `version`, `capabilities`)
- `WorkflowCompiler` — пайплайн компиляции Workflow→WASM: генерация WAT-текста, компиляция WAT→WASM через `wat`
- 8 unit-тестов: обнаружение capability из экспортов/импортов WASM, генерация JSON-манифеста, анализ интентов workflow, компиляция пустого/с шагами, WAT-вывод

#### EasyLang Parser — текстовый DSL → Workflow
- `EasyLangParser` — построчный декларативный DSL: `spawn "browser"`, `timer 5000`, `load "network"`, `query "memory"`, `compact`, `status`
- Автоматическая генерация label из текста команды; опциональный префикс `label:` для кастомных имён
- Комментарии: строки `//` и `#`; пустые строки игнорируются
- 10 unit-тестов: парсинг пустого/комментариев, одна/много команд, кастомные label, ошибка пробела в label, unicode-метки, JSON round-trip

### aios-llm: Новый крейт — Multi-Mode AI Engine
- Новый крейт `aios-llm` — унифицированный LLM-интерфейс с бэкендами Cloud, Micro-Local, Full-Local
- `LlmConfig` — сериализуемая конфигурация: тип бэкенда, модель, API ключ/URL, max tokens, temperature
- `CloudEngine` — HTTP/JSON бэкенд для Groq, OpenRouter, Google AI Studio (OpenAI-совместимый API)
- `LocalEngine` — заглушка для будущего GGUF/ONNX локального инференса (Micro-Local / Full-Local)
- `LlmEngine` enum с `from_config()` фабрикой и `async query()` диспетчеризацией
- 7 unit-тестов: конфиг по умолчанию, serde round-trip, провайдеры по умолчанию, диспетчеризация, локальная недоступность

### aios-bridge: Эндпоинт выполнения workflow
- `POST /api/v1/workflow` — новый эндпоинт, принимающий `{prompts: [string, ...]}` для пакетного выполнения интентов
- Последовательный парсинг и выполнение каждого prompt, возврат результатов по каждому шагу
- Проверка capability для каждого шага индивидуально
- `runWorkflow()` в Builder переведён на единый batch-запрос вместо N отдельных запросов

### aios-studio: Вкладка Easy Builder
- Новая вкладка "Builder" в боковой панели с визуальным step-редактором workflow
- Палитра блоков (Триггеры: Timer, Event; Действия: Spawn, Kill, Load, Unload, Compact, Query)
- Добавление/удаление/перестановка шагов; редактирование prompt для каждого шага (inline input)
- Сохранение/загрузка именованных workflow через localStorage с выпадающим списком и удалением
- Кнопка "Run Workflow" отправляет каждый шаг через `POST /api/v1/intent` и отображает результаты
- Toast-уведомления об операциях сохранения/загрузки/удаления

### aios-studio: SPA Веб-Дашборд
- Новая директория `aios-studio/` — самодостаточное HTML/CSS/JS SPA-приложение
- Дашборд телеметрии в реальном времени: график RAM на Canvas, таблица процессов, карточки здоровья
- Smart Command Palette (Ctrl+K) — отправка намерений на естественном языке через `POST /api/v1/intent`
- Вкладка Security Center — список блоков, матрица capability-токенов, кнопки быстрых действий
- Автопереподключение WebSocket с экспоненциальной задержкой и визуальным индикатором
- Тёмная тема, минимальные зависимости (ноль npm-пакетов), работает в любом современном браузере

### aios-bridge: Раздача Статики
- `tower-http` расширен фичей `fs` для `ServeDir`
- Fallback-роутер на `aios-studio/` — SPA по `/`, CSS по `/style.css`, JS по `/app.js`
- API-маршруты (`/api/v1/*`, `/ws/*`) имеют приоритет; все остальные пути уходят в статику

## v1.0.0 — Bridge & Intent Engine (2026-07-28)

### aios-bridge: HTTP/WebSocket API Gateway
- Новый крейт `aios-bridge` — внешний API-шлюз для GUI/Web-клиентов
- `GET /api/v1/health` — проверка работоспособности с версией и аптаймом
- `GET /api/v1/system/status` — полный снимок системы (процессы, блоки, watchdog, RAM)
- `POST /api/v1/intent` — обработка намерений на естественном языке с проверкой capabilities
- `GET /ws/telemetry` — WebSocket-эндпоинт с потоковой передачей метрик (100ms интервал)
- CorsLayer permissive для кросс-доменных Web-клиентов
- Асинхронный сервер на Axum 0.7 с tokio runtime

### aios-bridge/intent_engine: Правила-ориентированный парсер намерений
- `IntentParser` с двуязычным (RU/EN) сопоставлением правил
- `UserIntent` enum: ProcessControl, BlockManagement, SystemQuery, MemoryCompaction, WorkflowExecution
- Действия процессов: List, Kill, Spawn, AdjustPriority
- Действия блоков: List, Load, Unload, HotSwap
- `ExecutionPlan` DAG с маппингом требований `CapabilityToken`
- 25 unit-тестов, покрывающих все типы намерений на двух языках
- Graceful `Unknown` fallback с подсказками

### aios-bridge/security: Контроль прав доступа
- Каждое исполнение намерения проверяет `AccessControlLayer` перед системными вызовами
- Недостающая capability возвращает HTTP 403 Forbidden с описанием
- Bridge работает со своим `bridge_block_id` для идентификации в ACL
## v2.5.0 — Подписанные манифесты блоков Ed25519 с политикой доверия (2026-08-04)

### `aios-store`: реальная подпись и проверка Ed25519
- `manifest::canonical_bytes()` — детерминированная каноническая сериализация `aios-manifest-v1\n` + name/version/description/author/отсортированные capabilities/размер/`wasm_sha256`
- `manifest::sign_manifest(manifest, &SigningKey) -> SignatureInfo` — подпись Ed25519 (`ed25519-dalek` v2, фича `rand_core`) по каноническим байтам; `verify_signature` теперь выполняет реальную проверку `verify_strict`; `verify_signature_with_keys(manifest, &[String])` проверяет по списку доверенных публичных ключей
- Корневой `Cargo.toml` получил `ed25519-dalek = { version = "2", features = ["rand_core"] }`; `aios-store` добавил dep `ed25519-dalek` и dev-dep `rand_core` (для `OsRng` в тестах)
- 11 тестов манифеста: roundtrip подпись/проверка, изменение wasm/capabilities, чужой ключ, принятие/отклонение доверенным ключом, ошибка отсутствия подписи, неверный алгоритм

### `aios-store`: enforcement подписей в `BlockInstaller`
- `BlockInstaller.trusted_keys: Vec<String>` — если список не пуст, `install_from_bytes` отклоняет неподписанные манифесты и любые манифесты, не подписанные одним из доверенных ключей
- Новые конструкторы `with_trusted_keys(dir, keys)` и `from_env(dir)`; `Default` читает `AIOS_TRUSTED_PUBLIC_KEYS` (разделители `,`/`;`); без доверенных ключей подпись всё равно проверяется по встроенному ключу
- Sidecar теперь сохраняет полный `ManifestInfo` (включая подпись), поэтому подписанные установки остаются проверяемыми через `store verify`
- 16 тестов установщика: отклонение неподписанного/чужого ключа, принятие корректной подписи, отклонение изменённого манифеста, парсинг env, сохранение подписи в sidecar

### `aios-store`: политика доверия по источникам
- `StoreSource.trusted_public_keys: Vec<String>` (`#[serde(default)]`); `StoreManager::verify_source_manifest(source, manifest)` отклоняет манифест, не подписанный одним из доверенных ключей источника; применяется в `install()` и `update()`
- `github_default` наследует официальный ключ из `AIOS_OFFICIAL_PUBLIC_KEY` через `official_public_key()`; `StoreManager::new`/`with_sources` теперь используют `BlockInstaller::from_env`
- 2 теста менеджера: отклонение недоверенной / принятие доверенной подписи от источника

### Шелл `aios-tui`: `store sign` / `store verify`
- `store sign <file.wasm> [name] [version] [--key <secret_hex>]` — вычисляет SHA-256, строит манифест, подписывает его по Ed25519 (ключ из `AIOS_STORE_SIGNING_KEY`, если `--key` опущен), пишет подписанный sidecar JSON рядом с файлом и печатает публичный ключ
- `store verify <name>` — проверяет установленный блок: SHA-256 бинарника + подпись Ed25519 манифеста из sidecar
- `aios-tui` теперь зависит от `ed25519-dalek`

### Тесты и верификация
- `aios-store` вырос до 56 unit-тестов; всего в workspace 1148 тестов, все проходят
- Полная сборка workspace, `cargo test --workspace`, `cargo clippy --workspace` (0 предупреждений), `cargo fmt --all` — всё проходит

## v2.4.0 — Блок сетевых настроек в ядре + store publish (2026-08-03)

### Ядро `aios`: сетевые настройки через IPC
- Блок `net_settings` регистрируется при загрузке в реестре ядра и подключается к `MessageRouter` (`aios/src/orchestrator.rs`); его `BlockId` доступен как `OrchestratorState::net_block_id`
- Новая клавиша `n` в TUI ядра (`aios`): режим ввода пар `key=value` для частичного обновления сетевой конфигурации, уходит в блок по IPC (команда `net_set` через `MessageRouter`); возвращённый JSON конфигурации выводится в панель событий; `Esc` отменяет ввод
- Обработка событий TUI: `TuiApp` получил поля `net_input` / `net_mode`; `ui.rs` рисует строку-подсказку сети и обновлённую справку; переключение вкладок Alt+цифра также сбрасывает net-режим

### Шелл `aios-tui`: `store publish`
- Новая команда `store publish <file.wasm> [name] [version]` — читает файл, вычисляет SHA-256, кодирует wasm в base64 и отправляет `StorePublishRequest` в `POST /api/v1/store/publish` локального сервиса обновлений (порт моста из `AIOS_BRIDGE_PORT`, по умолчанию `8080`); имя по умолчанию — имя файла без расширения, версия — `1.0.0`
- `StorePublishRequest` / `StorePublishResponse` в `aios-bridge::dto` теперь оба `Serialize + Deserialize`, чтобы клиент мог их сериализовать и разбирать
- `aios-tui` теперь зависит от `aios-bridge`, `sha2`, `hex`, `base64`

### Тесты и верификация
- Новые тесты ядра в `aios/src/orchestrator.rs` (4): регистрация `net_settings` в реестре, маршрутизация `net_get` / `net_set` / `net_reset` через IPC по `MessageRouter`
- Полная сборка workspace, `cargo test --workspace`, `cargo clippy --workspace` (0 предупреждений), `cargo fmt --all` — всё проходит


## v1.0.0 — Автообнаружение, парсинг манифестов, enforcement capabilities (2026-07-28)

### Block Registry: автообнаружение
- `BlockRegistry::boot_discover(root)` — рекурсивный обход директории, обнаруживает все `.wasm` и `.bin` файлы во вложенных поддиректориях и регистрирует их
- Создаёт корневую директорию блоков, если она не существует
- Исправлен баг, когда `walk_recursive` создавал внутренний реестр вместо регистрации в `self`
- 3 новых теста: создание директории, обход поддиректорий, пропуск не-блочных файлов

### Block Loader: парсинг sidecar JSON-манифестов
- `BlockLoader::load_from_directory()` теперь ищет sidecar `.json` файлы рядом с `.wasm`/`.bin` файлами (например, `mynet_1.0.0.json` для `mynet_1.0.0.wasm`)
- Структура `BlockManifestJson`: парсит `name`, `version`, `capabilities`, `ttl_ms` из JSON
- Capabilities парсятся из строковых имён (`CAP_NET_BIND`, `CAP_NET_CONNECT` и т.д.) в `CapabilityToken`
- Если файл манифеста существует, его значения переопределяют дефолты из имени файла и автоматически назначают `CapabilityToken` записи блока
- Обратная совместимость: при отсутствии `.json` sidecar используется парсинг из имени файла
- `BlockLoader::load_from_binary_with_capabilities()` — новый метод загрузки с опциональным назначением capabilities
- 5 новых тестов: парсинг capabilities, пустые caps, from_file, с sidecar, без sidecar (fallback)

### RealTcpBlock: enforcement capability-токенов
- `RealTcpBlock` теперь хранит опциональный `CapabilityToken` через `set_capability()`
- `start_listening()` проверяет `CAP_NET_BIND` перед привязкой
- `connect()` проверяет `CAP_NET_CONNECT` перед исходящим соединением
- Без токена — разрешено всё (обратная совместимость)
- Просроченные токены отклоняются
- `Capability::All` предоставляет все capabilities
- Добавлена зависимость `aios-security` в крейт `aios-net`
- 7 новых тестов: нет токена — разрешено всё, grant/deny bind, grant/deny connect, отказ при истечении, All предоставляет всё
- 605 юнит-тестов проходят, ноль clippy-предупреждений, fmt чист

## v1.0.0 — Релиз: полная интеграция и продакшен-качество (2026-07-27)

### Документация интерфейса
- Добавлены `docs/INTERFACE.md` + `docs/INTERFACE.ru.md` — полное руководство по использованию GUI/TUI
- Включает: схемы компоновки, горячие клавиши, действия мышью, все 6 вкладок GUI, тему
- Раздел TUI: 5 вкладок, 11 горячих клавиш, совместимость с терминалами
- Раздел GUI: 6 вкладок (Обзор, Процессы, Блоки, Маркетплейс, Метрики, Зависимости), навигация F1-F6, мышь, справочник цветов тёмной темы
- Обновлён `AGENTS.md`: новое правило #5 — INTERFACE.md обязана обновляться при любом изменении пользовательского интерфейса

### Переход runtime: Mock → Real (65% → 75%)
- **Загрузка BlockRegistry с диска**: `load_from_path(dir)` сканирует директорию на `.wasm` и `.bin` файлы, парсит версию из имени файла, регистрирует и активирует все обнаруженные блоки
- **BlockExecutor загрузка+выполнение**: `load_from_path_and_execute()` выполняет одноразовую загрузку + компиляцию WASM + инстанцирование + `init`/`start` из директории
- **BlockLoader поддержка .wasm**: `load_from_directory()` теперь обрабатывает `.wasm` файлы наряду с `.bin`
- **Активное восстановление Watchdog**: ступенчатая эскалация — действия `KillProcess(pid)`, `DumpState(path)`, `SafeModeShell` с упорядочиванием по серьёзности
- **Escalation WatchdogRunner**: `escalate()` вызывает контекстно-зависимые действия восстановления на основе текущего состояния
- **RealUdpBlock**: реальный `std::net::UdpSocket` с `bind()`, `send_to()`, неблокирующим `receive_from()`, broadcast и метриками per-socket
- **Чеклист перехода runtime в TODO**: полный 6-секционный чеклист с целевыми показателями готовности по вехам
- 766 тестов всего, ноль clippy-предупреждений

### Интеграционные тесты: реальный I/O (75% → 85%)
- Добавлены 6 новых файлов интеграционных тестов с **реальным** аппаратным I/O, заменяющих mock-данные:
  - `tests/real_file_io.rs` — 10 тестов: SnapshotManager, CopyOnWriteStorage, RecoveryLog, загрузка BlockRegistry с диска, большие полезные нагрузки
  - `tests/real_network.rs` — 11 тестов: RealTcpBlock loopback (accept/send/receive, двунаправленный, мультиклиент, close+reopen), RealUdpBlock loopback (send/receive, несколько датаграмм, broadcast, метрики)
  - `tests/real_wasm.rs` — 9 тестов: end-to-end WASM compile→instantiate→call, изоляция мультиблочной загрузки, загрузка+выполнение с диска, пакетное выполнение, невалидный бинарник, метаданные
  - `tests/real_threads.rs` — 10 тестов: реальное выполнение ОС-потоков, сигнал завершения, приостановка/возобновление, параллельность (8 потоков), обнаружение завершения, контроль RAM, приоритетное планирование, race-free атомарный счётчик, смешанные real+logical
  - `tests/real_hot_swap.rs` — 8 тестов: WASM deploy+call, горячая замена версии (v1→v2 с другой логикой), откат, health check pass/fail, история замен, независимая замена мультиблоков
  - `tests/full_lifecycle.rs` — 7 тестов: полная система (HAL+IPC+scheduler+telemetry+ACL), WASM жизненный цикл (deploy→swap→rollback), watchdog+scheduler+IPC, crypto+bus, планировщик+real threads, disk→WASM fibonacci, stability+ACL
- **RealUdpBlock**: добавлен метод `port()` для доступа к фактическому привязанному порту в интеграционных тестах
- **WatchdogRunner**: исправлена нестабильность теста `test_runner_pop_actions` (тайминг)
- 821 тестов всего, ноль clippy-предупреждений

### Привязка к CPU в планировщике (85% → 90%)
- **`aios-process-mgr/src/cpu_affinity.rs`**: платформенная привязка к CPU через сырой FFI
  - Windows: `SetThreadAffinityMask` / `GetCurrentThread`
  - Linux: `sched_setaffinity` с `cpu_set_t`
  - Fallback: no-op на неподдерживаемых платформах
- **`Scheduler::set_cpu_affinity(pid, cores)`**: привязывает реальный ОС-поток к указанным ядрам CPU
- **`Scheduler::get_cpu_affinity(pid)`**: запрос текущей привязки к CPU для потока
- **`Scheduler::available_cpu_cores()`**: возвращает количество доступных ядер CPU
- 4 юнит-теста в модуле `cpu_affinity`, 3 теста на уровне планировщика
- 828 тестов всего, ноль clippy-предупреждений

### WASM-движок live-обновлений — реальная замена модулей и миграция состояния
- `WasmLiveUpdateEngine` в `aios-live-update/src/wasm_engine.rs` — связывает `LiveUpdateEngine` с `WasmSandbox` для реальной замены WASM-модулей при горячей замене
- `deploy_block()` — компилирует, инстанцирует и автоматически вызывает функции `init`/`start` на WASM-блоках
- `swap_block()` — выполняет атомарную замену через `LiveUpdateEngine.perform_swap()`, затем компилирует и инстанцирует новый WASM-модуль, мигрирует состояние linear memory из старого экземпляра, готов к использованию
- `rollback_block()` — удаляет активный WASM-экземпляр и восстанавливает предыдущую версию через `LiveUpdateEngine.rollback()`
- `call_block_func()` — вызывает экспортированные WASM-функции на активных (развёрнутых/заменённых) блоках
- **Миграция linear memory**: `extract_linear_memory()` считывает WASM linear memory перед заменой, `restore_linear_memory()` записывает его в новый экземпляр после замены — состояние сохраняется при горячей замене
- Структура `SwapParams` — инкапсулирует конфигурацию замены (new_binary, new_version, health_check, isolation)
- `SwapResult` включает `memory_migrated: bool` для указания, была ли перенесена linear memory
- 7 тестов WASM-памяти (4 на уровне sandbox, 2 live-update, 1 интеграционный), 834 теста всего

### Атомарное перенаправление IPC-каналов (90% → 100%)
- **`IpcBus::reroute(old_target, new_target)`** — атомарно перезаписывает `target_block` во всех ожидающих пакетах, совпадающих с `old_target`, на `new_target`
- **`StateTransferManager::reroute_snapshot()`** — перенаправляет пакеты внутри замороженного снапшота перед восстановлением шины
- **`WasmLiveUpdateEngine::reroute_pending()`** — freeze→reroute→unfreeze в одной атомарной операции
- 4 новых теста (2 bus, 1 state_transfer, 1 wasm_engine), **838 тестов всего**, ноль clippy-предупреждений

### TCP-опции сокетов — реальная конфигурация сокетов на уровне ОС (100%)
- **`set_keepalive()`** — платформенный сырой FFI для `SO_KEEPALIVE` на TCP-сокетах
  - Windows: Winsock `setsockopt` с константами `SOL_SOCKET`/`SO_KEEPALIVE`
  - Unix: `libc::setsockopt` с `libc::SO_KEEPALIVE`
- **`SO_REUSEADDR`** — сырой FFI в `RealTcpBlock::start_listening()` позволяет быстрое повторное использование порта после остановки
  - `TcpConfig.reuse_addr: bool` (по умолчанию: `true`)
- **`SO_KEEPALIVE`** — применяется на принимаемых и подключаемых TCP-сокетах
  - `TcpConfig.keepalive: bool` (по умолчанию: `true`)
- **`TCP_NODELAY`** — устанавливается через `stream.set_nodelay()` на всех новых соединениях
  - `TcpConfig.nodelay: bool` (по умолчанию: `true`)
- **`get_keepalive()`** — тестовая вспомогательная функция через сырой `getsockopt` FFI для проверки состояния keepalive
- 4 новых теста: быстрое переназначение через `SO_REUSEADDR`, проверка keepalive, проверка nodelay, отключённое reuse_addr
- **842 тестов всего**, ноль clippy-предупреждений

### Ступенчатая эскалация Watchdog (100%)
- **`WatchdogState::Warned`** — новое промежуточное состояние между Monitoring и Suspended для ступенчатого реагирования
- **`WatchdogConfig.warn_threshold: u32`** — настраиваемый порог для состояния предупреждения (по умолчанию: 2)
- **Ступенчатый поток `check_timeout()`**: Monitoring → Warned → Suspended → Recovering → SafeMode
  - Пропуск `warn_threshold` heartbeat'ов → действие `WarnOrchestrator`, состояние → `Warned`
  - Пропуск `max_missed_heartbeats` → действие `SuspendOrchestrator`, состояние → `Suspended`
  - Следующая проверка после Suspended → действие `KillProcess(0)`, состояние → `Recovering`
  - Тайм-аут восстановления → действие `SafeModeShell`, состояние → `SafeMode`
- **`WatchdogAction::WarnOrchestrator`** — новое действие с серьёзностью 1 (предупреждение перед приостановкой)
- **`escalate_actions()`** — теперь включает состояние `Warned` с действием `DumpState`
- **`receive_heartbeat()`** — восстанавливает из состояния `Warned` обратно в `Monitoring` (сбрасывает missed_count)
- **Пересортировка серьёзности**: None(0) < WarnOrchestrator(1) < WaitForRecovery(2) < SuspendOrchestrator(3) < AttemptRecovery(4) < KillProcess(5) < DumpState(6) < EnterSafeMode(7) < SafeModeShell(8) < InSafeMode(9)
- **Интеграция с TUI** — `WatchdogState::Warned` отображается как "WARNING" жёлтым цветом
- 5 новых тестов (ступенчатая эскалация, восстановление из warned, escalate в warned, полный warn→safe, серьёзность), **845 тестов всего**

### Постоянный реестр ProcessId → JoinHandle
- **`RealThreadState`** — структура запроса состояния реальных ОС-потоков (pid, finished, suspended, terminated)
- **`Scheduler::get_real_thread_state(pid)`** — запрашивает текущее состояние реального потока по ProcessId
- **`Scheduler::list_real_threads()`** — возвращает все ProcessId с реальными потоками
- HashMap `real_threads" служит постоянным реестром ProcessId → JoinHandle с публичными аксессорами
- 2 новых теста: `list_real_threads`, `get_real_thread_state`

### Потоко-локальное хранилище метрик per-process
- **Модуль `process_metrics`** — атомарные метрики per-process с потоко-локальной привязкой для записи без contention
- **`ProcessMetricsInner`** — атомарные счётчики: `messages_sent`, `messages_received`, `bytes_sent`, `bytes_received`, `errors`, `syscall_count`, `wakeups`
- **`ProcessMetricsStore`** — глобальный `HashMap<ProcessId, Arc<ProcessMetricsInner>>` с `OnceLock`-синглтоном
- **Потоко-локальная привязка**: `bind_current_thread(pid)` / `current_pid()` — ассоциирует текущий поток с PID
- **Функции便利**: `record_sent(bytes)`, `record_received(bytes)`, `record_error()`, `record_syscall()`, `record_wakeup()` — авто-определение PID через потоко-локальное хранилище
- **`snapshot(pid)`** / **`snapshot_all()`** — атомарное чтение всех счётчиков без блокировок
- `register(pid)`, `unregister(pid)`, `clear()`, `count()` — управление жизненным циклом
- 7 юнит-тестов: register/snapshot, unregister, snapshot_all, привязка+запись через поток, clear, независимость атомарных операций, noop без привязки
- **854 тестов всего**, ноль clippy-предупреждений
- `DeployResult`, `SwapResult`, `RollbackResult` — типизированные структуры возврата
- 6 модульных тестов: развёртывание, вызов функции, реальная WASM-замена (add→multiply), откат, падение проверки здоровья, история
- **Примечание**: закрывает разрыв, обозначенный в TODO — Live Update теперь **РЕАЛЬНЫЙ** (не mock)

### Планировщик — реальное управление ОС-потоками
- `TerminateFlag(Arc<AtomicBool>)` и `SuspendFlag(Arc<AtomicBool>)` для кооперативного управления потоками
- Структура `RealThread` — оборачивает ОС-поток с `Thread` + `JoinHandle` + флагами завершения/приостановки
- `spawn_real_process<F>()` — порождает реальные ОС-потоки с поддержкой кооперативного завершения
- `kill_process()` — устанавливает флаг завершения, разблокирует поток, присоединяет handle
- `suspend_process()` / `resume_process()` — приостанавливает/возобновляет реальные потоки через `AtomicBool` + `thread::park()`
- `check_real_threads()` — обнаруживает завершённые потоки через `is_finished()`, присоединяет их, обновляет состояние
- `is_real_process()`, `real_thread_count()` — вспомогательные функции запросов
- 6 новых модульных тестов жизненного цикла реальных потоков

### BlockExecutor — мост выполнения WASM-блоков
- `BlockExecutor` в `aios-wasm/src/executor.rs` — связывает `BlockRegistry` с `WasmSandbox`
- `execute_block()` — компилирует бинарник из реестра как WASM, инстанцирует, автоматически вызывает `init`/`start`
- `call_block_func()` — вызывает экспортированные функции на уже выполненных блоках
- `execute_all()` — пакетное выполнение всех блоков из реестра
- 6 модульных тестов: init+start, вызовы функций, выполнение всех, несуществующие блоки

### WatchdogRunner — реальный фоновый поток
- `WatchdogRunner` в `aios-watchdog/src/runner.rs` — реальный фоновый `std::thread::spawn` с `AtomicBool` флагом остановки
- Автоматическая проверка тайм-аутов через настраиваемые интервалы, сбор действий через `Arc<Mutex<Vec<WatchdogAction>>>`
- `start()`, `stop()`, `receive_heartbeat()`, `pop_actions()`, `force_safe_mode()`, `reset()`
- Реализация `Drop` обеспечивает очистку потока на всех путях кода
- 8 модульных тестов: старт/стоп, heartbeat, пропуск обнаружения, аварийный режим, сброс, извлечение действий, drop, восстановление

### RealTcpBlock — реальные OS-сокеты
- `RealTcpBlock` в `aios-net/src/real_tcp.rs` — реальные `std::net::TcpListener`/`TcpStream` с неблокирующим accept
- `start_listening()`, `accept_pending()`, `connect()`, `send()`, `receive()`, `close_connection()`, `stop()`
- `max_connections` проверяется в `accept_pending()`
- 6 модульных тестов: listen/stop, connect+send, двусторонний, close, макс. соединения, нет ожидающих данных

### Новый крейт: `aios-optim` — движок оптимизации во время выполнения
- **12-й крейт рабочего пространства** — профилирование производительности, обнаружение горячих путей, оптимизация раскладки памяти и авторегулировка
- **Профилировщик** (`profiler.rs`): замер wall-clock со скользящими средними, гистограммы, перцентили (p50/p95/p99), отслеживание пропускной способности
- **Детектор горячих путей** (`hotpath.rs`): отслеживание мест вызова с подсчётом попаданий, накопление длительности, вывод flamegraph, динамические пороги
- **Оптимизатор раскладки памяти** (`layout.rs`): перестановка полей структур для выравнивания по кеш-линии, анализ размера, рекомендации по выравниванию
- **Авторегулировщик** (`tuning.rs`): поиск параметров со стратегиями сетки/случайного/бинарного поиска, отслеживание лучших результатов, сбор метрик, детекция сходимости
- 29 модульных тестов для всех модулей оптегизации

### Интеграция кольцевого буфера и IPC-шины
- `RingTransport` в `aios-ipc/src/ring_transport.rs` связывает кольцевые буферы с IPC-шиной
- Автоматическая маршрутизация тяжёлых полезных нагрузок (>4KB) через разделяемую память для zero-copy производительности
- Fallback на стандартную VecDeque-шину для малых сообщений
- `RingMetrics`: отслеживание отправок/получений через кольцо, байтов отправлено/получено
- 10 модульных тестов

### Интеграция сжатия и контекстного хранилища
- `CompressedTelemetryStore` в `aios-context/src/compressed_telemetry.rs`
- Автоматическое сжатие холодных записей телеметрии (>1 часа) через ZSTD из `aios-compress`
- Прозрачная распаковка при чтении — вызывающие коды видят обычные `TelemetryEntry`
- Настраиваемые пороги сжатия и возраст холодных записей
- 6 модульных тестов

### Интеграция CoW-персистентности и live-update
- `CowLiveUpdateEngine` в `aios-live-update/src/cow_live_update.rs`
- Сохранение записей отката (бинарник, состояние, версия) в CoW-хранилище для восстановления после сбоев
- При запуске восстанавливает ожидающие откаты с диска
- 4 модульных теста

### Мост безопасности оборудования
- `HardwareSecurityBridge` в `aios-security/src/hardware_bridge.rs`
- Единый интерфейс для слоёв защиты MPK, TEE и IOMMU
- `protect_block()`, `unprotect_block()`, `check_access()` — единый API для всего аппаратного обеспечения безопасности
- `ProtectionReport` со статусом по каждому слою
- Graceful fallback при недоступности аппаратных слоёв
- 10 модульных тестов

### Исправление ошибок
- **BUG-012**: Исправлена функция `get_pending_entries()` в журнале восстановления — завершённые записи не фильтровались, так как функция только пропускала строки-маркеры `COMPLETED:` без использования их для исключения соответствующих ID записей
- Исправлена ошибка Windows в `atomic_write` — `sync_all()` завершается с ошибкой "Access Denied" при использовании `File::open()`; заменено на `OpenOptions::new().write(true)`

### Бенчмарк-сюита
- **5 файлов бенчмарков** на `criterion` 0.5: IPC, кольцевой буфер, шина, сжатие, персистентность
- `aios-core/benches/ipc_bench.rs`: сериализация/десериализация IPC при 1КБ/64КБ
- `aios-ringbuf/benches/ring_bench.rs`: запись/чтение/zero-copy кольцевого буфера
- `aios-ipc/benches/bus_bench.rs`: отправка/получение/приоритет шины
- `aios-compress/benches/compress_bench.rs`: сжатие/распаковка/коэффициент
- `aios-persistence/benches/persist_bench.rs`: атомарная запись/чтение/полный цикл

### Тестирование на свойства (proptest)
- `aios-core/tests/proptest_ipc.rs`: 8 тестов — roundtrip сериализации, валидность контрольной суммы, уникальные ID, roundtrip ответа, сохранение payloads, непустая сериализация
- `aios-ringbuf/tests/proptest_ring.rs`: 5 тестов — roundtrip записи/чтения, границы ёмкости, available_read, последовательные записи, zero-copy

### Хаос-тестирование
- `tests/chaos_test.rs`: 13 тестов — повреждение IPC, переполнение шины, исчерпание памяти планировщика, resilience при циклических сбоях, тайм-аут watchdog→safe mode, быстрые команды safe mode, отсутствие токена/неправильная capability, подделка HMAC heartbeat, исчерпание context store→compact, дубликаты загрузчика блоков, конкурентный drain шины, консистентность kill-after-schedule

### Авто-компакт Context Store
- `EmbeddedContextStore::with_compact_threshold(max_entries, threshold_ratio)` — настраиваемый авто-компакт
- `should_compact()` — проверка превышения порога
- `compact()` — очистка старых телеметрий, дедупликация workflow, возвращает `CompactReport`
- 4 модульных теста для проверки порога, очистки и сохранения минимальных данных

### Интеграция безопасности в BlockManager
- `BlockEntry` теперь хранит опциональный `CapabilityToken` для каждого блока
- `assign_capabilities(id, token)` — привязка токена к загруженному блоку
- `check_capability(id, cap)` — проверка наличия требуемой capability у блока (с проверкой срока действия)
- Блоки без назначенных токенов отклоняются при всех проверках capabilities
- 2 новых теста: назначение/проверка, none по умолчанию

### Дополнительные бенчмарки
- Бенчмарки коэффициента сжатия по паттернам данных (повторяющиеся, случайные, телеметрия) в `aios-compress`
- Бенчмарки времени создания снимка CoW, задержки отката и накладных расходов диска в `aios-persistence`

### VM-развёртывание
- **Dockerfile обновлён** — все 20 крейтов workspace, `debian:bookworm-slim` runtime
- **main.rs полный рефакторинг** — авто-компакт, загрузка блоков с диска, восстановление из persistence, корректное завершение
- **`BlockLoader::load_from_directory(dir)`** — загрузка `.bin` блоков из `AIOS_BLOCKS_DIR` при старте (формат name_version.bin)
- **Интеграция `PersistentStore`** — сохранение телеметрии при завершении, восстановление при запуске из `AIOS_DATA_DIR`
- **Переменные окружения**: `AIOS_DATA_DIR`, `AIOS_BLOCKS_DIR`, `AIOS_MOCK_PROFILE` (modern/legacy/none)
- **Linux HAL** — чтение `/proc/cpuinfo` и `/proc/meminfo` для определения оборудования

### Интерактивное управление блоками в TUI
- **Горячие клавиши на вкладке блоков**: `U` = выгрузить блок, `L` = загрузить с диска (диалог ввода имени+версии), `H` = горячая замена бинарника (выгрузка + перезагрузка)
- **Двухшаговый диалог загрузки блока**: ввод имени → ввод версии → подтверждение
- **Панель деталей блока** — отображает информацию о выбранном блоке, результаты операций и доступные действия
- **Подвал** обновлён с горячими клавишами U/L/H
- `DashboardState` расширен: `BlockInputMode`, `block_input_buffer`, `block_operation_result`
- `selected_block_name_version()` — возвращает имя+версию выбранного блока

### Визуализация графа зависимостей блоков в TUI
- **5-я вкладка: Deps** — интерактивная таблица графа зависимостей блоков
- Отображает зависимости и зависимых для каждого блока
- **Панель порядка загрузки** — топологическая сортировка последовательности загрузки блоков
- `BlockRegistry::dependency_graph()` — построение `DependencyGraph` из зарегистрированных блоков
- `BlockRegistry::set_block_dependencies(name, deps)` — объявление межблочных зависимостей
- Структура `DependencySnapshot` для рендеринга TUI: blocks, load_order, edges
- 1 новый тест для метода `dependency_graph()`

### CI/CD
- **GitHub Actions CI** (`.github/workflows/ci.yml`): check, fmt, clippy, test, coverage
- **Отчёт покрытия** через `cargo-tarpaulin` (LLVM engine, XML output)
- **Интеграция Codecov** для загрузки покрытия
- **Автоматизация релизов** (`.github/workflows/release.yml`): мультиплатформенные сборки по тегу
- Цели: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`
- Автогенерация GitHub-релизов с changelog и бинарными архивами

### Инфраструктура измерения задержки
- `LatencyTracker` в `aios-optim/src/latency.rs` — отслеживание задержки по операциям с алертами по порогам
- `LatencyGuard` — RAII-гард для автоматического тайминга (`tracker.guard("op")` → `guard.stop()`)
- `LatencyStats` — агрегированная статистика: min, max, avg, p50, p95, p99, количество нарушений
- `LatencyThreshold` — настраиваемые пороги warn/critical для каждой операции
- `LatencyLevel` — классификация Normal/Warning/Critical
- FIFO-вытеснение по операционным бакетам
- 11 модульных тестов

### Протокол наследования приоритетов
- `PriorityInheritance` в `aios-process-mgr/src/priority_inheritance.rs`
- `acquire_lock()` — захват блокировки с наследованием приоритета для высокоприоритетных ожидающих
- `release_lock()` — освобождение с восстановлением приоритета и цепочкой пробуждения
- `request_resource()` — запрос ресурса с наследованием приоритета
- `apply_pending_boosts()` — извлечение накопленных рекомендаций по повышению приоритета
- `release_all()` — освобождение всех блокировок процесса (для очистки при сбоях)
- 12 модульных тестов

### Расширение обнаружения аппаратуры
- **Обнаружение NPU Intel Meteor Lake** через PCI vendor/device ID (8086:7D0B) на Linux и Windows
- **Обнаружение NPU Qualcomm X Elite** через PCI vendor/device ID (17CB:1100) и имя процессора
- Профили `mock_intel_meteor_lake()` и `mock_qualcomm_x_elite()` с NPU, GPU и интерфейсами
- **Перечисление USB-устройств** через `lsusb` (Linux) и WMI (Windows) с классификацией скорости
- **Перечисление Thunderbolt-устройств** через sysfs (Linux) и WMI (Windows) с Tb1–Tb5
- 11 новых тестов для NPU-профилей, типов USB/TB и сериализации

### Интеграция WebAssembly рантайма (aios-wasm)
- Новый крейт `aios-wasm` v1.0.0 — встраивание Wasmtime v47 для песочницы блоков
- `WasmSandbox` — создание движка с потреблением топлива и эпохальным прерыванием
- `WasmBlock` — жизненный цикл WASM-блока: компиляция, инстанцирование, вызов функций
- `SandboxConfig` — лимиты страниц памяти, топлива, максимальные экземпляры, тайм-аут
- `WasiFilter` — фильтрация WASI-системных вызовов с политиками Allow/Deny/Log
- `IsolationConfig` — изоляция «без общего контента»: уровни None/Process/Memory/Network/Full
- `ResourceLimits` — лимиты памяти, CPU-времени, хранилища, сети и файлов на блок
- `IsolationBoundary` — реестр изоляции по блокам с управлением межблочной коммуникацией
- 39 тестов: жизненный цикл песочницы, компиляция WASM, вызовы функций, фильтрация WASI, границы изоляции

### Маркетплейс блоков
- `BlockMarketplace` в `aios-block-mgr/src/marketplace.rs` — реестр блоков с управлением репозиториями
- `BlockMetadata` — имя, версия, описание, автор, sha256, теги, количество загрузок
- `RepositoryEntry` — метаданные, статус, локальный путь
- `BlockStatus`: Available, Installed, UpdateAvailable, Deprecated
- Публикация, поиск, установка, удаление, проверка обновлений
- Поддержка нескольких репозиториев с кросс-поиском
- 18 модульных тестов для жизненного цикла маркетплейса

### Сетевой стек (aios-net)
- Новый крейт `aios-net` v1.0.0 — TCP/UDP блоки для сетевого взаимодействия
- `TcpBlock` — TCP клиент/сервер с управлением соединениями
- `UdpBlock` — UDP сокет с привязкой, отправкой, широковещанием
- 27 тестов для TCP и UDP

### Абстракция файловой системы
- `FileSystem` в `aios-core/src/filesystem.rs` — единый слой доступа к файлам
- Виртуальная, локальная, наложенная (overlay) файловая система
- `FilePermissions` — чтение/запись/выполнение
- 20 модульных тестов

### Графический дашборд (aios-gui)
- Новый крейт `aios-gui` v1.0.0 — нативный графический дашборд на egui/eframe
- **6 вкладок**: Обзор, Процессы, Блоки, Маркетплейс, Метрики, Зависимости
- **Обзор**: карточки статистики, системная информация, графики RAM, журнал активности
- **Процессы**: таблица с PID, именем, приоритетом, состоянием; Kill/Suspend/Resume
- **Блоки**: таблица блоков, диалог загрузки, выгрузка, горячая замена
- **Маркетплейс**: поиск, установка/обновление/удаление блоков
- **Метрики**: прогресс-бар RAM, распределение приоритетов, статистика блоков
- **Зависимости**: граф зависимостей, порядок загрузки
- `AiosTheme` — тёмная тема с настраиваемыми цветами
- 7 тестов для приложения

### Качество кода
- Исправлены все предупреждения clippy (ноль предупреждений)
- Удалены `#[cfg(unix)]` из тестов persistence — все тесты работают на Windows
- Все 708 тестов проходят в 20 крейтах рабочего пространства

### Повышение версии
- Все крейты повышены до 1.0.0

## v0.6.0 (Планирование) — Продвинутая оптимизация и надёжность оборудования (2026-07-27)

### Фаза 15: Zero-Copy IPC Ring Buffers ✅ РЕАЛИЗОВАНО
- ✅ Lock-free кольцевые буферы для single-producer/single-consumer (`aios-ringbuf` крейт)
- ✅ O(1) эффективность передачи данных (без копий в ядре)
- ✅ Zero-copy указатели чтения/записи для прямого доступа к памяти
- ✅ Обработка переноса с гарантиями атомарности
- ✅ 8 unit-тестов, охватывающих все операции
- Интеграция с существующим `IpcBus` транспортом (запланирована)

### Фаза 17: AI KV-Cache & State Compression ✅ РЕАЛИЗОВАНО
- ✅ FP8 квантизация (32 бита → 8 бит) для AI буферов
- ✅ INT4 квантизация (32 бита → 4 бита) для памятеёмких состояний
- ✅ ZSTD сжатие для таблиц состояния системы
- ✅ LRU кэш распаковки с настраиваемым размером
- ✅ 16 unit-тестов для квантизации, сжатия и кэширования
- Автоматические пороги сжатия на основе нехватки памяти (запланировано)

### Фаза 18: Atomic Copy-on-Write Persistence ✅ РЕАЛИЗОВАНО
- ✅ CoW движок хранилища с атомарным протоколом записи
- ✅ Снимки состояния с проверкой целостности SHA-256
- ✅ Журнал восстановления для защиты от сбоев при передаче состояния
- ✅ Атомарное переименование для безопасности при потере питания (write → fsync → rename)
- ✅ 6 unit-тестов (Unix) для операций хранилища
- Поддержка отката при неудачных live-updates (готово)

### Фаза 16: Hardware-Enforced Memory Protection ✅ РЕАЛИЗОВАНО
- ✅ Поддержка Intel MPK (Memory Protection Keys) с детектированием через CPUID из крейта `x86`
- ✅ ARM Memory Domains (fallback) с управлением DACR регистром
- ✅ Распределение PKEY per-block (макс. 16 ключей на Intel, 4 домена на ARM)
- ✅ MpkSecurityBridge для интеграции с системой capability `aios-security`
- ✅ Детектирование оборудования через `HwMemoryProtection::detect()`
- ✅ 27 comprehensive unit-тестов, охватывающих все операции
- Поддержка cross-architecture с graceful деградацией на неподдерживаемом оборудовании
- Интеграция с политиками блоков и control доступа готова для Фазы 2

## v0.5.0 — RT-планировщик, стресс-тесты и расширение оборудования (2026-07-26)

### Улучшение TUI дашборда — полноценный интерактивный 4-вкладочный дашборд
- Полная перезапись `dashboard.rs` со статичной 3-зонной компоновки на 4-вкладочный интерактивный дашборд
- **Вкладка 1 (Обзор)**: панель информации об оборудовании (CPU, GPU, хранилище, система) + журнал активности
- **Вкладка 2 (Процессы)**: полная таблица процессов (PID, имя, приоритет, состояние, RAM, CPU, сбои) с выбором строки и панелью деталей
- **Вкладка 3 (Блоки)**: таблица реестра блоков (ID, имя, версия, состояние, размер) со статистикой
- **Вкладка 4 (Метрики)**: индикатор использования RAM, гистограмма распределения приоритетов, временной ряд RAM
- `DashboardState` расширен: `processes: Vec<ProcessSnapshot>`, `blocks: Vec<BlockSnapshot>`, `selected_row`, `ram_history`, `process_kill_result`
- Снимки процессов/блоков берутся каждый кадр для согласованного рендеринга
- Структуры `ProcessSnapshot`/`BlockSnapshot` для отвязки рендеринга от блокировок scheduler/registry
- Цветовые стили приоритетов (Critical=Red, High=Yellow, Normal=Green, Low=Blue, Bg=DarkGray)
- Цветовые стили состояний (Running=Green, Crashed=Red, Terminated=DarkGray)
- Индикатор RAM с пороговой окраской (>85% Red, >60% Yellow, иначе Green)
- Отображение `BlockState` со стилями Active=Green, Error=Red
- 6 новых unit-тестов

### Интерактивные горячие клавиши TUI
- `j`/`Down` — перемещение выбора вниз в таблицах процессов/блоков
- `k`/`Up` — перемещение выбора вверх
- `K` — убийство выбранного процесса (с отображением подтверждения)
- `1`/`2`/`3`/`4` — переключение вкладок (Обзор/Процессы/Блоки/Метрики)
- Выбор сбрасывается при переключении вкладок
- Панель деталей процесса показывает информацию или результат убийства
- `r` — обновление, `s` — запись телеметрии, `x` — статус системы

### Архитектурные изменения TUI
- `update_from_scheduler()` теперь принимает `&Scheduler` и `&BlockRegistry` (был только `&Scheduler`)
- Выбор вкладки: `selected_tab` (0-3), выбор строки: `selected_row`
- Кольцевой буфер истории RAM (60 записей, по одной на кадр)
- Отображение результата убийства процесса (`Option<String>`)

### Менеджер процессов: планировщик реального времени
- Перечисление `SchedulingMode`: `Normal` (взвешенный round-robin) и `RealTime` (на основе дедлайнов)
- Структура `JitterEntry`: `pid`, `expected_ms`, `actual_ms`, `timestamp` — отслеживание джиттера планирования
- `set_scheduling_mode()`, `scheduling_mode()` — переключение между Normal и RT
- `set_rt_deadline(pid, deadline_ms)` — назначение абсолютного дедлайна процессу
- `clear_rt_deadline(pid)` — удаление дедлайна у процесса
- RT-планирование: выбор процесса с ранним дедлайном (наименьшее оставшееся время)
- Отслеживание джиттера: запись при превышении ожидаемого time slice или пропуске дедлайна
- `jitter_log()` и `clear_jitter_log()` для аудита джиттера
- 9 новых unit-тестов: режим по умолчанию, смена режима, управление дедлайнами, ранний дедлайн, пропуск не-gotовых, запись джиттера, очистка джиттера, нет кандидатов, смена режима

### Стресс-тесты и бенчмарки
- 11 стресс-тестов в `tests/stress_test.rs`:
  - `test_stress_mass_spawn_1000` — создание 1000 процессов + цикл планирования
  - `test_stress_ipc_bus_throughput` — отправка/получение 10k IPC-пакетов
  - `test_stress_rt_scheduler_500` — планирование 500 RT-задач с дедлайнами
  - `test_stress_block_registry_500` — регистрация/запрос 500 блоков
  - `test_stress_context_store_1000` — 1000 записей телеметрии
  - `test_stress_hardware_mock_serialize` — 10k сериализаций HW-профиля
  - `test_stress_heartbeat_1000` — 1000 HMAC heartbeat циклов
  - `test_stress_storage_profiles` — проверка мок-профилей NVMe/SATA
  - `test_stress_message_router_500` — 500 диспатчей маршрутизатора
  - `test_stress_live_update_20` — 20 параллельных горячих замен
  - `test_stress_persistent_store_batch` — 500 записей телеметрии в redb

### HAL: Определение устройств хранения
- Структура `StorageDevice`: `name`, `interface`, `capacity_gb`, `model`
- Перечисление `StorageInterface`: `NVMe`, `SATA`, `USB`, `Unknown`
- `detect_storage()` — Windows: `wmic diskdrive` / Linux: `/sys/block`
- `HardwareProfile::storage_devices: Vec<StorageDevice>` — во всех 4 мок-профилях

### HAL: Определение AMD GPU
- `detect_gpu_amd()` — Linux: парсинг вывода `rocm-smi --showproductname --showmeminfo vram`

### HAL: Unit-тесты для хранения
- 7 новых тестов: проверка NVMe/SATA профилей, сериализация StorageDevice, сериализация полного профиля

### Новый крейт: `aios-exec-compat` — мультибинарная совместимость
- **11-й крейт рабочего пространства** — интерцептор выполнения и транслятор syscall дляforeign-бинарников
- Неинвазивная архитектура: подключается к IPC Message Bus как модуль системы
- Zero-trust sandboxing: foreign-исполняемые файлы работают с ограниченными `CapabilityTokens`

#### Парсер заголовков (`format.rs`)
- `ExecutableType`: `AiosNative`, `LinuxElf`, `WindowsPe`, `Unknown`
- `HeaderFormat::from_bytes(data: &[u8])` — magic bytes: `MZ` для PE, `\x7fELF` для Linux, `AIOS` для нативных
- `ExecutableType::from_extension(path)` — определение типа по имени файла (.exe/.dll → PE, .so/.elf → ELF, .aib → AIOS)
- `BinaryHeader::parse(data)` — полный парсинг заголовка: entry_point_offset, is_64bit, machine_arch, subsystem
- ELF64/ELF32: e_entry со смещения 24, определение класса по байту
- PE32/PE32+: MZ→PE смещение, machine arch (0x8664/0x014C), magic optional header
- `CompatCapability` (9 вариантов): FilesystemRead/Write, ProcessCreate, NetworkAccess, RegistryAccess, WinApiCompat, PosixCompat, MemoryMap, ThreadCreate
- Скоростной тест: <5us на определение заголовка

#### POSIX подсистема (`posix.rs`)
- `PosixSyscall` (18 вариантов): SysOpen, SysRead, SysWrite, SysClose, SysLseek, SysFork, SysExec, SysExit, SysMmap, SysMunmap, SysSocket, SysConnect, SysSend, SysRecv, SysGetpid, SysGetuid, SysStat, SysFstat
- `PosixTranslator`: трансляция syscall Linux → IPC-пакеты AIOS
- `DefaultPosixTranslator` — реальная реализация трансляции
- Скоростной тест: <5us на трансляцию

#### Win32 подсистема (`win32.rs`)
- `Win32Api` (16 вариантов): CreateFileW, ReadFile, WriteFile, CloseHandle, GetProcAddress, LoadLibraryW, VirtualAlloc, VirtualFree, CreateThread, ExitProcess, GetLastError и др.
- Диспатч по Win32 ordinal (стандартные SSN Windows)
- `Win32Translator` с поддержкой регистрации DLL

#### Исцелитель зависимостей (`dependency_healer.rs`)
- Автоматическое обнаружение недостающих .dll/.so библиотек
- Пайплайн: `scan_dependencies()` → `resolve_missing()` → `heal_dependencies()`
- Настраиваемые пути поиска, кэш резолюции, автозагрузка в sandbox

#### Совместимость песочницы (`sandbox_compat.rs`)
- `CompatSandboxConfig` — лимиты по типу: память, файлы, потоки, capabilities
- `CompatProcess` — проверка capabilities, ограничения ресурсов, блокировка syscall
- `CompatSandboxManager` — управление жизненным циклом с лимитом процессов

#### Интеграционные тесты
- Парсинг заголовков (ELF/PE/AIOS), POSIX трансляция, Win32 трансляция, исцеление зависимостей, изоляция песочницы, кросс-подсистемный жизненный цикл

### Статистика
- **11 крейтов** рабочего пространства + crate интеграционных тестов + стресс-тесты
- **~9,500 строк** Rust (без тестов)
- **344 теста** (286 unit + 28 интеграционных + 11 стресс + 19 exec-compat)
- **0 предупреждений** clippy
- **90+ публичных типов**, **320+ публичных методов**

### Документация
- Двуязычная документация для всех новых функций (EN + RU)

### HAL: Определение NVIDIA GPU через nvidia-smi
- `GpuInfo` расширен полями `driver_version: String`, `cuda_cores: u32`, `compute_capability: String`
- `detect_gpu_nvidia()` — Windows: запускает `nvidia-smi --query-gpu=name,memory.total,driver_version,compute_cap --format=csv,noheader,nounits`
- `estimate_cuda_cores(gpu_name)` — отображение имён GPU на количество CUDA-ядер (RTX 4090→16384, A100→6912, H100→16896)
- `detect_gpu_wmic()` — наследуемый fallback через Windows WMI
- 8 новых модульных тестов: поля GpuInfo, мок-профили, оценка CUDA-ядер, цикл сериализации

### Менеджер блоков: горячая перезагрузка из файловой системы
- Структура `HotReloader` в `hot_reload.rs` — мониторинг директории на наличие файлов `.bin`/`.aib`
- `scan_and_reload(registry)` — обнаружение новых, обновлённых и удалённых файлов блоков
- `HotReloadConfig`: `watch_dir`, `poll_interval_ms`, `auto_activate`
- `TrackedFile` — отслеживание `path`, `modified`, `sha256`, `loaded_id` для каждого файла
- `ReloadEvent` enum: `NewBlock`, `UpdatedBlock`, `RemovedBlock`, `Error`, `NoChange`
- Обнаружение изменений по SHA-256 — перезагрузка только при реальном изменении содержимого
- Автосоздание директории при отсутствии; журнал событий для аудита
- 9 модульных тестов

### Менеджер процессов: группы и сессии
- Структура `ProcessGroup`: `id`, `name`, `priority`, `member_pids`, `created_at_ms`, `session_id`
- Структура `Process` расширена полем `group_id: Option<u64>` и билдером `with_group()`
- Управление группами планировщика: `create_group()`, `create_session()`, `add_to_group()`, `remove_from_group()`
- Операции с группами: `kill_group()`, `suspend_group()`, `resume_group()`, `set_group_priority()`
- `group_members()`, `all_groups()`, `group_count()`, `get_group()`
- 10 новых модульных тестов: создание групп, сессий, добавление/удаление участников, kill/suspend/resume, смена приоритета, ошибки

### Документация
- Двуязычная документация: все 4 файла (ARCHITECTURE, CHANGELOG, BUGS, TODO) ведутся на английском и русском
- AGENTS.md обновлён правилом двуязычной документации и структурой документации

## v0.4.0 — Укрепление системы и приоритет 2 (2026-07-26)

### Улучшения IPC Bus
- **Политики обратного давления**: `BackpressurePolicy::Reject` (по умолчанию) и `BackpressurePolicy::DropOldest`
- Метод-билдер `IpcBus::with_backpressure()` для `IpcBus` и `SharedIpcBus`
- Drop-oldest извлекает из начала очереди и удаляет из набора дедупликации
- **Дедупликация сообщений**: `IpcBus::with_dedup()` включает дедупликацию по `packet_id` через `HashSet<u64>`
- Дублирующие отправки молча отбрасываются, счётчик хранится в `metrics.total_deduplicated`
- **Метрики шины**: структура `BusMetrics` с отслеживанием `total_sent`, `total_received`, `total_dropped`, `total_deduplicated`, `peak_queue_depth`, `avg_send_latency_us`
- Методы `metrics()` и `reset_metrics()` у `IpcBus`
- 7 модульных тестов: обратное давление (reject + drop-oldest), дедупликация, метрики, сброс, приоритет с drop-oldest

### Улучшения планировщика
- **Взвешенный round-robin**: `priority_weight()` отображает Background=1, Low=2, Normal=3, High=4, Critical=5
- Квант времени = `default_time_slice_ms * priority_weight` (пропорционально приоритету)
- `round_robin_positions: HashMap<Priority, usize>` отслеживает позицию внутри каждой очереди приоритетов
- Исправлен баг с ранним `break` при предотвращении голода: внутренний цикл теперь оценивает все процессы в очереди (старение может поднять позже поступившие процессы выше ранее поступивших)
- **Обнаружение нехватки памяти**: `memory_pressure_threshold` (по умолчанию: 0.8)
- Перечисление `MemoryPressure`: `Normal(usage)`, `Warning(usage)`, `Critical(usage)`
- Структура `MemoryPressureEvent` с уровнем, использованием, занято/всего МБ, именами колбэков
- Методы `register_memory_pressure_callback()` и `check_memory_pressure()`
- 5 новых модульных тестов: вес приоритета, взвешенный квант времени (внутри и кросс-приоритет), нехватка памяти (normal, warning, critical)

### Улучшения менеджера блоков
- **Граф зависимостей** (`dependency.rs`): `DependencyGraph` с рёбрами `HashMap<String, Vec<String>>`
- `add_block()`, `add_dependency()` с обнаружением циклов через DFS
- `load_order()` — топологическая сортировка (алгоритм Кана) для корректного порядка инициализации
- `unload_order()` — обратная топологическая сортировка для безопасного завершения
- `dependencies_of()`, `dependents_of()`, `remove_block()`, `blocks()`, `has_block()`
- **Семантическое версионирование** (`version.rs`): структура `SemanticVersion` (major, minor, patch)
- `parse()` с необязательным префиксом `v`, форматирование `Display`
- Реализация `Ord` для сравнения версий
- `is_compatible_with()` (одинаковый major, >= minor), `is_newer_than()`
- `bump_major/minor/patch()` для увеличения версий
- 9 тестов зависимостей + 7 тестов версий

### Исправление ошибок
- **BUG-010**: Исправлен ранний `break` в `schedule_next()` во внутреннем цикле очереди приоритетов — старение могло поднять позже поступивший процесс выше ранее поступившего в рамках одной очереди, но `break` не давал оценить все процессы. Удалён `break`, теперь все процессы в состоянии Ready в очереди оцениваются.
- **BUG-011**: Исправлен нестабильный `test_unload_order_reversed` — порядок топологической сортировки недетерминирован для независимых узлов (итерация HashMap). Тесты теперь проверяют ограничения зависимостей, а не абсолютные позиции.

### Дополнительные интеграционные тесты (21–28)
- `test_ipc_bus_backpressure_dedup_metrics` — политика DropOldest + дедупликация + сброс метрик
- `test_scheduler_weighted_round_robin` — round-robin внутри одного уровня приоритета
- `test_scheduler_memory_pressure_detection` — уровни предупреждения и критической нехватки памяти с колбэками
- `test_block_dependency_graph_ordering` — граф зависимостей из 6 блоков, проверка порядка загрузки/выгрузки
- `test_semantic_version_with_block_registry` — сравнение версий + интеграция с реестром
- `test_ipc_bus_priority_cross_crates` — упорядочивание очереди приоритетов через send_priority
- `test_dependency_graph_complex_cycle` — обнаружение циклов + удаление узлов + повторная проверка
- `test_cross_subsystem_scheduler_security_ipc` — кросс-крейт тест планировщика + безопасности + IPC шины

## v0.3.0 — Интеграция системы и улучшения планирования (2026-07-26)

### Старение процессов в планировщике (предотвращение голода)
- Добавлены `aging_threshold_ms` и `last_scheduled_ms` в `Scheduler` для отслеживания времени ожидания
- `schedule_next()` теперь вычисляет эффективный приоритет = базовый приоритет + время ожидания / порог (ограничено повышением до +4)
- Все процессы оцениваются глобально (без раннего выхода по уровню очереди) для корректного поведения старения
- `ProcessTimer::force_expire()` для детерминированного тестирования
- Публичное API: `force_preempt()`, `set_last_scheduled()`, `is_scheduled()`, `with_aging_threshold()`
- Модульный тест: `test_aging_boosts_low_priority`

### Интеграция Watchdog и TUI
- Добавлены зависимости `aios-watchdog` и `aios-context` в `aios-tui`
- Поток heartbeat watchdog работает в фоне во время сессии TUI
- Заголовок панели отображает текущее состояние watchdog: OK (зелёный), SUSPENDED (красный), RECOVERING (жёлтый), SAFE MODE (пурпурный)
- `DashboardState::update_watchdog()` для синхронизации состояния
- Новые привязки клавиш: `s` — запись телеметрии, `x` — статус системы
- `SafeModeShell` интегрирован в основной цикл для выполнения команд в безопасном режиме

### Связка Context Store и планировщика
- `EmbeddedContextStore` и `TelemetryStore` инициализируются в основном цикле
- Запись телеметрии по клавише `s`: записывает количество процессов и метрики ОЗУ
- API `TelemetryEntry`: паттерн билдера `with_block()`, `with_process()`
- Интеграционный тест: `test_context_store_wired_to_scheduler` проверяет регулировку приоритета на основе телеметрии

### Очередь приоритетов IPC шины
- Метод `IpcBus::send_priority()` для упорядочивания извлечения по приоритету
- Пакеты с более высоким приоритетом извлекаются первыми, FIFO в пределах одного уровня приоритета
- 2 модульных теста: `test_priority_queue_ordering`, `test_priority_fifo_within_same_level`

### Дополнительные интеграционные тесты (11–20)
- `test_watchdog_heartbeat_lifecycle` — координация watchdog и IPC шины
- `test_safe_mode_shell_lifecycle` — разбор и выполнение команд безопасного режима
- `test_security_sandbox_enforcement` — кросс-модульное принуждение capability и песочницы
- `test_context_store_cross_collection` — API запросов телеметрии, рабочих процессов и стабильности
- `test_watchdog_scheduler_crash_coordination` — watchdog запускает обработку аварийного завершения планировщика
- `test_security_ipc_packet_capability_check` — проверка capability для IPC пакетов
- `test_live_update_with_security_revocation` — координация горячей замены и отзыва токенов
- `test_telemetry_driven_priority_adjustment` — запросы телеметрии управляют изменением приоритета планировщика
- `test_scheduler_aging_starvation_prevention` — старение повышает планирование низкоприоритетных процессов
- `test_context_store_wired_to_scheduler` — телеметрия контекстного хранилища питает решения планировщика

### Документация
- Созданы: AGENTS.md, README.md, docs/ARCHITECTURE.md, docs/CHANGELOG.md, docs/BUGS.md, docs/TODO.md

## v0.2.0 — Системы безопасности, защиты и контекста (2026-07-25)

### Фаза 8: AI Watchdog и движок аварийного восстановления (`aios-watchdog`)
- Структура `Heartbeat` с аутентификацией SHA-256 HMAC
- `Watchdog` с 4-состоянием конечным автоматом: Monitoring → Suspended → Recovering → SafeMode
- Настраиваемые интервал heartbeat, порог пропусков и тайм-аут восстановления
- `WatchdogConfig` с разумными значениями по умолчанию (интервал 1с, 3 пропуска, восстановление 10с)
- Перечисление `WatchdogAction` для решений ядра
- Журнал аудита `WatchdogEvent` для всех переходов состояний
- `SafeModeShell` с детерминированными CLI-командами (ps, blocks, kill, unload, status, logs, restart)
- Ограничение перезапусков для предотвращения бесконечных циклов
- 19 модульных тестов, покрывающих аутентификацию heartbeat, конечный автомат watchdog, циклы восстановления, безопасный режим

### Фаза 9: Capability-based безопасность и песочница (`aios-security`)
- Перечисление `Capability` с 15 конкретными разрешениями (сеть, файловая система, оборудование, память, система)
- `CapabilityToken` с HMAC-подписями и ограниченным по времени сроком действия
- `AccessControlLayer` для выдачи, проверки, отзыва токенов и отслеживания нарушений
- `Sandbox` — изоляция для каждого блока с проверкой системных вызовов, ограничениями памяти и лимитами количества системных вызовов
- Журнал аудита `Violation` для попыток несанкционированного доступа
- 20 модульных тестов, покрывающих жизненный цикл токенов, контроль доступа, принуждение песочницы

### Фаза 10: Постоянное контекстное хранилище системы (`aios-context`)
- `EmbeddedContextStore`, объединяющий телеметрию, рабочие процессы и коллекции стабильности
- `TelemetryStore` с переполнением FIFO (10k записей), запросами метрик, запросами по временному диапазону, запросами для каждого блока
- `WorkflowStore` для изученных профилей приоритетов с отслеживанием использования
- `StabilityStore` для оценки надёжности блоков с отслеживанием аварий/аптайма
- 18 модульных тестов, покрывающих все операции хранилищ

## v0.1.0 — Начальная система (2026-07-25)

### Фаза 1: Рабочее пространство + IPC протокол
- Создано плоское рабочее пространство с 7 крейтами (aios-core, aios-ipc, aios-hal, aios-block-mgr, aios-live-update, aios-process-mgr, aios-tui)
- Реализован бинарный IPC протокол с сериализацией bincode
- Структура `Header` с packet_id, source/target блоками, command_id, приоритетом, payload_len, SHA-256 контрольной суммой
- Перечисление `Payload` с 15 вариантами, покрывающими все операции ОС
- Перечисление `Response` (Success/Failure/Timeout)
- `IpcPacket` с автоматически генерируемым packet_id (AtomicU64) и проверкой целостности SHA-256
- Перечисление `CommandId` (u16) с 13 типами команд, организованными по доменам (block=0x0001–0x0003, process=0x0010–0x0012, system=0x0020–0x0050)
- Скоростные тесты с двойными порогами (debug: 50мкс, release: 1мкс)

### Фаза 2: Уровень абстракции оборудования (HAL)
- `HardwareProfile` с обнаружением CPU, GPU, NPU, Memory, PCI
- Реальное обнаружение через `wmic` (Windows) и `/proc/cpuinfo` + `/proc/meminfo` (Linux)
- `CpuInfo` с флагами AVX-512, AVX2, SSE4.2, NEON
- Структуры `GpuInfo`, `NpuInfo`, `PciDevice`, `MemoryInfo`
- Классификация `AiTier`: Tier1 (локальный LLM), Tier2 (edge-инференс), Tier3 (только лёгкие задачи)
- 4 мок-профиля: legacy, modern, legacy_2012, custom
- `HalBlock`, реализующий трейт `StatefulBlock` (извлечение/восстановление состояния профиля)
- 8 модульных тестов для логики классификации уровней

### Фаза 3: Менеджер блоков
- `BlockRegistry` с регистрацией/выгрузкой/активацией, проверкой подписи SHA-256
- `BlockEntry` хранит манифест + состояние + бинарный файл
- `BlockLoader` для валидации бинарного файла и одноразовой загрузки + активации
- `MessageRouter` с диспетчеризацией обработчиков и перенаправлением маршрутов
- `BlockHandler` = `Box<dyn FnMut(&IpcPacket) -> Result<Option<IpcPacket>>>`
- 15 модульных тестов по реестру, загрузчику и маршрутизатору

### Фаза 4: Менеджер процессов
- `ProcessId`, `Priority` (5 уровней: Background/Critical), `ProcessState` (5 состояний)
- Структура `Process` с crash_count, max_restarts, parent_pid
- `ProcessTimer` для временных квантов с отслеживанием квоты
- `Scheduler` с очередями приоритетов на основе BTreeMap, контроль квоты ОЗУ
- Планирование по приоритету с round-robin внутри одного приоритета
- Устойчивость к авариям: автоматический перезапуск до max_restarts, логирование CrashEvent
- `handle_process_command()` для управления spawn/kill/adjust_priority через IPC
- 10 модульных тестов, включая тесты аварий и дочерних процессов

### Фаза 5: Движок live-update
- `StateTransferManager` для заморозки/извлечения/восстановления состояния IPC шины
- Структура `Snapshot` с фиксацией ожидающих пакетов + байтов состояния
- `LiveUpdateEngine` с атомарной горячей заменой (5-шаговый процесс):
  1. Заморозка IPC шины + извлечение состояния
  2. Валидация SHA-256 нового бинарного файла
  3. Проверка работоспособности (опциональное замыкание)
  4. Сохранение записи для отката
  5. Восстановление IPC шины
- `HotSwapEntry` для данных отката (старый бинарный файл, состояние, версия)
- Журнал аудита `SwapRecord` для всех операций замены
- Откат с настраиваемым предупреждением о тайм-ауте
- 9 модульных тестов, покрывающих сценарии успеха, сбоя и отката

### Фаза 6: AI-оркестратор + TUI
- `IntentEngine`, преобразующий естественный язык в `IpcPacket`
- 8 категорий намерений: memory, video, block_update, kill, spawn, priority, health_check, topology
- `IntentContext`, предоставляющий состояние системы для преобразования намерений
- `TranslatedCommand` с пояснением, описанием намерения и IPC-пакетом
- Панель Ratatui с 3-зонной компоновкой: заголовок (уровень + метрики), основная часть (системная информация + лог), нижний колонтитул (привязки клавиш)
- `DashboardState` с буфером лога на 100 записей и синхронизацией с планировщиком
- Цветовая кодировка: цвета уровней (зелёный/жёлтый/красный), цвета серьёзности логов
- Точка входа main.rs: обнаружение оборудования → классификация уровня → загрузка блоков → запуск процессов → цикл обработки событий терминала
- 10 модульных тестов для преобразования намерений и состояния панели

### Фаза 7: Интеграционные тесты
- 10 интеграционных тестов, покрывающих:
  1. Полный жизненный цикл системы (HAL → уровень → реестр → планировщик → топология)
  2. Скорость сериализации IPC (50k раундов)
  3. 100 параллельных запусков процессов с отслеживанием ОЗУ
  4. Live-update с 50 сообщениями IPC в полёте
  5. Устойчивость к авариям (3 аварии, принуждение политики перезапуска)
  6. Интеграция маршрутизатора сообщений (прямая + перенаправленная диспетчеризация)
  7. Жизненный цикл управления процессами через IPC (spawn → PID → настройка → kill)
  8. Классификация AI-уровней для всех профилей
  9. Раунд-трип для stateful блока (извлечение/восстановление)
  10. Полный жизненный цикл горячей замены с сохранением шины и откатом

## v1.0.0 — Интеграция TEE (Trusted Execution Environment) (2026-07-28)

### Phase 20: TEE (Trusted Execution Environment) Integration ✅ РЕАЛИЗОВАНО
- ✅ Обнаружение платформы TEE (Intel SGX, ARM TrustZone, AMD SEV) с корректным fallback
- ✅ Запечатывание и распечатывание данных с привязкой к платформе (`SealingKey`, `SealedData`)
- ✅ Фреймворк удалённой аттестации с поддержкой PCR (Platform Configuration Register)
- ✅ Управление жизненным циклом анклавов (Created → Initialized → Running → Suspended → Exited/Failed)
- ✅ Конфигурация анклавов с управлением памятью и потоками
- ✅ Сохранение и сериализация состояния для всех типов TEE
- ✅ Кросс-платформенная поддержка: Windows (x86-64), Linux, ARM64
- ✅ 28 модульных тестов, покрывающих все операции TEE
- ✅ Интеграция с системой capabilities `aios-security` для контроля доступа
- ✅ Полная поддержка сериализации через `bincode` для IPC-транспорта

### Docker: Multi-stage production сборка для VM
- Полностью переработан `Dockerfile`: multi-stage сборка (builder → runtime)
- **builder** (rust:1.97-bookworm): компиляция `--release` + прогон `--lib` тестов
- **runtime** (debian:bookworm-slim): минимальный образ ~80MB с бинарником `aios-tui`
- `docker-compose.yml` обновлён: использует `target: runtime`, добавлены `stdin_open`/`tty` для TUI
- Сигнал завершения: `SIGINT` для корректного shutdown через crossterm
- Переменные окружения: `AIOS_DATA_DIR`, `AIOS_BLOCKS_DIR`, `AIOS_MOCK_PROFILE`, `RUST_LOG`

## v1.3.0 — Headless Daemon и исправление Docker (2026-07-29)

### aios-daemon — Новый крейт: фоновый сервер
- Новый крейт `aios-daemon` — headless AIOS сервер для Docker/фонового запуска
- Минимальные зависимости: без ratatui, crossterm, egui, wasmtime
- Бинарник `aiosd` — выполняет ту же инициализацию, что и `aios-tui` (блоки, планировщик, watchdog, БД) без доступа к терминалу
- Фоновый heartbeat: логи процессов, RAM, статус watchdog каждые 10 секунд
- Сохранение телеметрии в redb каждые 60 секунд
- Конфигурация через переменные окружения: `AIOS_DATA_DIR`, `AIOS_BLOCKS_DIR`, `AIOS_MOCK_PROFILE`, `RUST_LOG`

### aios-tui: Headless-режим
- Добавлен флаг `--headless` и переменная `AIOS_HEADLESS=1`
- В headless-режиме пропускает инициализацию TUI (ratatui/crossterm) и работает в фоне

### Docker-инфраструктура
- Dockerfile упрощён: собирает только `aios-daemon` (быстрая сборка ~2мин)
- Использует `aiosd` как CMD по умолчанию — TTY не требуется
- docker-compose.yml: daemon по умолчанию, профиль `interactive` для TUI
- Убран `stdin_open`/`tty` из сервиса по умолчанию
- Размер образа: ~120MB (против ~800MB при сборке всего workspace)

## Заметки об отладке
- Пороги скоростных тестов требуют двойных значений для debug/release из-за замедления в 10–20 раз в неоптимизированных сборках
- PATH в Windows должен собираться вручную из переменных среды Machine + User перед командами cargo
- Линт `skip_while().next()` заменён паттерном `position().nth()` для более чистой логики итераторов

## Общая статистика (v0.5.0)
- **11 крейтов** рабочего пространства + crate интеграционных тестов + стресс-тесты
- **~10,200 строк** Rust (без тестов)
- **350 тестов** (292 unit + 28 интеграционных + 11 стресс + 19 exec-compat)
- **0 предупреждений** clippy
- **90+ публичных типов**, **320+ публичных методов**

## 2026-11-27 — Голосовой конвейер

- Добавлен крейт `aios-voice`: захват `cpal` 16 кГц моно, PTT/toggle с VAD, уровни RMS/peak, мок аудиоисточника; `SttEngine` с локальным Candle Whisper, облачным HTTP, совместимым с Whisper, и мок/недоступным движками; шина событий `VoicePipeline`.
- Добавлена генерация скриптов в `aios-builder`: адаптеры `ScriptLlm` «только код», мок и детерминированный офлайн-фолбэк, ограниченные повторы, валидация EasyLang, защищённые импорты `SystemCommand` и отображение возможностей.
- Усилен `aios-wasm`: `HostPolicy` с проверкой возможностей, `instantiate_with_policy`, аудируемые host-вызовы `net_check`/`browse`/`console_cmd`/`notify` и восстановление после отравленных мьютексов.
- Добавлен голосовой API моста (`/api/v1/voice/start`, `/stop`, `/transcribe`, `/execute-text`, `/status`, `/ws/voice`), подтверждение через ACL сессии, сохранение рабочих процессов и `voice_phase` в телеметрии.
- Добавлены панель микрофона и горячая клавиша в Studio, а также маркеры голоса в AI Console TUI с выводом транскрипта и скрипта.
- Добавлен интеграционный тест `tests/voice_pipeline_test.rs`: мок аудио -> STT -> мок LLM -> выполнение WASM.
