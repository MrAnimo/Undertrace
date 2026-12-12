use undertrace::compute::{
    ComputeBackendKind,
    ComputeExecution,
    ComputeFallbackReason,
    ComputeManager,
    ComputeOperation,
    ComputePolicy,
    ComputeResult,
};

fn assert_vector_parity(
    expected: &ComputeResult,
    actual: &ComputeResult,
    label: &str,
) {
    match (expected, actual) {
        (
            ComputeResult::Vector(expected_values),
            ComputeResult::Vector(actual_values),
        ) => {
            assert_eq!(
                expected_values.len(),
                actual_values.len(),
                "{label}: result lengths differ"
            );

            for (index, (expected, actual)) in expected_values
                .iter()
                .zip(actual_values.iter())
                .enumerate()
            {
                assert!(
                    (expected - actual).abs() < 0.0001,
                    "{label}: mismatch at index {index}: \
                     expected={expected}, actual={actual}"
                );
            }
        }
    }
}

fn print_execution(
    label: &str,
    execution: &ComputeExecution,
) {
    println!("\n[{label}]");
    println!("Backend: {}", execution.backend_name());
    println!("Adapter ID: {:?}", execution.adapter_id);
    println!("Fallback: {:?}", execution.fallback_reason);
    println!("Result: {:?}", execution.result);
}

