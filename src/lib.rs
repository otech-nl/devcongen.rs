use std::fmt::Write as _;
use std::{collections::HashMap, fs, io::Write, path::Path}; // import without risk of name clashing

use color_eyre::eyre::{Result, eyre};
use log::info;
use yaml_serde::Value;

#[derive(strum::EnumString, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum Section {
    Devcongen,
    Dockerfile,
    Compose,
    Devcontainer,
}

pub type KeyStore = HashMap<String, String>;

/// get the key value pairs, like vars and env
#[must_use]
pub fn get_key_values(spec: &Value, field: &str) -> KeyStore {
    map_get(spec, field)
        .and_then(|pairs| match pairs {
            Value::Mapping(mapping) => {
                let mut result = HashMap::new();
                for (key, value) in mapping {
                    if let (Value::String(k), Value::String(v)) = (key, value) {
                        result.insert(k.clone(), v.clone());
                    }
                }
                Some(result)
            }
            _ => None,
        })
        .unwrap_or_default()
}

#[must_use]
pub fn render_key_values(kvs: &KeyStore) -> String {
    let mut result = String::new();
    for (key, value) in kvs {
        let _ = writeln!(&mut result, "{key}={value}");
    }
    result
}

/// # Errors
/// - If the parent directory cannot be created.
/// - If the file cannot be created.
/// - If writing to the file fails.
pub fn write_text(path: &Path, content: &str) -> Result<()> {
    info!("Writing to {}", path.display());
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(path)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}

/// remove a field from a section and return its contents
///
/// # Errors
/// - If the object is not a mapping.
pub fn pop(obj: &mut Value, key: &str) -> Result<Value> {
    let key = Value::String(key.to_string());
    let value = match obj {
        Value::Mapping(mapping) => mapping.remove(&key).unwrap_or(Value::Null),
        _ => return Err(eyre!("Expected a mapping for pop.")),
    };
    Ok(value)
}

/// get a value from a mapping
#[must_use]
pub fn map_get(map: &Value, key: &str) -> Option<Value> {
    map.get(Value::String(key.to_string())).cloned()
}

/// render a template
pub fn render_template(template: &str, vars: &KeyStore) -> Result<String> {
    let mut env = minijinja::Environment::new();
    env.add_template("template", template)?;
    let template = env.get_template("template")?;
    Ok(template.render(vars)?)
}
