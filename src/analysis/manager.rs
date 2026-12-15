use std::collections::HashMap;
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
    TryRecvError,
};
use std::thread::{self, JoinHandle};

use thiserror::Error;

use crate::analysis::static_analysis::radare2::{
    Radare2Backend,
};
use crate::domain::analysis::Analysis;
use crate::domain::artifact::Artifact;
use crate::domain::ids::AnalysisId;

#[derive(Debug, Error)]
pub enum Radare2ManagerError {
    #[error("A radare2 session already exists for this analysis.")]
    SessionAlreadyExists,

    #[error("No radare2 session exists for this analysis.")]
    SessionNotFound,

    #[error("Unable to communicate with the radare2 worker.")]
    WorkerUnavailable,

    #[error("Unable to create radare2 worker: {0}")]
    ThreadSpawn(String),

    #[error("Radare2 event channel disconnected.")]
    EventChannelDisconnected,
}

#[derive(Debug)]
pub enum Radare2Event {
    Ready {
        analysis_id: AnalysisId,
    },

    OpenFailed {
        analysis_id: AnalysisId,
        error: String,
    },

    CommandOutput {
        analysis_id: AnalysisId,
        command: String,
        output: String,
    },

    CommandFailed {
        analysis_id: AnalysisId,
        command: String,
        error: String,
    },

    HexColumnsUpdated {
        analysis_id: AnalysisId,
        columns: usize,
    },

    HexColumnsFailed {
        analysis_id: AnalysisId,
        columns: usize,
        error: String,
    },

    Closed {
        analysis_id: AnalysisId,
    },
}

enum WorkerCommand {
    Execute(String),
    SetHexColumns(usize),
    Close,
}

struct Radare2Worker {
    command_sender: Sender<WorkerCommand>,
    thread: Option<JoinHandle<()>>,
}

impl Radare2Worker {
    fn close(mut self) {
        let _ = self.command_sender.send(WorkerCommand::Close);

        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub struct Radare2Manager {
    workers: HashMap<AnalysisId, Radare2Worker>,
    event_sender: Sender<Radare2Event>,
    event_receiver: Receiver<Radare2Event>,
}

impl Default for Radare2Manager {
    fn default() -> Self {
        let (event_sender, event_receiver) = mpsc::channel();

        Self {
            workers: HashMap::new(),
            event_sender,
            event_receiver,
        }
    }
}

impl Radare2Manager {
    pub fn open_session(
        &mut self,
        analysis: &Analysis,
        artifact: Artifact,
    ) -> Result<(), Radare2ManagerError> {
        let analysis_id = analysis.id;

        if self.workers.contains_key(&analysis_id) {
            return Err(
                Radare2ManagerError::SessionAlreadyExists,
            );
        }

        let (command_sender, command_receiver) = mpsc::channel();

        let event_sender = self.event_sender.clone();

        let thread = thread::Builder::new()
            .name(format!("radare2-{}", analysis_id.0))
            .spawn(move || {
                let mut backend = match Radare2Backend::open(&artifact) {
                    Ok(backend) => backend,

                    Err(error) => {
                        let _ = event_sender.send(
                            Radare2Event::OpenFailed {
                                analysis_id,
                                error: error.to_string(),
                            },
                        );

                        return;
                    }
                };

                let _ = event_sender.send(
                    Radare2Event::Ready {
                        analysis_id,
                    },
                );

                while let Ok(command) = command_receiver.recv() {
                    match command {
                        WorkerCommand::Execute(command) => {
                            match backend.execute(&command) {
                                Ok(output) => {
                                    let _ = event_sender.send(
                                        Radare2Event::CommandOutput {
                                            analysis_id,
                                            command,
                                            output,
                                        },
                                    );
                                }

                                Err(error) => {
                                    let _ = event_sender.send(
                                        Radare2Event::CommandFailed {
                                            analysis_id,
                                            command,
                                            error: error.to_string(),
                                        },
                                    );
                                }
                            }
                        }

                        WorkerCommand::SetHexColumns(columns) => {
                            match backend.set_hex_cols(columns) {
                                Ok(()) => {
                                    let _ = event_sender.send(
                                        Radare2Event::HexColumnsUpdated {
                                            analysis_id,
                                            columns,
                                        },
                                    );
                                }

                                Err(error) => {
                                    let _ = event_sender.send(
                                        Radare2Event::HexColumnsFailed {
                                            analysis_id,
                                            columns,
                                            error: error.to_string(),
                                        },
                                    );
                                }
                            }
                        }

                        WorkerCommand::Close => {
                            let _ = backend.close();

                            let _ = event_sender.send(
                                Radare2Event::Closed { analysis_id }
                            );

                            break;
                        }
                    }
                }
            })
            .map_err(|error| {
                Radare2ManagerError::ThreadSpawn(
                    error.to_string(),
                )
            })?;

        self.workers.insert(
            analysis_id,
            Radare2Worker {
                command_sender,
                thread: Some(thread),
            },
        );

        Ok(())
    }

    pub fn execute(
        &self,
        analysis_id: AnalysisId,
        command: String,
    ) -> Result<(), Radare2ManagerError> {
        let worker = self
            .workers
            .get(&analysis_id)
            .ok_or(Radare2ManagerError::SessionNotFound)?;

        worker
            .command_sender
            .send(WorkerCommand::Execute(command))
            .map_err(|_| Radare2ManagerError::WorkerUnavailable)
    }

    pub fn close_session(
        &mut self,
        analysis_id: AnalysisId,
    ) -> Result<(), Radare2ManagerError> {
        let worker = self
            .workers
            .remove(&analysis_id)
            .ok_or(Radare2ManagerError::SessionNotFound)?;

        worker.close();

        Ok(())
    }

    pub fn has_session(
        &self,
        analysis_id: AnalysisId,
    ) -> bool {
        self.workers.contains_key(&analysis_id)
    }

    pub fn session_count(&self) -> usize {
        self.workers.len()
    }

    pub fn set_hex_cols(
        &self,
        analysis_id: AnalysisId,
        columns: usize,
    ) -> Result<(), Radare2ManagerError> {
        let worker = self
            .workers
            .get(&analysis_id)
            .ok_or(Radare2ManagerError::SessionNotFound)?;

        worker
            .command_sender
            .send(WorkerCommand::SetHexColumns(columns))
            .map_err(|_| Radare2ManagerError::WorkerUnavailable)
    }

    pub fn try_recv_event(
        &mut self,
    ) -> Result<Option<Radare2Event>, Radare2ManagerError> {
        match self.event_receiver.try_recv() {
            Ok(event) => {
                if let Radare2Event::OpenFailed {
                    analysis_id,
                    ..
                } = &event
                {
                    if let Some(worker) = self.workers.remove(analysis_id) {
                        if let Some(thread) = worker.thread {
                            let _ = thread.join();
                        }
                    }
                }

                Ok(Some(event))
            }

            Err(TryRecvError::Empty) => Ok(None),

            Err(TryRecvError::Disconnected) => {
                Err(
                    Radare2ManagerError::EventChannelDisconnected,
                )
            }
        }
    }
}

impl Drop for Radare2Manager {
    fn drop(&mut self) {
        for (_, worker) in self.workers.drain() {
            worker.close();
        }
    }
}
