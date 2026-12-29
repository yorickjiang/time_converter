use std::cmp::Ordering;
use std::fmt::{self, Display, Formatter};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use super::constant::*;
use super::{TimeSys, date};
use crate::basis::error::{Error, Result, err, throw};

/// Get the leap second value and total leap seconds given a MJD.
fn get_leap_sec(mjd: i32) -> (i8, i16) {
    let mut value = 0i8;
    let mut total = 0i16;

    for &(inc, cum, mjd_tmp) in UTC_LEAP_SEC {
        if mjd + 1 == mjd_tmp {
            value = inc;
        }

        if mjd >= mjd_tmp {
            total = cum;
            break;
        }
    }

    (value, total)
}

/// Epoch or time interval in a given time system.
///
/// Like the Date class, the Time class measures time using ordinal. One slight
/// difference is that the ordinal consists of an integer part and a decimal part.
/// The ordinal is the continuous and uniform count of days.
/// One ordinal is strictly equal to 86400 seconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Time {
    pub(super) sys: TimeSys,
    pub(super) ord_int: i32,
    pub(super) ord_dec: f64,
}

impl Display for Time {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (mjd_int, mjd_dec) = self.mjd_parts();
        write!(f, "{}_{}_{}", self.sys, mjd_int, mjd_dec)
    }
}

impl Time {
    fn judge_ord(&mut self) {
        let tmp = self.ord_dec.floor() as i32;

        self.ord_int += tmp;
        self.ord_dec -= tmp as f64;

        if self.ord_dec.abs() * (DAY2SECOND as f64) < TIME_EPSILON {
            self.ord_dec = 0.0;
        }

        if (self.ord_dec - 1.0).abs() * (DAY2SECOND as f64) < TIME_EPSILON {
            self.ord_int += 1;
            self.ord_dec = 0.0;
        }
    }

    /// Construct using ordinal.
    pub fn new(sys: TimeSys, ord_int: i32, ord_dec: f64) -> Self {
        let mut t = Self { sys, ord_int, ord_dec };
        t.judge_ord();
        t
    }

    /// Construct using date and time.
    pub fn from_date_time(
        sys: TimeSys,
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: f64,
    ) -> Result<Self> {
        if hour > 23 {
            throw!("invalid hour `{}`", hour);
        }

        if minute > 59 {
            throw!("invalid minute `{}`", minute);
        }

        let ord_int = date::ymd2ord(year, month, day)?;
        let mjd = ord_int + ORD0_MJD;
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;

        match sys {
            TimeSys::UTC => {
                (leap_val, leap_tot) = get_leap_sec(mjd);

                if hour != 23 || minute != 59 {
                    leap_val = 0;
                }
            }
            TimeSys::GLONASST => {
                if hour >= 3 {
                    (leap_val, leap_tot) = get_leap_sec(mjd);
                } else {
                    (leap_val, leap_tot) = get_leap_sec(mjd - 1);
                }

                if hour != 2 || minute != 59 {
                    leap_val = 0;
                }
            }
            _ => {}
        }

        let max_sec = MINUTE2SECOND as i8 + leap_val as i8;

        if second < 0.0 || second >= max_sec as f64 {
            throw!("invalid second `{}`", second);
        }

        let ord_dec = hour as f64 * HOUR2DAY + minute as f64 * MINUTE2DAY + (second + leap_tot as f64) * SECOND2DAY;

        Ok(Self::new(sys, ord_int, ord_dec))
    }

    /// Construct using year, day of year and second of day.
    pub fn from_year_doy_sod(sys: TimeSys, year: i32, doy: u16, sod: f64) -> Result<Self> {
        let max_doy: u16 = if date::is_leap_year(year) { 366 } else { 365 };

        if !(1..=max_doy).contains(&doy) {
            throw!("invalid day of year `{}`", doy);
        }

        let ord_int = date::ymd2ord(year, 1, 1)? + doy as i32 - 1;
        let mjd = ord_int + ORD0_MJD;
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;

        match sys {
            TimeSys::UTC => (leap_val, leap_tot) = get_leap_sec(mjd),
            TimeSys::GLONASST => (leap_val, leap_tot) = get_leap_sec(mjd - 1),
            _ => {}
        }

        let max_sod = DAY2SECOND as i32 + leap_val as i32;

        if sod < 0.0 || sod >= max_sod as f64 {
            throw!("invalid second of day `{}`", sod);
        }

        Ok(Self::new(sys, ord_int, (sod + leap_tot as f64) * SECOND2DAY))
    }

