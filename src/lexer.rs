use crate::token::Token;
use crate::token::TokenType;

pub struct Lexer {
    input: String,
    position: usize,
    read_position: usize,
    ch: char,
}

impl Lexer {
    pub fn new(input: &String) -> Lexer {
        let mut l = Lexer {
            input: input.to_string(),
            position: 0,
            read_position: 0,
            ch: '\0',
        };
        l.read_char();
        return l;
    }

    pub fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = '\0';
        } else {
            self.ch = self.input.chars().nth(self.read_position).unwrap();
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    pub fn next_token(&mut self) -> Token {
        let token = match self.ch {
            '=' => Token::new(self.ch, TokenType::ASSIGN),
            ';' => Token::new(self.ch, TokenType::SEMICOLON),
            '(' => Token::new(self.ch, TokenType::LPAREN),
            ')' => Token::new(self.ch, TokenType::RPAREN),
            '{' => Token::new(self.ch, TokenType::LBRACE),
            '}' => Token::new(self.ch, TokenType::RBRACE),
            ',' => Token::new(self.ch, TokenType::COMMA),
            '+' => Token::new(self.ch, TokenType::PLUS),
            _ => Token::new(self.ch, TokenType::ILLEGAL),
        };
        self.read_char();

        return token;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_token() {
        let input = "=+(){},;".to_string();

        let validation = vec![
            Token::new('=', TokenType::ASSIGN),
            Token::new('+', TokenType::PLUS),
            Token::new('(', TokenType::LPAREN),
            Token::new(')', TokenType::RPAREN),
            Token::new('{', TokenType::LBRACE),
            Token::new('}', TokenType::RBRACE),
            Token::new(',', TokenType::COMMA),
            Token::new(';', TokenType::SEMICOLON),
        ];

        let mut test_lexer = Lexer::new(&input);

        for n in 0..input.len() {
            let token = test_lexer.next_token();

            assert_eq!(token.literal, validation[n].literal);
            assert_eq!(token.t_type, validation[n].t_type);
        }
    }
}
