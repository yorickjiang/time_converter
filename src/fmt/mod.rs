#![allow(dead_code)]

use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;

use crate::basis::error::{Result, err, throw};

mod fmt_spec;
mod fmt_var;

pub use fmt_var::FmtVar;

/// Dynamic formatting based on a format string and a variable map.
///
/// Placeholder: `{name:[fill][align][sign][#][0][width][.precision][type]}`
///
/// `{{` and `}}` are used to escape curly braces.
///
/// Example:
/// - `{name}`
/// - `{name:02}`
/// - `{name:>8}`
/// - `{name:<8}`
/// - `{name:^8}`
/// - `{name:.3}`
pub fn dynamic_format<K>(template: &str, vars: &HashMap<K, Box<dyn FmtVar>>) -> Result<String>
where
    K: Eq + Hash + Borrow<str>,
{
    let mut output = String::new();
    let mut chars = template.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '{' => {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    output.push('{');
                    continue;
                }

                let (name, spec) = parse_placeholder(&mut chars)?;
                let value = vars
                    .get(name.as_str())
                    .ok_or_else(|| err!("missing format variable `{}`", name))?;

                let formatted = value.format(&spec)?;
                output.push_str(&formatted);
            }
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                    output.push('}');
                } else {
                    throw!("unmatched `}}` in format string");
                }
            }
            _ => output.push(c),
        }
    }

    Ok(output)
}

/// A formatter that supports dynamic formatting using a set of named variables.
#[derive(Default)]
pub struct DynamicFormatter {
    vars: HashMap<String, Box<dyn FmtVar>>,
}

impl DynamicFormatter {
    pub fn insert_variable<K>(&mut self, name: K, value: Box<dyn FmtVar>)
    where
        K: Into<String>,
    {
        self.vars.insert(name.into(), value);
    }

    pub fn remove_variable(&mut self, name: &str) {
        self.vars.remove(name);
    }

    pub fn clear(&mut self) {
        self.vars.clear();
    }

    pub fn format(&self, template: &str) -> Result<String> {
        dynamic_format(template, &self.vars)
    }
}

fn parse_placeholder<I>(chars: &mut std::iter::Peekable<I>) -> Result<(String, String)>
where
    I: Iterator<Item = char>,
{
    let mut name = String::new();
    let mut spec = String::new();
    let mut parsing_spec = false;

    loop {
        let Some(c) = chars.next() else {
            throw!("unmatched `{{` in format string");
        };

        match c {
            '}' => break,
            ':' if !parsing_spec => {
                parsing_spec = true;
            }
            '{' => {
                throw!("invalid format specifier `nested {{` is not allowed`");
            }
            _ if parsing_spec => spec.push(c),
            _ => name.push(c),
        }
    }

    if name.is_empty() {
        throw!("empty variable name in format string");
    }

    Ok((name, spec))
}
