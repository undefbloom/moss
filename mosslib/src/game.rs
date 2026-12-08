use crate::handler::{self, Adapter};

pub enum Loader {
    Vanilla,
}

/// Temporary
pub struct GameVersion {
    pub name: String,
}

/// Temporary
impl From<portablemc::moj::ManifestVersion<'_>> for GameVersion {
    fn from(value: portablemc::moj::ManifestVersion) -> Self {
        Self {
            name: value.name().into(),
        }
    }
}

pub fn search(
    handler: &mut impl handler::Download,
    query: &str,
    loader: &Option<Loader>,
) -> crate::Result<Vec<GameVersion>> {
    let mut handler = Adapter(handler);
    let manifest = portablemc::moj::Manifest::request(&mut handler)?;

    Ok(manifest.iter().map(GameVersion::from).collect())
}
