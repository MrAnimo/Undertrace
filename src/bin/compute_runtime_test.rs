use std::time::Duration;

use undertrace::compute::{
    ComputeBackendKind,
    ComputeExecution,
    ComputeOperation,
    ComputePolicy,
    ComputeResult,
    ComputeRuntime,
    ComputeRuntimeEvent,
};

fn wait_for_ready(runtime: &ComputeRuntime) {
    loop {
        match runtime.recv_event_timeout(Duration::from_secs(30)) {
            Ok(ComputeRuntimeEvent::Initializing) => {
                println!("Worker initializing...");
            }

            Ok(ComputeRuntimeEvent::Ready {
                capabilities,
                gpu_backend_count,
            }) => {
                println!("\n=== Compute Runtime Ready ===");
                println!("CPU available: {}", capabilities.cpu_available);
                println!("Adapters detected: {}", capabilities.adapter_count());
                println!(
                    "GPU accelerators: {}",
                    capabilities.accelerator_adapter_count()
                );
                println!("Initialized GPU backends: {gpu_backend_count}");

                for adapter in &capabilities.adapters {
                    println!(
                        "- {} | {:?} | {}",
                        adapter.name,
                        adapter.device_type,
                        adapter.backend
                    );
                }

                return;
            }

            Ok(ComputeRuntimeEvent::Stopped) => {
                panic!("Worker stopped during initialization");
            }

            Ok(event) => {
                panic!("Unexpected event during initialization: {event:?}");
            }

            Err(error) => {
                panic!("Timed out waiting for worker initialization: {error}");
            }
        }
    }
}

fn wait_for_execution(
    runtime: &ComputeRuntime,
    expected_id: undertrace::compute::ComputeRequestId,
) -> ComputeExecution {
    loop {
        match runtime.recv_event_timeout(Duration::from_secs(30)) {
            Ok(ComputeRuntimeEvent::ExecutionCompleted {
                request_id,
                execution,
            }) => {
                assert_eq!(
                    request_id,
                    expected_id,
                    "Response request ID does not match"
                );

                return execution;
            }

            Ok(ComputeRuntimeEvent::ExecutionFailed {
                request_id,
                error,
            }) => {
                assert_eq!(request_id, expected_id);
                panic!("Compute execution failed: {error}");
            }

            Ok(event) => {
                panic!("Unexpected event during execution: {event:?}");
            }

            Err(error) => {
                panic!("Timed out waiting for execution: {error}");
            }
        }
    }
}

fn assert_result(execution: &ComputeExecution) {
    match &execution.result {
        ComputeResult::Vector(values) => {
            assert_eq!(
                values,
                &[11.0, 22.0, 33.0, 44.0, 55.0]
            );
        }
    }
}

fn main() {
    println!("=== Undertrace Compute Runtime Test ===");

    let mut runtime = ComputeRuntime::new()
        .expect("Failed to create Compute Runtime");

    // --------------------------------------------------
    // Wait for worker initialization
    // --------------------------------------------------

    wait_for_ready(&runtime);

    println!("\nWorker initialization: PASSED");

    // --------------------------------------------------
    // Prepare operation
    // --------------------------------------------------

    let operation = ComputeOperation::VectorAdd {
        lhs: vec![1.0, 2.0, 3.0, 4.0, 5.0],
        rhs: vec![10.0, 20.0, 30.0, 40.0, 50.0],
    };

    // --------------------------------------------------
    // Submit CPU request
    // --------------------------------------------------

    let cpu_request_id = runtime
        .submit(
            operation.clone(),
            ComputePolicy::CpuOnly,
            None,
        )
        .expect("Failed to submit CPU request");

    println!("\nCPU request ID: {:?}", cpu_request_id);

    // --------------------------------------------------
    // Submit automatic request
    // --------------------------------------------------

    let auto_request_id = runtime
        .submit(
            operation,
            ComputePolicy::Auto,
            None,
        )
        .expect("Failed to submit Auto request");

    println!("Auto request ID: {:?}", auto_request_id);

    assert_ne!(cpu_request_id, auto_request_id);

    // --------------------------------------------------
    // Receive CPU response
    // --------------------------------------------------

    let cpu_execution = wait_for_execution(
        &runtime,
        cpu_request_id,
    );

    assert_eq!(
        cpu_execution.backend,
        ComputeBackendKind::Cpu
    );

    assert_result(&cpu_execution);

    println!("\n[CPU request]");
    println!("Backend: {}", cpu_execution.backend_name());
    println!("Result: {:?}", cpu_execution.result);
    println!("Request correlation: PASSED");

    // --------------------------------------------------
    // Receive Auto response
    // --------------------------------------------------

    let auto_execution = wait_for_execution(
        &runtime,
        auto_request_id,
    );

    assert_result(&auto_execution);

    println!("\n[Auto request]");
    println!("Backend: {}", auto_execution.backend_name());
    println!("Adapter: {:?}", auto_execution.adapter_id);
    println!("Fallback: {:?}", auto_execution.fallback_reason);
    println!("Result: {:?}", auto_execution.result);

    // --------------------------------------------------
    // Final result
    // --------------------------------------------------

    println!("\n================================");
    println!("COMPUTE RUNTIME TESTS: PASSED");
    println!("================================");


    println!("\n[Shutdown test]");

    match runtime.shutdown() {
        Ok(()) => {
            println!("Runtime shutdown: PASSED");
        }

        Err(error) => {
            println!("Runtime shutdown: FAILED");
            println!("{error}");
            return;
        }
    }

    println!(
        "Worker finished: {}",
        runtime.is_finished()
    );

    assert!(runtime.is_finished());

    println!("================================");
    println!("RUNTIME LIFECYCLE TESTS: PASSED");
    println!("================================");
}
