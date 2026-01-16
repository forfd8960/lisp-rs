//! Interactive REPL for the Lisp interpreter.
//!
//! Provides an interactive Read-Eval-Print Loop with history support.

use std::cell::RefCell;
use std::rc::Rc;

use rustyline::{config::Config, history::FileHistory, Editor};

use crate::env::Env;
use crate::error::LispError;
use crate::eval::{eval, register_primitives};

/// Run the interactive REPL.
pub fn run_repl() {
    let mut base_env = Env::new();
    register_primitives(&mut base_env);
    let env = Rc::new(RefCell::new(base_env));

    let config = Config::builder()
        .history_ignore_space(true)
        .completion_type(rustyline::CompletionType::List)
        .build();

    let mut rl: Editor<(), FileHistory> = Editor::with_config(config).expect("Failed to create REPL");

    if let Some(home) = home::home_dir() {
        let history_path = home.join(".lisp_rs_history");
        let _ = rl.load_history(&history_path);
    }

    println!("lisp-rs - A mini Lisp interpreter");
    println!("Type (exit) or Ctrl+D to quit.\n");

    loop {
        match rl.readline("> ") {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(trimmed);

                if let Some(home) = home::home_dir() {
                    let history_path = home.join(".lisp_rs_history");
                    let _ = rl.save_history(&history_path);
                }

                if trimmed == "(exit)" || trimmed == "(quit)" {
                    println!("Goodbye!");
                    break;
                }

                match eval(trimmed, &env) {
                    Ok(value) => {
                        if !value.is_nil() {
                            println!("{}", value);
                        }
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("\nGoodbye!");
                break;
            }
            Err(e) => {
                eprintln!("Readline error: {}", e);
                break;
            }
        }
    }
}

/// Evaluate a string and return the result as a string.
#[inline]
pub fn eval_str(input: &str, env: &Rc<RefCell<Env>>) -> Result<String, LispError> {
    eval(input, env).map(|v| v.to_string())
}
