use super::rng::Rng;
use crate::ast::*;

pub fn inject_dead_code(program: &mut Program, seed: u32) {
    let mut rng = Rng::new(seed);
    let mut counter: u32 = 0;
    inject_into_block(&mut program.body, &mut rng, &mut counter);
}

fn inject_into_block(body: &mut Vec<Stmt>, rng: &mut Rng, counter: &mut u32) {
    for stmt in body.iter_mut() {
        visit_stmt(stmt, rng, counter);
    }
    if body.is_empty() {
        return;
    }
    let position = rng.gen_range(0, body.len() as i64) as usize;
    body.insert(position, make_opaque_branch(rng, counter));
}

fn visit_stmt(stmt: &mut Stmt, rng: &mut Rng, counter: &mut u32) {
    match stmt {
        Stmt::FuncDecl(func) => inject_into_block(&mut func.body, rng, counter),
        Stmt::If(inner) => {
            ensure_block(&mut inner.consequent);
            if let Stmt::Block(body) = inner.consequent.as_mut() {
                inject_into_block(body, rng, counter);
            }
            if let Some(alternate) = &mut inner.alternate {
                ensure_block(alternate);
                if let Stmt::Block(body) = alternate.as_mut() {
                    inject_into_block(body, rng, counter);
                }
            }
        }
        Stmt::While(inner) => {
            ensure_block(&mut inner.body);
            if let Stmt::Block(body) = inner.body.as_mut() {
                inject_into_block(body, rng, counter);
            }
        }
        Stmt::For(inner) => {
            ensure_block(&mut inner.body);
            if let Stmt::Block(body) = inner.body.as_mut() {
                inject_into_block(body, rng, counter);
            }
        }
        Stmt::Block(body) => inject_into_block(body, rng, counter),
        Stmt::VarDecl(_) | Stmt::Return(_) | Stmt::Expr(_) => {}
    }
}

fn ensure_block(stmt: &mut Stmt) {
    if !matches!(stmt, Stmt::Block(_)) {
        let original = std::mem::replace(stmt, Stmt::Block(Vec::new()));
        *stmt = Stmt::Block(vec![original]);
    }
}

fn make_opaque_branch(rng: &mut Rng, counter: &mut u32) -> Stmt {
    *counter += 1;
    let a = rng.gen_range(2, 50);
    let offset = rng.gen_range(1, 17);
    let b = a * a + offset;
    let condition = Expr::Binary(Box::new(BinaryExpr {
        operator: BinOp::StrictEq,
        left: Expr::Binary(Box::new(BinaryExpr {
            operator: BinOp::Mul,
            left: Expr::Number(a as f64),
            right: Expr::Number(a as f64),
        })),
        right: Expr::Number(b as f64),
    }));
    let dummy_name = format!("_0xdead{}", counter);
    let dummy_value = Expr::Binary(Box::new(BinaryExpr {
        operator: BinOp::Mul,
        left: Expr::Number(a as f64),
        right: Expr::Number(b as f64),
    }));
    let body = vec![Stmt::VarDecl(VarDecl {
        kind: VarKind::Let,
        name: dummy_name,
        init: Some(dummy_value),
    })];
    Stmt::If(IfStmt {
        condition,
        consequent: Box::new(Stmt::Block(body)),
        alternate: None,
    })
}
