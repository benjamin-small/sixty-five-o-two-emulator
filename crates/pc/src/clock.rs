//! Dates and times, as DOS counts them.

/// A date and a time of day. DOS knows the years 1980 to 2099.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)] // They are what they are called.
pub struct DateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub hundredths: u8,
}

/// Hundredths of a second in a day.
const DAY: u64 = 24 * 60 * 60 * 100;

impl DateTime {
    /// Midnight at the start of a day. `None` if there is no such day, or DOS doesn't know it.
    pub fn midnight(year: u16, month: u8, day: u8) -> Option<Self> {
        let is_known = (1980..=2099).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in(year, month)).contains(&day);
        is_known.then_some(Self {
            year,
            month,
            day,
            hour: 0,
            minute: 0,
            second: 0,
            hundredths: 0,
        })
    }

    /// The same day at another time. `None` if there is no such time.
    pub fn at(self, hour: u8, minute: u8, second: u8, hundredths: u8) -> Option<Self> {
        let is_real = hour < 24 && minute < 60 && second < 60 && hundredths < 100;
        is_real.then_some(Self {
            hour,
            minute,
            second,
            hundredths,
            ..self
        })
    }

    /// This many hundredths of a second later.
    pub fn after(self, hundredths: u64) -> Self {
        let now = [self.hour, self.minute, self.second].map(u64::from);
        let so_far = ((now[0] * 60 + now[1]) * 60 + now[2]) * 100 + u64::from(self.hundredths);
        let total = so_far.saturating_add(hundredths);
        let mut date = self;
        for _ in 0..total / DAY {
            date = date.next_day();
        }
        let rest = total % DAY;
        Self {
            hour: (rest / 360_000) as u8,
            minute: (rest / 6_000 % 60) as u8,
            second: (rest / 100 % 60) as u8,
            hundredths: (rest % 100) as u8,
            ..date
        }
    }

    fn next_day(self) -> Self {
        let (mut year, mut month, mut day) = (self.year, self.month, self.day + 1);
        if day > days_in(year, month) {
            (month, day) = (month + 1, 1);
        }
        if month > 12 {
            (year, month) = (year + 1, 1);
        }
        Self {
            year,
            month,
            day,
            ..self
        }
    }

    /// The day of the week: 0 is Sunday.
    pub fn weekday(self) -> u8 {
        // Zeller's rule, which counts January and February as part of the year before.
        let (year, month) = match self.month {
            1 | 2 => (u32::from(self.year) - 1, u32::from(self.month) + 12),
            _ => (u32::from(self.year), u32::from(self.month)),
        };
        let days =
            u32::from(self.day) + 13 * (month + 1) / 5 + year + year / 4 - year / 100 + year / 400;
        ((days + 6) % 7) as u8
    }

    /// The date in 16 bits, as DOS keeps it for files.
    pub fn packed_date(self) -> u16 {
        (self.year - 1980) << 9 | u16::from(self.month) << 5 | u16::from(self.day)
    }

    /// The time in 16 bits, to two seconds.
    pub fn packed_time(self) -> u16 {
        u16::from(self.hour) << 11 | u16::from(self.minute) << 5 | u16::from(self.second >> 1)
    }

    /// Read what DOS keeps for a file. `None` if there is no such date or time.
    pub fn unpacked(date: u16, time: u16) -> Option<Self> {
        Self::midnight(1980 + (date >> 9), (date >> 5) as u8 & 15, date as u8 & 31)?.at(
            (time >> 11) as u8,
            (time >> 5) as u8 & 63,
            (time as u8 & 31) * 2,
            0,
        )
    }
}

impl Default for DateTime {
    /// Noon on 1 January 1990, which a PC starts at unless an app says otherwise.
    fn default() -> Self {
        Self {
            year: 1990,
            month: 1,
            day: 1,
            hour: 12,
            minute: 0,
            second: 0,
            hundredths: 0,
        }
    }
}

fn days_in(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_goes_on_into_the_next_year() {
        let eve = DateTime::midnight(1999, 12, 31).unwrap();
        let eve = eve.at(23, 59, 59, 99).unwrap();
        assert_eq!(eve.after(1), DateTime::midnight(2000, 1, 1).unwrap());
        assert_eq!(eve.after(1 + 60 * DAY).packed_date(), 20 << 9 | 3 << 5 | 1);
    }

    #[test]
    fn weekdays_are_right() {
        let weekday = |year, month, day| DateTime::midnight(year, month, day).unwrap().weekday();
        assert_eq!(weekday(1990, 1, 1), 1);
        assert_eq!(weekday(2000, 2, 29), 2);
        assert_eq!(weekday(1995, 12, 9), 6);
    }

    #[test]
    fn files_keep_dates_in_32_bits() {
        let moment = DateTime::midnight(1995, 12, 9)
            .unwrap()
            .at(13, 5, 42, 0)
            .unwrap();
        let packed = DateTime::unpacked(moment.packed_date(), moment.packed_time());
        assert_eq!(packed, Some(moment));
        assert_eq!(DateTime::unpacked(0, 0), None);
        assert_eq!(DateTime::midnight(1900, 1, 1), None);
        assert_eq!(DateTime::midnight(1999, 2, 29), None);
    }
}
