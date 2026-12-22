use super::rng::Rng;
use crate::ast::*;

pub fn obfuscate_constants(program: &mut Program, seed: u32) {
    let mut rng = Rng::new(seed);
    for stmt in &mut program.body {
        transform_stmt(stmt, &mut rng);
    }
}

fn transform_stmt(stmt: &mut Stmt, rng: &mut Rng) {
    match stmt {
        Stmt::VarDecl(decl) => {
            if let Some(init) = &mut decl.init {
                transform_expr(init, rng);
            }
        }
        Stmt::FuncDecl(func) => {
            for inner in &mut func.body {
                transform_stmt(inner, rng);
            }
        }
        Stmt::If(stmt) => {
            transform_expr(&mut stmt.condition, rng);
            transform_stmt(&mut stmt.consequent, rng);
            if let Some(alternate) = &mut stmt.alternate {
                transform_stmt(alternate, rng);
            }
        }
        Stmt::While(stmt) => {
            transform_expr(&mut stmt.condition, rng);
            transform_stmt(&mut stmt.body, rng);
        }
        Stmt::For(stmt) => {
            if let Some(init) = &mut stmt.init {
                transform_stmt(init, rng);
            }
            if let Some(condition) = &mut stmt.condition {
                transform_expr(condition, rng);
            }
            if let Some(update) = &mut stmt.update {
                transform_expr(update, rng);
            }
            transform_stmt(&mut stmt.body, rng);
        }
        Stmt::Return(stmt) => {
            if let Some(argument) = &mut stmt.argument {
                transform_expr(argument, rng);
            }
        }
        Stmt::Block(body) => {
            for inner in body {
                transform_stmt(inner, rng);
            }
        }
        Stmt::Expr(expr) => transform_expr(expr, rng),
    }
}

fn transform_expr(expr: &mut Expr, rng: &mut Rng) {
    match expr {
        Expr::Number(value) => {
            if let Some(replacement) = obfuscate_number(*value, rng) {
                *expr = replacement;
            }
        }
        Expr::Assign(assign) => transform_expr(&mut assign.value, rng),
        Expr::Binary(binary) => {
            transform_expr(&mut binary.left, rng);
            transform_expr(&mut binary.right, rng);
        }
        Expr::Logical(logical) => {
            transform_expr(&mut logical.left, rng);
            transform_expr(&mut logical.right, rng);
        }
        Expr::Unary(unary) => transform_expr(&mut unary.argument, rng),
        Expr::Call(call) => {
            transform_expr(&mut call.callee, rng);
            for argument in &mut call.arguments {
                transform_expr(argument, rng);
            }
        }
        Expr::Grouping(inner) => transform_expr(inner, rng),
        Expr::Str(_) | Expr::Bool(_) | Expr::Null | Expr::Ident(_) | Expr::Update(_) => {}
    }
}

fn obfuscate_number(value: f64, rng: &mut Rng) -> Option<Expr> {
    if value.fract() != 0.0 {
        return None;
    }
    let n = value as i64;
    if n.unsigned_abs() > 1_000_000 {
        return None;
    }
    match rng.gen_range(0, 2) {
        0 => {
            let k = rng.gen_range(1, 97);
            Some(binary(BinOp::BitXor, (n ^ k) as f64, k as f64))
        }
        1 => {
            let k = rng.gen_range(1, 97);
            Some(binary(BinOp::Add, (n - k) as f64, k as f64))
        }
        _ => Some(binary(BinOp::Shr, (n * 2) as f64, 1.0)),
    }
}

fn binary(operator: BinOp, left: f64, right: f64) -> Expr {
    Expr::Binary(Box::new(BinaryExpr {
        operator,
        left: Expr::Number(left),
        right: Expr::Number(right),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_fractional_literals_untouched() {
        let mut rng = Rng::new(1);
        assert!(obfuscate_number(3.5, &mut rng).is_none());
    }

    #[test]
    fn leaves_very_large_literals_untouched() {
        let mut rng = Rng::new(1);
        assert!(obfuscate_number(5_000_000.0, &mut rng).is_none());
    }

    #[test]
    fn replacement_is_always_a_computed_expression_not_a_bare_literal() {
        for seed in 0..20 {
            let mut rng = Rng::new(seed);
            let replacement = obfuscate_number(42.0, &mut rng).unwrap();
            assert!(matches!(replacement, Expr::Binary(_)));
            assert_ne!(replacement, Expr::Number(42.0));
        }
    }
}
