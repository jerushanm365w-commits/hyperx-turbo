use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub trait HxtLanguageBridge: Send + Sync {
    fn language_name(&self) -> &'static str;
    fn initialize(&mut self) -> Result<()>;
    fn execute_code(&self, code: &str, sandbox: &RustSecurityShield) -> Result<String>;
}

/// 6 மொழிகளுக்கும் இடையே Variables & Data பகிரும் பாதுகாப்பான மெமரி பெட்டகம்
#[derive(Clone, Default)]
pub struct SharedMemoryVault {
    pub variables: Arc<Mutex<HashMap<String, String>>>,
}

impl SharedMemoryVault {
    pub fn new() -> Self {
        Self {
            variables: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn set(&self, key: &str, val: &str) {
        if let Ok(mut map) = self.variables.lock() {
            map.insert(key.to_string(), val.to_string());
        }
    }

    /// கோடில் உள்ள $var_name இடங்களை உண்மையான மதிப்பால் மாற்றும் (Cross-Language Data Injection)
    pub fn inject_variables(&self, code: &str) -> String {
        let mut resolved = code.to_string();
        if let Ok(map) = self.variables.lock() {
            for (k, v) in map.iter() {
                let placeholder = format!("${}", k);
                resolved = resolved.replace(&placeholder, v);
            }
        }
        resolved
    }
}

/// அனைத்து ஆப்களையும் பாதுகாக்கும் Rust Memory & Sandbox கவசம்
pub struct RustSecurityShield {
    pub max_memory_bytes: usize,
}

impl RustSecurityShield {
    pub fn new_strict(max_mb: usize) -> Self {
        Self {
            max_memory_bytes: max_mb * 1024 * 1024,
        }
    }

    pub fn validate_memory_boundary(&self, data_size: usize) -> Result<()> {
        if data_size > self.max_memory_bytes {
            anyhow::bail!("[SECURITY BLOCK] Memory limit exceeded!");
        }
        Ok(())
    }
}
