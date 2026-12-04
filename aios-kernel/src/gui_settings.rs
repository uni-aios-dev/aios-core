//! Persisted desktop settings for the bare-metal framebuffer GUI.
//!
//! The native desktop has no writable filesystem, so the few personalization
//! knobs live in the free CMOS user-bank bytes `0x7B..=0x7E`, right after the
//! network settings block (`0x40..=0x7A`). A magic byte, a packed wallpaper /
//! accent pair, a flag byte and a checksum make the record self-validating;
//! an absent or corrupt record falls back to [`DesktopSettings::DEFAULT`].
//!
//! Every colour helper reads the live record, so a change made in the
//! Desktop Settings window repaints the wallpaper, title bars and task bar on
//! the next frame without rebuilding or rebooting.

use crate::framebuffer::Color;
use crate::port;
use core::sync::atomic::{AtomicBool, Ordering};

/// CMOS index port.
const CMOS_INDEX: u16 = 0x70;
/// CMOS data port.
const CMOS_DATA: u16 = 0x71;
/// First spare user-bank byte after the network record.
const KEY_START: u8 = 0x7B;
/// Magic marker identifying an AIOS desktop settings record.
const MAGIC: u8 = 0xD5;
/// Checksum salt mixed into the record.
const SALT: u8 = 0xA5;

/// Desktop wallpaper presets (top and bottom stops of the vertical wash).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wallpaper {
    /// The classic midnight blue desktop (boot default).
    Midnight,
    /// Teal-to-green aurora.
    Aurora,
    /// Dusky violet-to-ember sunset.
    Sunset,
    /// Deep forest green.
    Forest,
    /// Deep ocean blue.
    Ocean,
    /// Neutral graphite grey.
    Graphite,
    /// Muted lavender.
    Lavender,
}

impl Wallpaper {
    /// Every preset, in picker order.
    pub const ALL: [Wallpaper; 7] = [
        Wallpaper::Midnight,
        Wallpaper::Aurora,
        Wallpaper::Sunset,
        Wallpaper::Forest,
        Wallpaper::Ocean,
        Wallpaper::Graphite,
        Wallpaper::Lavender,
    ];

    /// Short Russian label used in the settings window.
    pub const fn label(self) -> &'static str {
        match self {
            Wallpaper::Midnight => "Ночь",
            Wallpaper::Aurora => "Аврора",
            Wallpaper::Sunset => "Закат",
            Wallpaper::Forest => "Лес",
            Wallpaper::Ocean => "Океан",
            Wallpaper::Graphite => "Графит",
            Wallpaper::Lavender => "Лаванда",
        }
    }

    /// Top gradient stop.
    pub const fn top(self) -> Color {
        match self {
            Wallpaper::Midnight => 0x00_0c_10_18,
            Wallpaper::Aurora => 0x00_08_24_30,
            Wallpaper::Sunset => 0x00_28_10_24,
            Wallpaper::Forest => 0x00_08_1e_12,
            Wallpaper::Ocean => 0x00_06_1e_2c,
            Wallpaper::Graphite => 0x00_14_16_1c,
            Wallpaper::Lavender => 0x00_1c_14_30,
        }
    }

    /// Bottom gradient stop.
    pub const fn bottom(self) -> Color {
        match self {
            Wallpaper::Midnight => 0x00_04_08_10,
            Wallpaper::Aurora => 0x00_06_32_22,
            Wallpaper::Sunset => 0x00_38_16_10,
            Wallpaper::Forest => 0x00_04_12_0a,
            Wallpaper::Ocean => 0x00_04_12_1c,
            Wallpaper::Graphite => 0x00_08_09_0c,
            Wallpaper::Lavender => 0x00_10_0a_1e,
        }
    }

    /// Preset at `index`, or [`Wallpaper::Midnight`] when out of range.
    pub const fn from_index(index: u8) -> Wallpaper {
        match index {
            1 => Wallpaper::Aurora,
            2 => Wallpaper::Sunset,
            3 => Wallpaper::Forest,
            4 => Wallpaper::Ocean,
            5 => Wallpaper::Graphite,
            6 => Wallpaper::Lavender,
            _ => Wallpaper::Midnight,
        }
    }

    /// Picker index of this preset.
    pub const fn index(self) -> u8 {
        match self {
            Wallpaper::Midnight => 0,
            Wallpaper::Aurora => 1,
            Wallpaper::Sunset => 2,
            Wallpaper::Forest => 3,
            Wallpaper::Ocean => 4,
            Wallpaper::Graphite => 5,
            Wallpaper::Lavender => 6,
        }
    }
}

