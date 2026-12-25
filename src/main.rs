mod bridges;
mod compiler;
mod core;

use anyhow::Result;
use bridges::{CPythonBridge, RealCBridge, RealCppBridge, RealDotNetBridge, RealJavaBridge};
use compiler::{build_standalone_exe, run_hxt_program};
use core::{HxtLanguageBridge, RustSecurityShield, SharedMemoryVault};
use std::collections::HashMap;
use std::{env, fs};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    // --version அல்லது -v கட்டளை (rustc --version போல)
    if args.len() == 2 && (args[1] == "--version" || args[1] == "-v") {
        println!("hxt 0.2.0 (Hyper-x Turbo 6-in-1 Polyglot Compiler - Rust Memory Safe)");
        return Ok(());
    }

    if args.len() < 3 {
        println!("Hyper-x Turbo (hxt) 0.2.0");
        println!("Usage:");
        println!("  hxt --version         -> Show Hyper-x Turbo compiler version");
        println!("  hxt run <file.hxt>    -> Run .hxt with 6-in-1 Live Engines");
        println!("  hxt build <file.hxt>  -> Compile .hxt into Standalone .exe");
        return Ok(());
    }

    match args[1].as_str() {
        "run" => {
            let shield = RustSecurityShield::new_strict(512);
            let vault = SharedMemoryVault::new();
            let mut bridges: HashMap<String, Box<dyn HxtLanguageBridge>> = HashMap::new();
            bridges.insert("c".to_string(), Box::new(RealCBridge));
            bridges.insert("cpp".to_string(), Box::new(RealCppBridge));
            bridges.insert("py".to_string(), Box::new(CPythonBridge));
            bridges.insert("java".to_string(), Box::new(RealJavaBridge));
            bridges.insert("dotnet".to_string(), Box::new(RealDotNetBridge));

            let content = fs::read_to_string(&args[2])?;
            println!("🚀 [Hyper-x Turbo 6-in-1] Rust Security Shield & Shared Memory Active!\n");
            run_hxt_program(&content, &mut bridges, &shield, &vault)?;
        }
        "build" => {
            build_standalone_exe(&args[2])?;
        }
        _ => {
            println!("Unknown command '{}'. Use 'run', 'build', or '--version'.", args[1]);
        }
    }

    Ok(())
}
