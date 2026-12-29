use std::ops::{Add, AddAssign, Sub, SubAssign};

use super::constant::{ORD0_DAY, ORD0_MJD, ORD0_MONTH, ORD0_YEAR};
use crate::basis::error::{Result, throw};

const DAYS_IN_MONTH: &[u8] = &[31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const DAYS_BEFORE_MONTH: &[u16] = &[0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

/// Check whether the given year is a leap year.
pub(super) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Convert year/month/day to ordinal (MJD-relative, 1858-11-17 = 0).
pub(super) fn ymd2ord(year: i32, month: u8, day: u8) -> Result<i32> {
    if !(1..=12).contains(&month) {
        throw!("invalid month `{}`", month);
    }

    let max_dim: u8 = if is_leap_year(year) && month == 2 {
        29
    } else {
        DAYS_IN_MONTH[(month - 1) as usize]
    };

    if !(1..=max_dim).contains(&day) {
        throw!("invalid day `{}`", day);
    }

    let ref_year = year / 400 * 400 + 1 - if year < 0 || year % 400 == 0 { 400 } else { 0 }; // The year just after the nearest year divisible by 400 before 'year'
    let mut dby = (year - ref_year) * 365 + (year - ref_year) / 4 - (year - ref_year) / 100 + (year - ref_year) / 400; // number of days before January 1st of year
    let mut dbm = DAYS_BEFORE_MONTH[(month - 1) as usize] + if is_leap_year(year) && month > 2 { 1 } else { 0 }; // number of days in year preceding first day of month
    let mut ord = dby + dbm as i32 + day as i32;
    let ref_year0 = ORD0_YEAR / 400 * 400 + 1 - if ORD0_YEAR < 0 || ORD0_YEAR % 400 == 0 { 400 } else { 0 }; // The year just after the nearest year divisible by 400 before 'ORD0_YEAR'

    dby = (ORD0_YEAR - ref_year0) * 365 + (ORD0_YEAR - ref_year0) / 4 - (ORD0_YEAR - ref_year0) / 100
        + (ORD0_YEAR - ref_year0) / 400;
    dbm = DAYS_BEFORE_MONTH[(ORD0_MONTH - 1) as usize]
        + if is_leap_year(ORD0_YEAR) && ORD0_MONTH > 2 {
            1
        } else {
            0
        };

    ord += (ref_year - ref_year0) / 400 * (400 * 365 + 97) - dby - dbm as i32 - ORD0_DAY as i32;
    Ok(ord)
}

/// Convert ordinal to year/month/day.
pub(super) fn ord2ymd(mut ord: i32) -> (i32, u8, u8) {
    let di4y = 4 * 365 + 1;
    let di100y = 25 * di4y - 1;
    let di400y = 4 * di100y + 1;
    let mut ref_year = ORD0_YEAR / 400 * 400 + 1 - if ORD0_YEAR < 0 || ORD0_YEAR % 400 == 0 { 400 } else { 0 };

    ord += (ORD0_YEAR - ref_year) * 365 + (ORD0_YEAR - ref_year) / 4 - (ORD0_YEAR - ref_year) / 100
        + (ORD0_YEAR - ref_year) / 400;
    ord += DAYS_BEFORE_MONTH[(ORD0_MONTH - 1) as usize] as i32
        + if is_leap_year(ORD0_YEAR) && ORD0_MONTH == 2 {
            1
        } else {
            0
        };
    ord += ORD0_DAY as i32;

    if ord <= 0 {
        let n400 = (1 - ord) / (400 * 365 + 97) + 1;
        ref_year -= n400 * 400;
        ord += n400 * (400 * 365 + 97);
    }

    ord -= 1;
    let n400 = ord / di400y;
    ord %= di400y;
    let n100 = ord / di100y;
    ord %= di100y;
    let n4 = ord / di4y;
    ord %= di4y;
    let n1 = ord / 365;
    ord %= 365;

    let mut year = 400 * n400 + 100 * n100 + 4 * n4 + n1 + ref_year;

    if (n1 == 4 || n100 == 4) && ord == 0 {
        year -= 1;
        return (year, 12, 31);
    }

    let mut month = ((ord + 50) >> 5) as u8;
    let mut dbm = DAYS_BEFORE_MONTH[(month - 1) as usize] + if is_leap_year(year) && month > 2 { 1 } else { 0 };

    if dbm as i32 > ord {
        month -= 1;
        dbm -= DAYS_IN_MONTH[(month - 1) as usize] as u16 + if is_leap_year(year) && month == 2 { 1 } else { 0 };
    }

    let day = (ord - dbm as i32 + 1) as u8;
    (year, month, day)
}

/// Date representation.
/// The Date class imitates python's datetime.date class, and represents
/// a date in the Gregorian calender indefinitely extended in both directions.
/// Of cource this assumption is not always true, because the Julian calender
/// was used until 1582. However, the classes implemented here mainly focus on
/// time representaton and conversion in GNSS field, and such ancient time is
/// not relevant. So, just let the suttle difference between the two calenders
/// goes to the hell!
///
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Date {
    ord: i32,
}

impl Date {
    /// Construct using ordinal.
    pub fn new(ord: i32) -> Self {
        Self { ord }
    }

    /// Construct using year, month, and day.
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self> {
        Ok(Self {
            ord: ymd2ord(year, month, day)?,
        })
    }

    /// Construct using year, and day of year.
    pub fn from_year_doy(year: i32, doy: u16) -> Result<Self> {
        let max_doy = if is_leap_year(year) { 366 } else { 365 };

        if !(1..=max_doy).contains(&doy) {
            throw!("invalid day of year `{}`", doy);
        }

        Ok(Self {
            ord: ymd2ord(year, 1, 1)? + doy as i32 - 1,
        })
    }

    /// Construct using modified julian date.
    pub fn from_mjd(mjd: i32) -> Self {
        Self { ord: mjd - ORD0_MJD }
    }
}

impl Date {
    pub fn ord(&self) -> i32 {
        self.ord
    }

    pub fn ymd(&self) -> (i32, u8, u8) {
        ord2ymd(self.ord)
    }

    pub fn year_doy(&self) -> (i32, u16) {
        let (y, m, d) = ord2ymd(self.ord);

        (
            y,
            DAYS_BEFORE_MONTH[(m - 1) as usize] + if is_leap_year(y) && m > 2 { 1 } else { 0 } + d as u16,
        )
    }

    pub fn mjd(&self) -> i32 {
        self.ord + ORD0_MJD
    }
}

impl AddAssign<i32> for Date {
    fn add_assign(&mut self, days: i32) {
        self.ord += days;
    }
}

impl SubAssign<i32> for Date {
    fn sub_assign(&mut self, days: i32) {
        self.ord -= days;
    }
}

impl Add<i32> for Date {
    type Output = Date;

    fn add(mut self, days: i32) -> Date {
        self.ord += days;
        self
    }
}

impl Sub<i32> for Date {
    type Output = Date;

    fn sub(mut self, days: i32) -> Date {
        self.ord -= days;
        self
    }
}

impl Sub<Date> for Date {
    type Output = i32;

    fn sub(self, other: Date) -> i32 {
        self.ord - other.ord
    }
}
