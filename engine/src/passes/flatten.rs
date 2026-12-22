use crate::ast::*;

const STATE_NAME: &str = "_state";

pub fn flatten_control_flow(program: &mut Program) {
    for stmt in &mut program.body {
        flatten_nested_functions(stmt);
    }
}

fn flatten_nested_functions(stmt: &mut Stmt) {
    match stmt {
        Stmt::FuncDecl(func) => {
            for inner in &mut func.body {
                flatten_nested_functions(inner);
            }
            flatten_function_body(&mut func.body);
        }
        Stmt::If(inner) => {
            flatten_nested_functions(&mut inner.consequent);
            if let Some(alternate) = &mut inner.alternate {
                flatten_nested_functions(alternate);
            }
        }
        Stmt::While(inner) => flatten_nested_functions(&mut inner.body),
        Stmt::For(inner) => flatten_nested_functions(&mut inner.body),
        Stmt::Block(body) => {
            for inner in body {
                flatten_nested_functions(inner);
            }
        }
        Stmt::VarDecl(_) | Stmt::Return(_) | Stmt::Expr(_) => {}
    }
}

fn flatten_function_body(body: &mut Vec<Stmt>) {
    if body.is_empty() {
        return;
    }
    let original = std::mem::take(body);
    let count = original.len();
    let mut hoisted: Vec<Stmt> = Vec::new();
    let mut normalized: Vec<Stmt> = Vec::with_capacity(count);
    for stmt in original {
        normalized.push(normalize_declaration(stmt, &mut hoisted));
    }

    let mut dispatcher = Stmt::Block(vec![assign_state(negative_one())]);
    for (index, stmt) in normalized.into_iter().enumerate().rev() {
        let is_last = index + 1 == count;
        let case_body = if matches!(stmt, Stmt::Return(_)) {
            vec![stmt]
        } else {
            let next_state = if is_last {
                negative_one()
            } else {
                Expr::Number((index + 1) as f64)
            };
            vec![stmt, assign_state(next_state)]
        };
        let condition = Expr::Binary(Box::new(BinaryExpr {
            operator: BinOp::StrictEq,
            left: Expr::Ident(STATE_NAME.to_string()),
            right: Expr::Number(index as f64),
        }));
        dispatcher = Stmt::If(IfStmt {
            condition,
            consequent: Box::new(Stmt::Block(case_body)),
            alternate: Some(Box::new(dispatcher)),
        });
    }

    let while_condition = Expr::Binary(Box::new(BinaryExpr {
        operator: BinOp::StrictNotEq,
        left: Expr::Ident(STATE_NAME.to_string()),
        right: negative_one(),
    }));

    body.extend(hoisted);
    body.push(Stmt::VarDecl(VarDecl {
        kind: VarKind::Let,
        name: STATE_NAME.to_string(),
        init: Some(Expr::Number(0.0)),
    }));
    body.push(Stmt::While(WhileStmt {
        condition: while_condition,
        body: Box::new(Stmt::Block(vec![dispatcher])),
    }));
}

fn normalize_declaration(stmt: Stmt, hoisted: &mut Vec<Stmt>) -> Stmt {
    match stmt {
        Stmt::VarDecl(decl) => {
            let hoisted_kind = match decl.kind {
                VarKind::Const => VarKind::Let,
                other => other,
            };
            hoisted.push(Stmt::VarDecl(VarDecl {
                kind: hoisted_kind,
                name: decl.name.clone(),
                init: None,
            }));
            match decl.init {
                Some(value) => Stmt::Expr(Expr::Assign(Box::new(AssignExpr {
                    operator: AssignOp::Assign,
                    target: decl.name,
                    value,
                }))),
                None => Stmt::Expr(Expr::Number(0.0)),
            }
        }
        other => other,
    }
}

fn assign_state(value: Expr) -> Stmt {
    Stmt::Expr(Expr::Assign(Box::new(AssignExpr {
        operator: AssignOp::Assign,
        target: STATE_NAME.to_string(),
        value,
    })))
}

fn negative_one() -> Expr {
    Expr::Unary(Box::new(UnaryExpr {
        operator: UnOp::Neg,
        argument: Expr::Number(1.0),
    }))
}
