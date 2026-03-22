use std::process;

use clap::Parser;

use orbit::cli::Cli;
use orbit::error::OrbitError;
use orbit::logger;

fn main() -> Result<(), OrbitError> {
    let args = Cli::parse();
    logger::init(&args.log_file);

    if let Err(e) = &args.command.handle() {
        log::error!("Execution failed: {}", e);
        process::exit(1);
    }

    Ok(())
}
