//! Variable dynamically formatted.
//!
//! By default, it provides implementations for common types like numbers and strings.
//! If a type needs special formatting, implement for that type specifically.

use std::fmt::{Binary, Debug, Display, LowerExp, LowerHex, Octal, UpperExp, UpperHex};

use super::fmt_spec::{Align, FmtSpec, Sign};
use crate::basis::date_time::{Date, Time};
use crate::basis::error::{Result, err, throw};

pub trait FmtVar {
    fn format(&self, spec_str: &str) -> Result<String>;
}

fn apply_padding(mut text: String, spec: &FmtSpec) -> String {
    let Some(width) = spec.width else {
        return text;
    };

    let len = text.chars().count();

    if len >= width {
        return text;
    }

    let pad_len = width - len;
    let align = spec.align.unwrap_or(Align::Right);

    let fill = if spec.zero_pad && spec.align.is_none() {
        '0'
    } else {
        spec.fill.unwrap_or(' ') // Default to space if no fill character is specified
    };

    let padding = fill.to_string().repeat(pad_len);

    // sign / prefix aware zero padding:
    // - `{v:04}`   => `0007`
    // - `{v:#06x}` => `0x0007`
    if fill == '0' && align == Align::Right {
        let mut idx = 0;

        if text.starts_with(['-', '+', ' ']) {
            idx += 1;
        }

        let rest = &text[idx..];

        if rest.starts_with("0x") || rest.starts_with("0X") || rest.starts_with("0b") || rest.starts_with("0o") {
            idx += 2;
        }

        if idx > 0 {
            let mut result = String::new();
            let suffix = text.split_off(idx);

            result.push_str(&text);
            result.push_str(&padding);
            result.push_str(&suffix);

            return result;
        }
    }

    match align {
        Align::Left => {
            text.push_str(&padding);
            text
        }
        Align::Right => {
            let mut result = padding;
            result.push_str(&text);
            result
        }
        Align::Center => {
            let left = pad_len / 2;
            let right = pad_len - left;

            let mut result = fill.to_string().repeat(left);
            result.push_str(&text);
            result.push_str(&fill.to_string().repeat(right));
            result
        }
    }
}

fn format_display<T: Display>(value: &T, spec: &FmtSpec) -> Result<String> {
    let mut text = match (spec.alternate, spec.precision) {
        (false, None) => format!("{value}"),
        (true, None) => format!("{value:#}"),
        (false, Some(precision)) => format!("{value:.precision$}"),
        (true, Some(precision)) => format!("{value:#.precision$}"),
    };

    match spec.sign {
        Some(Sign::Plus) if !text.starts_with(['-', '+', ' ']) => {
            text.insert(0, '+');
        }
        Some(Sign::Space) if !text.starts_with(['-', '+', ' ']) => {
            text.insert(0, ' ');
        }
        _ => {}
    }

    Ok(apply_padding(text, spec))
}

fn format_debug<T: Debug>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for Debug");
    }

    let text = match (spec.alternate, spec.precision) {
        (false, None) => format!("{value:?}"),
        (true, None) => format!("{value:#?}"),
        (false, Some(precision)) => format!("{value:.precision$?}"),
        (true, Some(precision)) => format!("{value:#.precision$?}"),
    };

    Ok(apply_padding(text, spec))
}

fn format_lower_hex<T: LowerHex>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for LowerHex");
    }

    let text = if spec.alternate {
        format!("{value:#x}")
    } else {
        format!("{value:x}")
    };

    Ok(apply_padding(text, spec))
}

fn format_upper_hex<T: UpperHex>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for UpperHex");
    }

    let text = if spec.alternate {
        format!("{value:#X}")
    } else {
        format!("{value:X}")
    };

    Ok(apply_padding(text, spec))
}

fn format_binary<T: Binary>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for Binary");
    }

    let text = if spec.alternate {
        format!("{value:#b}")
    } else {
        format!("{value:b}")
    };

    Ok(apply_padding(text, spec))
}

fn format_octal<T: Octal>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for Octal");
    }

    let text = if spec.alternate {
        format!("{value:#o}")
    } else {
        format!("{value:o}")
    };

    Ok(apply_padding(text, spec))
}

fn format_lower_exp<T: LowerExp>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for LowerExp");
    }

    let text = match (spec.alternate, spec.precision) {
        (false, None) => format!("{value:e}"),
        (true, None) => format!("{value:#e}"),
        (false, Some(precision)) => format!("{value:.precision$e}"),
        (true, Some(precision)) => format!("{value:#.precision$e}"),
    };

    Ok(apply_padding(text, spec))
}

fn format_upper_exp<T: UpperExp>(value: &T, spec: &FmtSpec) -> Result<String> {
    if spec.sign.is_some() {
        throw!("invalid format specifier: sign flag is not supported for UpperExp");
    }

    let text = match (spec.alternate, spec.precision) {
        (false, None) => format!("{value:E}"),
        (true, None) => format!("{value:#E}"),
        (false, Some(precision)) => format!("{value:.precision$E}"),
        (true, Some(precision)) => format!("{value:#.precision$E}"),
    };

    Ok(apply_padding(text, spec))
}

