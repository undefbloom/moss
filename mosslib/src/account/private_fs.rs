use crate::{Error, Result};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::{
    fs::{DirBuilder, OpenOptions},
    io::Write,
    path::Path,
};

const EMPTY_DB_CONTENT: &[u8] = b"{\"accounts\":[]}";

/// Make sure 'path' exists as a file readably only by its owner,
/// creating missing parent directories.
pub(super) fn ensure_private_db_file(path: &Path) -> Result<()> {
    // Ensure parent folder exists
    if let Some(parent) = path.parent() {
        DirBuilder::new()
            .recursive(true)
            .create(parent)
            .map_err(|src| Error::Io {
                path: parent.into(),
                source: src,
            })?;
    }

    let mut options = OpenOptions::new();
    options.write(true).truncate(false).create(true);

    // Set permission mode to exclude group and everyone from any access
    #[cfg(unix)]
    options.mode(0o600);

    // Check if file exists
    let exists = path.exists();

    // Open file
    let mut file = options.open(path).map_err(|src| Error::Io {
        path: path.into(),
        source: src,
    })?;

    // If the file did not exist, populate with empty database
    if !exists {
        file.write_all(EMPTY_DB_CONTENT).map_err(|src| Error::Io {
            path: path.into(),
            source: src,
        })?;
    }

    // The above permission mode only applies to newly created files,
    // so here an existing one is checked and tightened if needed
    #[cfg(unix)]
    if file
        .metadata()
        .map_err(|src| Error::Io {
            path: path.into(),
            source: src,
        })?
        .permissions()
        .mode()
        & 0o077
        != 0
    {
        use std::{fs::Permissions, os::unix::fs::PermissionsExt};

        file.set_permissions(Permissions::from_mode(0o600))
            .map_err(|src| Error::Io {
                path: path.into(),
                source: src,
            })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{self, File},
        io::Read,
    };
    use tempfile::tempdir;

    #[test]
    fn creates_file_and_missing_parents() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("test/dir/accounts.json");

        ensure_private_db_file(&path).unwrap();

        // Check if file has been created
        assert!(path.is_file());

        // Read file contents
        let mut file = File::open(path).unwrap();
        let mut content: Vec<u8> = Vec::new();

        file.read_to_end(&mut content).unwrap();

        // Check if contents are equal to empty db
        assert_eq!(content, EMPTY_DB_CONTENT);
    }

    #[test]
    fn is_idempotent_and_keeps_contents() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("accounts.json");

        ensure_private_db_file(&path).unwrap();
        fs::write(&path, b"account").unwrap();
        ensure_private_db_file(&path).unwrap();

        assert_eq!(fs::read(&path).unwrap(), b"account");
    }

    #[test]
    fn fails_when_parent_is_a_file() {
        let tmp = tempdir().unwrap();
        let blocker = tmp.path().join("blocker");
        fs::write(&blocker, b"").unwrap();

        assert!(ensure_private_db_file(&blocker.join("accounts.json")).is_err());
    }

    #[cfg(unix)]
    mod unix {
        use super::*;

        fn mode_of(path: &Path) -> u32 {
            fs::metadata(path).unwrap().permissions().mode() & 0o777
        }

        #[test]
        fn new_file_is_0600() {
            let tmp = tempdir().unwrap();
            let path = tmp.path().join("accounts.json");

            ensure_private_db_file(&path).unwrap();
            assert_eq!(mode_of(&path), 0o600);
        }

        #[test]
        fn loose_existing_file_is_tightened() {
            let tmp = tempdir().unwrap();
            let path = tmp.path().join("accounts.json");
            fs::write(&path, b"account").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

            ensure_private_db_file(&path).unwrap();

            assert_eq!(mode_of(&path), 0o600);
            assert_eq!(fs::read(&path).unwrap(), b"account");
        }

        #[test]
        fn already_private_file_is_unchanged() {
            let tmp = tempdir().unwrap();
            let path = tmp.path().join("accounts.json");
            ensure_private_db_file(&path).unwrap();

            ensure_private_db_file(&path).unwrap();
            assert_eq!(mode_of(&path), 0o600);
        }
    }
}
