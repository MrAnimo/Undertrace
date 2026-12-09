use std::path::Path;

use r2pipe::R2;
use serde_json::Value;
use thiserror::Error;

use crate::domain::artifact::Artifact;

#[derive(Debug, Error)]
pub enum Radare2Error {
    #[error("Artifact file does not exist: {0}")]
    FileNotFound(String),

    #[error("Unable to initialize radare2: {0}")]
    Initialization(String),

    #[error("Radare2 communication error: {0}")]
    Communication(String),
}

pub struct Radare2Backend {
    r2: R2,
}

impl Radare2Backend {
    pub fn open(artifact: &Artifact) -> Result<Self, Radare2Error> {
        let path = Path::new(&artifact.path);

        if !path.is_file() {
            return Err(Radare2Error::FileNotFound(
                path.display().to_string(),
            ));
        }

        let path_string = path.to_string_lossy().into_owned();

        let r2 = R2::new(Some(path_string.as_str()))
            .map_err(|error| {
                Radare2Error::Initialization(error.to_string())
            })?;

        Ok(Self { r2 })
    }

    fn query_json(
        &mut self,
        command: &str,
    ) -> Result<Value, Radare2Error> {
        self.r2
            .send(command)
            .map_err(|error| {
                Radare2Error::Communication(error.to_string())
            })?;

        self.r2
            .recv_json()
            .map_err(|error| {
                Radare2Error::Communication(error.to_string())
            })
    }

    pub fn execute(
        &mut self,
        command: &str,
    ) -> Result<String, Radare2Error> {
        self.r2
            .send(command)
            .map_err(|error| {
                Radare2Error::Communication(error.to_string())
            })?;

        Ok(self.r2.recv())
    }

    pub fn binary_info(&mut self) -> Result<Value, Radare2Error> {
        self.query_json("ij")
    }

    pub fn sections(&mut self) -> Result<Value, Radare2Error> {
        self.query_json("iSj")
    }

    pub fn close(&mut self) -> Result<(), Radare2Error> {
        self.r2
            .close()
            .map_err(|error| {
                Radare2Error::Communication(error.to_string())
            })
    }
}
