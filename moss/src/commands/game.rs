use anyhow::Context;
use clap::{Subcommand, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "kebab-case")]
pub(crate) enum Loader {
    Vanilla,
}

impl From<Loader> for mosslib::game::defs::Loader {
    fn from(value: Loader) -> Self {
        match value {
            Loader::Vanilla => Self::Vanilla,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "kebab-case")]
pub(crate) enum Channel {
    /// Major stable releases (Vanilla only)
    Release,
    /// Snapshots and Pre-Releases (Vanilla only)
    Snapshot,
    /// Beta versions (Vanilla only)
    Beta,
    /// Alpha versions (Vanilla only)
    Alpha,
    /// Stable versions (Modded only)
    Stable,
    /// Unstable versions (Modded only)
    Unstable,
}

impl From<Channel> for mosslib::game::defs::Channel {
    fn from(value: Channel) -> Self {
        match value {
            Channel::Release => Self::Release,
            Channel::Snapshot => Self::Snapshot,
            Channel::Beta => Self::Beta,
            Channel::Alpha => Self::Alpha,
            Channel::Stable => Self::Stable,
            Channel::Unstable => Self::Unstable,
        }
    }
}

#[derive(Debug, Subcommand)]
pub(crate) enum GameCommand {
    /// Search all available game versions online
    Search {
        /// The search query string
        #[arg(value_delimiter = ',')]
        filters: Vec<String>,
        /// Include snapshots in the list
        #[arg(short = 'c', long, value_delimiter = ',')]
        channels: Vec<Channel>,
        /// Limits the number of shown results
        #[arg(short = 'n', long, default_value_t = usize::MAX)]
        limit: usize,
        /// Specifies what loader versions to search
        #[arg(short = 'l', long, default_value = "vanilla")]
        loader: Loader,
    },
    /// List all installed game versions present in the local store
    List,
}

pub(crate) fn run(cmd: GameCommand) -> anyhow::Result<()> {
    match cmd {
        GameCommand::Search {
            filters: query,
            channels,
            limit,
            loader,
        } => search(query, channels, limit, loader),
        GameCommand::List => todo!(),
    }
}

/// Temporary
struct DownloadHandler {}

/// Temporary
impl mosslib::handler::Download for DownloadHandler {
    fn on_progress(&mut self, count: u32, total_count: u32, size: u32, total_size: u32) {
        println!(
            "[Download Handler] Count: {count}, Total Count: {total_count}, Size: {size}, Total Size: {total_size}"
        );
    }
}

fn search(
    filters: Vec<String>,
    channels: Vec<Channel>,
    limit: usize,
    loader: Loader,
) -> anyhow::Result<()> {
    let mut handler = DownloadHandler {};
    let versions = mosslib::game::search(
        &mut handler,
        &mosslib::game::search::Args {
            filters,
            channels: channels.iter().map(|c| (*c).into()).collect(),
            limit,
            loader: loader.into(),
        },
    )
    .context("error during game search")?;

    if versions.is_empty() {
        println!("No matches found");
        return Ok(());
    }

    let mut table_builder = tabled::builder::Builder::new();
    table_builder.push_record(["Name", "Channel", "Release Time"]);

    for version in versions {
        table_builder.push_record([
            version.name,
            version.channel,
            format!("{}", version.release_time.format("%Y/%m/%d %H:%M")),
        ]);
    }

    let mut table = table_builder.build();
    table.with(tabled::settings::Style::blank());
    println!("{}", table);

    Ok(())
}
