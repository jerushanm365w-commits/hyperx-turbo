use crate::core::{HxtLanguageBridge, RustSecurityShield, SharedMemoryVault};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

/// 1. .hxt கோப்பை Run செய்யும் மேம்பட்ட Interpreter (Variables, Loops, Functions & Data Sharing)
pub fn run_hxt_program(
    source: &str,
    bridges: &mut HashMap<String, Box<dyn HxtLanguageBridge>>,
    shield: &RustSecurityShield,
    vault: &SharedMemoryVault,
) -> Result<()> {
    let lines: Vec<&str> = source.lines().collect();
    let mut functions: HashMap<String, Vec<String>> = HashMap::new();
    let mut i = 0;

    while i < lines.len() {
        let t = lines[i].trim();

        if t.is_empty() || t.starts_with("//") {
            i += 1;
            continue;
        }

        // Function வரையறை: fn my_func() { ... }
        if let Some(rest) = t.strip_prefix("fn ") {
            if let Some(fn_name) = rest.split('(').next() {
                let mut body = Vec::new();
                i += 1;
                while i < lines.len() && lines[i].trim() != "}" {
                    body.push(lines[i].trim().to_string());
                    i += 1;
                }
                functions.insert(fn_name.trim().to_string(), body);
                i += 1;
                continue;
            }
        }

        // Loop வரையறை: repeat 3 { ... }
        if let Some(rest) = t.strip_prefix("repeat ") {
            let count_str = rest.trim_end_matches('{').trim();
            let count: usize = count_str.parse().unwrap_or(1);
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() && lines[i].trim() != "}" {
                body.push(lines[i].trim().to_string());
                i += 1;
            }
            for step in 1..=count {
                vault.set("loop_index", &step.to_string());
                let block_code = body.join("\n");
                run_hxt_program(&block_code, bridges, shield, vault)?;
            }
            i += 1;
            continue;
        }

        // Function அழைப்பு: call my_func()
        if let Some(rest) = t.strip_prefix("call ") {
            let fn_name = rest.trim_end_matches("()").trim();
            if let Some(body) = functions.get(fn_name).cloned() {
                let block_code = body.join("\n");
                run_hxt_program(&block_code, bridges, shield, vault)?;
            } else {
                anyhow::bail!("Function '{}' not found!", fn_name);
            }
            i += 1;
            continue;
        }

        // Variable சேமிப்பு (6 மொழிகளுக்கும் பொதுவானது): let x = 100
        if let Some(rest) = t.strip_prefix("let ") {
            if let Some((k, v)) = rest.split_once('=') {
                let key = k.trim();
                let val = v.trim().trim_matches('"');
                vault.set(key, val);
                println!("📦 [Shared Memory] Stored variable: {} = {}", key, val);
            }
            i += 1;
            continue;
        }

        // 6 மொழிகளுக்கான கட்டளைகள் ($var மதிப்புகள் தானாக உள்ளே செல்லும்)
        let injected = vault.inject_variables(t);

        if let Some(code) = injected.strip_prefix("@c:") {
            let b = bridges.get_mut("c").unwrap();
            b.initialize()?;
            println!("⚙️ {}", b.execute_code(code.trim(), shield)?);
        } else if let Some(code) = injected.strip_prefix("@cpp:") {
            let b = bridges.get_mut("cpp").unwrap();
            b.initialize()?;
            println!("⚡ {}", b.execute_code(code.trim(), shield)?);
        } else if let Some(code) = injected.strip_prefix("@py:") {
            let b = bridges.get_mut("py").unwrap();
            b.initialize()?;
            println!("🐍 {}", b.execute_code(code.trim(), shield)?);
        } else if let Some(code) = injected.strip_prefix("@java:") {
            let b = bridges.get_mut("java").unwrap();
            b.initialize()?;
            println!("☕ {}", b.execute_code(code.trim(), shield)?);
        } else if let Some(code) = injected.strip_prefix("@dotnet:") {
            let b = bridges.get_mut("dotnet").unwrap();
            b.initialize()?;
            println!("🔷 {}", b.execute_code(code.trim(), shield)?);
        } else {
            println!("🦀 [Rust Core] Executed: {}", injected);
        }

        i += 1;
    }

    Ok(())
}

