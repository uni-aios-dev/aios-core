//! CMOS real-time clock (MC146818-compatible) access for the desktop clock.
//!
//! The kernel has no NTP and no writable filesystem, but the platform RTC is
//! always present behind the CMOS index/data ports `0x70`/`0x71` (the same
//! ports the network and desktop-settings records use). [`read`] returns a
//! decoded [`WallClock`] snapshot — BCD or binary, 12- or 24-hour — and is
//! guarded against the update-in-progress window so it never reports a
//! half-updated time. Results are cached for one timer second because the
//! registers only change at 1 Hz and the desktop renderer asks for the clock
//! every frame. Callers fall back to the tick-based uptime when the RTC does
//! not settle.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::interrupts::{TICKS, TIMER_HZ};
use crate::port;

/// CMOS index port.
const CMOS_INDEX: u16 = 0x70;
/// CMOS data port.
const CMOS_DATA: u16 = 0x71;

/// Seconds register (BCD or binary).
const REG_SECONDS: u8 = 0x00;
/// Minutes register.
const REG_MINUTES: u8 = 0x02;
/// Hours register (bit 7 is the 12-hour PM flag).
const REG_HOURS: u8 = 0x04;
/// Day-of-month register.
const REG_DAY: u8 = 0x07;
/// Month register.
const REG_MONTH: u8 = 0x08;
/// Year register (two-digit offset from 2000).
const REG_YEAR: u8 = 0x09;
/// Status register A (bit 7 = update in progress).
const REG_STATUS_A: u8 = 0x0A;
/// Status register B (bit 1 = 24-hour, bit 2 = binary).
const REG_STATUS_B: u8 = 0x0B;

/// Status A: update-in-progress flag.
const UIP: u8 = 0x80;
/// Status B: 24-hour mode flag (else 12-hour).
const HOUR24: u8 = 0x02;
/// Status B: binary mode flag (else BCD).
const BINARY: u8 = 0x04;

/// Three-letter English weekday names, indexed by [`WallClock::weekday`]
/// (`0` = Sunday).
pub const WEEKDAY_NAMES: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// One consistent wall-clock reading from the CMOS RTC.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WallClock {
    /// Two-digit year (offset from 2000).
    pub year: u8,
    /// Month, 1-12.
    pub month: u8,
    /// Day of month, 1-31.
    pub day: u8,
    /// Hour, 0-23.
    pub hour: u8,
    /// Minute, 0-59.
    pub minute: u8,
    /// Second, 0-59.
    pub second: u8,
}

impl WallClock {
    /// Gregorian day of week: `0` = Sunday … `6` = Saturday.
    ///
    /// Sakamoto's algorithm is evaluated on the full year (`2000 + year`), so
    /// the result stays correct across month and year boundaries. The RTC only
    /// exposes a two-digit year, which the desktop maps to 2000-2099; `month`
    /// is clamped so a corrupt record cannot index past the table.
    pub fn weekday(self) -> usize {
        const TABLE: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = 2000 + self.year as u32;
        let m = self.month.clamp(1, 12) as usize;
        if m < 3 {
            y -= 1;
        }
        ((y + y / 4 - y / 100 + y / 400 + TABLE[m - 1] + self.day as u32) % 7) as usize
    }

    /// Three-letter English weekday abbreviation (`Sun`..`Sat`).
    pub fn weekday_name(self) -> &'static str {
        WEEKDAY_NAMES[self.weekday()]
    }
}

/// Reads one CMOS register.
fn cmos_read(reg: u8) -> u8 {
    // SAFETY: ring-0 port I/O to the fixed CMOS index/data ports; `reg` is a
    // register index, never a memory address.
    unsafe {
        port::outb(CMOS_INDEX, reg);
        port::inb(CMOS_DATA)
    }
}

/// Waits (bounded) for an RTC update window to finish. Returns `false` when the
/// update flag never clears, so [`read`] can fall back instead of spinning.
fn wait_ready() -> bool {
    for _ in 0..1_000_000u32 {
        if cmos_read(REG_STATUS_A) & UIP == 0 {
            return true;
        }
    }
    false
}

/// Converts one BCD byte to binary.
fn bcd_to_bin(v: u8) -> u8 {
    (v & 0x0F) + (v >> 4) * 10
}

/// Decodes a register value according to the RTC's binary/BCD mode.
fn decode(v: u8, binary: bool) -> u8 {
    if binary {
        v
    } else {
        bcd_to_bin(v)
    }
}

/// Captures and decodes all time/date registers in one pass.
fn snapshot() -> WallClock {
    let status_b = cmos_read(REG_STATUS_B);
    let binary = status_b & BINARY != 0;
    let hour24 = status_b & HOUR24 != 0;

    let hour_raw = cmos_read(REG_HOURS);
    let mut hour = decode(hour_raw & 0x7F, binary);
    if !hour24 {
        let pm = hour_raw & 0x80 != 0;
        if pm {
            if hour < 12 {
                hour += 12;
            }
        } else if hour == 12 {
            hour = 0;
        }
    }

    WallClock {
        year: decode(cmos_read(REG_YEAR), binary),
        month: decode(cmos_read(REG_MONTH), binary),
        day: decode(cmos_read(REG_DAY), binary),
        hour,
        minute: decode(cmos_read(REG_MINUTES), binary),
        second: decode(cmos_read(REG_SECONDS), binary),
    }
}

/// Whether a decoded record is a plausible calendar/clock value.
fn plausible(t: &WallClock) -> bool {
    (1..=12).contains(&t.month)
        && (1..=31).contains(&t.day)
        && t.hour < 24
        && t.minute < 60
        && t.second < 60
}

