//! A lightweight, `anyhow`-like error type.
//!
//! Errors are type-erased and form a context chain for display.
//! There is no downcasting or typed matching, so use this only
//! when reporting failures is needed.

use std::error::Error as StdError;
use std::fmt::{self, Display};

#[derive(Debug)]
enum Repr {
    /// Ad-hoc message with no cause.
    Message(String),
    /// Wrapped standard error (root of a chain).
    Root(Box<dyn StdError + Send + Sync + 'static>),
    /// Context layer around another error.
    Context { context: String, source: Box<Error> },
}

/// Type-erased error with an optional context chain.
#[derive(Debug)]
pub struct Error {
    repr: Repr,
}

/// `Result` with prism's [`Error`] as the error type.
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    /// Create an error from a displayable message.
    pub fn msg<M: Display>(message: M) -> Self {
        Self {
            repr: Repr::Message(message.to_string()),
        }
    }

    fn write_top(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.repr {
            Repr::Message(msg) => write!(f, "{msg}"),
            Repr::Root(e) => write!(f, "{e}"),
            Repr::Context { context, .. } => write!(f, "{context}"),
        }
    }

    fn write_causes(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.repr {
            Repr::Message(_) => Ok(()),
            Repr::Root(err) => {
                let mut source = err.source();

                while let Some(cause) = source {
                    write!(f, "\nCaused by:\n    {cause}")?;
                    source = cause.source();
                }

                Ok(())
            }
            Repr::Context { source, .. } => {
                write!(f, "\nCaused by:\n    ")?;
                source.write_top(f)?;
                source.write_causes(f)
            }
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            self.write_top(f)?;
            self.write_causes(f)
        } else {
            self.write_top(f)
        }
    }
}

/// Wrap any standard error, preserving its source chain.
impl<E> From<E> for Error
where
    E: StdError + Send + Sync + 'static,
{
    fn from(error: E) -> Self {
        Self {
            repr: Repr::Root(Box::new(error)),
        }
    }
}

/// Attach human-readable context to a [`Result`] or [`Option`].
pub trait Context<T> {
    /// Wrap the error with a context message.
    fn context<C: Display>(self, context: C) -> Result<T>;

    /// Wrap the error with a lazily computed context message.
    fn with_context<C, F>(self, f: F) -> Result<T>
    where
        C: Display,
        F: FnOnce() -> C;
}

impl<T, E> Context<T> for std::result::Result<T, E>
where
    E: Into<Error>,
{
    fn context<C: Display>(self, context: C) -> Result<T> {
        match self {
            Ok(ok) => Ok(ok),
            Err(e) => Err(Error {
                repr: Repr::Context {
                    context: context.to_string(),
                    source: Box::new(e.into()),
                },
            }),
        }
    }

    fn with_context<C, F>(self, f: F) -> Result<T>
    where
        C: Display,
        F: FnOnce() -> C,
    {
        match self {
            Ok(ok) => Ok(ok),
            Err(e) => Err(Error {
                repr: Repr::Context {
                    context: f().to_string(),
                    source: Box::new(e.into()),
                },
            }),
        }
    }
}

impl<T> Context<T> for Option<T> {
    fn context<C: Display>(self, context: C) -> Result<T> {
        match self {
            Some(ok) => Ok(ok),
            None => Err(Error::msg(context)),
        }
    }

    fn with_context<C, F>(self, f: F) -> Result<T>
    where
        C: Display,
        F: FnOnce() -> C,
    {
        match self {
            Some(ok) => Ok(ok),
            None => Err(Error::msg(f())),
        }
    }
}

/// Construct an [`Error`] from a format string (or a single error expression).
#[macro_export]
macro_rules! err {
    ($msg:literal $(,)?) => {
        $crate::basis::error::Error::msg(format!($msg))
    };
    ($fmt:literal, $($arg:tt)*) => {
        $crate::basis::error::Error::msg(format!($fmt, $($arg)*))
    };
}

/// Return early with an [`Error`] from a format string (or a single error expression).
#[macro_export]
macro_rules! throw {
    ($msg:literal $(,)?) => {
        return Err($crate::err!($msg))
    };
    ($fmt:literal, $($arg:tt)*) => {
        return Err($crate::err!($fmt, $($arg)*))
    };
}

pub use crate::{err, throw};
