use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub(crate) enum InstanceCommand {
    /// Create a new instance
    Add,
    /// List instances
    List,
}

pub(crate) fn run(cmd: InstanceCommand) -> anyhow::Result<()> {
    match cmd {
        InstanceCommand::Add => todo!(),
        InstanceCommand::List => todo!(),
    }
}