    /// Construct using week number and seconds of week.
    pub fn from_week_sow(sys: TimeSys, week: i32, sow: f64) -> Result<Self> {
        if sow < 0.0 || sow >= WEEK2SECOND as f64 {
            throw!("invalid second of week `{}`", sow);
        }

        let dt = Self::new(sys, week * WEEK2DAY as i32, sow * SECOND2DAY);

        match sys {
            TimeSys::GPST => Ok(TIME_GPST0 + dt),
            TimeSys::BDT => Ok(TIME_BDT0 + dt),
            TimeSys::GST => Ok(TIME_GST0 + dt),
            TimeSys::QZSST => Ok(TIME_QZSST0 + dt),
            TimeSys::IRNSST => Ok(TIME_IRNSST0 + dt),
            _ => Ok(dt),
        }
    }

    /// Construct using MJD.
    pub fn from_mjd(sys: TimeSys, mjd: f64) -> Self {
        let mjd_int = mjd.floor() as i32;
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;

        match sys {
            TimeSys::UTC => (leap_val, leap_tot) = get_leap_sec(mjd_int),
            TimeSys::GLONASST => (leap_val, leap_tot) = get_leap_sec(mjd_int - 1),
            _ => {}
        }

        let ord_int = mjd_int - ORD0_MJD;
        let max_sod = DAY2SECOND as i32 + leap_val as i32;
        let ord_dec = ((mjd - mjd_int as f64) * max_sod as f64 + leap_tot as f64) * SECOND2DAY;
        Self::new(sys, ord_int, ord_dec)
    }

    /// Construct using MJD (2 parts: integer and decimal).
    pub fn from_mjd2(sys: TimeSys, mjd_int: i32, mjd_dec: f64) -> Self {
        let mjd_int = mjd_int + mjd_dec.floor() as i32;
        let mjd_dec = mjd_dec - mjd_dec.floor();
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;

        match sys {
            TimeSys::UTC => (leap_val, leap_tot) = get_leap_sec(mjd_int),
            TimeSys::GLONASST => (leap_val, leap_tot) = get_leap_sec(mjd_int - 1),
            _ => {}
        }

        let ord_int = mjd_int - ORD0_MJD;
        let max_sod = DAY2SECOND as i32 + leap_val as i32;
        let ord_dec = (mjd_dec * max_sod as f64 + leap_tot as f64) * SECOND2DAY;
        Self::new(sys, ord_int, ord_dec)
    }

    /// Construct using seconds.
    ///
    /// Note: The time system is set to [`TimeSys::None`],
    /// and thus the Time can only be used in an "interval" style.
    pub fn from_seconds(seconds: f64) -> Self {
        let tmp = seconds * SECOND2DAY;
        let ord_int = tmp.floor() as i32;
        Self::new(TimeSys::None, ord_int, tmp - ord_int as f64)
    }

    /// Current time.
    pub fn now(sys: TimeSys) -> Result<Self> {
        let sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| err!("failed to get current system time"))?
            .as_secs_f64();
        let t = Self::from_year_doy_sod(TimeSys::TAI, 1970, 1, 0.0)? + Self::from_seconds(sec);
        let (y, m, d, h, min, s) = t.date_time();

        Self::from_date_time(sys, y, m, d, h, min, s)
    }
}

impl FromStr for Time {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let parse_fail = || err!("failed to parse time from `{}`", s);
        let subs: Vec<&str> = s.split_ascii_whitespace().collect();

