use std::io;
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
use std::thread::{
    self,
    JoinHandle,
};

use crate::compute::ComputeManager;

use super::request::ComputeRequest;
use super::response::ComputeRuntimeEvent;

pub(super) enum WorkerCommand {
    Execute(ComputeRequest),
    Shutdown,
}

pub(super) fn spawn_worker() -> io::Result<(
    Sender<WorkerCommand>,
    Receiver<ComputeRuntimeEvent>,
    JoinHandle<()>,
)> {
    let (command_tx, command_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();

    let handle = thread::Builder::new()
        .name("undertrace-compute".into())
        .spawn(move || {
            run_worker(command_rx, event_tx);
        })?;

    Ok((command_tx, event_rx, handle))
}

fn run_worker(
    command_rx: Receiver<WorkerCommand>,
    event_tx: Sender<ComputeRuntimeEvent>,
) {
    let _ = event_tx.send(
        ComputeRuntimeEvent::Initializing,
    );

    // ComputeManager se crea dentro de este hilo.
    // La detección de adaptadores y la inicialización
    // de los backends no bloquean la GUI.
    let manager = ComputeManager::new();

    let capabilities = manager.capabilities().clone();
    let gpu_backend_count = manager.gpu_backend_count();

    if event_tx
        .send(ComputeRuntimeEvent::Ready {
            capabilities,
            gpu_backend_count,
        })
        .is_err()
    {
        return;
    }

    while let Ok(command) = command_rx.recv() {
        match command {
            WorkerCommand::Execute(request) => {
                let result = manager.execute(
                    request.operation,
                    request.policy,
                    request.adapter_id.as_deref(),
                );

                let event = match result {
                    Ok(execution) => {
                        ComputeRuntimeEvent::ExecutionCompleted {
                            request_id: request.id,
                            execution,
                        }
                    }

                    Err(error) => {
                        ComputeRuntimeEvent::ExecutionFailed {
                            request_id: request.id,
                            error: error.to_string(),
                        }
                    }
                };

                if event_tx.send(event).is_err() {
                    break;
                }
            }

            WorkerCommand::Shutdown => {
                break;
            }
        }
    }

    let _ = event_tx.send(
        ComputeRuntimeEvent::Stopped,
    );
}