/// Accent presets used for title bars, the Start button and selected rows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    /// The classic AIOS blue (boot default).
    Blue,
    /// Bright cyan.
    Cyan,
    /// Soft violet.
    Violet,
    /// Fresh green.
    Green,
    /// Warm amber.
    Amber,
    /// Warning red.
    Red,
    /// Playful pink.
    Pink,
}

impl Accent {
    /// Every preset, in picker order.
    pub const ALL: [Accent; 7] = [
        Accent::Blue,
        Accent::Cyan,
        Accent::Violet,
        Accent::Green,
        Accent::Amber,
        Accent::Red,
        Accent::Pink,
    ];

    /// Short Russian label used in the settings window.
    pub const fn label(self) -> &'static str {
        match self {
            Accent::Blue => "Синий",
            Accent::Cyan => "Бирюза",
            Accent::Violet => "Фиолет",
            Accent::Green => "Зелёный",
            Accent::Amber => "Янтарь",
            Accent::Red => "Красный",
            Accent::Pink => "Розовый",
        }
    }

    /// Base `0x00RRGGBB` colour.
    pub const fn color(self) -> Color {
        match self {
            Accent::Blue => 0x00_2e_5a_c2,
            Accent::Cyan => 0x00_00_c8_dc,
            Accent::Violet => 0x00_b4_78_ff,
            Accent::Green => 0x00_50_d2_78,
            Accent::Amber => 0x00_f5_be_3c,
            Accent::Red => 0x00_f0_5a_5a,
            Accent::Pink => 0x00_ff_78_be,
        }
    }

    /// Preset at `index`, or [`Accent::Blue`] when out of range.
    pub const fn from_index(index: u8) -> Accent {
        match index {
            1 => Accent::Cyan,
            2 => Accent::Violet,
            3 => Accent::Green,
            4 => Accent::Amber,
            5 => Accent::Red,
            6 => Accent::Pink,
            _ => Accent::Blue,
        }
    }

    /// Picker index of this preset.
    pub const fn index(self) -> u8 {
        match self {
            Accent::Blue => 0,
            Accent::Cyan => 1,
            Accent::Violet => 2,
            Accent::Green => 3,
            Accent::Amber => 4,
            Accent::Red => 5,
            Accent::Pink => 6,
        }
    }
}

/// One complete persisted desktop configuration.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DesktopSettings {
    /// Desktop gradient preset.
    pub wallpaper: Wallpaper,
    /// Accent preset.
    pub accent: Accent,
    /// Show the uptime clock in the task-bar tray.
    pub taskbar_clock: bool,
    /// Show the network state globe in the tray.
    pub network_globe: bool,
    /// Cascade new windows instead of stacking them at one spot.
    pub cascade_windows: bool,
    /// Format the wall clock as 24-hour (else 12-hour with `AM`/`PM`).
    pub clock_24h: bool,
}

impl DesktopSettings {
    /// Factory defaults: midnight wallpaper, blue accent, all badges visible,
    /// windows cascaded and a 24-hour clock.
    pub const DEFAULT: DesktopSettings = DesktopSettings {
        wallpaper: Wallpaper::Midnight,
        accent: Accent::Blue,
        taskbar_clock: true,
        network_globe: true,
        cascade_windows: true,
        clock_24h: true,
    };
}

/// Live settings record (written only through [`set`]).
static mut SETTINGS: DesktopSettings = DesktopSettings::DEFAULT;
/// Whether the record was already loaded from CMOS.
static LOADED: AtomicBool = AtomicBool::new(false);

/// The current desktop settings.
pub fn settings() -> DesktopSettings {
    // SAFETY: the kernel GUI is single-threaded; `DesktopSettings` is `Copy`, so
    // the read copies the whole record and never returns a partial value.
    unsafe { *core::ptr::addr_of!(SETTINGS) }
}

/// Replaces the live record, logs the change and persists it to CMOS.
pub fn set(next: DesktopSettings) {
    // SAFETY: the kernel GUI is the only writer and runs on one core path; the
    // static lives for the whole kernel lifetime.
    unsafe { *core::ptr::addr_of_mut!(SETTINGS) = next };
    LOADED.store(true, Ordering::Relaxed);
    save_record(next);
    crate::kprintln!(
        "[gui] settings wallpaper={} accent={} clock={} globe={} cascade={} fmt24={}",
        next.wallpaper.index(),
        next.accent.index(),
        next.taskbar_clock,
        next.network_globe,
        next.cascade_windows,
        next.clock_24h,
    );
}

/// Loads the persisted record once. Safe to call from every GUI entry point.
pub fn init() {
    if LOADED.swap(true, Ordering::Relaxed) {
        return;
    }
    let loaded = load_record();
    let s = loaded.unwrap_or(DesktopSettings::DEFAULT);
    // SAFETY: `init` runs before the first frame on the single GUI thread; the
    // static lives for the whole kernel lifetime.
    unsafe { *core::ptr::addr_of_mut!(SETTINGS) = s };
    crate::kprintln!(
        "[gui] settings {}",
        if loaded.is_some() {
            "loaded from cmos"
        } else {
            "defaults (no valid cmos)"
        }
    );
}