        match subs.len() {
            7 => {
                let sys = TimeSys::from_str(subs[0])?;
                let year: i32 = subs[1].parse().map_err(|_| parse_fail())?;
                let month: u8 = subs[2].parse().map_err(|_| parse_fail())?;
                let day: u8 = subs[3].parse().map_err(|_| parse_fail())?;
                let hour: u8 = subs[4].parse().map_err(|_| parse_fail())?;
                let minute: u8 = subs[5].parse().map_err(|_| parse_fail())?;
                let second: f64 = subs[6].parse().map_err(|_| parse_fail())?;
                Self::from_date_time(sys, year, month, day, hour, minute, second)
            }
            4 => {
                let sys = TimeSys::from_str(subs[0])?;
                let year: i32 = subs[1].parse().map_err(|_| parse_fail())?;
                let doy: u16 = subs[2].parse().map_err(|_| parse_fail())?;
                let sod: f64 = subs[3].parse().map_err(|_| parse_fail())?;
                Self::from_year_doy_sod(sys, year, doy, sod)
            }
            3 => {
                let sys = TimeSys::from_str(subs[0])?;
                let week: i32 = subs[1].parse().map_err(|_| parse_fail())?;
                let sow: f64 = subs[2].parse().map_err(|_| parse_fail())?;
                Self::from_week_sow(sys, week, sow)
            }
            // parse from MJD
            2 => {
                let sys = TimeSys::from_str(subs[0])?;
                let mjd: f64 = subs[1].parse().map_err(|_| parse_fail())?;
                Ok(Self::from_mjd(sys, mjd))
            }
            // parse from MJD (2 parts: integer and decimal)
            1 => {
                let parts: Vec<&str> = subs[0].split('_').collect();

                if parts.len() != 3 {
                    return Err(parse_fail());
                }

                let sys = TimeSys::from_str(parts[0])?;
                let mjd_int: i32 = parts[1].parse().map_err(|_| parse_fail())?;
                let mjd_dec: f64 = parts[2].parse().map_err(|_| parse_fail())?;
                Ok(Self::from_mjd2(sys, mjd_int, mjd_dec))
            }
            _ => Err(parse_fail()),
        }
    }
}

impl Time {
    /// Convert to another time system.
    ///
    /// The conversion is performed in place, i.e. on the Time instance itself.
    pub fn convert(&mut self, sys: TimeSys) {
        if sys == self.sys {
            return;
        }

        // `None` is an interval label; GPST/GST/QZSST/IRNSST share one timescale.
        // Mutual conversion among them (and with `None`) only retags `sys`.
        if self.sys == TimeSys::None || sys == TimeSys::None || (self.sys.is_gpst_aligned() && sys.is_gpst_aligned()) {
            self.sys = sys;
            return;
        }

        // Convert to TAI first.
        match self.sys {
            TimeSys::TT => *self += Self::from_seconds(DELTA_TAI_TT),
            TimeSys::UTC => *self += Self::from_seconds(DELTA_TAI_UTC),
            TimeSys::GPST | TimeSys::GST | TimeSys::QZSST | TimeSys::IRNSST => {
                *self += Self::from_seconds(DELTA_TAI_GPST);
            }
            TimeSys::GLONASST => *self += Self::from_seconds(DELTA_TAI_UTC - DELTA_GLOT_UTC),
            TimeSys::BDT => *self += Self::from_seconds(DELTA_TAI_BDT),
            _ => {}
        }

        self.sys = TimeSys::TAI;

        // Convert from TAI to the target time system.
        match sys {
            TimeSys::TT => *self -= Self::from_seconds(DELTA_TAI_TT),
            TimeSys::UTC => *self -= Self::from_seconds(DELTA_TAI_UTC),
            TimeSys::GPST | TimeSys::GST | TimeSys::QZSST | TimeSys::IRNSST => {
                *self -= Self::from_seconds(DELTA_TAI_GPST);
            }
            TimeSys::GLONASST => *self -= Self::from_seconds(DELTA_TAI_UTC - DELTA_GLOT_UTC),
            TimeSys::BDT => *self -= Self::from_seconds(DELTA_TAI_BDT),
            _ => {}
        }

        self.sys = sys;
    }

    pub fn converted(&self, sys: TimeSys) -> Time {
        let mut t = *self;
        t.convert(sys);
        t
    }
}

impl Time {
    pub fn sys(&self) -> TimeSys {
        self.sys
    }

    pub fn ord_parts(&self) -> (i32, f64) {
        (self.ord_int, self.ord_dec)
    }

    pub fn ord(&self) -> f64 {
        self.ord_int as f64 + self.ord_dec
    }

