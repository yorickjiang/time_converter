use crate::basis::error::{Error, Result, throw};

/// Time system representation.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum TimeSys {
    #[default]
    None = 0, // used when Time represents a time interval rather than an epoch
    TAI,      // international atomic time
    TT,       // terrestrial time
    UTC,      // coordinate universal time
    GPST,     // GPS time
    GLONASST, // GLONASS time
    BDT,      // BDS time
    GST,      // Galileo time
    QZSST,    // QZSS time
    IRNSST,   // NavIC time
}

impl std::fmt::Display for TimeSys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl TimeSys {
    /// Convert Time system to &str.
    pub fn as_str(&self) -> &'static str {
        match *self {
            TimeSys::None => "NONE",
            TimeSys::TAI => "TAI",
            TimeSys::TT => "TT",
            TimeSys::UTC => "UTC",
            TimeSys::GPST => "GPST",
            TimeSys::GLONASST => "GLONASST",
            TimeSys::BDT => "BDT",
            TimeSys::GST => "GST",
            TimeSys::QZSST => "QZSST",
            TimeSys::IRNSST => "IRNSST",
        }
    }

    /// GPST / GST / QZSST / IRNSST share the same continuous timescale (TAI−19 s).
    pub fn is_gpst_aligned(self) -> bool {
        matches!(self, Self::GPST | Self::GST | Self::QZSST | Self::IRNSST)
    }
}

impl std::str::FromStr for TimeSys {
    type Err = Error;

    /// Parse Time system from &str.
    fn from_str(s: &str) -> Result<Self> {
        match s.to_ascii_uppercase().as_str() {
            "NONE" => Ok(TimeSys::None),
            "TAI" => Ok(TimeSys::TAI),
            "TT" => Ok(TimeSys::TT),
            "UTC" => Ok(TimeSys::UTC),
            "GPST" | "GPS" | "G" => Ok(TimeSys::GPST),
            "GLONASST" | "GLO" | "R" => Ok(TimeSys::GLONASST),
            "BDT" | "BDS" | "C" => Ok(TimeSys::BDT),
            "GST" | "GAL" | "E" => Ok(TimeSys::GST),
            "QZSST" | "QZS" | "J" => Ok(TimeSys::QZSST),
            "IRNSST" | "IRN" | "I" => Ok(TimeSys::IRNSST),
            _ => throw!("invalid time system `{}`", s),
        }
    }
}

impl TryFrom<u8> for TimeSys {
    type Error = Error;

    /// Convert u8 to Time system.
    fn try_from(value: u8) -> Result<Self> {
        match value {
            0 => Ok(TimeSys::None),
            1 => Ok(TimeSys::TAI),
            2 => Ok(TimeSys::TT),
            3 => Ok(TimeSys::UTC),
            4 => Ok(TimeSys::GPST),
            5 => Ok(TimeSys::GLONASST),
            6 => Ok(TimeSys::BDT),
            7 => Ok(TimeSys::GST),
            8 => Ok(TimeSys::QZSST),
            9 => Ok(TimeSys::IRNSST),
            _ => throw!("invalid time system `{}`", value),
        }
    }
}