/// Last successful reading, packed into 48 bits (six `u8` fields).
static CACHE: AtomicU64 = AtomicU64::new(0);
/// Whether [`CACHE`] holds a reading (`AtomicBool` keeps the cache lock-free).
static CACHE_VALID: AtomicBool = AtomicBool::new(false);
/// Tick count at which [`CACHE`] was captured.
static CACHE_TICK: AtomicU64 = AtomicU64::new(0);
/// Tick count of the last failed read, or `u64::MAX` when none.
static FAIL_TICK: AtomicU64 = AtomicU64::new(u64::MAX);

/// Packs a reading into a `u64` for lock-free caching.
fn pack(t: &WallClock) -> u64 {
    (t.year as u64)
        | ((t.month as u64) << 8)
        | ((t.day as u64) << 16)
        | ((t.hour as u64) << 24)
        | ((t.minute as u64) << 32)
        | ((t.second as u64) << 40)
}

/// Unpacks a reading previously produced by [`pack`].
fn unpack(v: u64) -> WallClock {
    WallClock {
        year: (v & 0xFF) as u8,
        month: ((v >> 8) & 0xFF) as u8,
        day: ((v >> 16) & 0xFF) as u8,
        hour: ((v >> 24) & 0xFF) as u8,
        minute: ((v >> 32) & 0xFF) as u8,
        second: ((v >> 40) & 0xFF) as u8,
    }
}

/// Reads the registers directly, without the one-second cache.
///
/// Two consecutive snapshots are compared so a value read across an RTC
/// update tick is discarded.
fn read_raw() -> Option<WallClock> {
    for _ in 0..8 {
        if !wait_ready() {
            return None;
        }
        let first = snapshot();
        if !wait_ready() {
            return None;
        }
        let second = snapshot();
        if first == second {
            return plausible(&first).then_some(first);
        }
    }
    None
}

/// Reads the current wall-clock time.
///
/// The result is cached for one timer second (the RTC updates at 1 Hz), so the
/// 60 Hz render loop does not issue CMOS port I/O on every frame. A failed read
/// is cached the same way, so hardware with an unresponsive RTC retries at most
/// once per second instead of spinning on every frame. Returns `None` when the
/// RTC never settles or reports an implausible value; callers then fall back to
/// [`super::gui`]'s tick-based uptime.
pub fn read() -> Option<WallClock> {
    let now = TICKS.load(Ordering::Relaxed);
    if CACHE_VALID.load(Ordering::Relaxed) {
        let age = now.saturating_sub(CACHE_TICK.load(Ordering::Relaxed));
        if age < TIMER_HZ {
            return Some(unpack(CACHE.load(Ordering::Relaxed)));
        }
    }
    let failed = FAIL_TICK.load(Ordering::Relaxed);
    if failed != u64::MAX && now.saturating_sub(failed) < TIMER_HZ {
        return None;
    }
    match read_raw() {
        Some(t) => {
            CACHE.store(pack(&t), Ordering::Relaxed);
            CACHE_TICK.store(now, Ordering::Relaxed);
            CACHE_VALID.store(true, Ordering::Relaxed);
            FAIL_TICK.store(u64::MAX, Ordering::Relaxed);
            Some(t)
        }
        None => {
            FAIL_TICK.store(now, Ordering::Relaxed);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bcd_conversion_is_correct() {
        assert_eq!(bcd_to_bin(0x00), 0);
        assert_eq!(bcd_to_bin(0x09), 9);
        assert_eq!(bcd_to_bin(0x10), 10);
        assert_eq!(bcd_to_bin(0x23), 23);
        assert_eq!(bcd_to_bin(0x59), 59);
        assert_eq!(bcd_to_bin(0x99), 99);
    }

    #[test]
    fn decode_respects_binary_mode() {
        assert_eq!(decode(0x23, false), 23);
        assert_eq!(decode(0x23, true), 0x23);
        assert_eq!(decode(0x59, false), 59);
        assert_eq!(decode(0x59, true), 0x59);
    }

    #[test]
    fn cache_pack_round_trips() {
        let t = WallClock {
            year: 26,
            month: 12,
            day: 3,
            hour: 23,
            minute: 59,
            second: 58,
        };
        assert_eq!(unpack(pack(&t)), t);
        let zero = WallClock {
            year: 0,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
        };
        assert_eq!(unpack(pack(&zero)), zero);
    }

    #[test]
    fn plausible_rejects_bad_values() {
        let good = WallClock {
            year: 26,
            month: 12,
            day: 3,
            hour: 23,
            minute: 59,
            second: 59,
        };
        assert!(plausible(&good));
        let mut bad = good;
        bad.month = 0;
        assert!(!plausible(&bad));
        bad = good;
        bad.day = 32;
        assert!(!plausible(&bad));
        bad = good;
        bad.hour = 24;
        assert!(!plausible(&bad));
        bad = good;
        bad.minute = 60;
        assert!(!plausible(&bad));
    }

    #[test]
    fn weekday_matches_known_dates() {
        let wd = |year, month, day| {
            WallClock {
                year,
                month,
                day,
                hour: 0,
                minute: 0,
                second: 0,
            }
            .weekday()
        };
        // 2000-01-01 was a Saturday.
        assert_eq!(wd(0, 1, 1), 6);
        // 2024-02-29 (leap day) was a Thursday.
        assert_eq!(wd(24, 2, 29), 4);
        // 2026-12-04 is a Friday.
        assert_eq!(wd(26, 12, 4), 5);
        assert_eq!(
            WallClock {
                year: 26,
                month: 12,
                day: 4,
                hour: 0,
                minute: 0,
                second: 0,
            }
            .weekday_name(),
            "Fri"
        );
        // 2099-12-31 was a Thursday (year-boundary sanity check).
        assert_eq!(wd(99, 12, 31), 4);
    }
}