    /// The date and time of Time.
    pub fn date_time(&self) -> (i32, u8, u8, u8, u8, f64) {
        let mut mjd = self.ord_int + ORD0_MJD;
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;
        let mut ord_int = self.ord_int;
        let mut ord_dec = self.ord_dec;
        let mut sod: f64;
        let mut max_sod: i32;

        loop {
            match self.sys {
                TimeSys::UTC => (leap_val, leap_tot) = get_leap_sec(mjd),
                TimeSys::GLONASST => (leap_val, leap_tot) = get_leap_sec(mjd - 1),
                _ => {}
            }

            max_sod = DAY2SECOND as i32 + leap_val as i32;
            sod = ord_dec * (DAY2SECOND as f64) - leap_tot as f64;

            if sod < -TIME_EPSILON {
                mjd -= 1;
                ord_int -= 1;
                ord_dec += 1.0;
            } else if sod > max_sod as f64 - TIME_EPSILON {
                mjd += 1;
                ord_int += 1;
                ord_dec -= 1.0;
            } else {
                break;
            }
        }

        let (year, month, day) = date::ord2ymd(ord_int);
        let mut hour = 0u8;

        for i in 0..DAY2HOUR {
            leap_tot = 0;

            if self.sys == TimeSys::UTC && i == 23 {
                leap_tot = leap_val as i16;
            } else if self.sys == TimeSys::GLONASST && i == 2 {
                leap_tot = leap_val as i16;
            }

            hour = i;

            if sod - (HOUR2SECOND as f64) - (leap_tot as f64) < -TIME_EPSILON {
                break;
            }

            sod -= (HOUR2SECOND as f64) + (leap_tot as f64);
        }

        let mut minute = 0u8;

        for i in 0..HOUR2MINUTE {
            leap_tot = 0;

            if self.sys == TimeSys::UTC && hour == 23 && i == 59 {
                leap_tot = leap_val as i16;
            } else if self.sys == TimeSys::GLONASST && hour == 2 && i == 59 {
                leap_tot = leap_val as i16;
            }

            minute = i;

            if sod - (MINUTE2SECOND as f64) - (leap_tot as f64) < -TIME_EPSILON {
                break;
            }

            sod -= (MINUTE2SECOND as f64) + (leap_tot as f64);
        }

        let mut second = sod;

        if second.abs() < TIME_EPSILON {
            second = 0.0;
        }

        (year, month, day, hour, minute, second)
    }

    pub fn year_doy_sod(&self) -> (i32, u16, f64) {
        let mut mjd = self.ord_int + ORD0_MJD;
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;
        let mut ord_int = self.ord_int;
        let mut ord_dec = self.ord_dec;
        let mut sod: f64;
        let mut max_sod: i32;

        loop {
            match self.sys {
                TimeSys::UTC => (leap_val, leap_tot) = get_leap_sec(mjd),
                TimeSys::GLONASST => (leap_val, leap_tot) = get_leap_sec(mjd - 1),
                _ => {}
            }

            max_sod = DAY2SECOND as i32 + leap_val as i32;
            sod = ord_dec * (DAY2SECOND as f64) - leap_tot as f64;

            if sod < -TIME_EPSILON {
                mjd -= 1;
                ord_int -= 1;
                ord_dec += 1.0;
            } else if sod > max_sod as f64 - TIME_EPSILON {
                mjd += 1;
                ord_int += 1;
                ord_dec -= 1.0;
            } else {
                break;
            }
        }

        let year = date::ord2ymd(ord_int).0;
        let doy = (ord_int - date::ymd2ord(year, 1, 1).unwrap_or_else(|_| 0) + 1) as u16;

        if sod.abs() < TIME_EPSILON {
            sod = 0.0;
        }

        (year, doy, sod)
    }

    pub fn week_sow(&self) -> (i32, f64) {
        let dt = match self.sys {
            TimeSys::GPST => *self - TIME_GPST0,
            TimeSys::BDT => *self - TIME_BDT0,
            TimeSys::GST => *self - TIME_GST0,
            TimeSys::QZSST => *self - TIME_QZSST0,
            TimeSys::IRNSST => *self - TIME_IRNSST0,
            _ => *self,
        };

        let mut week = dt.ord_int / WEEK2DAY as i32;
        let mut sow = (dt.ord_int % WEEK2DAY as i32) as f64 * (DAY2SECOND as f64) + dt.ord_dec * (DAY2SECOND as f64);

        if sow < -TIME_EPSILON {
            sow += WEEK2SECOND as f64;
            week -= 1;
        }

        if sow.abs() < TIME_EPSILON {
            sow = 0.0;
        }

        (week, sow)
    }

