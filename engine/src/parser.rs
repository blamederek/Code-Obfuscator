use crate::ast::*;
use crate::error::Diagnostic;
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, position: 0 }
    }

    pub fn parse_program(mut self) -> Result<Program, Diagnostic> {
        let mut body = Vec::new();
        while !self.check(&TokenKind::Eof) {
            body.push(self.parse_statement()?);
        }
        Ok(Program { body })
    }

    fn current(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn check(&self, kind: &TokenKind) -> bool {
        self.current().kind == *kind
    }

    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.position += 1;
        }
        token
    }

    fn expect(&mut self, kind: TokenKind, context: &str) -> Result<Token, Diagnostic> {
        if self.check(&kind) {
            Ok(self.advance())
        } else {
            let found = self.current();
            Err(Diagnostic::new(
                format!("expected {} {}, found {}", kind, context, found.kind),
                found.line,
                found.column,
            ))
        }
    }

    fn expect_identifier(&mut self, context: &str) -> Result<String, Diagnostic> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Identifier(name) => {
                self.position += 1;
                Ok(name)
            }
            _ => Err(Diagnostic::new(
                format!("expected identifier {}, found {}", context, token.kind),
                token.line,
                token.column,
            )),
        }
    }

    fn parse_statement(&mut self) -> Result<Stmt, Diagnostic> {
        match &self.current().kind {
            TokenKind::Var | TokenKind::Let | TokenKind::Const => {
                let decl = self.parse_var_decl()?;
                self.expect(TokenKind::Semicolon, "after variable declaration")?;
                Ok(Stmt::VarDecl(decl))
            }
            TokenKind::Function => self.parse_func_decl(),
            TokenKind::If => self.parse_if_stmt(),
            TokenKind::While => self.parse_while_stmt(),
            TokenKind::For => self.parse_for_stmt(),
            TokenKind::Return => {
                self.advance();
                let argument = if self.check(&TokenKind::Semicolon) {
                    None
                } else {
                    Some(self.parse_expression()?)
                };
                self.expect(TokenKind::Semicolon, "after return statement")?;
                Ok(Stmt::Return(ReturnStmt { argument }))
            }
            TokenKind::LeftBrace => Ok(Stmt::Block(self.parse_block()?)),
            _ => {
                let expr = self.parse_expression()?;
                self.expect(TokenKind::Semicolon, "after expression statement")?;
                Ok(Stmt::Expr(expr))
            }
        }
    }

    fn parse_var_decl(&mut self) -> Result<VarDecl, Diagnostic> {
        let kind = match self.advance().kind {
            TokenKind::Var => VarKind::Var,
            TokenKind::Let => VarKind::Let,
            TokenKind::Const => VarKind::Const,
            _ => unreachable!("parse_var_decl called without a declaration keyword"),
        };
        let name = self.expect_identifier("after declaration keyword")?;
        let init = if self.check(&TokenKind::Equal) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };
        Ok(VarDecl { kind, name, init })
    }

    fn parse_func_decl(&mut self) -> Result<Stmt, Diagnostic> {
        self.expect(TokenKind::Function, "to start a function declaration")?;
        let name = self.expect_identifier("after `function`")?;
        self.expect(TokenKind::LeftParen, "after function name")?;
        let mut params = Vec::new();
        if !self.check(&TokenKind::RightParen) {
            loop {
                params.push(self.expect_identifier("in parameter list")?);
                if self.check(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(TokenKind::RightParen, "after parameter list")?;
        let body = self.parse_block()?;
        Ok(Stmt::FuncDecl(FuncDecl { name, params, body }))
    }

    fn parse_if_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        self.expect(TokenKind::If, "to start an if statement")?;
        self.expect(TokenKind::LeftParen, "after `if`")?;
        let condition = self.parse_expression()?;
        self.expect(TokenKind::RightParen, "after if condition")?;
        let consequent = Box::new(self.parse_statement()?);
        let alternate = if self.check(&TokenKind::Else) {
            self.advance();
            Some(Box::new(self.parse_statement()?))
        } else {
            None
        };
        Ok(Stmt::If(IfStmt {
            condition,
            consequent,
            alternate,
        }))
    }

    fn parse_while_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        self.expect(TokenKind::While, "to start a while statement")?;
        self.expect(TokenKind::LeftParen, "after `while`")?;
        let condition = self.parse_expression()?;
        self.expect(TokenKind::RightParen, "after while condition")?;
        let body = Box::new(self.parse_statement()?);
        Ok(Stmt::While(WhileStmt { condition, body }))
    }

    fn parse_for_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        self.expect(TokenKind::For, "to start a for statement")?;
        self.expect(TokenKind::LeftParen, "after `for`")?;
        let init = if self.check(&TokenKind::Semicolon) {
            None
        } else if matches!(
            self.current().kind,
            TokenKind::Var | TokenKind::Let | TokenKind::Const
        ) {
            Some(Box::new(Stmt::VarDecl(self.parse_var_decl()?)))
        } else {
            Some(Box::new(Stmt::Expr(self.parse_expression()?)))
        };
        self.expect(TokenKind::Semicolon, "after for-loop initializer")?;
        let condition = if self.check(&TokenKind::Semicolon) {
            None
        } else {
            Some(self.parse_expression()?)
        };
        self.expect(TokenKind::Semicolon, "after for-loop condition")?;
        let update = if self.check(&TokenKind::RightParen) {
            None
        } else {
            Some(self.parse_expression()?)
        };
        self.expect(TokenKind::RightParen, "after for-loop update")?;
        let body = Box::new(self.parse_statement()?);
        Ok(Stmt::For(ForStmt {
            init,
            condition,
            update,
            body,
        }))
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, Diagnostic> {
        self.expect(TokenKind::LeftBrace, "to start a block")?;
        let mut body = Vec::new();
        while !self.check(&TokenKind::RightBrace) && !self.check(&TokenKind::Eof) {
            body.push(self.parse_statement()?);
        }
        self.expect(TokenKind::RightBrace, "to close a block")?;
        Ok(body)
    }

    fn parse_expression(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr, Diagnostic> {
        let target = self.parse_logical_or()?;
        let operator = match self.current().kind {
            TokenKind::Equal => Some(AssignOp::Assign),
            TokenKind::PlusEqual => Some(AssignOp::AddAssign),
            TokenKind::MinusEqual => Some(AssignOp::SubAssign),
            TokenKind::StarEqual => Some(AssignOp::MulAssign),
            TokenKind::SlashEqual => Some(AssignOp::DivAssign),
            _ => None,
        };
        let Some(operator) = operator else {
            return Ok(target);
        };
        let token = self.advance();
        let Expr::Ident(name) = target else {
            return Err(Diagnostic::new(
                "left-hand side of assignment must be an identifier",
                token.line,
                token.column,
            ));
        };
        let value = self.parse_assignment()?;
        Ok(Expr::Assign(Box::new(AssignExpr {
            operator,
            target: name,
            value,
        })))
    }

    fn parse_logical_or(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_logical_and()?;
        while self.check(&TokenKind::PipePipe) {
            self.advance();
            let right = self.parse_logical_and()?;
            left = Expr::Logical(Box::new(LogicalExpr {
                operator: LogicalOp::Or,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_bitwise_or()?;
        while self.check(&TokenKind::AmpAmp) {
            self.advance();
            let right = self.parse_bitwise_or()?;
            left = Expr::Logical(Box::new(LogicalExpr {
                operator: LogicalOp::And,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_bitwise_or(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_bitwise_xor()?;
        while self.check(&TokenKind::Pipe) {
            self.advance();
            let right = self.parse_bitwise_xor()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator: BinOp::BitOr,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_bitwise_xor(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_bitwise_and()?;
        while self.check(&TokenKind::Caret) {
            self.advance();
            let right = self.parse_bitwise_and()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator: BinOp::BitXor,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_bitwise_and(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_equality()?;
        while self.check(&TokenKind::Amp) {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator: BinOp::BitAnd,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_relational()?;
        loop {
            let operator = match self.current().kind {
                TokenKind::EqualEqual => BinOp::Eq,
                TokenKind::BangEqual => BinOp::NotEq,
                TokenKind::EqualEqualEqual => BinOp::StrictEq,
                TokenKind::BangEqualEqual => BinOp::StrictNotEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_relational()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_relational(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_shift()?;
        loop {
            let operator = match self.current().kind {
                TokenKind::Less => BinOp::Lt,
                TokenKind::LessEqual => BinOp::LtEq,
                TokenKind::Greater => BinOp::Gt,
                TokenKind::GreaterEqual => BinOp::GtEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_shift()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_additive()?;
        loop {
            let operator = match self.current().kind {
                TokenKind::LessLess => BinOp::Shl,
                TokenKind::GreaterGreater => BinOp::Shr,
                _ => break,
            };
            self.advance();
            let right = self.parse_additive()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let operator = match self.current().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_unary()?;
        loop {
            let operator = match self.current().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary(Box::new(BinaryExpr {
                operator,
                left,
                right,
            }));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        match self.current().kind {
            TokenKind::Minus => {
                self.advance();
                let argument = self.parse_unary()?;
                Ok(Expr::Unary(Box::new(UnaryExpr {
                    operator: UnOp::Neg,
                    argument,
                })))
            }
            TokenKind::Bang => {
                self.advance();
                let argument = self.parse_unary()?;
                Ok(Expr::Unary(Box::new(UnaryExpr {
                    operator: UnOp::Not,
                    argument,
                })))
            }
            TokenKind::PlusPlus | TokenKind::MinusMinus => {
                let operator = if self.current().kind == TokenKind::PlusPlus {
                    UpdateOp::Increment
                } else {
                    UpdateOp::Decrement
                };
                let token = self.advance();
                let operand = self.parse_unary()?;
                let Expr::Ident(name) = operand else {
                    return Err(Diagnostic::new(
                        "prefix increment or decrement requires an identifier",
                        token.line,
                        token.column,
                    ));
                };
                Ok(Expr::Update(Box::new(UpdateExpr {
                    operator,
                    prefix: true,
                    target: name,
                })))
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, Diagnostic> {
        let expr = self.parse_call()?;
        match self.current().kind {
            TokenKind::PlusPlus | TokenKind::MinusMinus => {
                let operator = if self.current().kind == TokenKind::PlusPlus {
                    UpdateOp::Increment
                } else {
                    UpdateOp::Decrement
                };
                let token = self.advance();
                let Expr::Ident(name) = expr else {
                    return Err(Diagnostic::new(
                        "postfix increment or decrement requires an identifier",
                        token.line,
                        token.column,
                    ));
                };
                Ok(Expr::Update(Box::new(UpdateExpr {
                    operator,
                    prefix: false,
                    target: name,
                })))
            }
            _ => Ok(expr),
        }
    }

    fn parse_call(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_primary()?;
        while self.check(&TokenKind::LeftParen) {
            self.advance();
            let mut arguments = Vec::new();
            if !self.check(&TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression()?);
                    if self.check(&TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
            self.expect(TokenKind::RightParen, "after call arguments")?;
            expr = Expr::Call(Box::new(CallExpr {
                callee: expr,
                arguments,
            }));
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Number(value) => {
                self.advance();
                Ok(Expr::Number(value))
            }
            TokenKind::StringLiteral(value) => {
                self.advance();
                Ok(Expr::Str(value))
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expr::Null)
            }
            TokenKind::Identifier(name) => {
                self.advance();
                Ok(Expr::Ident(name))
            }
            TokenKind::LeftParen => {
                self.advance();
                let inner = self.parse_expression()?;
                self.expect(TokenKind::RightParen, "to close a grouped expression")?;
                Ok(Expr::Grouping(Box::new(inner)))
            }
            other => Err(Diagnostic::new(
                format!("unexpected token {} in expression", other),
                token.line,
                token.column,
            )),
        }
    }
}
