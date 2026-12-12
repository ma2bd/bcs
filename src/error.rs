// Copyright (c) The Diem Core Contributors
// SPDX-License-Identifier: Apache-2.0

use serde_core::{de, ser};
use std::{fmt, io::ErrorKind as IoErrorKind};

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error returned during BCS serialization or deserialization.
///
/// The error payload is boxed so that `size_of::<Error>() == size_of::<usize>()` (8 bytes on
/// 64-bit targets), keeping `Result<T, Error>` small enough to return in registers on the hot
/// path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error(Box<ErrorKind>);

/// The specific kind of BCS serialization or deserialization error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    Eof,
    Io(String),
    ExceededMaxLen(usize),
    ExceededContainerDepthLimit(&'static str),
    ExpectedBoolean,
    ExpectedMapKey,
    ExpectedMapValue,
    NonCanonicalMap,
    ExpectedOption,
    Custom(String),
    MissingLen,
    NotSupported(&'static str),
    RemainingInput,
    Utf8,
    NonCanonicalUleb128Encoding,
    IntegerOverflowDuringUleb128Decoding,
}

impl Error {
    /// Creates a new boxed `Error` from an [`ErrorKind`].
    #[cold]
    #[inline(never)]
    pub fn new(kind: ErrorKind) -> Self {
        Self(Box::new(kind))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn eof() -> Self {
        Self(Box::new(ErrorKind::Eof))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn exceeded_max_len(len: usize) -> Self {
        Self(Box::new(ErrorKind::ExceededMaxLen(len)))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn exceeded_container_depth(name: &'static str) -> Self {
        Self(Box::new(ErrorKind::ExceededContainerDepthLimit(name)))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn expected_boolean() -> Self {
        Self(Box::new(ErrorKind::ExpectedBoolean))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn expected_map_key() -> Self {
        Self(Box::new(ErrorKind::ExpectedMapKey))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn expected_map_value() -> Self {
        Self(Box::new(ErrorKind::ExpectedMapValue))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn non_canonical_map() -> Self {
        Self(Box::new(ErrorKind::NonCanonicalMap))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn expected_option() -> Self {
        Self(Box::new(ErrorKind::ExpectedOption))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn missing_len() -> Self {
        Self(Box::new(ErrorKind::MissingLen))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn not_supported(msg: &'static str) -> Self {
        Self(Box::new(ErrorKind::NotSupported(msg)))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn remaining_input() -> Self {
        Self(Box::new(ErrorKind::RemainingInput))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn utf8() -> Self {
        Self(Box::new(ErrorKind::Utf8))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn non_canonical_uleb128() -> Self {
        Self(Box::new(ErrorKind::NonCanonicalUleb128Encoding))
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn uleb128_overflow() -> Self {
        Self(Box::new(ErrorKind::IntegerOverflowDuringUleb128Decoding))
    }

    /// Returns a reference to the underlying [`ErrorKind`].
    #[inline]
    pub fn kind(&self) -> &ErrorKind {
        &self.0
    }

    /// Consumes the error and returns the underlying [`ErrorKind`].
    #[inline]
    pub fn into_kind(self) -> ErrorKind {
        *self.0
    }
}

impl From<ErrorKind> for Error {
    #[cold]
    #[inline(never)]
    fn from(kind: ErrorKind) -> Self {
        Self::new(kind)
    }
}

impl std::error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Eof => f.write_str("unexpected end of input"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::ExceededMaxLen(len) => write!(f, "exceeded max sequence length: {len}"),
            Self::ExceededContainerDepthLimit(ty) => {
                write!(f, "exceeded max container depth while entering: {ty}")
            }
            Self::ExpectedBoolean => f.write_str("expected boolean"),
            Self::ExpectedMapKey => f.write_str("expected map key"),
            Self::ExpectedMapValue => f.write_str("expected map value"),
            Self::NonCanonicalMap => {
                f.write_str("keys of serialized maps must be unique and in increasing order")
            }
            Self::ExpectedOption => f.write_str("expected option type"),
            Self::Custom(msg) => f.write_str(msg),
            Self::MissingLen => f.write_str("sequence missing length"),
            Self::NotSupported(msg) => write!(f, "not supported: {msg}"),
            Self::RemainingInput => f.write_str("remaining input"),
            Self::Utf8 => f.write_str("malformed utf8"),
            Self::NonCanonicalUleb128Encoding => {
                f.write_str("ULEB128 encoding was not minimal in size")
            }
            Self::IntegerOverflowDuringUleb128Decoding => {
                f.write_str("ULEB128-encoded integer did not fit in the target size")
            }
        }
    }
}

impl From<std::io::Error> for Error {
    #[cold]
    #[inline(never)]
    fn from(err: std::io::Error) -> Self {
        if err.kind() == IoErrorKind::UnexpectedEof {
            Error::new(ErrorKind::Eof)
        } else {
            Error::new(ErrorKind::Io(err.to_string()))
        }
    }
}

impl ser::Error for Error {
    #[cold]
    #[inline(never)]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error::new(ErrorKind::Custom(msg.to_string()))
    }
}

impl de::Error for Error {
    #[cold]
    #[inline(never)]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error::new(ErrorKind::Custom(msg.to_string()))
    }
}
