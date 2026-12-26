pub mod account;
pub mod game;
pub mod handler;
pub mod instance;
pub mod model;

mod datadir;
mod error;

use std::path::PathBuf;

pub use error::{Error, Result};
use uuid::Uuid;

use crate::{account::Accounts, datadir::DataDir, instance::Instances};

pub struct MosslibConfig {
    pub root_data_path: PathBuf,
    pub msa_client_id: Uuid,
}

pub struct Mosslib {
    pub accounts: Accounts,
    pub instances: Instances,
}

impl Mosslib {
    pub fn new(config: MosslibConfig) -> Result<Self> {
        let datadir = DataDir::new(config.root_data_path)?;

        Ok(Self {
            accounts: Accounts::new(datadir.clone(), config.msa_client_id)?,
            instances: Instances::new(datadir)?,
        })
    }
}
