//! Environment management for the Lisp interpreter.
//!
//! Provides lexical scoping with closures through a chain of environment frames.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

use crate::{error::LispError, Value};

/// An environment frame containing variable bindings.
///
/// Environments form a linked chain where each frame can reference
/// a parent frame for variable lookup.
#[derive(Debug, Clone)]
pub struct Env {
    /// The bindings in this frame.
    bindings: HashMap<String, Value>,
    /// The parent environment (weak reference to avoid cycles).
    parent: Option<Weak<RefCell<Env>>>,
}

impl PartialEq for Env {
    fn eq(&self, other: &Env) -> bool {
        // Compare bindings, but not parent (Weak pointers can't be compared)
        self.bindings == other.bindings
    }
}

impl Env {
    /// Create a new empty global environment.
    #[inline]
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
            parent: None,
        }
    }

    /// Create a new child environment with the given parent.
    #[inline]
    pub fn new_child(parent: &Rc<RefCell<Env>>) -> Self {
        Self {
            bindings: HashMap::new(),
            parent: Some(Rc::downgrade(parent)),
        }
    }

    /// Look up a symbol in the environment chain.
    ///
    /// Returns the value if found, or an [`LispError::UndefinedSymbol`] error.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lisp_rs::{Env, Value};
    /// use std::cell::RefCell;
    /// use std::rc::Rc;
    ///
    /// let env = Rc::new(RefCell::new(Env::new()));
    /// env.borrow_mut().define("x", Value::Number(42.0));
    /// assert!(env.borrow().lookup("x").is_ok());
    /// ```
    pub fn lookup(&self, name: &str) -> Result<Value, LispError> {
        if let Some(value) = self.bindings.get(name).cloned() {
            return Ok(value);
        }

        if let Some(parent_ref) = &self.parent {
            if let Some(parent) = parent_ref.upgrade() {
                return parent.borrow().lookup(name);
            }
        }

        Err(LispError::undefined_symbol(name))
    }

    /// Define a new binding in this environment.
    ///
    /// The binding shadows any existing binding with the same name
    /// in the current frame.
    pub fn define(&mut self, name: impl Into<String>, value: Value) {
        self.bindings.insert(name.into(), value);
    }

    /// Set an existing binding in the environment chain.
    ///
    /// Returns an error if the symbol is not found in any frame.
    pub fn set(&mut self, name: &str, value: Value) -> Result<(), LispError> {
        if self.bindings.contains_key(name) {
            self.bindings.insert(name.to_string(), value);
            return Ok(());
        } else if let Some(parent_ref) = &self.parent {
            if let Some(parent) = parent_ref.upgrade() {
                return parent.borrow_mut().set(name, value);
            }
        }
        Err(LispError::undefined_symbol(name))
    }

    /// Check if a symbol is defined in this environment.
    #[inline]
    pub fn contains(&self, name: &str) -> bool {
        self.bindings.contains_key(name)
    }
}

impl Default for Env {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}
