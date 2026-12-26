// MARK: Content
// region:      -- Content

use crate::{Error, Result};
use std::io::ErrorKind;
#[cfg(unix)]
use std::{
    fs::OpenOptions,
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
        ensure_file(&accounts_path, true, EMPTY_DB_CONTENT)?;
        Ok(accounts_path)
    }

    pub fn instances(&self) -> Result<PathBuf> {
        let instances_path = self.root.join("instances/");
        ensure_dir(&instances_path)?;
        Ok(instances_path)
    }
}

/// Makes sure that a directory exists
///
/// # Arguments
///
/// - `path` (`&Path`) - Absolute path to the target directory
///
/// # Errors
///
/// - `Error::PathNotAbsolute` - Path is not absolute
/// - `Error::Io` - IO Errors mapped from `std::io:Error`sure_dir();
fn ensure_dir(path: &Path) -> Result<()> {
    // Guard against non absolute and empty paths
    if !path.is_absolute() {
        return Err(Error::PathNotAbsolute { path: path.into() });
    }

    // Does nothing if the directory is already present
    std::fs::create_dir_all(path).map_err(|source| Error::Io {
        path: path.into(),
        source,
    })
}

/// Makes sure that a file exists
///
/// # Arguments
///
/// - `path` (`&Path`) - Absolute path to the target file
/// - `private` (`bool`) - (Unix only) If `true` the file will be created or converted to permission 0o600
/// - `empty_content` (`&[u8]`) - Raw buffer that will be inserted into the newly created file, if the target did not exist before
///
/// # Errors
///
/// - `Error::PathNotAbsolute` - Path is not absolute
/// - `Error::Io` - IO Errors mapped from `std::io:Error`sure_dir();
fn ensure_file(path: &Path, private: bool, empty_content: &[u8]) -> Result<()> {
    // Guard against non absolute paths
    if !path.is_absolute() {
        return Err(Error::PathNotAbsolute {
            path: path.to_owned(),
        });
    }

    // Predefine lambda to map `std::io::Error` to `Error:Io`
    let io_err = |source| Error::Io {
        path: path.into(),
        source,
    };

    let mut options = OpenOptions::new();
    options.write(true);

    #[cfg(unix)]
    if private {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    // Try to create new file with `empty_content`, skipped over when already exists
    match options.clone().create_new(true).open(path) {
        Ok(mut file) => file.write_all(empty_content).map_err(io_err)?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(io_err(e)),
    }

    let file = options.open(path).map_err(io_err)?;

    // Set permissions to 0o600 for already existing file as well
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
            .map_err(io_err)?;
    }

    Ok(())
}

// endregion:   -- Content

// MARK: Tests
// region:      -- Tests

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

// endregion:   -- Tests
