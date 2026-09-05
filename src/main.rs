use std::{io::Write, path::PathBuf};

use askama::Template;
use clap::Parser;

#[derive(clap::ValueEnum, Clone, Debug, Default)]
#[allow(non_camel_case_types)]
pub enum Language {
    #[default]
    rs,
    py,
    cc,
    uv,
    node,
}

/// Tool for generating devcontainer files
#[derive(Clone, Parser, Debug, Default)]
#[clap(version, author)]
pub struct Arguments {
    /// main programming language of the project
    #[clap(default_value = "rs")]
    pub lang: Language,

    /// name of the project
    #[clap(default_value = "")]
    pub name: String,

    /// target directory for the devcontainer files
    #[clap(long, default_value = ".devcontainer")]
    pub target: PathBuf,

    /// overwrite existing files in the target directory
    #[clap(short, long, default_value_t = false)]
    pub force: bool,
}

#[derive(Template)]
#[template(path = "Dockerfile.jinja2")]
struct Dockerfile {
    name: String,
    lang: Language,
}

#[derive(Template)]
#[template(path = "env.jinja2")]
struct Env {
    lang: Language,
}

#[derive(Template)]
#[template(path = "compose.jinja2")]
struct Compose<'a> {
    name: String,
    services: &'a [&'a str],
}

#[derive(Template)]
#[template(path = "devcontainer.jinja2")]
struct Devcontainer<'a> {
    name: &'a str,
    lang: Language,
    service: Option<&'a str>,
}

fn get_path(dir: &PathBuf, filename: &str) -> anyhow::Result<PathBuf> {
    if !dir.exists() {
        std::fs::create_dir_all(&dir)?;
    }
    Ok(dir.join(filename))
}

fn write<T: Template>(filename: &PathBuf, content: &T) -> anyhow::Result<()> {
    let mut file = std::fs::File::create(filename)?;
    let rendered_content = content.render()?;
    file.write_all(rendered_content.as_bytes())?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut args = Arguments::parse();

    if args.target.exists() {
        if !args.force {
            return Err(anyhow::anyhow!(
                "Target directory '{}' already exists. Use --force to overwrite.",
                args.target.display()
            ));
        } else {
            std::fs::remove_dir_all(&args.target)?;
        }
    }

    if args.name.is_empty() {
        args.name = std::env::current_dir()?
            .file_name()
            .and_then(|n| n.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "app".to_string());
        println!(
            "Project name not specified. Using current directory name as project name: {}",
            args.name
        );
    }

    let dockerfile = Dockerfile {
        name: args.name.clone(),
        lang: args.lang.clone(),
    };
    write(
        &get_path(&args.target.join(&args.name), "Dockerfile")?,
        &dockerfile,
    )?;

    let env = Env {
        lang: args.lang.clone(),
    };
    write(&get_path(&args.target, "devcontainer.env")?, &env)?;

    let compose = Compose {
        name: args.name.clone(),
        services: &vec![args.name.as_str()],
    };
    write(&get_path(&args.target, "compose.yml")?, &compose)?;

    let devcontainer = Devcontainer {
        name: args.name.as_str(),
        lang: args.lang.clone(),
        service: Some(&args.name),
    };
    write(
        &get_path(&args.target.join("main-container"), "devcontainer.json")?,
        &devcontainer,
    )?;

    println!(
        "Devcontainer files for {:?} generated in {}",
        args.lang,
        args.target.display()
    );
    println!("You can now open the project in a devcontainer environment.");

    Ok(())
}
