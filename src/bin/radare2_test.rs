use std::path::PathBuf;

use undertrace::analysis::static_analysis::radare2::Radare2Backend;
use undertrace::domain::artifact::Artifact;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("Usage: cargo run --bin radare2_test -- <firmware_path>");

    let artifact = Artifact::new(
        "Firmware Test",
        PathBuf::from(path),
    );

    let mut backend = match Radare2Backend::open(&artifact) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("Failed to open artifact: {error}");
            return;
        }
    };

    println!("\n=== BINARY INFO ===");

    match backend.binary_info() {
        Ok(info) => println!(
            "{}",
            serde_json::to_string_pretty(&info).unwrap()
        ),
        Err(error) => eprintln!("Binary info error: {error}"),
    }

    println!("\n=== SECTIONS ===");

    match backend.sections() {
        Ok(sections) => println!(
            "{}",
            serde_json::to_string_pretty(&sections).unwrap()
        ),
        Err(error) => eprintln!("Sections error: {error}"),
    }

    if let Err(error) = backend.close() {
        eprintln!("Failed to close radare2: {error}");
    }
}