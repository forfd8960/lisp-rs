//! Evaluator for the Lisp interpreter.
//!
//! Implements the Eval-Apply cycle for Lisp S-expressions.

use std::cell::RefCell;
use std::rc::Rc;

use crate::env::Env;
use crate::error::LispError;
use crate::parser::parse;
use crate::value::Value;

/// Evaluate a string in the given environment.
#[inline]
pub fn eval(input: &str, env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    let value = parse(input)?;
    eval_sexpr(&value, env)
}

/// Evaluate an S-expression.
pub fn eval_sexpr(expr: &Value, env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    match expr {
        // Self-evaluating values
        Value::Number(_) | Value::Bool(_) | Value::String(_) | Value::Nil => Ok(expr.clone()),

        // Symbols: look up in environment
        Value::Symbol(name) => Ok(env.borrow().lookup(name)?.clone()),

        // Lists: function application or special form
        Value::List(items) => {
            if items.is_empty() {
                return Ok(Value::Nil);
            }

            let first = &items[0];

            // Check if it's a special form
            if let Value::Symbol(name) = first {
                match name.as_str() {
                    "quote" => eval_quote(items),
                    "if" => eval_if(items, env),
                    "define" => eval_define(items, env),
                    "lambda" => eval_lambda(items, env),
                    "set!" => eval_set_bang(items, env),
                    _ => eval_application(items, env),
                }
            } else {
                eval_application(items, env)
            }
        }

        // Functions cannot be evaluated directly
        Value::Primitive(_) => Err(LispError::runtime_error(
            "Cannot evaluate a primitive function",
        )),
        Value::Lambda(_) => Err(LispError::runtime_error(
            "Cannot evaluate a lambda directly",
        )),
    }
}

/// Evaluate a quote special form.
fn eval_quote(items: &[Value]) -> Result<Value, LispError> {
    if items.len() != 2 {
        return Err(LispError::arity_error(1, items.len() - 1));
    }
    Ok(items[1].clone())
}

/// Evaluate an if special form.
fn eval_if(items: &[Value], env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    if items.len() != 4 {
        return Err(LispError::arity_error(3, items.len() - 1));
    }

    let condition = eval_sexpr(&items[1], env)?;
    let condition_bool = match &condition {
        Value::Bool(b) => *b,
        Value::Nil => false,
        _ => true,
    };

    if condition_bool {
        eval_sexpr(&items[2], env)
    } else {
        eval_sexpr(&items[3], env)
    }
}

/// Evaluate a define special form.
fn eval_define(items: &[Value], env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    if items.len() < 3 {
        return Err(LispError::arity_error(2, items.len() - 1));
    }

    match &items[1] {
        // Simple variable definition: (define x 10)
        Value::Symbol(name) => {
            let value = eval_sexpr(&items[2], env)?;
            env.borrow_mut().define(name.clone(), value);
            Ok(Value::Nil)
        }
        // Function definition: (define (add x y) (+ x y))
        Value::List(formal_params) => {
            if formal_params.is_empty() {
                return Err(LispError::runtime_error(
                    "Function name is required in define",
                ));
            }

            let name = match &formal_params[0] {
                Value::Symbol(s) => s.clone(),
                _ => {
                    return Err(LispError::runtime_error(
                        "Function name must be a symbol",
                    ))
                }
            };

            let params: Vec<String> = formal_params[1..]
                .iter()
                .filter_map(|v| match v {
                    Value::Symbol(s) => Some(s.clone()),
                    _ => None,
                })
                .collect();

            let body = items[2].clone();
            let lambda = Value::Lambda(crate::value::Lambda {
                params,
                body: Rc::new(body),
                env: Rc::clone(env),
            });

            env.borrow_mut().define(name, lambda);
            Ok(Value::Nil)
        }
        _ => Err(LispError::runtime_error(
            "Invalid define syntax: expected symbol or (name params...)",
        )),
    }
}

