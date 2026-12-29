use crate::basis::error::{Result, err, throw};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Right,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    Plus,
    Minus,
    Space,
}

/// Format specifier for dynamic formatting.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct FmtSpec {
    pub fill: Option<char>,
    pub align: Option<Align>,
    pub sign: Option<Sign>,
    pub alternate: bool,
    pub zero_pad: bool,
    pub width: Option<usize>,
    pub precision: Option<usize>,
    pub ty: Option<char>,
}

impl Default for FmtSpec {
    fn default() -> Self {
        Self {
            fill: None,
            align: None,
            sign: None,
            alternate: false,
            zero_pad: false,
            width: None,
            precision: None,
            ty: None,
        }
    }
}

impl FmtSpec {
    fn parse_align(c: char) -> Option<Align> {
        match c {
            '<' => Some(Align::Left),
            '>' => Some(Align::Right),
            '^' => Some(Align::Center),
            _ => None,
        }
    }

    /// Parse format specifier.
    ///
    /// [fill][align][sign][#][0][width][.precision][type]
    pub fn parse(spec_str: &str) -> Result<Self> {
        let mut spec = Self::default();

        if spec_str.is_empty() {
            return Ok(spec);
        }

        let chars: Vec<char> = spec_str.chars().collect();
        let mut idx = 0;

        // [[fill]align]
        if idx + 1 < chars.len()
            && let Some(align) = Self::parse_align(chars[idx + 1])
        {
            spec.fill = Some(chars[idx]);
            spec.align = Some(align);
            idx += 2;
        }

        // [align]
        if idx < chars.len()
            && let Some(align) = Self::parse_align(chars[idx])
        {
            spec.align = Some(align);
            idx += 1;
        }

        // [sign]
        if idx < chars.len() {
            spec.sign = match chars[idx] {
                '+' => {
                    idx += 1;
                    Some(Sign::Plus)
                }
                '-' => {
                    idx += 1;
                    Some(Sign::Minus)
                }
                ' ' => {
                    idx += 1;
                    Some(Sign::Space)
                }
                _ => None,
            };
        }

        // [#] alternate
        if idx < chars.len() && chars[idx] == '#' {
            spec.alternate = true;
            idx += 1;
        }

        // [0] padding zero
        if idx < chars.len() && chars[idx] == '0' {
            spec.zero_pad = true;
            idx += 1;
        }

        // [width]
        let width_start = idx;

        while idx < chars.len() && chars[idx].is_ascii_digit() {
            idx += 1;
        }

        if width_start != idx {
            let width_str: String = chars[width_start..idx].iter().collect();
            spec.width = Some(
                width_str
                    .parse()
                    .map_err(|_| err!("invalid format specifier `{}`", spec_str))?,
            );
        }

        // [precision]
        if idx < chars.len() && chars[idx] == '.' {
            idx += 1;
            let precision_start = idx;

            while idx < chars.len() && chars[idx].is_ascii_digit() {
                idx += 1;
            }

            if precision_start == idx {
                throw!("invalid format specifier `{}`", spec_str);
            }

            let precision_str: String = chars[precision_start..idx].iter().collect();
            spec.precision = Some(
                precision_str
                    .parse()
                    .map_err(|_| err!("invalid format specifier `{}`", spec_str))?,
            );
        }

        // [type]
        if idx < chars.len() {
            spec.ty = Some(chars[idx]);
            idx += 1;
        }

        if idx != chars.len() {
            throw!("invalid format type `{}`", chars[idx]);
        }

        Ok(spec)
    }
}
