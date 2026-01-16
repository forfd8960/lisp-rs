//! Lexer for the Lisp interpreter.
//!
//! Converts input strings into tokens for the parser.

use std::fmt;

use crate::error::LispError;

/// Token types produced by the lexer.
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    /// Left parenthesis: `(`
    LParen,
    /// Right parenthesis: `)`
    RParen,
    /// A number literal.
    Number(f64),
    /// A symbol/identifier.
    Symbol(String),
    /// A string literal.
    String(String),
    /// Quote character: `'`
    Quote,
    /// Boolean literal: `#t` or `#f`
    Bool(bool),
    /// End of file.
    Eof,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::Number(n) => write!(f, "{}", n),
            Token::Symbol(s) => write!(f, "{}", s),
            Token::String(s) => write!(f, "\"{}\"", s),
            Token::Quote => write!(f, "'"),
            Token::Bool(true) => write!(f, "#t"),
            Token::Bool(false) => write!(f, "#f"),
            Token::Eof => write!(f, "<eof>"),
        }
    }
}

/// The lexer state.
#[derive(Debug)]
pub struct Lexer<'a> {
    input: &'a str,
    position: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    /// Create a new lexer for the given input.
    #[inline]
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            position: 0,
            line: 1,
            column: 1,
        }
    }

    /// Check if at end of input.
    #[inline]
    fn at_end(&self) -> bool {
        self.position >= self.input.len()
    }

    /// Get the current character.
    #[inline]
    fn current_char(&self) -> Option<char> {
        self.input[self.position..].chars().next()
    }

    /// Advance the lexer position.
    fn advance(&mut self) {
        if let Some(c) = self.current_char() {
            if c == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            self.position += c.len_utf8();
        }
    }

    /// Skip whitespace and comments.
    fn skip_whitespace(&mut self) {
        while !self.at_end() {
            // Skip whitespace
            if self.current_char().is_some_and(|c| c.is_whitespace()) {
                self.advance();
                continue;
            }

            // Skip comments (semicolon to end of line)
            if self.current_char() == Some(';') {
                self.advance();
                while let Some(c) = self.current_char() {
                    if c == '\n' {
                        break;
                    }
                    self.advance();
                }
                continue;
            }

            break;
        }
    }

    /// Read a string literal.
    fn read_string(&mut self) -> Result<Token, LispError> {
        self.advance(); // Skip opening quote
        let mut value = String::new();

        while let Some(c) = self.current_char() {
            if c == '"' {
                self.advance(); // Skip closing quote
                return Ok(Token::String(value));
            }

            if c == '\\' {
                self.advance();
                match self.current_char() {
                    Some('n') => value.push('\n'),
                    Some('t') => value.push('\t'),
                    Some('r') => value.push('\r'),
                    Some('\\') => value.push('\\'),
                    Some('"') => value.push('"'),
                    Some(c) => value.push(c),
                    None => return Err(LispError::parse_error("Unterminated string")),
                }
            } else {
                value.push(c);
            }

            self.advance();
        }

        Err(LispError::parse_error("Unterminated string"))
    }

    /// Read a number literal.
    fn read_number(&mut self) -> Result<Token, LispError> {
        let start = self.position;
        let mut has_dot = false;

        while let Some(c) = self.current_char() {
            if c.is_ascii_digit() {
                self.advance();
            } else if c == '.' && !has_dot {
                has_dot = true;
                self.advance();
            } else {
                break;
            }
        }

        let number_str = &self.input[start..self.position];
        let number: f64 = number_str
            .parse()
            .map_err(|_| LispError::parse_error(format!("Invalid number: {}", number_str)))?;

        Ok(Token::Number(number))
    }

    /// Read a symbol or keyword.
    fn read_symbol(&mut self) -> Result<Token, LispError> {
        let start = self.position;

        while let Some(c) = self.current_char() {
            if c.is_ascii_alphanumeric()
                || matches!(
                    c,
                    '-' | '_' | '+' | '*' | '/' | '<' | '>' | '=' | '?' | '!'
                )
            {
                self.advance();
            } else {
                break;
            }
        }

        let symbol = &self.input[start..self.position];

        // Check for booleans
        match symbol {
            "#t" => return Ok(Token::Bool(true)),
            "#f" => return Ok(Token::Bool(false)),
            _ => Ok(Token::Symbol(symbol.to_string())),
        }
    }

    /// Get the next token.
    pub fn next_token(&mut self) -> Result<Token, LispError> {
        self.skip_whitespace();

        if self.at_end() {
            return Ok(Token::Eof);
        }

        match self.current_char().unwrap() {
            '(' => {
                self.advance();
                Ok(Token::LParen)
            }
            ')' => {
                self.advance();
                Ok(Token::RParen)
            }
            '\'' => {
                self.advance();
                Ok(Token::Quote)
            }
            '"' => self.read_string(),
            '#' => {
                self.advance();
                match self.current_char() {
                    Some('t') => {
                        self.advance();
                        Ok(Token::Bool(true))
                    }
                    Some('f') => {
                        self.advance();
                        Ok(Token::Bool(false))
                    }
                    Some(c) => Err(LispError::parse_error(format!(
                        "Invalid character after #: {}",
                        c
                    ))),
                    None => Err(LispError::parse_error("Unexpected end of input after #")),
                }
            }
            c if c.is_ascii_digit() || c == '.' => self.read_number(),
            c if c.is_ascii_alphabetic()
                || matches!(
                    c,
                    '+' | '*' | '/' | '-' | '=' | '<' | '>' | '?' | '!' | '_'
                ) =>
            {
                self.read_symbol()
            }
            c => Err(LispError::parse_error(format!("Unexpected character: {}", c))),
        }
    }

    /// Tokenize the entire input.
    ///
    /// Returns a vector of all tokens except the final `Eof`.
    pub fn tokenize(&mut self) -> Result<Vec<Token>, LispError> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            if matches!(token, Token::Eof) {
                break;
            }
            tokens.push(token);
        }
        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(input: &str) -> Vec<Token> {
        let mut lexer = Lexer::new(input);
        lexer.tokenize().unwrap()
    }

    #[test]
    fn test_parens() {
        assert_eq!(tokens("()"), vec![Token::LParen, Token::RParen]);
    }

    #[test]
    fn test_numbers() {
        assert_eq!(tokens("42"), vec![Token::Number(42.0)]);
        assert_eq!(tokens("3.14"), vec![Token::Number(3.14)]);
    }

    #[test]
    fn test_symbols() {
        assert_eq!(tokens("foo"), vec![Token::Symbol("foo".to_string())]);
        assert_eq!(tokens("+"), vec![Token::Symbol("+".to_string())]);
        assert_eq!(tokens("my-var"), vec![Token::Symbol("my-var".to_string())]);
    }

    #[test]
    fn test_booleans() {
        assert_eq!(tokens("#t"), vec![Token::Bool(true)]);
        assert_eq!(tokens("#f"), vec![Token::Bool(false)]);
    }

    #[test]
    fn test_quote() {
        assert_eq!(tokens("'"), vec![Token::Quote]);
    }

    #[test]
    fn test_string() {
        assert_eq!(
            tokens("\"hello\""),
            vec![Token::String("hello".to_string())]
        );
    }

    #[test]
    fn test_whitespace() {
        assert_eq!(tokens("  (   foo   bar  )"), vec![
            Token::LParen,
            Token::Symbol("foo".to_string()),
            Token::Symbol("bar".to_string()),
            Token::RParen,
        ]);
    }

    #[test]
    fn test_comment() {
        assert_eq!(tokens("(foo ; comment\n bar)"), vec![
            Token::LParen,
            Token::Symbol("foo".to_string()),
            Token::Symbol("bar".to_string()),
            Token::RParen,
        ]);
    }
}