/// Evaluate a lambda special form.
fn eval_lambda(items: &[Value], env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    if items.len() < 3 {
        return Err(LispError::arity_error(2, items.len() - 1));
    }

    let params = match &items[1] {
        Value::List(params) => params
            .iter()
            .filter_map(|p| match p {
                Value::Symbol(s) => Some(s.clone()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        _ => {
            return Err(LispError::runtime_error(
                "lambda requires a parameter list",
            ))
        }
    };

    let body = items[2].clone();
    Ok(Value::Lambda(crate::value::Lambda {
        params,
        body: Rc::new(body),
        env: Rc::clone(env),
    }))
}

/// Evaluate a set! special form.
fn eval_set_bang(items: &[Value], env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    if items.len() != 3 {
        return Err(LispError::arity_error(2, items.len() - 1));
    }

    let name = match &items[1] {
        Value::Symbol(s) => s.clone(),
        _ => {
            return Err(LispError::runtime_error(
                "set! requires a symbol as the first argument",
            ))
        }
    };

    let value = eval_sexpr(&items[2], env)?;
    env.borrow_mut().set(&name, value)?;
    Ok(Value::Nil)
}

/// Evaluate a function application.
fn eval_application(items: &[Value], env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    // Evaluate the function
    let func = eval_sexpr(&items[0], env)?;

    // Evaluate all arguments using iterator
    let args: Result<Vec<_>, _> = items[1..].iter().map(|item| eval_sexpr(item, env)).collect();

    apply(&func, &args?, env)
}

/// Apply a function to arguments.
pub fn apply(func: &Value, args: &[Value], _env: &Rc<RefCell<Env>>) -> Result<Value, LispError> {
    match func {
        Value::Primitive(f) => f(args),
        Value::Lambda(lambda) => {
            // Create a new environment for the function call
            let mut call_env = Env::new_child(&lambda.env);

            // Bind arguments to parameters
            if args.len() != lambda.params.len() {
                return Err(LispError::arity_error(
                    lambda.params.len(),
                    args.len(),
                ));
            }

            for (param, arg) in lambda.params.iter().zip(args.iter()) {
                call_env.define(param.clone(), arg.clone());
            }

            let call_env_rc = Rc::new(RefCell::new(call_env));

            // Evaluate the function body
            eval_sexpr(&lambda.body, &call_env_rc)
        }
        _ => Err(LispError::runtime_error(
            "Cannot apply non-function value",
        )),
    }
}

/// Register all primitive functions in the environment.
pub fn register_primitives(env: &mut Env) {
    // Arithmetic
    env.define("+", Value::Primitive(add));
    env.define("-", Value::Primitive(sub));
    env.define("*", Value::Primitive(mul));
    env.define("/", Value::Primitive(div));

    // Comparison
    env.define("=", Value::Primitive(eq));
    env.define("<", Value::Primitive(lt));
    env.define(">", Value::Primitive(gt));
    env.define("<=", Value::Primitive(le));
    env.define(">=", Value::Primitive(ge));

    // List operations
    env.define("car", Value::Primitive(car));
    env.define("cdr", Value::Primitive(cdr));
    env.define("cons", Value::Primitive(cons));
    env.define("list", Value::Primitive(list_fn));
    env.define("null?", Value::Primitive(nullp));
    env.define("list?", Value::Primitive(listp));

    // Type predicates
    env.define("number?", Value::Primitive(numberp));
    env.define("symbol?", Value::Primitive(symbolp));
    env.define("string?", Value::Primitive(stringp));
    env.define("boolean?", Value::Primitive(booleanp));
    env.define("procedure?", Value::Primitive(procedurep));
}

// Primitive functions

/// Addition: `(+ 1 2 3)` => `6`
fn add(args: &[Value]) -> Result<Value, LispError> {
    args.iter()
        .map(|v| match v {
            Value::Number(n) => Ok(*n),
            _ => Err(LispError::type_error("number", v.type_name())),
        })
        .sum::<Result<f64, _>>()
        .map(Value::Number)
}

/// Subtraction: `(- 10 3 2)` => `5`
fn sub(args: &[Value]) -> Result<Value, LispError> {
    let nums: Result<Vec<_>, _> = args
        .iter()
        .map(|v| match v {
            Value::Number(n) => Ok(*n),
            _ => Err(LispError::type_error("number", v.type_name())),
        })
        .collect();

    let nums = nums?;

    match nums.len() {
        0 => Err(LispError::arity_error(1, 0)),
        1 => Ok(Value::Number(-nums[0])),
        _ => {
            let result = nums[0] - nums[1..].iter().sum::<f64>();
            Ok(Value::Number(result))
        }
    }
}

/// Multiplication: `(* 2 3 4)` => `24`
fn mul(args: &[Value]) -> Result<Value, LispError> {
    args.iter()
        .map(|v| match v {
            Value::Number(n) => Ok(*n),
            _ => Err(LispError::type_error("number", v.type_name())),
        })
        .product::<Result<f64, _>>()
        .map(Value::Number)
}

/// Division: `(/ 10 2)` => `5`
fn div(args: &[Value]) -> Result<Value, LispError> {
    let nums: Result<Vec<_>, _> = args
        .iter()
        .map(|v| match v {
            Value::Number(n) => Ok(*n),
            _ => Err(LispError::type_error("number", v.type_name())),
        })
        .collect();

    let nums = nums?;

    match nums.len() {
        0 => Err(LispError::arity_error(1, 0)),
        1 => {
            if nums[0] == 0.0 {
                return Err(LispError::DivisionByZero);
            }
            Ok(Value::Number(1.0 / nums[0]))
        }
        _ => {
            let mut result = nums[0];
            for n in &nums[1..] {
                if *n == 0.0 {
                    return Err(LispError::DivisionByZero);
                }
                result /= *n;
            }
            Ok(Value::Number(result))
        }
    }
}

/// Equality comparison: `(= 5 5)` => `#t`
fn eq(args: &[Value]) -> Result<Value, LispError> {
    if args.len() < 2 {
        return Err(LispError::arity_error(2, args.len()));
    }
    let first = &args[0];
    let all_equal = args[1..].iter().all(|arg| first == arg);
    Ok(Value::Bool(all_equal))
}

/// Comparison helper for `<`, `>`, `<=`, `>=`.
fn compare<F>(args: &[Value], mut f: F) -> Result<Value, LispError>
where
    F: FnMut(f64, f64) -> bool,
{
    if args.len() < 2 {
        return Err(LispError::arity_error(2, args.len()));
    }
    let nums: Result<Vec<_>, _> = args
        .iter()
        .map(|v| match v {
            Value::Number(n) => Ok(*n),
            _ => Err(LispError::type_error("number", v.type_name())),
        })
        .collect();

    let nums = nums?;
    let all_pass = nums.windows(2).all(|w| f(w[0], w[1]));
    Ok(Value::Bool(all_pass))
}

/// Less than: `(< 3 5)` => `#t`
#[inline]
fn lt(args: &[Value]) -> Result<Value, LispError> {
    compare(args, |a, b| a < b)
}

/// Greater than: `(> 5 3)` => `#t`
#[inline]
fn gt(args: &[Value]) -> Result<Value, LispError> {
    compare(args, |a, b| a > b)
}

/// Less than or equal: `(<= 3 5)` => `#t`
#[inline]
fn le(args: &[Value]) -> Result<Value, LispError> {
    compare(args, |a, b| a <= b)
}

/// Greater than or equal: `(>= 5 3)` => `#t`
#[inline]
fn ge(args: &[Value]) -> Result<Value, LispError> {
    compare(args, |a, b| a >= b)
}

/// Get first element: `(car '(1 2 3))` => `1`
fn car(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    match &args[0] {
        Value::List(items) => items.first().cloned().ok_or_else(|| {
            LispError::runtime_error("car on empty list")
        }),
        _ => Err(LispError::type_error("list", args[0].type_name())),
    }
}

/// Get rest of list: `(cdr '(1 2 3))` => `(2 3)`
fn cdr(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    match &args[0] {
        Value::List(items) => {
            if items.is_empty() {
                return Err(LispError::runtime_error("cdr on empty list"));
            }
            Ok(Value::List(items[1..].to_vec()))
        }
        _ => Err(LispError::type_error("list", args[0].type_name())),
    }
}

/// Construct list cell: `(cons 1 '(2 3))` => `(1 2 3)`
fn cons(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 2 {
        return Err(LispError::arity_error(2, args.len()));
    }
    match &args[1] {
        Value::List(items) => {
            let mut new_list = vec![args[0].clone()];
            new_list.extend(items.iter().cloned());
            Ok(Value::List(new_list))
        }
        _ => Err(LispError::type_error("list", args[1].type_name())),
    }
}

/// Create list: `(list 1 2 3)` => `(1 2 3)`
fn list_fn(args: &[Value]) -> Result<Value, LispError> {
    Ok(Value::List(args.to_vec()))
}

/// Check if nil: `(null? '())` => `#t`
fn nullp(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(args[0].is_nil()))
}

/// Check if list: `(list? '(1 2))` => `#t`
fn listp(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(args[0].is_list()))
}

/// Check if number: `(number? 42)` => `#t`
fn numberp(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Number(_))))
}

/// Check if symbol: `(symbol? 'x)` => `#t`
fn symbolp(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Symbol(_))))
}

/// Check if string: `(string? "hello")` => `#t`
fn stringp(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::String(_))))
}

/// Check if boolean: `(boolean? #t)` => `#t`
fn booleanp(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(matches!(args[0], Value::Bool(_))))
}

/// Check if procedure: `(procedure? +)` => `#t`
fn procedurep(args: &[Value]) -> Result<Value, LispError> {
    if args.len() != 1 {
        return Err(LispError::arity_error(1, args.len()));
    }
    Ok(Value::Bool(
        matches!(args[0], Value::Primitive(_) | Value::Lambda(_)),
    ))
}