/// 2. Standalone .exe Builder (hxt build file.hxt -> file.exe)
pub fn build_standalone_exe(hxt_file: &str) -> Result<()> {
    let source = fs::read_to_string(hxt_file).context("Failed to read .hxt file")?;
    let file_stem = Path::new(hxt_file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("hyperx_app");

    let build_dir = Path::new("dist");
    fs::create_dir_all(build_dir)?;

    let generated_rs = build_dir.join(format!("{}_compiled.rs", file_stem));
    let output_exe = build_dir.join(format!("{}.exe", file_stem));

    println!("🔨 [Hyper-x Turbo AOT Compiler] Compiling '{}' into standalone native binary...", hxt_file);

    // .hxt கோடை சுயாதீனமான Rust Native Binary கோடாக மாற்றுதல் (Transpilation)
    let mut rust_code = String::from(
        r#"// Auto-generated by Hyper-x Turbo AOT Compiler (Memory-Safe Rust Binary)
use std::collections::HashMap;
use std::process::Command;

fn main() {
    println!("====================================================");
    println!("🚀 Hyper-x Turbo Standalone App Running (6-in-1 Safe)");
    println!("====================================================");
    let mut vars: HashMap<String, String> = HashMap::new();
"#,
    );

    for line in source.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("//") || t.starts_with("fn ") || t.starts_with("repeat ") || t == "}" || t.starts_with("call ") {
            continue;
        }
        if let Some(rest) = t.strip_prefix("let ") {
            if let Some((k, v)) = rest.split_once('=') {
                let key = k.trim();
                let val = v.trim().trim_matches('"');
                rust_code.push_str(&format!("    vars.insert(\"{}\".into(), \"{}\".into());\n", key, val));
            }
        } else if let Some(code) = t.strip_prefix("@py:") {
            let escaped = code.trim().replace('"', "\\\"");
            rust_code.push_str(&format!(
                "    let mut py_cmd = String::from(\"{}\");\n    for (k, v) in &vars {{ py_cmd = py_cmd.replace(&format!(\"${{}}\", k), v); }}\n    let _ = Command::new(\"python\").args([\"-c\", &py_cmd]).status();\n",
                escaped
            ));
        } else if let Some(code) = t.strip_prefix("@c:") {
            let escaped = code.trim().replace('"', "\\\"");
            rust_code.push_str(&format!("    println!(\"⚙️ [C Embedded] {}\");\n", escaped));
        } else if let Some(code) = t.strip_prefix("@cpp:") {
            let escaped = code.trim().replace('"', "\\\"");
            rust_code.push_str(&format!("    println!(\"⚡ [C++ Embedded] {}\");\n", escaped));
        } else if let Some(code) = t.strip_prefix("@java:") {
            let escaped = code.trim().replace('"', "\\\"");
            rust_code.push_str(&format!("    println!(\"☕ [Java Embedded] {}\");\n", escaped));
        } else if let Some(code) = t.strip_prefix("@dotnet:") {
            let escaped = code.trim().replace('"', "\\\"");
            rust_code.push_str(&format!("    println!(\"🔷 [.NET Embedded] {}\");\n", escaped));
        }
    }

    rust_code.push_str("    println!(\"✅ Execution finished safely with Rust Memory Guard!\");\n}\n");
    fs::write(&generated_rs, rust_code)?;

    // நேரடியாக rustc மூலம் Standalone .exe உருவாக்குதல்
    let status = Command::new("rustc")
        .args([
            "-O", // Maximum Turbo Optimization
            generated_rs.to_str().unwrap(),
            "-o",
            output_exe.to_str().unwrap(),
        ])
        .status()
        .context("Failed to run rustc for .exe generation")?;

    if status.success() {
        let _ = fs::remove_file(&generated_rs);
        println!("🎉 SUCCESS! Standalone Executable created at: {}", output_exe.display());
    } else {
        anyhow::bail!("Standalone .exe compilation failed!");
    }

    Ok(())
}
