mod constants;
mod deadcode;
mod flatten;
mod mangle;
mod rng;
mod strings;

use crate::ast::Program;

#[derive(Debug, Clone, Copy)]
pub struct PassOptions {
    pub mangle_identifiers: bool,
    pub encode_strings: bool,
    pub obfuscate_constants: bool,
    pub inject_dead_code: bool,
    pub flatten_control_flow: bool,
    pub seed: u32,
}

impl Default for PassOptions {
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

pub struct PassOutput {
    pub program: Program,
    pub runtime_header: Option<String>,
}

pub fn apply(mut program: Program, options: &PassOptions) -> PassOutput {
    if options.mangle_identifiers {
        mangle::mangle_identifiers(&mut program);
    }
    let runtime_header = if options.encode_strings {
        strings::encode_strings(&mut program).map(|output| output.runtime_header)
    } else {
        None
    };
    if options.obfuscate_constants {
        constants::obfuscate_constants(&mut program, options.seed);
    }
    if options.inject_dead_code {
        deadcode::inject_dead_code(&mut program, options.seed.wrapping_add(1));
    }
    if options.flatten_control_flow {
        flatten::flatten_control_flow(&mut program);
    }
    PassOutput {
        program,
        runtime_header,
    }
}