    pub fn day_of_week(&self) -> u8 {
        let sow = self.week_sow().1;
        (sow * SECOND2DAY) as u8
    }

    pub fn mjd_parts(&self) -> (i32, f64) {
        let mut leap_val = 0i8;
        let mut leap_tot = 0i16;
        let mut ord_dec = self.ord_dec;
        let mut mjd_int = self.ord_int + ORD0_MJD;
        let mut sod: f64;
        let mut max_sod: i32;

        loop {
            match self.sys {
                TimeSys::UTC => (leap_val, leap_tot) = get_leap_sec(mjd_int),
                TimeSys::GLONASST => (leap_val, leap_tot) = get_leap_sec(mjd_int - 1),
                _ => {}
            }

            sod = ord_dec * (DAY2SECOND as f64) - leap_tot as f64;
            max_sod = DAY2SECOND as i32 + leap_val as i32;

            if sod < -TIME_EPSILON {
                mjd_int -= 1;
                ord_dec += 1.0;
            } else if sod > max_sod as f64 - TIME_EPSILON {
                mjd_int += 1;
                ord_dec -= 1.0;
            } else {
                break;
            }
        }

        if sod.abs() < TIME_EPSILON {
            sod = 0.0;
        }

        let mjd_dec = sod / max_sod as f64;
        (mjd_int, mjd_dec)
    }

    pub fn mjd(&self) -> f64 {
        let (i, d) = self.mjd_parts();
        i as f64 + d
    }

    pub fn to_seconds(&self) -> f64 {
        self.ord() * DAY2SECOND as f64
    }
}

impl Neg for Time {
    type Output = Time;

    fn neg(self) -> Time {
        Time::new(self.sys, -self.ord_int, -self.ord_dec)
    }
}

impl AddAssign<Time> for Time {
    fn add_assign(&mut self, rhs: Time) {
        self.ord_dec += rhs.ord_dec;
        self.ord_int += rhs.ord_int;
        self.judge_ord();
    }
}

impl SubAssign<Time> for Time {
    fn sub_assign(&mut self, rhs: Time) {
        self.ord_dec -= rhs.ord_dec;
        self.ord_int -= rhs.ord_int;
        self.judge_ord();
    }
}

impl MulAssign<f64> for Time {
    fn mul_assign(&mut self, c: f64) {
        let mut tmp = self.ord_int as f64 * c;
        self.ord_int = tmp.floor() as i32;
        tmp -= self.ord_int as f64;

        self.ord_dec *= c;
        self.ord_dec += tmp;
        self.judge_ord();
    }
}

impl DivAssign<f64> for Time {
    fn div_assign(&mut self, c: f64) {
        let c_inv = 1.0 / c;
        let mut tmp = self.ord_int as f64 * c_inv;
        self.ord_int = tmp.floor() as i32;
        tmp -= self.ord_int as f64;

        self.ord_dec *= c_inv;
        self.ord_dec += tmp;
        self.judge_ord();
    }
}

impl Add<Time> for Time {
    type Output = Time;

    fn add(mut self, other: Time) -> Time {
        self += other;
        self
    }
}

impl Sub<Time> for Time {
    type Output = Time;

    fn sub(mut self, other: Time) -> Time {
        match other.sys {
            TimeSys::None => {
                self -= other;
                self
            }
            _ => {
                self.convert(other.sys);
                self -= other;
                self.sys = TimeSys::None;
                self
            }
        }
    }
}

impl Mul<f64> for Time {
    type Output = Time;

    fn mul(mut self, rhs: f64) -> Time {
        self *= rhs;
        self
    }
}

impl Div<f64> for Time {
    type Output = Time;

    fn div(mut self, rhs: f64) -> Time {
        self /= rhs;
        self
    }
}

impl PartialEq for Time {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp(other).map(|o| o == Ordering::Equal).unwrap_or(false)
    }
}

impl Eq for Time {}

impl PartialOrd for Time {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Time {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.ord_dec.is_nan(), other.ord_dec.is_nan()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let t = other.converted(self.sys);
                let diff = (self.ord_int - t.ord_int) as f64 + (self.ord_dec - t.ord_dec);
                let eps = TIME_EPSILON * SECOND2DAY;

                if diff > eps {
                    Ordering::Greater
                } else if diff < -eps {
                    Ordering::Less
                } else {
                    Ordering::Equal
                }
            }
        }
    }
}
