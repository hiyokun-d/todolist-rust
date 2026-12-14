mod error;
mod store;
mod task;

pub use error::{Result, TodoError};
pub use store::Store;
pub use task::Task;

/// The in-memory task list, saved back to disk after every change.
pub struct TodoList {
    store: Store,
    tasks: Vec<Task>,
}

impl TodoList {
    pub fn open(store: Store) -> Result<Self> {
        let tasks = store.load()?;
        Ok(Self { store, tasks })
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn done_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.done).count()
    }

    pub fn all_done(&self) -> bool {
        !self.tasks.is_empty() && self.tasks.iter().all(|t| t.done)
    }

    pub fn add(&mut self, text: &str) -> Result<Task> {
        let id = self.tasks.iter().map(|t| t.id).max().map_or(1, |m| m + 1);
        let task = Task::new(id, text);
        self.tasks.push(task.clone());
        self.save()?;
        Ok(task)
    }

    /// Removes a task and renumbers the rest so IDs stay 1..=n.
    pub fn remove(&mut self, id: u32) -> Result<Task> {
        let index = self.index_of(id)?;
        let removed = self.tasks.remove(index);
        for (i, task) in self.tasks.iter_mut().enumerate() {
            task.id = i as u32 + 1;
        }
        self.save()?;
        Ok(removed)
    }

    pub fn set_done(&mut self, id: u32, done: bool) -> Result<Task> {
        let index = self.index_of(id)?;
        self.tasks[index].done = done;
        self.save()?;
        Ok(self.tasks[index].clone())
    }

    pub fn toggle(&mut self, id: u32) -> Result<Task> {
        let index = self.index_of(id)?;
        self.tasks[index].done = !self.tasks[index].done;
        self.save()?;
        Ok(self.tasks[index].clone())
    }

    pub fn index_of(&self, id: u32) -> Result<usize> {
        self.tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))
    }

    pub fn save(&self) -> Result<()> {
        Ok(self.store.save(&self.tasks)?)
    }
}
