mod request;
mod response;
mod worker;

use std::time::Duration;
use std::io;
use std::sync::mpsc::{
    Receiver,
    Sender,
    TryRecvError,
};
use std::thread::JoinHandle;

use crate::compute::{
    ComputeOperation,
    ComputePolicy,
};

pub use request::ComputeRequestId;
pub use response::ComputeRuntimeEvent;

use request::ComputeRequest;
use worker::{
    WorkerCommand,
    spawn_worker,
};

pub struct ComputeRuntime {
    command_tx: Sender<WorkerCommand>,
    event_rx: Receiver<ComputeRuntimeEvent>,
    worker_handle: Option<JoinHandle<()>>,
    next_request_id: u64,
    shutting_down: bool,
}

impl ComputeRuntime {
    pub fn new() -> io::Result<Self> {
        let (
            command_tx,
            event_rx,
            worker_handle,
        ) = spawn_worker()?;

        Ok(Self {
            command_tx,
            event_rx,
            worker_handle: Some(worker_handle),
            next_request_id: 1,
            shutting_down: false,
        })
    }

    pub fn submit(
        &mut self,
        operation: ComputeOperation,
        policy: ComputePolicy,
        adapter_id: Option<String>,
    ) -> Result<ComputeRequestId, String> {
        if self.shutting_down {
            return Err("Compute runtime is shutting down.".to_string());
        }

        let request_id = ComputeRequestId(
            self.next_request_id,
        );

        self.next_request_id += 1;

        let request = ComputeRequest {
            id: request_id,
            operation,
            policy,
            adapter_id,
        };

        self.command_tx
            .send(WorkerCommand::Execute(request))
            .map_err(|error| error.to_string())?;

        Ok(request_id)
    }

    pub fn try_recv_event(
        &self,
    ) -> Result<ComputeRuntimeEvent, TryRecvError> {
        self.event_rx.try_recv()
    }

    pub fn is_finished(&self) -> bool {
        match self.worker_handle.as_ref() {
            Some(handle) => handle.is_finished(),
            None => true,
        }
    }

    pub fn recv_event_timeout(
        &self,
        timeout: Duration,
    ) -> Result<ComputeRuntimeEvent, std::sync::mpsc::RecvTimeoutError> {
        self.event_rx.recv_timeout(timeout)
    }

    pub fn shutdown(&mut self) -> Result<(), String> {
        if self.worker_handle.is_none() {
            return Ok(());
        }

        let send_result = if self.shutting_down {
            Ok(())
        } else {
            self.shutting_down = true;

            self.command_tx
                .send(WorkerCommand::Shutdown)
                .map_err(|error| error.to_string())
        };

        let join_result = match self.worker_handle.take() {
            Some(handle) => handle
                .join()
                .map_err(|_| "Compute worker panicked during shutdown.".to_string()),

            None => Ok(()),
        };

        match (send_result, join_result) {
            (Ok(()), Ok(())) => Ok(()),

            (Err(send_error), Ok(())) => Err(send_error),

            (Ok(()), Err(join_error)) => Err(join_error),

            (Err(send_error), Err(join_error)) => {
                Err(format!("{send_error}; {join_error}"))
            }
        }
    }
}

impl Drop for ComputeRuntime {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
