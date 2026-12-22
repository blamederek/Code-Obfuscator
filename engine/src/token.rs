use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize, column: usize) -> Self {
        Self { kind, line, column }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Number(f64),
    StringLiteral(String),

    Var,
    Let,
    Const,
    Function,
    Return,
    If,
    Else,
    For,
    While,
    True,
    False,
    Null,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    PlusPlus,
    MinusMinus,

    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,

    Equal,
    EqualEqual,
    EqualEqualEqual,
    BangEqual,
    BangEqualEqual,
    Bang,

    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    AmpAmp,
    PipePipe,
    Amp,
    Pipe,
    Caret,
    LessLess,
    GreaterGreater,

    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,

    Semicolon,
    Comma,

    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Identifier(name) => write!(f, "identifier `{}`", name),
            TokenKind::Number(value) => write!(f, "number `{}`", value),
            TokenKind::StringLiteral(value) => write!(f, "string `{}`", value),
            TokenKind::Var => write!(f, "`var`"),
            TokenKind::Let => write!(f, "`let`"),
            TokenKind::Const => write!(f, "`const`"),
            TokenKind::Function => write!(f, "`function`"),
            TokenKind::Return => write!(f, "`return`"),
            TokenKind::If => write!(f, "`if`"),
            TokenKind::Else => write!(f, "`else`"),
            TokenKind::For => write!(f, "`for`"),
            TokenKind::While => write!(f, "`while`"),
            TokenKind::True => write!(f, "`true`"),
            TokenKind::False => write!(f, "`false`"),
            TokenKind::Null => write!(f, "`null`"),
            TokenKind::Plus => write!(f, "`+`"),
            TokenKind::Minus => write!(f, "`-`"),
            TokenKind::Star => write!(f, "`*`"),
            TokenKind::Slash => write!(f, "`/`"),
            TokenKind::Percent => write!(f, "`%`"),
            TokenKind::PlusPlus => write!(f, "`++`"),
            TokenKind::MinusMinus => write!(f, "`--`"),
            TokenKind::PlusEqual => write!(f, "`+=`"),
            TokenKind::MinusEqual => write!(f, "`-=`"),
            TokenKind::StarEqual => write!(f, "`*=`"),
            TokenKind::SlashEqual => write!(f, "`/=`"),
            TokenKind::Equal => write!(f, "`=`"),
            TokenKind::EqualEqual => write!(f, "`==`"),
            TokenKind::EqualEqualEqual => write!(f, "`===`"),
            TokenKind::BangEqual => write!(f, "`!=`"),
            TokenKind::BangEqualEqual => write!(f, "`!==`"),
            TokenKind::Bang => write!(f, "`!`"),
            TokenKind::Less => write!(f, "`<`"),
            TokenKind::LessEqual => write!(f, "`<=`"),
            TokenKind::Greater => write!(f, "`>`"),
            TokenKind::GreaterEqual => write!(f, "`>=`"),
            TokenKind::AmpAmp => write!(f, "`&&`"),
            TokenKind::PipePipe => write!(f, "`||`"),
            TokenKind::Amp => write!(f, "`&`"),
            TokenKind::Pipe => write!(f, "`|`"),
            TokenKind::Caret => write!(f, "`^`"),
            TokenKind::LessLess => write!(f, "`<<`"),
            TokenKind::GreaterGreater => write!(f, "`>>`"),
            TokenKind::LeftParen => write!(f, "`(`"),
            TokenKind::RightParen => write!(f, "`)`"),
            TokenKind::LeftBrace => write!(f, "`{{`"),
            TokenKind::RightBrace => write!(f, "`}}`"),
            TokenKind::Semicolon => write!(f, "`;`"),
            TokenKind::Comma => write!(f, "`,`"),
            TokenKind::Eof => write!(f, "end of input"),
        }
    }
}