fn main() {
    // --------------------------------------------------
    // Initialize ComputeManager
    // --------------------------------------------------

    let manager = ComputeManager::new();

    let capabilities = manager.capabilities();

    println!("=== Undertrace Compute Manager ===");

    println!(
        "CPU available: {}",
        capabilities.cpu_available
    );

    println!(
        "Adapter count: {}",
        capabilities.adapter_count()
    );

    println!(
        "GPU accelerator adapters: {}",
        capabilities.accelerator_adapter_count()
    );

    println!(
        "Initialized GPU backends: {}",
        manager.gpu_backend_count()
    );

    // --------------------------------------------------
    // Display detected adapters
    // --------------------------------------------------

    for adapter in &capabilities.adapters {
        println!("\n=== Adapter ===");

        println!("Name: {}", adapter.name);
        println!("ID: {}", adapter.id);
        println!("Type: {:?}", adapter.device_type);
        println!("Backend: {}", adapter.backend);
        println!("Driver: {}", adapter.driver);

        println!(
            "Compute supported: {}",
            adapter.compute_supported
        );

        println!(
            "GPU accelerator eligible: {}",
            adapter.device_type.is_gpu_accelerator()
                && adapter.compute_supported
        );
    }

    // --------------------------------------------------
    // Prepare operation
    // --------------------------------------------------

    let operation = ComputeOperation::VectorAdd {
        lhs: vec![1.0, 2.0, 3.0, 4.0, 5.0],
        rhs: vec![10.0, 20.0, 30.0, 40.0, 50.0],
    };

    println!("\n=== Compute Policy Tests ===");

    // --------------------------------------------------
    // CPU ONLY
    // --------------------------------------------------

    let cpu_execution = manager
        .execute(
            operation.clone(),
            ComputePolicy::CpuOnly,
            None,
        )
        .expect("CpuOnly execution failed");

    print_execution("CpuOnly", &cpu_execution);

    assert_eq!(
        cpu_execution.backend,
        ComputeBackendKind::Cpu,
        "CpuOnly must use CPU"
    );

    assert!(
        cpu_execution.adapter_id.is_none(),
        "CpuOnly must not report a GPU adapter"
    );

    assert!(
        cpu_execution.fallback_reason.is_none(),
        "CpuOnly must not report a fallback"
    );

    println!("CpuOnly backend verification: PASSED");

    // --------------------------------------------------
    // Select GPU adapter
    // --------------------------------------------------

    let selected_adapter = capabilities
        .adapters
        .iter()
        .find(|adapter| {
            adapter.compute_supported
                && adapter.device_type.is_gpu_accelerator()
        })
        .expect("No eligible GPU adapter found");

    let adapter_id = selected_adapter.id.as_str();

    println!("\n=== Selected GPU Adapter ===");
    println!("Name: {}", selected_adapter.name);
    println!("ID: {adapter_id}");
    println!("Backend: {}", selected_adapter.backend);

    // --------------------------------------------------
    // GPU ONLY
    // --------------------------------------------------

    let gpu_execution = manager
        .execute(
            operation.clone(),
            ComputePolicy::GpuOnly,
            Some(adapter_id),
        )
        .expect("GpuOnly execution failed");

    print_execution("GpuOnly", &gpu_execution);

    assert_eq!(
        gpu_execution.backend,
        ComputeBackendKind::Gpu,
        "GpuOnly must use GPU"
    );

    assert_eq!(
        gpu_execution.adapter_id.as_deref(),
        Some(adapter_id),
        "GpuOnly must report the selected adapter"
    );

    assert!(
        gpu_execution.fallback_reason.is_none(),
        "GpuOnly must not report a fallback"
    );

    assert_vector_parity(
        &cpu_execution.result,
        &gpu_execution.result,
        "CpuOnly/GpuOnly",
    );

    println!("GPU backend verification: PASSED");
    println!("CPU/GPU parity: PASSED");

    // --------------------------------------------------
    // AUTO - automatic GPU selection
    // --------------------------------------------------

    let auto_execution = manager
        .execute(
            operation.clone(),
            ComputePolicy::Auto,
            None,
        )
        .expect("Auto execution failed");

    print_execution(
        "Auto - automatic selection",
        &auto_execution,
    );

    assert_eq!(
        auto_execution.backend,
        ComputeBackendKind::Gpu,
        "Auto should select the available GPU"
    );

    assert!(
        auto_execution.adapter_id.is_some(),
        "Auto GPU execution must report its adapter"
    );

    assert!(
        auto_execution.fallback_reason.is_none(),
        "Successful GPU execution must not report fallback"
    );

    assert_vector_parity(
        &cpu_execution.result,
        &auto_execution.result,
        "CpuOnly/Auto",
    );

    println!("Auto GPU selection: PASSED");
    println!("Result parity: PASSED");

    // --------------------------------------------------
    // AUTO - fallback to CPU
    // --------------------------------------------------

    let fallback_execution = manager
        .execute(
            operation.clone(),
            ComputePolicy::Auto,
            Some("invalid-adapter-id"),
        )
        .expect("Auto fallback execution failed");

    print_execution(
        "Auto - CPU fallback",
        &fallback_execution,
    );

    assert_eq!(
        fallback_execution.backend,
        ComputeBackendKind::Cpu,
        "Auto should use CPU after GPU selection fails"
    );

    assert!(
        fallback_execution.adapter_id.is_none(),
        "CPU fallback must not report a GPU adapter"
    );

    assert!(
        matches!(
            fallback_execution.fallback_reason.as_ref(),
            Some(
                ComputeFallbackReason::AdapterNotFound {
                    adapter_id
                }
            ) if adapter_id == "invalid-adapter-id"
        ),
        "Fallback reason should identify the missing adapter"
    );

    assert_vector_parity(
        &cpu_execution.result,
        &fallback_execution.result,
        "CpuOnly/Auto fallback",
    );

    println!("CPU fallback: PASSED");
    println!("Fallback reason verification: PASSED");

    // --------------------------------------------------
    // GPU ONLY - unavailable adapter
    // --------------------------------------------------

    let unavailable_gpu_result = manager.execute(
        operation,
        ComputePolicy::GpuOnly,
        Some("invalid-adapter-id"),
    );

    assert!(
        matches!(
            unavailable_gpu_result,
            Err(undertrace::compute::ComputeError::AdapterNotFound(
                ref adapter_id
            )) if adapter_id == "invalid-adapter-id"
        ),
        "GpuOnly should return AdapterNotFound"
    );

    println!("\n[GpuOnly - unavailable adapter]");
    println!("Expected error: {:?}", unavailable_gpu_result.err());

    println!("GPU requirement enforcement: PASSED");

    // --------------------------------------------------
    // Final result
    // --------------------------------------------------

    println!("\n================================");
    println!("COMPUTE MANAGER TESTS: PASSED");
    println!("================================");
}
