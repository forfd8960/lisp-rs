//! lisp-rs - A mini Lisp interpreter
//!
//! Run with no arguments for interactive REPL,
//! or provide a file path to execute a script.

use lisp_rs::repl::run_repl;

fn main() {
    run_repl();
}
