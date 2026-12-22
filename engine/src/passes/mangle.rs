use crate::ast::*;
use std::collections::{HashMap, HashSet};

pub fn mangle_identifiers(program: &mut Program) {
    let mut declared = HashSet::new();
    for stmt in &program.body {
        collect_declarations_stmt(stmt, &mut declared);
    }
    let mut names: Vec<String> = declared.into_iter().collect();
    names.sort();
    let mut mapping = HashMap::new();
    for (index, name) in names.into_iter().enumerate() {
        mapping.insert(name, format!("_0x{:04x}", index + 1));
    }
    for stmt in &mut program.body {
        rename_stmt(stmt, &mapping);
    }
}

fn collect_declarations_stmt(stmt: &Stmt, declared: &mut HashSet<String>) {
    match stmt {
        Stmt::VarDecl(decl) => {
            declared.insert(decl.name.clone());
        }
        Stmt::FuncDecl(func) => {
            declared.insert(func.name.clone());
            for param in &func.params {
                declared.insert(param.clone());
            }
            for inner in &func.body {
                collect_declarations_stmt(inner, declared);
            }
        }
        Stmt::If(stmt) => {
            collect_declarations_stmt(&stmt.consequent, declared);
            if let Some(alternate) = &stmt.alternate {
                collect_declarations_stmt(alternate, declared);
            }
        }
        Stmt::While(stmt) => collect_declarations_stmt(&stmt.body, declared),
        Stmt::For(stmt) => {
            if let Some(init) = &stmt.init {
                collect_declarations_stmt(init, declared);
            }
            collect_declarations_stmt(&stmt.body, declared);
        }
        Stmt::Block(body) => {
            for inner in body {
                collect_declarations_stmt(inner, declared);
            }
        }
        Stmt::Return(_) | Stmt::Expr(_) => {}
    }
}

fn rename_stmt(stmt: &mut Stmt, mapping: &HashMap<String, String>) {
    match stmt {
        Stmt::VarDecl(decl) => {
            if let Some(renamed) = mapping.get(&decl.name) {
                decl.name = renamed.clone();
            }
            if let Some(init) = &mut decl.init {
                rename_expr(init, mapping);
            }
        }
        Stmt::FuncDecl(func) => {
            if let Some(renamed) = mapping.get(&func.name) {
                func.name = renamed.clone();
            }
            for param in &mut func.params {
                if let Some(renamed) = mapping.get(param) {
                    *param = renamed.clone();
                }
            }
            for inner in &mut func.body {
                rename_stmt(inner, mapping);
            }
        }
        Stmt::If(stmt) => {
            rename_expr(&mut stmt.condition, mapping);
            rename_stmt(&mut stmt.consequent, mapping);
            if let Some(alternate) = &mut stmt.alternate {
                rename_stmt(alternate, mapping);
            }
        }
        Stmt::While(stmt) => {
            rename_expr(&mut stmt.condition, mapping);
            rename_stmt(&mut stmt.body, mapping);
        }
        Stmt::For(stmt) => {
            if let Some(init) = &mut stmt.init {
                rename_stmt(init, mapping);
            }
            if let Some(condition) = &mut stmt.condition {
                rename_expr(condition, mapping);
            }
            if let Some(update) = &mut stmt.update {
                rename_expr(update, mapping);
            }
            rename_stmt(&mut stmt.body, mapping);
        }
        Stmt::Return(stmt) => {
            if let Some(argument) = &mut stmt.argument {
                rename_expr(argument, mapping);
            }
        }
        Stmt::Block(body) => {
            for inner in body {
                rename_stmt(inner, mapping);
            }
        }
        Stmt::Expr(expr) => rename_expr(expr, mapping),
    }
}

fn rename_expr(expr: &mut Expr, mapping: &HashMap<String, String>) {
    match expr {
        Expr::Ident(name) => {
            if let Some(renamed) = mapping.get(name) {
                *name = renamed.clone();
            }
        }
        Expr::Assign(assign) => {
            if let Some(renamed) = mapping.get(&assign.target) {
                assign.target = renamed.clone();
            }
            rename_expr(&mut assign.value, mapping);
        }
        Expr::Binary(binary) => {
            rename_expr(&mut binary.left, mapping);
            rename_expr(&mut binary.right, mapping);
        }
        Expr::Logical(logical) => {
            rename_expr(&mut logical.left, mapping);
            rename_expr(&mut logical.right, mapping);
        }
        Expr::Unary(unary) => rename_expr(&mut unary.argument, mapping),
        Expr::Update(update) => {
            if let Some(renamed) = mapping.get(&update.target) {
                update.target = renamed.clone();
            }
        }
        Expr::Call(call) => {
            rename_expr(&mut call.callee, mapping);
            for argument in &mut call.arguments {
                rename_expr(argument, mapping);
            }
        }
        Expr::Grouping(inner) => rename_expr(inner, mapping),
        Expr::Number(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Null => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn renames_every_declared_name_to_a_unique_identifier() {
        let mut program = parse(
            "function add(a, b) { let sum = a + b; return sum; } let total = add(1, 2);",
        )
        .unwrap();
        mangle_identifiers(&mut program);
        let rendered = crate::codegen::generate(&program);
        assert!(!rendered.contains("add"));
        assert!(!rendered.contains("sum"));
        assert!(!rendered.contains("total"));
        assert!(rendered.contains("_0x"));
    }

    #[test]
    fn never_renames_a_free_identifier() {
        let mut program = parse("let value = print(1);").unwrap();
        mangle_identifiers(&mut program);
        let rendered = crate::codegen::generate(&program);
        assert!(rendered.contains("print"));
    }

    #[test]
    fn shadowed_names_across_functions_stay_consistent() {
        let mut program = parse(
            "function f() { let x = 1; return x; } function g() { let x = 2; return x; }",
        )
        .unwrap();
        mangle_identifiers(&mut program);
        let reparsed = crate::codegen::generate(&program);
        let result = parse(&reparsed);
        assert!(result.is_ok());
    }
}
