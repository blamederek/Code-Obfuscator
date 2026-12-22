use obfuscator_engine::ast::*;
use obfuscator_engine::parse;

#[test]
fn parses_variable_declaration_with_initializer() {
    let program = parse("let total = 42;").unwrap();
    assert_eq!(program.body.len(), 1);
    match &program.body[0] {
        Stmt::VarDecl(decl) => {
            assert_eq!(decl.kind, VarKind::Let);
            assert_eq!(decl.name, "total");
            assert_eq!(decl.init, Some(Expr::Number(42.0)));
        }
        other => panic!("expected VarDecl, got {:?}", other),
    }
}

#[test]
fn parses_binary_precedence() {
    let program = parse("const result = 2 + 3 * 4;").unwrap();
    match &program.body[0] {
        Stmt::VarDecl(decl) => match decl.init.as_ref().unwrap() {
            Expr::Binary(expr) => {
                assert_eq!(expr.operator, BinOp::Add);
                assert_eq!(expr.left, Expr::Number(2.0));
                match &expr.right {
                    Expr::Binary(inner) => {
                        assert_eq!(inner.operator, BinOp::Mul);
                        assert_eq!(inner.left, Expr::Number(3.0));
                        assert_eq!(inner.right, Expr::Number(4.0));
                    }
                    other => panic!("expected nested Binary, got {:?}", other),
                }
            }
            other => panic!("expected Binary, got {:?}", other),
        },
        other => panic!("expected VarDecl, got {:?}", other),
    }
}

#[test]
fn parses_function_declaration() {
    let source = r#"
        function add(a, b) {
            return a + b;
        }
    "#;
    let program = parse(source).unwrap();
    match &program.body[0] {
        Stmt::FuncDecl(func) => {
            assert_eq!(func.name, "add");
            assert_eq!(func.params, vec!["a".to_string(), "b".to_string()]);
            assert_eq!(func.body.len(), 1);
            assert!(matches!(func.body[0], Stmt::Return(_)));
        }
        other => panic!("expected FuncDecl, got {:?}", other),
    }
}

#[test]
fn parses_if_else_statement() {
    let source = r#"
        if (x > 0) {
            y = 1;
        } else {
            y = -1;
        }
    "#;
    let program = parse(source).unwrap();
    match &program.body[0] {
        Stmt::If(stmt) => {
            assert!(matches!(stmt.condition, Expr::Binary(_)));
            assert!(stmt.alternate.is_some());
        }
        other => panic!("expected If, got {:?}", other),
    }
}

#[test]
fn parses_while_loop() {
    let program = parse("while (n > 0) { n--; }").unwrap();
    assert!(matches!(program.body[0], Stmt::While(_)));
}

#[test]
fn parses_for_loop_with_update_expression() {
    let source = "for (let i = 0; i < 10; i++) { total += i; }";
    let program = parse(source).unwrap();
    match &program.body[0] {
        Stmt::For(stmt) => {
            assert!(stmt.init.is_some());
            assert!(stmt.condition.is_some());
            match stmt.update.as_ref().unwrap() {
                Expr::Update(update) => {
                    assert_eq!(update.operator, UpdateOp::Increment);
                    assert!(!update.prefix);
                    assert_eq!(update.target, "i");
                }
                other => panic!("expected Update, got {:?}", other),
            }
        }
        other => panic!("expected For, got {:?}", other),
    }
}

#[test]
fn parses_string_literal_with_escapes() {
    let program = parse(r#"let message = "line one\nline two";"#).unwrap();
    match &program.body[0] {
        Stmt::VarDecl(decl) => {
            assert_eq!(decl.init, Some(Expr::Str("line one\nline two".to_string())));
        }
        other => panic!("expected VarDecl, got {:?}", other),
    }
}

#[test]
fn parses_logical_and_call_expression() {
    let program = parse("let ok = isValid(key) && length > 0;").unwrap();
    match &program.body[0] {
        Stmt::VarDecl(decl) => match decl.init.as_ref().unwrap() {
            Expr::Logical(expr) => {
                assert_eq!(expr.operator, LogicalOp::And);
                assert!(matches!(expr.left, Expr::Call(_)));
            }
            other => panic!("expected Logical, got {:?}", other),
        },
        other => panic!("expected VarDecl, got {:?}", other),
    }
}

#[test]
fn parses_compound_assignment() {
    let program = parse("sum += value;").unwrap();
    match &program.body[0] {
        Stmt::Expr(Expr::Assign(expr)) => {
            assert_eq!(expr.operator, AssignOp::AddAssign);
            assert_eq!(expr.target, "sum");
        }
        other => panic!("expected Assign expression statement, got {:?}", other),
    }
}

#[test]
fn reports_unterminated_string_literal() {
    let error = parse("let a = \"unterminated;").unwrap_err();
    assert!(error.message.contains("unterminated string literal"));
}

#[test]
fn reports_unexpected_token() {
    let error = parse("let 123abc = 1;").unwrap_err();
    assert!(error.message.contains("expected identifier"));
}

#[test]
fn reports_invalid_assignment_target() {
    let error = parse("1 + 1 = 2;").unwrap_err();
    assert!(error.message.contains("left-hand side of assignment"));
}
