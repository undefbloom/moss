use anyhow::Context;
use clap::Subcommand;
use mosslib::instance::Instances;

use crate::model::Loader;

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

pub(crate) fn run(cmd: InstanceCommand, instances: Instances) -> anyhow::Result<()> {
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
        InstanceCommand::List => list(instances),
    }
}

fn list(instances: Instances) -> anyhow::Result<()> {
    let records = instances
        .list()
        .context("could not list instance records")?;
    let mut table_builder = tabled::builder::Builder::new();
    table_builder.push_record(["UUID", "Current gen", "Next gen"]);
    let mut counter: i32 = 0;

    for rec in records {
        table_builder.push_record([
            rec.uuid.to_string(),
            rec.current_gen.to_string(),
            rec.next_gen.to_string(),
        ]);
        counter += 1;
    }

    if counter > 0 {
        let mut table = table_builder.build();
        table.with(tabled::settings::Style::blank());

        println!("{}", table);
    } else {
        println!("No instances present yet");
    }
    Ok(())
}
