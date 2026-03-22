use std::env;
use std::error::Error;
use std::fs;

use orbit::Runner;
use tempfile::tempdir;

pub fn test_parallel_execution_safety() -> Result<(), Box<dyn Error>> {
    // Smell: non-resuable and doing too many things

    // Sandbox environment
    let sandbox = tempdir()?;

    // Creating the tasks.json file
    let config_path = "tests_tasks.json"; // Smell: hardcoded path
    let config_path = sandbox.path().join(config_path);
    let tasks_json = r#"[
        {
            "name": "Safety Test",
            "command": "echo 'System Safe' > proof.txt",
            "status": "Pending"
        }
    ]"#;
    fs::write(&config_path, tasks_json)?;

    // Setting the sandbox environment path
    let original_dir = env::current_dir()?;
    env::set_current_dir(sandbox.path())?;

    assert!(env::current_dir()?.to_str().unwrap().contains("Temp"));

    Runner::load_from_file(config_path.to_str().unwrap())?.run_all_parallel()?;

    // Validating the output of the command
    let proof_path = "proof.txt";
    let proof_path = sandbox.path().join(proof_path);
    let proof = fs::read_to_string(proof_path)?;
    assert_eq!(proof.trim(), "System Safe"); // Smell: duplicated and hardcoded ground truth

    env::set_current_dir(original_dir)?;
    Ok(())
}
