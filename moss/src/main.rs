use std::str::FromStr;

use anyhow::Context;
use clap::Parser;
use uuid::Uuid;

use crate::{
    cli::{Args, Commands},
    paths::Paths,
};
use mosslib::{Mosslib, MosslibConfig};

mod cli;
mod commands;
mod config;
mod constants;
mod handler;
mod model;
mod paths;

// pub(crate) use config::Config;

fn main() -> anyhow::Result<()> {
    let paths = Paths::new(/*None*/)?;
    // let config = Config::load(&paths.config_file, &paths.root)?;

    let mosslib = Mosslib::new(MosslibConfig {
        root_data_path: paths.root,
        msa_client_id: Uuid::from_str(constants::MSA_CLIENT_ID)
            .context("Invalid Microsoft Authentication Client ID")?,
    })?;

    let cli = Args::parse();

    match cli.cmd {
        Commands::Account(cmd) => commands::account::run(cmd, mosslib.accounts),
        Commands::Game(cmd) => commands::game::run(cmd),
        Commands::Instance(cmd) => commands::instance::run(cmd, mosslib.instances),
    }
}
