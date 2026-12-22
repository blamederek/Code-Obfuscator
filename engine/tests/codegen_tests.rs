use obfuscator_engine::codegen::generate;
use obfuscator_engine::parse;

fn roundtrip(source: &str) -> String {
    let program = parse(source).unwrap();
    let printed = generate(&program);
    let reparsed = parse(&printed).unwrap_or_else(|err| {
        panic!("generated code failed to re-parse: {}\n---\n{}\n---", err, printed)
    });
    assert_eq!(program, reparsed, "AST changed across a print/reparse cycle:\n{}", printed);
    printed
}

#[test]
fn roundtrips_variable_declaration() {
    roundtrip("let total = 42;");
}

#[test]
fn roundtrips_nested_binary_precedence() {
    let printed = roundtrip("const result = (2 + 3) * 4;");
    assert!(printed.contains("(2 + 3) * 4"));
}

#[test]
fn roundtrips_function_with_loop() {
    roundtrip(
        r#"
        function fibonacci(n) {
            let a = 0;
            let b = 1;
            for (let i = 0; i < n; i++) {
                let next = a + b;
                a = b;
                b = next;
            }
            return a;
        }
        "#,
    );
}

#[test]
fn roundtrips_if_else_chain() {
    roundtrip(
        r#"
        if (x > 0) {
            y = 1;
        } else if (x < 0) {
            y = -1;
        } else {
            y = 0;
        }
        "#,
    );
}

#[test]
fn roundtrips_bitwise_and_shift_operators() {
    let printed = roundtrip("let mask = (a | b) & (c ^ d) << 2;");
    assert!(printed.contains("|"));
    assert!(printed.contains("<<"));
}

#[test]
fn does_not_merge_adjacent_unary_minus_into_decrement() {
    let printed = roundtrip("let x = - -5;");
    assert!(!printed.contains("--5"));
}

#[test]
fn does_not_merge_unary_minus_with_prefix_decrement() {
    let printed = roundtrip("let x = - --y;");
    assert!(!printed.contains("---"));
}

#[test]
fn roundtrips_string_escapes() {
    let printed = roundtrip(r#"let message = "quote: \" backslash: \\ newline: \n";"#);
    assert!(printed.contains("\\\""));
    assert!(printed.contains("\\\\"));
    assert!(printed.contains("\\n"));
}

#[test]
fn roundtrips_compound_assignment_and_calls() {
    roundtrip("total += add(1, 2 * 3);");
}
