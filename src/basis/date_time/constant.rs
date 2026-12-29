use super::{Time, TimeSys};

pub const DAY2HOUR: u8 = 24;
pub const DAY2MINUTE: u16 = DAY2HOUR as u16 * HOUR2MINUTE as u16;
pub const DAY2SECOND: u32 = DAY2HOUR as u32 * HOUR2MINUTE as u32 * MINUTE2SECOND as u32;
pub const HOUR2DAY: f64 = 1.0 / DAY2HOUR as f64;
pub const HOUR2MINUTE: u8 = 60;
pub const HOUR2SECOND: u16 = HOUR2MINUTE as u16 * MINUTE2SECOND as u16;
pub const MINUTE2DAY: f64 = 1.0 / DAY2MINUTE as f64;
pub const MINUTE2HOUR: f64 = 1.0 / HOUR2MINUTE as f64;
pub const MINUTE2SECOND: u8 = 60;
pub const SECOND2DAY: f64 = 1.0 / DAY2SECOND as f64;
pub const SECOND2HOUR: f64 = 1.0 / HOUR2SECOND as f64;
pub const SECOND2MINUTE: f64 = 1.0 / MINUTE2SECOND as f64;
pub const WEEK2DAY: u8 = 7;
pub const WEEK2SECOND: u32 = WEEK2DAY as u32 * DAY2SECOND;
pub const DAY2WEEK: f64 = 1.0 / WEEK2DAY as f64;
pub const SECOND2WEEK: f64 = 1.0 / WEEK2SECOND as f64;

/// Julian century to days.
pub const JC2DAY: f64 = 36525.0;
/// Days to Julian century.
pub const DAY2JC: f64 = 1.0 / JC2DAY;
/// Julian year to days.
pub const JY2DAY: f64 = 365.25;
/// Days to Julian year.
pub const DAY2JY: f64 = 1.0 / JY2DAY;

/// Julian Date of MJD 0.
pub const JD_MJD0: f64 = 2400000.5;
// MJD of `J2000.0`.
pub const MJD_J2000: f64 = 51544.5;
// JD of `J2000.0`.
pub const JD_J2000: f64 = JD_MJD0 + MJD_J2000;

/// Time offset between TAI and TT `[s]`.
pub const DELTA_TAI_TT: f64 = -32.184;
/// Time offset between TAI and GPST/GST/QZSST/IRNSST `[s]`.
pub const DELTA_TAI_GPST: f64 = 19.0;
/// Time offset between TAI and BDT `[s]`.
pub const DELTA_TAI_BDT: f64 = 33.0;
/// Time offset between TAI and UTC `[s]`.
pub const DELTA_TAI_UTC: f64 = 10.0;
/// Time offset between GLOT and UTC `[s]`.
pub const DELTA_GLOT_UTC: f64 = 3.0 * HOUR2SECOND as f64;

/// margin to consider two times identical [s].
pub const TIME_EPSILON: f64 = 1e-6;

/// UTC leap-second table: `(increment, cumulative total, mjd)`.
pub const UTC_LEAP_SEC: &[(i8, i16, i32)] = &[
    (1, 27, 57754), // 2017-01-01
    (1, 26, 57204), // 2015-07-01
    (1, 25, 56109), // 2012-07-01
    (1, 24, 54832), // 2009-01-01
    (1, 23, 53736), // 2006-01-01
    (1, 22, 51179), // 1999-01-01
    (1, 21, 50630), // 1997-07-01
    (1, 20, 50083), // 1996-01-01
    (1, 19, 49534), // 1994-07-01
    (1, 18, 49169), // 1993-07-01
    (1, 17, 48804), // 1992-07-01
    (1, 16, 48257), // 1991-01-01
    (1, 15, 47892), // 1990-01-01
    (1, 14, 47161), // 1988-01-01
    (1, 13, 46247), // 1985-07-01
    (1, 12, 45516), // 1983-07-01
    (1, 11, 45151), // 1982-07-01
    (1, 10, 44786), // 1981-07-01
    (1, 9, 44239),  // 1980-01-01
    (1, 8, 43874),  // 1979-01-01
    (1, 7, 43509),  // 1978-01-01
    (1, 6, 43144),  // 1977-01-01
    (1, 5, 42778),  // 1976-01-01
    (1, 4, 42413),  // 1975-01-01
    (1, 3, 42048),  // 1974-01-01
    (1, 2, 41683),  // 1973-01-01
    (1, 1, 41499),  // 1972-07-01
];

/// mjd of ordinal 0
pub(super) const ORD0_MJD: i32 = 0;
pub(super) const ORD0_YEAR: i32 = 1858;
pub(super) const ORD0_MONTH: u8 = 11;
pub(super) const ORD0_DAY: u8 = 17;

/// 1980-01-06 00:00:00
pub(super) const TIME_GPST0: Time = Time {
    sys: TimeSys::GPST,
    ord_int: 44244 - ORD0_MJD,
    ord_dec: 0.0,
};

/// 2006-01-01 00:00:00
pub(super) const TIME_BDT0: Time = Time {
    sys: TimeSys::BDT,
    ord_int: 53736 - ORD0_MJD,
    ord_dec: 0.0,
};

/// 1999-08-22 00:00:00
pub(super) const TIME_GST0: Time = Time {
    sys: TimeSys::GST,
    ord_int: 51412 - ORD0_MJD,
    ord_dec: 0.0,
};

/// 1980-01-06 00:00:00
pub(super) const TIME_QZSST0: Time = Time {
    sys: TimeSys::QZSST,
    ord_int: 44244 - ORD0_MJD,
    ord_dec: 0.0,
};

/// 1999-08-22 00:00:00
pub(super) const TIME_IRNSST0: Time = Time {
    sys: TimeSys::IRNSST,
    ord_int: 51412 - ORD0_MJD,
    ord_dec: 0.0,
};
