use crate::error::Result;
use serde::{de::DeserializeOwned, Serialize};
use std::fs::File;
use std::path::Path;

pub struct Persistence;

impl Persistence {
    pub fn save<T: Serialize, P: AsRef<Path>>(data: &T, path: P) -> Result<()> {
        let file = File::create(path)?;
        serde_json::to_writer_pretty(file, data)?;
        Ok(())
    }

    pub fn load<T: DeserializeOwned, P: AsRef<Path>>(path: P) -> Result<T> {
        let file = File::open(path)?;
        let data = serde_json::from_reader(file)?;
        Ok(data)
    }
}
