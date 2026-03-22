use std::fs;

use rayon::iter::{IntoParallelRefMutIterator, ParallelIterator};

use crate::error::OrbitError;
use crate::task::Task;

#[derive(Default)]
pub struct Runner {
    pub tasks: Vec<Task>, // Smell: encapsulation breach
}

impl Runner {
    pub fn load_from_file(path: &str) -> Result<Self, OrbitError> {
        let content = fs::read_to_string(path)?;
        let tasks = serde_json::from_str(&content)?;
        Ok(Self { tasks })
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_task(&mut self, task: Task) -> &mut Self {
        self.tasks.push(task);
        self
    }

    pub fn run_all(&mut self) -> Result<(), OrbitError> {
        self.tasks.iter_mut().try_for_each(|t| t.execute())?;
        Ok(())
    }

    pub fn run_all_parallel(&mut self) -> Result<(), OrbitError> {
        self.tasks.par_iter_mut().try_for_each(|t| t.execute())?;
        Ok(())
    }

    pub fn run_task_by_name(&mut self, task_name: &str) -> Result<(), OrbitError> {
        let task = self
            .tasks
            .iter_mut()
            .find(move |t| t.name() == task_name)
            .ok_or_else(|| OrbitError::NotFoundError(task_name.to_string()))?;

        task.execute()
    }
}
