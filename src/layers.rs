use color_eyre::eyre::{Context, Result, eyre};
use log::{info, warn};
use serde_json::Value as JsonValue;
use std::{
    fs,
    path::{Path, PathBuf},
};
use yaml_serde::Value;

use crate::{convert::json_to_yaml, data};
use devcongen::{KeyStore, Section, render_template};

pub fn resolve_layer_path(section: &Section, reference: &str) -> Result<PathBuf> {
    let reference = reference.trim();
    if reference.is_empty() {
        return Err(eyre!("Layer reference is empty."));
    }

    let provided = if reference.starts_with('/')
        || reference.starts_with("./")
        || reference.starts_with("../")
    {
        Ok(PathBuf::from(reference))
    } else {
        data::find_file(section, reference)
    };

    match provided {
        Ok(path) => Ok(path.canonicalize()?),
        Err(e) => Err(e.wrap_err(format!(
            "Layer reference '{reference}' for '{section}' could not be resolved"
        ))),
    }
}

pub fn read_layer_file(path: &Path, vars: &KeyStore) -> Result<Value> {
    let template = fs::read_to_string(path)
        .wrap_err_with(|| format!("Failed to read layer file '{}'", path.display()))?;
    let text = render_template(&template, vars)?;

    match path.extension().and_then(|ext| ext.to_str()) {
        Some("json") => {
            let json = serde_json::from_str::<JsonValue>(&text)
                .wrap_err_with(|| format!("Invalid JSON in layer '{}'", path.display()))?;
            Ok(json_to_yaml(json))
        }
        Some("yaml" | "yml") => yaml_serde::from_str::<Value>(&text)
            .wrap_err_with(|| format!("Invalid YAML in layer '{}'", path.display())),
        _ => yaml_serde::from_str::<Value>(&text)
            .wrap_err_with(|| format!("Invalid YAML in layer '{}'", path.display())),
    }
}

pub fn get_layer_references(obj: &mut Value, section: &Section) -> Result<Vec<PathBuf>> {
    // look for layers or use the object itself if "layers" key is not present
    let references = devcongen::pop(obj, "layers").unwrap_or_else(|_| obj.clone());
    match references {
        Value::Sequence(items) => {
            let mut result = Vec::new();
            for item in items {
                if let Value::String(s) = item {
                    let full = resolve_layer_path(section, &s)?;
                    info!("- found '{}': {}", s, full.display());
                    result.push(full);
                } else {
                    return Err(eyre!("layers entries must be strings."));
                }
            }
            Ok(result)
        }
        Value::Null => {
            warn!("No layers found for section '{}'", section);
            Ok(Vec::new())
        }
        _ => Err(eyre!("layers must be a sequence.")),
    }
}

pub fn section_layers_and_tweaks(
    section: &mut Value,
    section_type: Section,
    vars: &KeyStore,
) -> Result<(Vec<Value>, Value)> {
    let files = get_layer_references(section, &section_type)?;

    let mut layers = Vec::new();
    for path in files {
        layers.push(read_layer_file(&path, vars)?);
    }
    Ok((layers, section.clone()))
}
