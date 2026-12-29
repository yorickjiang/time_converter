//! Parse GUI time fields and format converted results.

use crate::basis::date_time::{Date, TIME_EPSILON, Time, TimeSys};
use crate::basis::error::{Result, err, throw};
use crate::fmt::DynamicFormatter;

/// Input / output forms on each tab.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TimeForm {
    DateTime,
    YearDoySod,
    WeekSow,
    Mjd,
    RjdSod,
}

impl TimeForm {
    pub fn label(self) -> &'static str {
        match self {
            Self::DateTime => "年/月/日 时:分:秒",
            Self::YearDoySod => "年 年积日 天内秒",
            Self::WeekSow => "周 周内秒",
            Self::Mjd => "简化儒略日 (MJD)",
            Self::RjdSod => "约化儒略日 (RJD)",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::DateTime => "年/月/日    时:分:秒",
            Self::YearDoySod => "年    年积日    天内秒",
            Self::WeekSow => "周    周内秒",
            Self::Mjd => "MJD",
            Self::RjdSod => "日    天内秒",
        }
    }
}

/// Forms available for a time system.
pub fn forms_for(sys: TimeSys) -> &'static [TimeForm] {
    match sys {
        TimeSys::GPST | TimeSys::BDT | TimeSys::GST => &[
            TimeForm::DateTime,
            TimeForm::YearDoySod,
            TimeForm::WeekSow,
            TimeForm::Mjd,
            TimeForm::RjdSod,
        ],
        _ => &[
            TimeForm::DateTime,
            TimeForm::YearDoySod,
            TimeForm::Mjd,
            TimeForm::RjdSod,
        ],
    }
}

/// Parse one GUI field into a [`Time`].
pub fn parse_field(sys: TimeSys, form: TimeForm, text: &str) -> Result<Time> {
    let parts: Vec<&str> = text.split_whitespace().collect();

    match form {
        TimeForm::DateTime => {
            if parts.len() != 2 {
                throw!("invalid date/time `{}`", text);
            }

            let date: Vec<&str> = parts[0].split('/').collect();
            let time: Vec<&str> = parts[1].split(':').collect();

            if date.len() != 3 || time.len() != 3 {
                throw!("invalid date/time `{}`", text);
            }

            Time::from_date_time(
                sys,
                parse_num(date[0])?,
                parse_num(date[1])?,
                parse_num(date[2])?,
                parse_num(time[0])?,
                parse_num(time[1])?,
                parse_num(time[2])?,
            )
        }
        TimeForm::YearDoySod => {
            if parts.len() != 3 {
                throw!("invalid year/doy/sod `{}`", text);
            }

            Time::from_year_doy_sod(sys, parse_num(parts[0])?, parse_num(parts[1])?, parse_num(parts[2])?)
        }
        TimeForm::WeekSow => {
            if parts.len() != 2 {
                throw!("invalid week/sow `{}`", text);
            }

            Time::from_week_sow(sys, parse_num(parts[0])?, parse_num(parts[1])?)
        }
        TimeForm::Mjd => {
            if parts.len() != 1 {
                throw!("invalid MJD `{}`", text);
            }

            Ok(Time::from_mjd(sys, parse_num(parts[0])?))
        }
        TimeForm::RjdSod => {
            if parts.len() != 2 {
                throw!("invalid RJD `{}`", text);
            }

            let rjd: f64 = parse_num(parts[0])?;
            let sod: f64 = parse_num(parts[1])?;
            let rjd_int = rjd.floor() as i32;
            let frac = rjd - f64::from(rjd_int);

            if (frac - 0.5).abs() > TIME_EPSILON {
                throw!("invalid RJD `{}`", text);
            }

            let date = Date::from_ymd(2000, 1, 2)? + rjd_int;
            let (year, doy) = date.year_doy();
            Time::from_year_doy_sod(sys, year, doy, sod)
        }
    }
}

/// Format a converted time for one GUI field.
pub fn format_field(time: Time, form: TimeForm) -> Result<String> {
    let mut formatter = DynamicFormatter::default();
    formatter.insert_variable("t", Box::new(time));

    match form {
        TimeForm::DateTime => formatter.format("{t:.0y}/{t:m}/{t:d}    {t:H}:{t:M}:{t:08.5S}"),
        TimeForm::YearDoySod => formatter.format("{t:.0y}    {t:.0O}    {t:.5o}"),
        TimeForm::WeekSow => formatter.format("{t:.0W}    {t:.5s}"),
        TimeForm::Mjd => {
            formatter.insert_variable("mjd", Box::new(time.mjd()));
            formatter.format("{mjd:.5}")
        }
        TimeForm::RjdSod => {
            let (year, doy, sod) = time.year_doy_sod();
            let date = Date::from_year_doy(year, doy)?;
            let rjd = (date - Date::from_ymd(2000, 1, 1)?) as f64 - 0.5;
            formatter.insert_variable("rjd", Box::new(rjd));
            formatter.insert_variable("sod", Box::new(sod));
            formatter.format("{rjd:.1}    {sod:.5}")
        }
    }
}

fn parse_num<T: std::str::FromStr>(text: &str) -> Result<T> {
    text.parse().map_err(|_| err!("cannot parse `{}`", text))
}
