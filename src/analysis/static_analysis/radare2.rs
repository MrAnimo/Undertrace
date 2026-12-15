use std::path::Path;

use r2pipe::R2Pipe;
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

    #[error("Invalid hex column count: {0}. Expected 1..=256.")]
    InvalidHexColumns(usize),
}

pub struct Radare2Backend {
    r2: R2Pipe,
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

        let r2 = match R2Pipe::load_native(path_string.as_str()) {
            Ok(pipe) => pipe,
            Err(_) => {
                R2Pipe::spawn(path_string.as_str(), None)
                    .map_err(|error| {
                        Radare2Error::Initialization(error.to_string())
                    })?
            }
        };

        Ok(Self { r2 })
    }

    fn query_json(
        &mut self,
        command: &str,
    ) -> Result<Value, Radare2Error> {
        self.r2
            .cmdj(command)
            .map_err(|error| {
                Radare2Error::Communication(error.to_string())
            })
    }

    pub fn execute(
        &mut self,
        command: &str,
    ) -> Result<String, Radare2Error> {
        self.r2
            .cmd(command)
            .map_err(|error| {
                Radare2Error::Communication(error.to_string())
            })
    }

    pub fn set_hex_cols(
        &mut self,
        columns: usize,
    ) -> Result<(), Radare2Error> {
        if !(1..=256).contains(&columns) {
            return Err(
                Radare2Error::InvalidHexColumns(columns)
            );
        }

        self.execute(&format!("e hex.cols={columns}"))?;

        let output = self.execute("e hex.cols")?;

        let actual = output.trim().parse::<usize>()
            .map_err(|_| {
                Radare2Error::Communication(
                    format!(
                        "Unable to verify hex.cols: {:?}",
                        output
                    )
                )
            })?;

        if actual != columns {
            return Err(
                Radare2Error::Communication(
                    format!(
                        "Requested hex.cols={columns}, but Radare2 reported {actual}."
                    )
                )
            );
        }

        Ok(())
    }

    pub fn binary_info(&mut self) -> Result<Value, Radare2Error> {
        self.query_json("ij")
    }

    pub fn sections(&mut self) -> Result<Value, Radare2Error> {
        self.query_json("iSj")
    }

    pub fn close(&mut self) -> Result<(), Radare2Error> {
        self.r2.close();

        Ok(())
    }
}
