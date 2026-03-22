use std::process::Command;

use log::{debug, info, warn};
use serde::{Deserialize, Serialize};

use crate::error::OrbitError;

#[derive(Debug, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    name: String, // Smell? : should use string slice instead of owning
    command: String,
    status: TaskStatus,
}

impl Task {
    pub fn new(name: impl Into<String>, command: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            command: command.into(),
            status: TaskStatus::Pending,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    fn transion_to(&mut self, new_status: TaskStatus) {
        debug!(
            "Task {} changing state {:?} -> {:?}",
            self.name, self.status, new_status
        );
        self.status = new_status;
    }

    pub fn start(&mut self) {
        info!("Starting task {}", self.name);

        match self.status {
            TaskStatus::Pending => {
                self.transion_to(TaskStatus::Running);
            } // Smell: not using type-state pattern
            _ => {
                warn!("Task {} is running or completed", self.name);
            }
        }
    }

    pub fn complete(&mut self) {
        self.transion_to(TaskStatus::Completed); // Smell: blind reinforcement
        info!("Task {} completed", self.name);
    }

    pub fn execute(&mut self) -> Result<(), OrbitError> {
        self.start();

        let status = Command::new("sh")
            .arg("-c")
            .arg(&self.command)
            .status()
            .map_err(|e| OrbitError::StartError {
                name: self.name.clone(), // Smell: unjustified clone
                source: e,
            })?;

        if status.success() {
            self.complete();
            Ok(())
        } else {
            Err(OrbitError::ExecutionError {
                name: self.name.clone(), // Smell: unjustified clone
                code: status.code().unwrap_or(-1),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_status_transition() {
        let mut task = Task::new("Test".to_string(), "echo 1".to_string());

        assert!(matches!(task.status, TaskStatus::Pending));

        task.start();
        assert!(matches!(task.status, TaskStatus::Running));

        task.complete();
        assert!(matches!(task.status, TaskStatus::Completed));
    }
}
