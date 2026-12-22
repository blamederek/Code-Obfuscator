use obfuscator_engine::parse;

const FIBONACCI_AND_LOOPS: &str = r#"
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

let result = fibonacci(10);
"#;

fn main() {
    match parse(FIBONACCI_AND_LOOPS) {
        Ok(program) => println!("{:#?}", program),
        Err(diagnostic) => eprintln!("parse error: {}", diagnostic),
    }
}
