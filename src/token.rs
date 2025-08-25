#[derive(Debug, PartialEq)]
pub enum TokenType {
    ILLEGAL,
    EOF,
    IDENT(String),
    INT(i64),
    ASSIGN,
    PLUS,
    COMMA,
    SEMICOLON,
    LPAREN,
    RPAREN,
    LBRACE,
    RBRACE,
    FUNCTION,
    LETKW,
}

pub struct Token {
    pub t_type: TokenType,
    pub literal: char,
}

impl Token {
    pub fn new(literal: char, t_type: TokenType) -> Token {
        return Token {
            t_type: t_type,
            literal: literal,
        };
    }
}
