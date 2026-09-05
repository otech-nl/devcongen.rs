use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use color_eyre::eyre::{Context, Result, eyre};
use devcongen::Section;
use devcongen::render_template;
use log::info;
use log::warn;
use yaml_serde::{Mapping, Value};

use crate::layers;
use crate::merge::merge_yaml_values;
use devcongen::{KeyStore, get_key_values, map_get, render_key_values, write_text};

pub fn merge_section(spec: &Value, section_name: Section, vars: &KeyStore) -> Result<Value> {
    match map_get(spec, &section_name.to_string()) {
        Some(mut section) => {
            let (layers, tweaks) =
                layers::section_layers_and_tweaks(&mut section, section_name, vars)?;
            let mut merged = Value::Mapping(Mapping::new());
            for layer in layers {
                merged = merge_yaml_values(merged, layer);
            }
            info!("- merging tweaks");
            Ok(merge_yaml_values(merged, tweaks))
        }
        None => Ok(Value::Mapping(Mapping::new())),
    }
}

/// read and parse a spec file into a Value.
fn read_spec(spec: &str) -> Result<Value> {
    let path = layers::resolve_layer_path(&Section::Devcongen, spec)?;
    info!("Reading spec file from {}", path.display());
    let spec_text = fs::read_to_string(&path)
        .wrap_err_with(|| format!("Failed to read spec file '{}'", path.display()))?;
    yaml_serde::from_str(&spec_text).wrap_err_with(|| format!("Spec '{}' is not valid YAML.", spec))
}

/// get the project name from the spec, falling back to the current directory name or "app" if not specified.
fn get_project_name(vars: &KeyStore) -> String {
    vars.get("name").cloned().unwrap_or_else(|| {
        env::current_dir()
            .ok()
            .and_then(|dir| {
                dir.file_name()
                    .map(|name| name.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| "app".to_string())
    })
}

pub fn collect_dockerfiles(section: Option<Value>, vars: &KeyStore) -> Result<KeyStore> {
    match section {
        Some(section) => {
            let mut entries = HashMap::new();

            match section {
                Value::Mapping(mapping) => {
                    for (name, mut config) in mapping {
                        let name = match name {
                            Value::String(value) => value.clone(),
                            _ => {
                                return Err(eyre!("Dockerfile names in the spec must be strings."));
                            }
                        };
                        info!("* {name}");

                        // concat layers
                        let layers =
                            layers::get_layer_references(&mut config, &Section::Dockerfile)?;
                        let content = layers
                            .iter()
                            .map(fs::read_to_string)
                            .collect::<Result<Vec<String>, std::io::Error>>()?
                            .join("\n\n");
                        let instructions = devcongen::pop(&mut config, "instructions")
                            .unwrap_or_else(|_| Value::Sequence(Vec::new()));

                        // add instructions from spec
                        let mut text = render_template(&content, vars)?;
                        if let Value::Sequence(items) = instructions {
                            info!("- adding instructions from spec");
                            let _ = writeln!(text, "\n");
                            for item in items {
                                if let Value::String(instr) = item {
                                    let _ = writeln!(text, "{instr}");
                                }
                            }
                        }

                        entries.insert(name, text);
                    }
                }
                _ => return Err(eyre!("The dockerfile section must be a mapping")),
            }

            Ok(entries)
        }
        None => Ok(HashMap::new()),
    }
}

pub struct Spec {
    env: String,
    devcontainer: String,
    compose: String,
    dockerfiles: KeyStore,
}

impl Spec {
    pub fn collect(spec: &str) -> Result<Self> {
        info!("========== Collection phase ==========");
        let spec = read_spec(spec)?;
        let mut vars = get_key_values(&spec, "vars");
        let project_name = get_project_name(&vars);
        info!("Project name '{project_name}'");

        info!("Collecting devcontainer files");
        let devcontainer = merge_section(&spec, Section::Devcontainer, &vars)?;
        let devcontainer_str = serde_json::to_string_pretty(&devcontainer)?;

        info!("Collecting Dockerfiles");
        let dockerfiles = map_get(&spec, &Section::Dockerfile.to_string());
        let dockerfiles_str = collect_dockerfiles(dockerfiles, &vars)?;

        info!("Collecting compose files");
        let dockerfile = dockerfiles_str.keys().next().cloned().unwrap_or_else(|| {
            vars.get("name")
                .unwrap_or(&"unknown".to_string())
                .to_string()
        });
        vars.insert("dockerfile".to_string(), dockerfile);
        let compose = merge_section(&spec, Section::Compose, &vars)?;
        let compose_str = yaml_serde::to_string(&compose)?;

        info!("Collecting environment file");
        let env = get_key_values(&spec, "env");
        let env_str = render_key_values(&env);

        Ok(Self {
            // spec: spec_path.to_path_buf(),
            // name: project_name,
            // vars,
            devcontainer: devcontainer_str,
            compose: compose_str,
            env: env_str,
            dockerfiles: dockerfiles_str,
        })
    }

    pub fn write_to(&self, target: &Path, force: bool) -> Result<()> {
        info!("========== Writing phase ==========");
        let target = target.join(".devcontainer");
        if target.exists() {
            if force {
                warn!(
                    "Overwriting existing target directory at {}",
                    target.display()
                );
                fs::remove_dir_all(&target)?;
            } else {
                return Err(eyre!(
                    "Target directory '{}' already exists. Use --force to overwrite.",
                    target.display()
                ));
            }
        }
        info!("Writing to {}", target.display());
        fs::create_dir_all(&target)?;

        write_text(&target.join("devcontainer.env"), &self.env)?;
        write_text(&target.join("compose.yml"), &self.compose)?;
        write_text(
            &target.join("main-container").join("devcontainer.json"),
            &self.devcontainer,
        )?;

        for (name, content) in &self.dockerfiles {
            let dockerfile_path = target.join(name).join("Dockerfile");
            write_text(&dockerfile_path, content)?;
        }

        Ok(())
    }
}
