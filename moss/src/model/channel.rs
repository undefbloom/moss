use clap::ValueEnum;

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

impl From<Channel> for mosslib::model::Channel {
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
