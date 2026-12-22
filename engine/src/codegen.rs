use crate::ast::*;

pub fn generate(program: &Program) -> String {
    let mut out = String::new();
    for stmt in &program.body {
        write_statement(&mut out, stmt, 0);
    }
    out
}

fn indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("  ");
    }
}

fn write_statement(out: &mut String, stmt: &Stmt, level: usize) {
    indent(out, level);
    match stmt {
        Stmt::VarDecl(decl) => {
            write_var_decl(out, decl);
            out.push_str(";\n");
        }
        Stmt::FuncDecl(func) => {
            out.push_str("function ");
            out.push_str(&func.name);
            out.push('(');
            out.push_str(&func.params.join(", "));
            out.push_str(") {\n");
            for inner in &func.body {
                write_statement(out, inner, level + 1);
            }
            indent(out, level);
            out.push_str("}\n");
        }
        Stmt::If(stmt) => {
            out.push_str("if (");
            write_expr(out, &stmt.condition, 0);
            out.push_str(") {\n");
            write_as_block(out, &stmt.consequent, level);
            indent(out, level);
            if let Some(alternate) = &stmt.alternate {
                out.push_str("} else ");
                match alternate.as_ref() {
                    Stmt::If(_) => {
                        write_statement_inline(out, alternate, level);
                    }
                    _ => {
                        out.push_str("{\n");
                        write_as_block(out, alternate, level);
                        indent(out, level);
                        out.push_str("}\n");
                    }
                }
            } else {
                out.push_str("}\n");
            }
        }
        Stmt::While(stmt) => {
            out.push_str("while (");
            write_expr(out, &stmt.condition, 0);
            out.push_str(") {\n");
            write_as_block(out, &stmt.body, level);
            indent(out, level);
            out.push_str("}\n");
        }
        Stmt::For(stmt) => {
            out.push_str("for (");
            if let Some(init) = &stmt.init {
                write_for_clause(out, init);
            }
            out.push_str("; ");
            if let Some(condition) = &stmt.condition {
                write_expr(out, condition, 0);
            }
            out.push_str("; ");
            if let Some(update) = &stmt.update {
                write_expr(out, update, 0);
            }
            out.push_str(") {\n");
            write_as_block(out, &stmt.body, level);
            indent(out, level);
            out.push_str("}\n");
        }
        Stmt::Return(stmt) => {
            out.push_str("return");
            if let Some(argument) = &stmt.argument {
                out.push(' ');
                write_expr(out, argument, 0);
            }
            out.push_str(";\n");
        }
        Stmt::Block(body) => {
            out.push_str("{\n");
            for inner in body {
                write_statement(out, inner, level + 1);
            }
            indent(out, level);
            out.push_str("}\n");
        }
        Stmt::Expr(expr) => {
            write_expr(out, expr, 0);
            out.push_str(";\n");
        }
    }
}

fn write_statement_inline(out: &mut String, stmt: &Stmt, level: usize) {
    let mut rendered = String::new();
    write_statement(&mut rendered, stmt, level);
    out.push_str(rendered.trim_start());
}

fn write_as_block(out: &mut String, stmt: &Stmt, level: usize) {
    match stmt {
        Stmt::Block(body) => {
            for inner in body {
                write_statement(out, inner, level + 1);
            }
        }
        other => write_statement(out, other, level + 1),
    }
}

fn write_for_clause(out: &mut String, stmt: &Stmt) {
    match stmt {
        Stmt::VarDecl(decl) => write_var_decl(out, decl),
        Stmt::Expr(expr) => write_expr(out, expr, 0),
        other => write_statement_inline(out, other, 0),
    }
}

fn write_var_decl(out: &mut String, decl: &VarDecl) {
    let keyword = match decl.kind {
        VarKind::Var => "var",
        VarKind::Let => "let",
        VarKind::Const => "const",
    };
    out.push_str(keyword);
    out.push(' ');
    out.push_str(&decl.name);
    if let Some(init) = &decl.init {
        out.push_str(" = ");
        write_expr(out, init, 1);
    }
}

