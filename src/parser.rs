//! Parser for the Lisp interpreter.
//!
//! Converts tokens into an abstract syntax tree (AST) represented by [`Value`].

use crate::{
    error::LispError,
    lexer::{Lexer, Token},
    Value,
};

use std::marker::PhantomData;

/// A Lisp parser.
///
/// Parses tokens into [`Value`] AST nodes.
#[derive(Debug)]
pub struct Parser<'a> {
    _marker: PhantomData<&'a ()>,
    tokens: Vec<Token>,
    position: usize,
}

impl<'a> Parser<'a> {
    /// Create a new parser for the given input.
    #[inline]
    pub fn new(input: &'a str) -> Result<Self, LispError> {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize()?;
        Ok(Self {
            _marker: PhantomData,
            tokens,
            position: 0,
        })
    }

    /// Get the current token.
    #[inline]
    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    /// Advance to the next token.
    #[inline]
    fn advance(&mut self) {
        self.position += 1;
    }

    /// Check if at end of tokens.
    #[inline]
    fn at_end(&self) -> bool {
        self.position >= self.tokens.len()
    }

    /// Parse an S-expression.
    ///
    /// Returns the parsed [`Value`] or an error.
    pub fn parse(&mut self) -> Result<Value, LispError> {
        self.parse_sexpr()
    }

    /// Parse an S-expression.
    fn parse_sexpr(&mut self) -> Result<Value, LispError> {
        if self.at_end() {
            return Err(LispError::parse_error("Unexpected end of input"));
        }

        // Clone the current token to avoid borrow checker issues
        let token = self.current().unwrap().clone();

        match token {
            Token::LParen => self.parse_list(),
            Token::Quote => self.parse_quote(),
            Token::Number(n) => {
                self.advance();
                Ok(Value::Number(n))
            }
            Token::Symbol(s) => {
                self.advance();
                Ok(Value::Symbol(s))
            }
            Token::String(s) => {
                self.advance();
                Ok(Value::String(s))
            }
            Token::Bool(b) => {
                self.advance();
                Ok(Value::Bool(b))
            }
            Token::RParen => Err(LispError::parse_error("Unexpected ')'")),
            Token::Eof => Err(LispError::parse_error("Unexpected end of file")),
        }
    }

    /// Parse a list.
    fn parse_list(&mut self) -> Result<Value, LispError> {
        self.advance(); // Skip '('

        let mut items = Vec::new();
        while !self.at_end() && !matches!(self.current(), Some(Token::RParen)) {
            items.push(self.parse_sexpr()?);
        }

        match self.current() {
            Some(Token::RParen) => {
                self.advance(); // Skip ')'
                Ok(Value::List(items))
            }
            Some(Token::Eof) => Err(LispError::parse_error("Unterminated list")),
            _ => Err(LispError::parse_error("Expected ')'")),
        }
    }

    /// Parse a quote expression.
    ///
    /// Transforms `'(x)` into `(quote x)`.
    fn parse_quote(&mut self) -> Result<Value, LispError> {
        self.advance(); // Skip '\''

        // Parse the quoted expression
        let quoted = self.parse_sexpr()?;

        // Transform '(x) into (quote x)
        Ok(Value::List(vec![
            Value::Symbol("quote".to_string()),
            quoted,
        ]))
    }
}

/// Parse a string into a [`Value`].
///
/// This is a convenience function that creates a parser and parses the input.
///
/// # Examples
///
/// ```
/// use lisp_rs::parse;
///
/// let value = parse("(+ 1 2)").unwrap();
/// ```
#[inline]
pub fn parse(input: &str) -> Result<Value, LispError> {
    let mut parser = Parser::new(input)?;
    parser.parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_number() {
        assert_eq!(parse("42").unwrap(), Value::Number(42.0));
    }

    #[test]
    fn test_parse_symbol() {
        assert_eq!(
            parse("foo").unwrap(),
            Value::Symbol("foo".to_string())
        );
    }

    #[test]
    fn test_parse_list() {
        let result = parse("(1 2 3)").unwrap();
        assert_eq!(
            result,
            Value::List(vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Number(3.0)
            ])
        );
    }

    #[test]
    fn test_parse_nested_list() {
        let result = parse("(a (b c) d)").unwrap();
        assert_eq!(
            result,
            Value::List(vec![
                Value::Symbol("a".to_string()),
                Value::List(vec![
                    Value::Symbol("b".to_string()),
                    Value::Symbol("c".to_string())
                ]),
                Value::Symbol("d".to_string())
            ])
        );
    }

    #[test]
    fn test_parse_empty_list() {
        assert_eq!(parse("()").unwrap(), Value::List(vec![]));
    }

    #[test]
    fn test_parse_quote() {
        let result = parse("'x").unwrap();
        assert_eq!(
            result,
            Value::List(vec![
                Value::Symbol("quote".to_string()),
                Value::Symbol("x".to_string())
            ])
        );
    }

    #[test]
    fn test_parse_nested_quote() {
        let result = parse("'(a b)").unwrap();
        assert_eq!(
            result,
            Value::List(vec![
                Value::Symbol("quote".to_string()),
                Value::List(vec![
                    Value::Symbol("a".to_string()),
                    Value::Symbol("b".to_string())
                ])
            ])
        );
    }

    #[test]
    fn test_parse_string() {
        assert_eq!(
            parse("\"hello\"").unwrap(),
            Value::String("hello".to_string())
        );
    }

    #[test]
    fn test_parse_bool() {
        assert_eq!(parse("#t").unwrap(), Value::Bool(true));
        assert_eq!(parse("#f").unwrap(), Value::Bool(false));
    }
}
