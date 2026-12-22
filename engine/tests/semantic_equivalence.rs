use obfuscator_engine::bridge::run_obfuscate;
use serde_json::Value;
use std::io::Write;
use std::process::Command;

const PRINT_SHIM: &str = "function print(value) { console.log(value); }\n";

const LICENSE_KEY_CHECK: &str = r#"
function checkLicense(partA, partB, partC, partD) {
    let checksum = partA * 7 + partB * 5 + partC * 3 + partD;
    if (checksum % 11 === 0) {
        return true;
    } else {
        return false;
    }
}

let validOne = checkLicense(11, 0, 0, 0);
let validTwo = checkLicense(3, 1, 4, 1);
print(validOne);
print(validTwo);
"#;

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
print(result);
"#;

const STRING_VALIDATION: &str = r#"
function isAllowedRole(role) {
    if (role === "admin" || role === "editor" || role === "viewer") {
        return true;
    } else {
        return false;
    }
}

let roleOne = isAllowedRole("admin");
let roleTwo = isAllowedRole("guest");
print(roleOne);
print(roleTwo);
"#;

fn run_node(source: &str) -> String {
    let mut path = std::env::temp_dir();
    let unique = format!(
        "obfuscator_engine_test_{}_{}.js",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    path.push(unique);
    {
        let mut file = std::fs::File::create(&path).expect("create temp js file");
        file.write_all(source.as_bytes()).expect("write temp js file");
    }
    let output = Command::new("node")
        .arg(&path)
        .output()
        .expect("failed to run node, is it installed?");
    std::fs::remove_file(&path).ok();
    assert!(
        output.status.success(),
        "node execution failed:\nstdout: {}\nstderr: {}\nsource:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
        source
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn assert_equivalent(preset_name: &str, source: &str, options_json: &str) {
    let original_output = run_node(&format!("{}{}", PRINT_SHIM, source));

    let response_json = run_obfuscate(source, options_json);
    let response: Value = serde_json::from_str(&response_json).expect("valid JSON response");
    assert_eq!(
        response["success"], true,
        "{} failed to obfuscate with options {}: {:?}",
        preset_name, options_json, response["error"]
    );
    let obfuscated_code = response["obfuscatedCode"].as_str().unwrap();

    let obfuscated_output = run_node(&format!("{}{}", PRINT_SHIM, obfuscated_code));

    assert_eq!(
        original_output, obfuscated_output,
        "{} diverged under options {}\n--- obfuscated code ---\n{}",
        preset_name, options_json, obfuscated_code
    );
}

const PRESETS: &[(&str, &str)] = &[
    ("license_key_check", LICENSE_KEY_CHECK),
    ("fibonacci_and_loops", FIBONACCI_AND_LOOPS),
    ("string_validation", STRING_VALIDATION),
];

const SINGLE_PASS_OPTIONS: &[(&str, &str)] = &[
    ("mangle_only", r#"{"mangleIdentifiers":true}"#),
    ("strings_only", r#"{"encodeStrings":true}"#),
    ("constants_only", r#"{"obfuscateConstants":true,"seed":7}"#),
    ("deadcode_only", r#"{"injectDeadCode":true,"seed":3}"#),
    ("flatten_only", r#"{"flattenControlFlow":true}"#),
    (
        "all_passes",
        r#"{"mangleIdentifiers":true,"encodeStrings":true,"obfuscateConstants":true,"injectDeadCode":true,"flattenControlFlow":true,"seed":42}"#,
    ),
];

#[test]
fn every_preset_is_behaviorally_identical_under_every_pass_combination() {
    for (preset_name, source) in PRESETS {
        for (options_name, options_json) in SINGLE_PASS_OPTIONS {
            assert_equivalent(&format!("{preset_name}/{options_name}"), source, options_json);
        }
    }
}

#[test]
fn invalid_source_reports_a_clean_error_without_panicking() {
    let response_json = run_obfuscate("let x = ;", r#"{"mangleIdentifiers":true}"#);
    let response: Value = serde_json::from_str(&response_json).expect("valid JSON response");
    assert_eq!(response["success"], false);
    assert!(response["error"].as_str().unwrap().len() > 0);
}
