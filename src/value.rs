//! Value types for the Lisp interpreter.
//!
//! Defines the core [`Value`] enum representing all Lisp values and the
//! [`Lambda`] struct for user-defined functions with closures.

use std::{cell::RefCell, fmt, rc::Rc};

use crate::env::Env;

/// A primitive function pointer type.
///
/// Primitive functions are Rust functions that implement Lisp operations.
pub type PrimitiveFn = fn(&[Value]) -> Result<Value, crate::error::LispError>;

/// A callable function (user-defined or primitive).
///
/// Lambdas capture their definition environment, enabling closures.
#[derive(Debug, Clone)]
pub struct Lambda {
    /// The parameter names.
    pub params: Vec<String>,
    /// The function body.
    pub body: Rc<Value>,
    /// The captured environment (for closures).
    pub env: Rc<RefCell<Env>>,
}

impl Lambda {
    /// Check if two lambdas have the same structure (excluding environment).
    fn eq_structure(&self, other: &Lambda) -> bool {
        self.params == other.params && *self.body == *other.body
    }
}

/// Possible values in the Lisp interpreter.
///
/// Variants that can be `Copy` implement the trait for efficiency.
#[derive(Debug, Clone)]
pub enum Value {
    /// A numeric value (f64).
    Number(f64),
    /// A symbol (identifier).
    Symbol(String),
    /// A boolean value.
    Bool(bool),
    /// A string literal.
    String(String),
    /// A list of values.
    List(Vec<Value>),
    /// A primitive function.
    Primitive(PrimitiveFn),
    /// A user-defined function (closure).
    Lambda(Lambda),
    /// The empty list / nil.
    Nil,
}

impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Symbol(a), Value::Symbol(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Lambda(a), Value::Lambda(b)) => a.eq_structure(b),
            (Value::Nil, Value::Nil) => true,
            _ => false,
        }
    }
}

impl Eq for Value {}

impl Value {
    /// Check if the value is self-evaluating (doesn't need evaluation).
    #[inline]
    pub fn is_self_evaluating(&self) -> bool {
        matches!(
            self,
            Value::Number(_) | Value::Bool(_) | Value::String(_) | Value::Nil
        )
    }

    /// Check if the value is a list.
    #[inline]
    pub fn is_list(&self) -> bool {
        matches!(self, Value::List(_))
    }

    /// Check if the value is nil (empty list).
    #[inline]
    pub fn is_nil(&self) -> bool {
        matches!(self, Value::Nil)
    }

    /// Get the type name as a string.
    #[inline]
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "number",
            Value::Symbol(_) => "symbol",
            Value::Bool(_) => "boolean",
            Value::String(_) => "string",
            Value::List(_) => "list",
            Value::Primitive(_) => "primitive",
            Value::Lambda(_) => "lambda",
            Value::Nil => "nil",
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::Symbol(s) => write!(f, "{}", s),
            Value::Bool(true) => write!(f, "#t"),
            Value::Bool(false) => write!(f, "#f"),
            Value::String(s) => write!(f, "{}", s),
            Value::List(items) => {
                if items.is_empty() {
                    write!(f, "()")
                } else {
                    write!(f, "({})", Self::format_list(items))
                }
            }
            Value::Primitive(_) => write!(f, "#<primitive>"),
            Value::Lambda(_) => write!(f, "#<lambda>"),
            Value::Nil => write!(f, "()"),
        }
    }
}

impl Value {
    /// Format a list of values for display.
    fn format_list(items: &[Value]) -> String {
        items.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ")
    }
}
