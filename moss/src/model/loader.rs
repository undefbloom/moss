use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "kebab-case")]
pub(crate) enum Loader {
    Vanilla,
}

impl From<Loader> for mosslib::model::Loader {
    fn from(value: Loader) -> Self {
        match value {
            Loader::Vanilla => Self::Vanilla,
        }
    }
}
