mod convert;
mod data;
mod layers;
mod merge;
mod spec;

use std::{env, path::PathBuf};

use clap::Parser;
use color_eyre::Result;
use log::info;

use crate::spec::Spec;

#[derive(Clone, Debug, Parser)]
#[clap(version, author)]
pub struct Arguments {
    /// YAML spec file
    pub spec: String,

    /// Target directory for generated devcontainer files.
    #[arg(long, default_value = ".")]
    pub target: PathBuf,

    /// Overwrite an existing target directory.
    #[arg(short, long, default_value_t = false)]
    pub force: bool,

    /// Reseed the data directory.
    #[arg(short, long, default_value_t = false, hide = true)]
    pub reseed: bool,
}

fn main() -> Result<()> {
    let args = Arguments::parse();
    env_logger::builder()
        .filter_level(log::LevelFilter::Debug)
        .init();
    info!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    color_eyre::install()?;
    data::populate(args.reseed)?;

    let spec = Spec::collect(&args.spec)?;
    spec.write_to(&args.target, args.force)?;
    info!("Generated devcontainer spec in {}", args.target.display());
    Ok(())
}