fn precedence(expr: &Expr) -> u8 {
    match expr {
        Expr::Assign(_) => 1,
        Expr::Logical(inner) => match inner.operator {
            LogicalOp::Or => 2,
            LogicalOp::And => 3,
        },
        Expr::Binary(inner) => match inner.operator {
            BinOp::BitOr => 4,
            BinOp::BitXor => 5,
            BinOp::BitAnd => 6,
            BinOp::Eq | BinOp::NotEq | BinOp::StrictEq | BinOp::StrictNotEq => 7,
            BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => 8,
            BinOp::Shl | BinOp::Shr => 9,
            BinOp::Add | BinOp::Sub => 10,
            BinOp::Mul | BinOp::Div | BinOp::Mod => 11,
        },
        Expr::Unary(_) => 12,
        Expr::Update(_) => 13,
        Expr::Call(_) => 14,
        Expr::Number(_)
        | Expr::Str(_)
        | Expr::Bool(_)
        | Expr::Null
        | Expr::Ident(_)
        | Expr::Grouping(_) => 15,
    }
}

fn write_expr(out: &mut String, expr: &Expr, min_precedence: u8) {
    let own_precedence = precedence(expr);
    let needs_parens = own_precedence < min_precedence;
    if needs_parens {
        out.push('(');
    }
    match expr {
        Expr::Number(value) => out.push_str(&format_number(*value)),
        Expr::Str(value) => out.push_str(&format_string_literal(value)),
        Expr::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Expr::Null => out.push_str("null"),
        Expr::Ident(name) => out.push_str(name),
        Expr::Grouping(inner) => {
            out.push('(');
            write_expr(out, inner, 0);
            out.push(')');
        }
        Expr::Assign(assign) => {
            out.push_str(&assign.target);
            out.push_str(match assign.operator {
                AssignOp::Assign => " = ",
                AssignOp::AddAssign => " += ",
                AssignOp::SubAssign => " -= ",
                AssignOp::MulAssign => " *= ",
                AssignOp::DivAssign => " /= ",
            });
            write_expr(out, &assign.value, 1);
        }
        Expr::Binary(binary) => {
            let prec = precedence(expr);
            write_expr(out, &binary.left, prec);
            out.push(' ');
            out.push_str(&binary.operator.to_string());
            out.push(' ');
            write_expr(out, &binary.right, prec + 1);
        }
        Expr::Logical(logical) => {
            let prec = precedence(expr);
            write_expr(out, &logical.left, prec);
            out.push_str(match logical.operator {
                LogicalOp::And => " && ",
                LogicalOp::Or => " || ",
            });
            write_expr(out, &logical.right, prec + 1);
        }
        Expr::Unary(unary) => {
            out.push_str(match unary.operator {
                UnOp::Neg => "-",
                UnOp::Not => "!",
            });
            if unary.operator == UnOp::Neg && starts_with_minus(&unary.argument) {
                out.push(' ');
            }
            write_expr(out, &unary.argument, precedence(expr));
        }
        Expr::Update(update) => {
            let symbol = match update.operator {
                UpdateOp::Increment => "++",
                UpdateOp::Decrement => "--",
            };
            if update.prefix {
                out.push_str(symbol);
                out.push_str(&update.target);
            } else {
                out.push_str(&update.target);
                out.push_str(symbol);
            }
        }
        Expr::Call(call) => {
            write_expr(out, &call.callee, precedence(expr));
            out.push('(');
            for (index, argument) in call.arguments.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_expr(out, argument, 1);
            }
            out.push(')');
        }
    }
    if needs_parens {
        out.push(')');
    }
}

fn starts_with_minus(expr: &Expr) -> bool {
    match expr {
        Expr::Unary(inner) => inner.operator == UnOp::Neg,
        Expr::Update(inner) => inner.prefix && inner.operator == UpdateOp::Decrement,
        _ => false,
    }
}

pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{}", value)
    }
}

pub fn format_string_literal(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
