//! # lisp-rs
//!
//! A mini Lisp interpreter written in Rust.
//!
//! ## Overview
//!
//! This crate implements a simple Lisp interpreter with the following features:
//! - S-expression parsing and evaluation
//! - Basic data types: numbers, booleans, strings, symbols, lists
//! - Lexical scoping with closures
//! - Special forms: quote, if, define, lambda, set!
//! - Interactive REPL
//!
//! ## Example
//!
//! ```rust
//! use lisp_rs::{eval, register_primitives, Env};
//! use std::cell::RefCell;
//! use std::rc::Rc;
//!
//! let mut base_env = Env::default();
//! register_primitives(&mut base_env);
//! let env = Rc::new(RefCell::new(base_env));
//!
//! let result = eval("(+ 1 2 3)", &env);
//! assert_eq!(result.unwrap().to_string(), "6");
//! ```

pub mod error;
pub mod eval;
pub mod env;
pub mod lexer;
pub mod parser;
pub mod repl;
pub mod value;

pub use env::Env;
pub use eval::{eval, register_primitives};
pub use parser::parse;
pub use value::Value;
