use crate::{
    game::defs::{Channel, Loader},
    handler::{self, Adapter},
};
use chrono::{DateTime, FixedOffset};

/// Temporary
pub struct GameVersion {
    pub name: String,
    pub channel: String,
    pub release_time: DateTime<FixedOffset>,
}

pub struct Args {
    pub filters: Vec<String>,
    pub channels: Vec<Channel>,
    pub limit: usize,
    pub loader: Loader,
}

impl Args {
    fn match_filter(&self, haystack: &str) -> bool {
        self.filters.is_empty() || self.filters.iter().any(|s| haystack.contains(s))
    }

    fn match_channel(&self, channel: Channel) -> bool {
        self.channels.is_empty() || self.channels.contains(&channel)
    }
}

pub fn search(
    handler: &mut impl handler::Download,
    args: &Args,
) -> crate::Result<Vec<GameVersion>> {
    let mut handler = Adapter(handler);
    let manifest = portablemc::moj::Manifest::request(&mut handler)?;

    let mut remaining = args.limit;
    let mut result: Vec<GameVersion> = Vec::new();

    for version in manifest.iter() {
        if remaining == 0 {
            break;
        }

        if !args.match_filter(version.name()) {
            continue;
        }

        let (channel, channel_name) = match version.channel() {
            portablemc::base::VersionChannel::Release => (Channel::Release, "Release"),
            portablemc::base::VersionChannel::Snapshot => (Channel::Snapshot, "Snapshot"),
            portablemc::base::VersionChannel::Beta => (Channel::Beta, "Beta"),
            portablemc::base::VersionChannel::Alpha => (Channel::Alpha, "Alpha"),
        };

        if !args.match_channel(channel) {
            continue;
        }

        result.push(GameVersion {
            name: version.name().into(),
            channel: channel_name.into(),
            release_time: version.release_time().to_owned(),
        });

        remaining -= 1;
    }

    Ok(result)
}