/// Top gradient stop of the selected wallpaper.
pub fn desk_top() -> Color {
    settings().wallpaper.top()
}

/// Bottom gradient stop of the selected wallpaper.
pub fn desk_bottom() -> Color {
    settings().wallpaper.bottom()
}

/// Base accent colour.
pub fn accent() -> Color {
    settings().accent.color()
}

/// Active title-bar / Start-button colour.
pub fn title_on() -> Color {
    accent()
}

/// Selected-row / active-task colour: a darker shade of the accent.
pub fn bar_on() -> Color {
    crate::vector::mix(accent(), 0x00_00_00_00, 60)
}

/// Packs a record into the four spare CMOS bytes.
fn pack(s: DesktopSettings) -> [u8; 4] {
    let packed = (s.wallpaper.index() & 0x07) | ((s.accent.index() & 0x07) << 3);
    let mut flags = 0u8;
    if s.taskbar_clock {
        flags |= 1;
    }
    if s.network_globe {
        flags |= 2;
    }
    if s.cascade_windows {
        flags |= 4;
    }
    if s.clock_24h {
        flags |= 8;
    }
    let check = MAGIC ^ packed ^ flags ^ SALT;
    [MAGIC, packed, flags, check]
}

/// Unpacks and validates a record; `None` means "use defaults".
fn unpack(bytes: [u8; 4]) -> Option<DesktopSettings> {
    let [magic, packed, flags, check] = bytes;
    if magic != MAGIC || check != (MAGIC ^ packed ^ flags ^ SALT) {
        return None;
    }
    let wallpaper = packed & 0x07;
    let accent = (packed >> 3) & 0x07;
    if wallpaper as usize >= Wallpaper::ALL.len() || accent as usize >= Accent::ALL.len() {
        return None;
    }
    Some(DesktopSettings {
        wallpaper: Wallpaper::from_index(wallpaper),
        accent: Accent::from_index(accent),
        taskbar_clock: flags & 1 != 0,
        network_globe: flags & 2 != 0,
        cascade_windows: flags & 4 != 0,
        clock_24h: flags & 8 != 0,
    })
}

/// Reads the four settings bytes from CMOS.
fn load_record() -> Option<DesktopSettings> {
    let mut bytes = [0u8; 4];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = cmos_read(KEY_START + i as u8);
    }
    unpack(bytes)
}

/// Writes the four settings bytes to CMOS.
fn save_record(s: DesktopSettings) {
    for (i, b) in pack(s).iter().enumerate() {
        cmos_write(KEY_START + i as u8, *b);
    }
}

/// Reads one CMOS register.
fn cmos_read(index: u8) -> u8 {
    // SAFETY: ring-0 port I/O to the fixed CMOS index/data ports; the caller
    // passes a register index, never an address.
    unsafe {
        port::outb(CMOS_INDEX, index);
        port::inb(CMOS_DATA)
    }
}

/// Writes one CMOS register.
fn cmos_write(index: u8, value: u8) {
    // SAFETY: ring-0 port I/O to the fixed CMOS index/data ports; the caller
    // passes a register index, never an address.
    unsafe {
        port::outb(CMOS_INDEX, index);
        port::outb(CMOS_DATA, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_record_roundtrips() {
        assert_eq!(
            unpack(pack(DesktopSettings::DEFAULT)),
            Some(DesktopSettings::DEFAULT)
        );
    }

    #[test]
    fn every_preset_roundtrips() {
        for wallpaper in Wallpaper::ALL {
            for accent in Accent::ALL {
                let s = DesktopSettings {
                    wallpaper,
                    accent,
                    taskbar_clock: false,
                    network_globe: true,
                    cascade_windows: false,
                    clock_24h: false,
                };
                assert_eq!(unpack(pack(s)), Some(s));
            }
        }
    }

    #[test]
    fn corrupt_record_falls_back_to_defaults() {
        assert_eq!(unpack([0, 0, 0, 0]), None);
        assert_eq!(unpack([MAGIC, 0x38, 0x07, 0x00]), None);
    }

    #[test]
    fn preset_indices_are_stable() {
        for (i, wallpaper) in Wallpaper::ALL.iter().enumerate() {
            assert_eq!(wallpaper.index() as usize, i);
            assert_eq!(Wallpaper::from_index(i as u8), *wallpaper);
        }
        for (i, accent) in Accent::ALL.iter().enumerate() {
            assert_eq!(accent.index() as usize, i);
            assert_eq!(Accent::from_index(i as u8), *accent);
        }
    }
}
