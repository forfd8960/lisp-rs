//! Error types for the Lisp interpreter.
//!
//! Defines the [`LispError`] enum for all interpreter errors.

use thiserror::Error;

/// Result type for Lisp operations.
pub type Result<T> = std::result::Result<T, LispError>;

/// All possible errors in the Lisp interpreter.
#[derive(Debug, Error)]
pub enum LispError {
    /// An error occurred during parsing.
    #[error("Parse error: {message}")]
    ParseError {
        /// The error message.
        message: String,
        /// Optional source location (line number).
        line: Option<usize>,
        /// Optional source location (column number).
        column: Option<usize>,
    },

    /// An error occurred during evaluation.
    #[error("Runtime error: {message}")]
    RuntimeError {
        /// The error message.
        message: String,
        /// Optional source location for debugging.
        location: Option<String>,
    },

    /// An undefined symbol was referenced.
    #[error("Undefined symbol: {name}")]
    UndefinedSymbol {
        /// The name of the undefined symbol.
        name: String,
    },

    /// Type mismatch error.
    #[error("Type error: expected {expected}, found {found}")]
    TypeError {
        /// Expected type description.
        expected: String,
        /// Found type description.
        found: String,
    },

    /// Wrong number of arguments.
    #[error("Arity error: expected {expected}, found {found}")]
    ArityError {
        /// Expected argument count.
        expected: usize,
        /// Actual argument count.
        found: usize,
    },

    /// Division by zero.
    #[error("Division by zero")]
    DivisionByZero,
}

impl LispError {
    /// Create a parse error.
    #[inline]
    pub fn parse_error(message: impl Into<String>) -> Self {
        Self::ParseError {
            message: message.into(),
            line: None,
            column: None,
        }
    }

    /// Create a parse error with location.
    #[inline]
    pub fn parse_error_at(message: impl Into<String>, line: usize, column: usize) -> Self {
        Self::ParseError {
            message: message.into(),
            line: Some(line),
            column: Some(column),
        }
    }

    /// Create a runtime error.
    #[inline]
    pub fn runtime_error(message: impl Into<String>) -> Self {
        Self::RuntimeError {
            message: message.into(),
            location: None,
        }
    }

    /// Create an undefined symbol error.
    #[inline]
    pub fn undefined_symbol(name: impl Into<String>) -> Self {
        Self::UndefinedSymbol {
            name: name.into(),
        }
    }

    /// Create a type error.
    #[inline]
    pub fn type_error(expected: impl Into<String>, found: impl Into<String>) -> Self {
        Self::TypeError {
            expected: expected.into(),
            found: found.into(),
        }
    }

    /// Create an arity error.
    #[inline]
    pub fn arity_error(expected: usize, found: usize) -> Self {
        Self::ArityError { expected, found }
    }
}
