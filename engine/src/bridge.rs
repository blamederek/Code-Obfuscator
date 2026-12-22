use crate::codegen;
use crate::metrics;
use crate::parse;
use crate::passes::{self, PassOptions};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct ObfuscateOptions {
    mangle_identifiers: bool,
    encode_strings: bool,
    obfuscate_constants: bool,
    inject_dead_code: bool,
    flatten_control_flow: bool,
    seed: u32,
}

impl Default for ObfuscateOptions {
    fn default() -> Self {
        Self {
            mangle_identifiers: false,
            encode_strings: false,
            obfuscate_constants: false,
            inject_dead_code: false,
            flatten_control_flow: false,
            seed: 1,
        }
    }
}

impl From<ObfuscateOptions> for PassOptions {
    fn from(options: ObfuscateOptions) -> Self {
        Self {
            mangle_identifiers: options.mangle_identifiers,
            encode_strings: options.encode_strings,
            obfuscate_constants: options.obfuscate_constants,
            inject_dead_code: options.inject_dead_code,
            flatten_control_flow: options.flatten_control_flow,
            seed: options.seed,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MetricsOutput {
    original_bytes: usize,
    obfuscated_bytes: usize,
    original_entropy: f64,
    obfuscated_entropy: f64,
    entropy_increase: f64,
}

impl From<metrics::Metrics> for MetricsOutput {
    fn from(value: metrics::Metrics) -> Self {
        Self {
            original_bytes: value.original_bytes,
            obfuscated_bytes: value.obfuscated_bytes,
            original_entropy: value.original_entropy,
            obfuscated_entropy: value.obfuscated_entropy,
            entropy_increase: value.entropy_increase,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ObfuscateResponse {
    success: bool,
    obfuscated_code: String,
    original_ast: serde_json::Value,
    obfuscated_ast: serde_json::Value,
    metrics: Option<MetricsOutput>,
    error: Option<String>,
}

pub fn run_obfuscate(source: &str, options_json: &str) -> String {
    let options: ObfuscateOptions = if options_json.trim().is_empty() {
        ObfuscateOptions::default()
    } else {
        match serde_json::from_str(options_json) {
            Ok(value) => value,
            Err(error) => return error_response(&format!("invalid options: {}", error)),
        }
    };

    let program = match parse(source) {
        Ok(program) => program,
        Err(diagnostic) => return error_response(&diagnostic.to_string()),
    };

    let original_ast = serde_json::to_value(&program).unwrap_or(serde_json::Value::Null);
    let pass_options: PassOptions = options.into();
    let output = passes::apply(program, &pass_options);
    let obfuscated_ast = serde_json::to_value(&output.program).unwrap_or(serde_json::Value::Null);

    let mut obfuscated_code = codegen::generate(&output.program);
    if let Some(header) = &output.runtime_header {
        obfuscated_code = format!("{}\n{}", header, obfuscated_code);
    }

    let computed_metrics = metrics::compute(source, &obfuscated_code);

    let response = ObfuscateResponse {
        success: true,
        obfuscated_code,
        original_ast,
        obfuscated_ast,
        metrics: Some(computed_metrics.into()),
        error: None,
    };
    serde_json::to_string(&response)
        .unwrap_or_else(|_| error_response("failed to serialize response"))
}

fn error_response(message: &str) -> String {
    let response = ObfuscateResponse {
        success: false,
        obfuscated_code: String::new(),
        original_ast: serde_json::Value::Null,
        obfuscated_ast: serde_json::Value::Null,
        metrics: None,
        error: Some(message.to_string()),
    };
    serde_json::to_string(&response).unwrap_or_else(|_| {
        "{\"success\":false,\"obfuscatedCode\":\"\",\"error\":\"internal error\"}".to_string()
    })
}

#[wasm_bindgen]
pub fn obfuscate(source: &str, options_json: &str) -> String {
    run_obfuscate(source, options_json)
}
