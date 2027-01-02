//! Decoding of the PC real-time clock registers.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateTime {
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

/// `raw` is registers 2 (minute), 4 (hour), 7 (day), 8 (month), 9 (year);
/// `status` is register B. Years are 20xx. `None` if the values make no sense.
pub fn decode(raw: [u8; 5], status: u8) -> Option<DateTime> {
    let binary = status & 4 != 0;
    let number = |v: u8| {
        if binary {
            Some(u32::from(v))
        } else if v & 15 < 10 && v >> 4 < 10 {
            Some(u32::from(v >> 4) * 10 + u32::from(v & 15))
        } else {
            None
        }
    };
    let [minute, hour, day, month, year] = raw;
    let pm = hour & 0x80 != 0;
    let mut hour = number(hour & 0x7f)?;
    if status & 2 == 0 {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + if pm { 12 } else { 0 };
    }
    let time = DateTime {
        year: 2000 + number(year)?,
        month: number(month)?,
        day: number(day)?,
        hour,
        minute: number(minute)?,
    };
    ((1..=12).contains(&time.month)
        && (1..=31).contains(&time.day)
        && time.hour < 24
        && time.minute < 60
        && time.year < 2100)
        .then_some(time)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_bcd_binary_and_twelve_hour_clocks() {
        let want = DateTime {
            year: 2027,
            month: 1,
            day: 2,
            hour: 14,
            minute: 37,
        };
        assert_eq!(decode([0x37, 0x14, 2, 1, 0x27], 2), Some(want));
        assert_eq!(decode([37, 14, 2, 1, 27], 6), Some(want));
        assert_eq!(decode([0x37, 0x82, 2, 1, 0x27], 0), Some(want));
    }

    #[test]
    fn rejects_nonsense() {
        assert_eq!(decode([0xff; 5], 2), None);
        assert_eq!(decode([0x61, 0x14, 2, 1, 0x27], 2), None);
        assert_eq!(decode([0, 0, 0, 1, 0x27], 2), None);
    }
}
