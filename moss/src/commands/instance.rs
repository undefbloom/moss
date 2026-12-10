use clap::Subcommand;

use crate::model::{Channel, Loader};

#[derive(Debug, Subcommand)]
pub(crate) enum InstanceCommand {
    /// Create a new instance
    Add {
        /// Name of the new instance
        name: String,
        /// What loader the instance should use
        #[arg(short = 'l', long, default_value = "vanilla")]
        loader: Loader,
        /// What loader version to use (You can find the version with 'moss game search')
        #[arg(short = 'v', long)]
        version: Option<String>,
    },
    /// List instances
    List,
}

pub(crate) fn run(cmd: InstanceCommand) -> anyhow::Result<()> {
    match cmd {
        InstanceCommand::Add {
            name,
            loader,
            version,
        } => {
            println!(
                "[PLACEHOLDER] Name: {name}, Loader: {:?}, Version: {:?}",
                loader, version
            );
            todo!();
        }
        InstanceCommand::List => todo!(),
    }
}