macro_rules! impl_fmt_var_for_integer {
    ($($ty:ty),* $(,)?) => {
        $(
            impl FmtVar for $ty {
                fn format(&self, spec_str: &str) -> Result<String> {
                    let spec = FmtSpec::parse(spec_str)?;

                    match spec.ty {
                        None => format_display(self, &spec),
                        Some('?') => format_debug(self, &spec),
                        Some('x') => format_lower_hex(self, &spec),
                        Some('X') => format_upper_hex(self, &spec),
                        Some('b') => format_binary(self, &spec),
                        Some('o') => format_octal(self, &spec),
                        Some('e') => format_lower_exp(self, &spec),
                        Some('E') => format_upper_exp(self, &spec),
                        Some(ty) => throw!("invalid format type `{}`", ty),
                    }
                }
            }
        )*
    };
}

macro_rules! impl_fmt_var_for_float {
    ($($ty:ty),* $(,)?) => {
        $(
            impl FmtVar for $ty {
                fn format(&self, spec_str: &str) -> Result<String> {
                    let spec = FmtSpec::parse(spec_str)?;

                    match spec.ty {
                        None => format_display(self, &spec),
                        Some('?') => format_debug(self, &spec),
                        Some('e') => format_lower_exp(self, &spec),
                        Some('E') => format_upper_exp(self, &spec),
                        Some(ty) => throw!("invalid format type `{}`", ty),
                    }
                }
            }
        )*
    };
}

macro_rules! impl_fmt_var_for_display_debug {
    ($($ty:ty),* $(,)?) => {
        $(
            impl FmtVar for $ty {
                fn format(&self, spec_str: &str) -> Result<String> {
                    let spec = FmtSpec::parse(spec_str)?;

                    match spec.ty {
                        None => format_display(self, &spec),
                        Some('?') => format_debug(self, &spec),
                        Some(ty) => throw!("invalid format type `{}`", ty),
                    }
                }
            }
        )*
    };
}

macro_rules! impl_fmt_var_for_string {
    ($($ty:ty),* $(,)?) => {
        $(
            impl FmtVar for $ty {
                fn format(&self, spec_str: &str) -> Result<String> {
                    let mut spec = FmtSpec::parse(spec_str)?;

                    if spec.align.is_none() {
                        spec.align = Some(Align::Left);  // Default to left alignment for string.
                    }

                    match spec.ty {
                        None => format_display(self, &spec),
                        Some('?') => format_debug(self, &spec),
                        Some(ty) => throw!("invalid format type `{}`", ty),
                    }
                }
            }
        )*
    };
}

impl_fmt_var_for_integer!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize,);

impl_fmt_var_for_float!(f32, f64);

impl_fmt_var_for_display_debug!(bool, char);

impl_fmt_var_for_string!(String, &'static str);

impl FmtVar for Date {
    fn format(&self, spec_str: &str) -> Result<String> {
        let spec = FmtSpec::parse(spec_str)?;

        match spec.ty {
            None => Err(err!(
                "invalid format specifier: `{}` is not a valid Date format",
                spec_str
            )),
            Some('?') => format_debug(self, &spec),
            Some('Y') => format_display(&(self.ymd().0 % 100), &spec),
            Some('y') => format_display(&self.ymd().0, &spec),
            Some('m') => format_display(&self.ymd().1, &spec),
            Some('d') => format_display(&self.ymd().2, &spec),
            Some('O') => format_display(&self.year_doy().1, &spec),
            Some(ty) => throw!("invalid format type `{}`", ty),
        }
    }
}

impl FmtVar for Time {
    fn format(&self, spec_str: &str) -> Result<String> {
        let spec = FmtSpec::parse(spec_str)?;

        match spec.ty {
            None => throw!("invalid format specifier: `{}` is not a valid Time format", spec_str),
            Some('?') => format_debug(self, &spec),
            Some('Y') => format_display(&(self.date_time().0 % 100), &spec),
            Some('y') => format_display(&self.date_time().0, &spec),
            Some('m') => format_display(&self.date_time().1, &spec),
            Some('d') => format_display(&self.date_time().2, &spec),
            Some('H') => format_display(&self.date_time().3, &spec),
            Some('M') => format_display(&self.date_time().4, &spec),
            Some('S') => format_display(&self.date_time().5, &spec),
            Some('O') => format_display(&self.year_doy_sod().1, &spec),
            Some('o') => format_display(&self.year_doy_sod().2, &spec),
            Some('W') => format_display(&self.week_sow().0, &spec),
            Some('w') => format_display(&self.day_of_week(), &spec),
            Some('s') => format_display(&self.week_sow().1, &spec),
            Some(ty) => throw!("invalid format type `{}`", ty),
        }
    }
}
