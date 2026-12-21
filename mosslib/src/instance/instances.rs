use serde::Deserialize;
use uuid::Uuid;

use crate::{Error, Result};
use std::{
    fs::{self, File},
    io::Read,
    path::PathBuf,
};

const RECORD_FILE_NAME: &str = "instance.toml";

pub struct InstancesConfig {
    pub instances_path: PathBuf,
}

#[derive(Deserialize)]
pub struct InstanceRecord {
    pub uuid: Uuid,
    pub current_gen: i32,
    pub next_gen: i32,
}

pub struct Instances {
    config: InstancesConfig,
}

impl Instances {
    pub fn new(config: InstancesConfig) -> Result<Self> {
        Ok(Self { config })
    }

    pub fn list(&self) -> Result<Vec<InstanceRecord>> {
        let mut records: Vec<InstanceRecord> = Vec::new();

        for entry in fs::read_dir(&self.config.instances_path).map_err(|src| Error::Io {
            path: self.config.instances_path.clone(),
            source: src,
        })? {
            let entry = entry.map_err(|src| Error::Io {
                path: self.config.instances_path.clone(),
                source: src,
            })?;

            if !entry.path().is_dir() {
                continue;
            }

            let instance_root = entry.path();
            let record_path = instance_root.join(RECORD_FILE_NAME);

            let mut raw_record: Vec<u8> = Vec::new();
            let mut record_file = File::open(&record_path).map_err(|src| Error::Io {
                path: record_path.clone(),
                source: src,
            })?;

            record_file
                .read_to_end(&mut raw_record)
                .map_err(|src| Error::Io {
                    path: record_path.clone(),
                    source: src,
                })?;

            let record: InstanceRecord =
                toml::from_slice(&raw_record).map_err(|src| Error::TomlDe(src))?;
            records.push(record);
        }

        Ok(records)
    }
}
