use clap::{Parser, Subcommand};

use crate::error::OrbitError;
use crate::runner::Runner;
use crate::task::Task;

#[derive(Parser)]
#[command(name = "orbit")]
#[command(about="A lightweight task runner", long_about=None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
    #[arg(long, default_value = "orbit.log")]
    pub log_file: String,
}

#[derive(Subcommand)]
pub enum Commands {
    Run {
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        cmd: String,
    },
    Load {
        path: String,
        #[arg(short, long, default_value_t = false)]
        parallel: bool,
    },
    Exec {
        name: String,
        #[arg(short, long, default_value = "tasks.json")]
        path: String,
    },
    Demo,
}

impl Commands {
    pub fn handle(&self) -> Result<(), OrbitError> {
        match self {
            Commands::Run { name, cmd } => {
                Runner::new().add_task(Task::new(name, cmd)).run_all()?;
            }
            Commands::Demo => {
                Runner::new()
                    .add_task(Task::new("Check Directory", "ls -la"))
                    .add_task(Task::new("Check Rust Version", "rustc --version"))
                    .run_all()?;
            }
            Commands::Load { path, parallel } => {
                let mut runner = Runner::load_from_file(path)?;

                if *parallel {
                    runner.run_all_parallel()?;
                } else {
                    runner.run_all()?;
                }
            }
            Commands::Exec { name, path } => {
                Runner::load_from_file(path)?.run_task_by_name(name)?
            }
        }

        Ok(())
    }
}
