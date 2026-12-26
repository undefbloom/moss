use crate::{Error, Result};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::{
    fs::{DirBuilder, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

const EMPTY_DB_CONTENT: &[u8] = b"{\"accounts\":[]}";

#[derive(Clone)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    pub fn new(root: PathBuf) -> Result<Self> {
        ensure_dir(&root)?;
        Ok(Self { root })
    }

    pub fn accounts(&self) -> Result<PathBuf> {
        let accounts_path = self.root.join("accounts.json");
        ensure_private_db_file(&accounts_path)?;
        Ok(accounts_path)
    }

    pub fn instances(&self) -> Result<PathBuf> {
        let instances_path = self.root.join("instances/");
        ensure_dir(&instances_path)?;
        Ok(instances_path)
    }
}

/// Makes sure a directory exists
fn ensure_dir(path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(Error::CannotEnsureDirPathsIsNotAbsolute {
            path: path.to_owned(),
        });
    }

    if path.is_empty() || path.is_file() || path.is_symlink() {
        return Err(Error::CannotEnsureDirPathsIsNotDir {
            path: path.to_owned(),
        });
    }

    Ok(DirBuilder::new()
        .recursive(true)
        .create(path)
        .map_err(|src| Error::Io {
            path: path.to_owned(),
            source: src,
        })?)
}

// TODO: Refactor this function
/// Make sure 'path' exists as a file readably only by its owner,
/// creating missing parent directories.
pub(super) fn ensure_private_db_file(path: &Path) -> Result<()> {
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

// TODO: Rewrite tests to make more sense than these (These are the old ones shimmed to work with the new structure)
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
        let root = tempdir().unwrap().path().to_owned();
        let datadir = DataDir::new(root).unwrap();
        let path = datadir.accounts().unwrap();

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
        let root = tempdir().unwrap().path().to_owned();
        let datadir = DataDir::new(root.clone()).unwrap();
        let path = datadir.accounts().unwrap();

        fs::write(&path, b"account").unwrap();

        let datadir = DataDir::new(root).unwrap();
        let path = datadir.accounts().unwrap();

        assert_eq!(fs::read(&path).unwrap(), b"account");
    }

    #[test]
    fn fails_when_parent_is_a_file() {
        let root = tempdir().unwrap().path().to_owned();
        ensure_dir(&root).unwrap();

        let blocker = root.join("blocker");
        fs::write(&blocker, b"").unwrap();

        assert!(DataDir::new(blocker).is_err());
    }

    #[cfg(unix)]
    mod unix {
        use std::{os::unix::fs::PermissionsExt, path::Path};

        use super::*;

        fn mode_of(path: &Path) -> u32 {
            fs::metadata(path).unwrap().permissions().mode() & 0o777
        }

        #[test]
        fn new_file_is_0600() {
            let root = tempdir().unwrap().path().to_owned();
            let datadir = DataDir::new(root).unwrap();
            let path = datadir.accounts().unwrap();

            assert_eq!(mode_of(&path), 0o600);
        }

        #[test]
        fn loose_existing_file_is_tightened() {
            let root = tempdir().unwrap().path().to_owned();
            let datadir = DataDir::new(root.clone()).unwrap();
            let path = datadir.accounts().unwrap();

            fs::write(&path, b"account").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

            let datadir = DataDir::new(root).unwrap();
            let path = datadir.accounts().unwrap();

            assert_eq!(mode_of(&path), 0o600);
            assert_eq!(fs::read(&path).unwrap(), b"account");
        }
    }
}
