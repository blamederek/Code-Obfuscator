use crate::error::Diagnostic;
use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
    source: &'a [u8],
    position: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source: source.as_bytes(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens = Vec::new();
        loop {
            self.skip_trivia();
            let line = self.line;
            let column = self.column;
            let Some(ch) = self.peek() else {
                tokens.push(Token::new(TokenKind::Eof, line, column));
                break;
            };
            let kind = match ch {
                b'0'..=b'9' => self.read_number(),
                b'"' | b'\'' => self.read_string(ch)?,
                b'a'..=b'z' | b'A'..=b'Z' | b'_' | b'$' => self.read_identifier(),
                _ => self.read_symbol()?,
            };
            tokens.push(Token::new(kind, line, column));
        }
        Ok(tokens)
    }

    fn peek(&self) -> Option<u8> {
        self.source.get(self.position).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.source.get(self.position + offset).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let ch = self.peek()?;
        self.position += 1;
        if ch == b'\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') => {
                    self.advance();
                }
                Some(b'/') if self.peek_at(1) == Some(b'/') => {
                    while !matches!(self.peek(), None | Some(b'\n')) {
                        self.advance();
                    }
                }
                Some(b'/') if self.peek_at(1) == Some(b'*') => {
                    self.advance();
                    self.advance();
                    while !(self.peek().is_none()
                        || (self.peek() == Some(b'*') && self.peek_at(1) == Some(b'/')))
                    {
                        self.advance();
                    }
                    self.advance();
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn read_number(&mut self) -> TokenKind {
        if self.peek() == Some(b'0') && matches!(self.peek_at(1), Some(b'x') | Some(b'X')) {
            self.advance();
            self.advance();
            let start = self.position;
            while matches!(self.peek(), Some(b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')) {
                self.advance();
            }
            let text = std::str::from_utf8(&self.source[start..self.position]).unwrap_or("0");
            let value = i64::from_str_radix(text, 16).unwrap_or(0);
            return TokenKind::Number(value as f64);
        }
        let start = self.position;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.advance();
        }
        if self.peek() == Some(b'.') && matches!(self.peek_at(1), Some(b'0'..=b'9')) {
            self.advance();
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.advance();
            }
        }
        let text = std::str::from_utf8(&self.source[start..self.position]).unwrap_or("0");
        TokenKind::Number(text.parse().unwrap_or(0.0))
    }

    fn read_string(&mut self, quote: u8) -> Result<TokenKind, Diagnostic> {
        let (line, column) = (self.line, self.column);
        self.advance();
        let mut value = String::new();
        loop {
            match self.peek() {
                None => {
                    return Err(Diagnostic::new("unterminated string literal", line, column));
                }
                Some(ch) if ch == quote => {
                    self.advance();
                    break;
                }
                Some(b'\\') => {
                    self.advance();
                    match self.advance() {
                        Some(b'n') => value.push('\n'),
                        Some(b't') => value.push('\t'),
                        Some(b'r') => value.push('\r'),
                        Some(b'0') => value.push('\0'),
                        Some(b'\\') => value.push('\\'),
                        Some(b'\'') => value.push('\''),
                        Some(b'"') => value.push('"'),
                        Some(other) => value.push(other as char),
                        None => {
                            return Err(Diagnostic::new(
                                "unterminated string literal",
                                line,
                                column,
                            ));
                        }
                    }
                }
                Some(ch) => {
                    value.push(ch as char);
                    self.advance();
                }
            }
        }
        Ok(TokenKind::StringLiteral(value))
    }

    fn read_identifier(&mut self) -> TokenKind {
        let start = self.position;
        while matches!(self.peek(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'$')) {
            self.advance();
        }
        let text = std::str::from_utf8(&self.source[start..self.position]).unwrap_or("");
        match text {
            "var" => TokenKind::Var,
            "let" => TokenKind::Let,
            "const" => TokenKind::Const,
            "function" => TokenKind::Function,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "for" => TokenKind::For,
            "while" => TokenKind::While,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,
            _ => TokenKind::Identifier(text.to_string()),
        }
    }

    fn read_symbol(&mut self) -> Result<TokenKind, Diagnostic> {
        let (line, column) = (self.line, self.column);
        let ch = self.advance().expect("read_symbol called at end of input");
        let kind = match ch {
            b'+' => match self.peek() {
                Some(b'+') => {
                    self.advance();
                    TokenKind::PlusPlus
                }
                Some(b'=') => {
                    self.advance();
                    TokenKind::PlusEqual
                }
                _ => TokenKind::Plus,
            },
            b'-' => match self.peek() {
                Some(b'-') => {
                    self.advance();
                    TokenKind::MinusMinus
                }
                Some(b'=') => {
                    self.advance();
                    TokenKind::MinusEqual
                }
                _ => TokenKind::Minus,
            },
            b'*' => match self.peek() {
                Some(b'=') => {
                    self.advance();
                    TokenKind::StarEqual
                }
                _ => TokenKind::Star,
            },
            b'/' => match self.peek() {
                Some(b'=') => {
                    self.advance();
                    TokenKind::SlashEqual
                }
                _ => TokenKind::Slash,
            },
            b'%' => TokenKind::Percent,
            b'=' => match self.peek() {
                Some(b'=') if self.peek_at(1) == Some(b'=') => {
                    self.advance();
                    self.advance();
                    TokenKind::EqualEqualEqual
                }
                Some(b'=') => {
                    self.advance();
                    TokenKind::EqualEqual
                }
                _ => TokenKind::Equal,
            },
            b'!' => match self.peek() {
                Some(b'=') if self.peek_at(1) == Some(b'=') => {
                    self.advance();
                    self.advance();
                    TokenKind::BangEqualEqual
                }
                Some(b'=') => {
                    self.advance();
                    TokenKind::BangEqual
                }
                _ => TokenKind::Bang,
            },
            b'<' => match self.peek() {
                Some(b'=') => {
                    self.advance();
                    TokenKind::LessEqual
                }
                Some(b'<') => {
                    self.advance();
                    TokenKind::LessLess
                }
                _ => TokenKind::Less,
            },
            b'>' => match self.peek() {
                Some(b'=') => {
                    self.advance();
                    TokenKind::GreaterEqual
                }
                Some(b'>') => {
                    self.advance();
                    TokenKind::GreaterGreater
                }
                _ => TokenKind::Greater,
            },
            b'&' => match self.peek() {
                Some(b'&') => {
                    self.advance();
                    TokenKind::AmpAmp
                }
                _ => TokenKind::Amp,
            },
            b'|' => match self.peek() {
                Some(b'|') => {
                    self.advance();
                    TokenKind::PipePipe
                }
                _ => TokenKind::Pipe,
            },
            b'^' => TokenKind::Caret,
            b'(' => TokenKind::LeftParen,
            b')' => TokenKind::RightParen,
            b'{' => TokenKind::LeftBrace,
            b'}' => TokenKind::RightBrace,
            b';' => TokenKind::Semicolon,
            b',' => TokenKind::Comma,
            other => {
                return Err(Diagnostic::new(
                    format!("unexpected character `{}`", other as char),
                    line,
                    column,
                ));
            }
        };
        Ok(kind)
    }
}
