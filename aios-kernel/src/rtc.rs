//! CMOS real-time clock (MC146818-compatible) access for the desktop clock.
//!
//! The kernel has no NTP and no writable filesystem, but the platform RTC is
//! always present behind the CMOS index/data ports `0x70`/`0x71` (the same
//! ports the network and desktop-settings records use). [`read`] returns a
//! decoded [`WallClock`] snapshot — BCD or binary, 12- or 24-hour — and is
//! guarded against the update-in-progress window so it never reports a
//! half-updated time. Callers fall back to the tick-based uptime when the RTC
//! does not settle.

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

/// Reads the current wall-clock time.
///
/// Two consecutive snapshots are compared so a value read across an RTC
/// update tick is discarded. Returns `None` when the RTC never settles or
/// reports an implausible value; callers then fall back to [`super::gui`]'s
/// tick-based uptime.
pub fn read() -> Option<WallClock> {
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
}
