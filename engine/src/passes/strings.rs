use crate::ast::*;
use std::collections::HashMap;

pub const TABLE_NAME: &str = "_0xStrTbl";
pub const DECODER_NAME: &str = "_0xDecodeStr";

pub struct StringEncodingOutput {
    pub runtime_header: String,
}

pub fn encode_strings(program: &mut Program) -> Option<StringEncodingOutput> {
    let mut table: Vec<String> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for stmt in &mut program.body {
        transform_stmt(stmt, &mut table, &mut seen);
    }
    if table.is_empty() {
        return None;
    }
    Some(StringEncodingOutput {
        runtime_header: build_header(&table),
    })
}

fn transform_stmt(stmt: &mut Stmt, table: &mut Vec<String>, seen: &mut HashMap<String, usize>) {
    match stmt {
        Stmt::VarDecl(decl) => {
            if let Some(init) = &mut decl.init {
                transform_expr(init, table, seen);
            }
        }
        Stmt::FuncDecl(func) => {
            for inner in &mut func.body {
                transform_stmt(inner, table, seen);
            }
        }
        Stmt::If(stmt) => {
            transform_expr(&mut stmt.condition, table, seen);
            transform_stmt(&mut stmt.consequent, table, seen);
            if let Some(alternate) = &mut stmt.alternate {
                transform_stmt(alternate, table, seen);
            }
        }
        Stmt::While(stmt) => {
            transform_expr(&mut stmt.condition, table, seen);
            transform_stmt(&mut stmt.body, table, seen);
        }
        Stmt::For(stmt) => {
            if let Some(init) = &mut stmt.init {
                transform_stmt(init, table, seen);
            }
            if let Some(condition) = &mut stmt.condition {
                transform_expr(condition, table, seen);
            }
            if let Some(update) = &mut stmt.update {
                transform_expr(update, table, seen);
            }
            transform_stmt(&mut stmt.body, table, seen);
        }
        Stmt::Return(stmt) => {
            if let Some(argument) = &mut stmt.argument {
                transform_expr(argument, table, seen);
            }
        }
        Stmt::Block(body) => {
            for inner in body {
                transform_stmt(inner, table, seen);
            }
        }
        Stmt::Expr(expr) => transform_expr(expr, table, seen),
    }
}

fn transform_expr(expr: &mut Expr, table: &mut Vec<String>, seen: &mut HashMap<String, usize>) {
    match expr {
        Expr::Str(value) => {
            let index = *seen.entry(value.clone()).or_insert_with(|| {
                table.push(value.clone());
                table.len() - 1
            });
            *expr = Expr::Call(Box::new(CallExpr {
                callee: Expr::Ident(DECODER_NAME.to_string()),
                arguments: vec![Expr::Number(index as f64)],
            }));
        }
        Expr::Assign(assign) => transform_expr(&mut assign.value, table, seen),
        Expr::Binary(binary) => {
            transform_expr(&mut binary.left, table, seen);
            transform_expr(&mut binary.right, table, seen);
        }
        Expr::Logical(logical) => {
            transform_expr(&mut logical.left, table, seen);
            transform_expr(&mut logical.right, table, seen);
        }
        Expr::Unary(unary) => transform_expr(&mut unary.argument, table, seen),
        Expr::Call(call) => {
            transform_expr(&mut call.callee, table, seen);
            for argument in &mut call.arguments {
                transform_expr(argument, table, seen);
            }
        }
        Expr::Grouping(inner) => transform_expr(inner, table, seen),
        Expr::Number(_) | Expr::Bool(_) | Expr::Null | Expr::Ident(_) | Expr::Update(_) => {}
    }
}

fn encode_hex(value: &str) -> String {
    value.chars().map(|ch| format!("{:04x}", ch as u32)).collect()
}

fn build_header(table: &[String]) -> String {
    let entries: Vec<String> = table
        .iter()
        .map(|entry| format!("\"{}\"", encode_hex(entry)))
        .collect();
    format!(
        "var {table_name} = [{entries}];\nfunction {decoder_name}(index) {{\n  var hex = {table_name}[index];\n  var result = \"\";\n  for (var cursor = 0; cursor < hex.length; cursor += 4) {{\n    result += String.fromCharCode(parseInt(hex.substr(cursor, 4), 16));\n  }}\n  return result;\n}}\n",
        table_name = TABLE_NAME,
        decoder_name = DECODER_NAME,
        entries = entries.join(", "),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn repeated_identical_strings_share_one_table_entry() {
        let mut program = parse(r#"let a = "same"; let b = "same"; let c = "different";"#).unwrap();
        let output = encode_strings(&mut program).unwrap();
        let needle = format!("\"{}\"", encode_hex("same"));
        let occurrences = output.runtime_header.matches(needle.as_str()).count();
        assert_eq!(occurrences, 1);
    }

    #[test]
    fn programs_without_strings_produce_no_header() {
        let mut program = parse("let a = 1 + 2;").unwrap();
        assert!(encode_strings(&mut program).is_none());
    }

    #[test]
    fn decoder_round_trips_through_node() {
        let mut program = parse(r#"print("hello"); print("world");"#).unwrap();
        let output = encode_strings(&mut program).unwrap();
        let body = crate::codegen::generate(&program);
        let source = format!(
            "function print(value) {{ console.log(value); }}\n{}\n{}",
            output.runtime_header, body
        );
        let mut path = std::env::temp_dir();
        path.push(format!("strings_test_{}.js", std::process::id()));
        std::fs::write(&path, &source).unwrap();
        let result = std::process::Command::new("node").arg(&path).output().unwrap();
        std::fs::remove_file(&path).ok();
        assert!(result.status.success());
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert_eq!(stdout.trim(), "hello\nworld");
    }
}
