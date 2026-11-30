#![forbid(unsafe_code)]
//! BASIC interpreter and legacy program runner for SigmaOS
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ComponentError {
    #[error("entry not found: {0}")]
    NotFound(String),
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("duplicate entry: {0}")]
    AlreadyExists(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EntryStatus {
    Ready,
    Running,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentEntry {
    pub id: String,
    pub label: String,
    pub status: EntryStatus,
    pub tags: Vec<String>,
}

impl ComponentEntry {
    pub fn new(id: &str, label: &str) -> Result<Self, ComponentError> {
        if id.trim().is_empty() {
            return Err(ComponentError::InvalidConfig("id cannot be empty".into()));
        }
        Ok(Self {
            id: id.into(),
            label: label.into(),
            status: EntryStatus::Ready,
            tags: Vec::new(),
        })
    }

    pub fn start(&mut self) {
        self.status = EntryStatus::Running;
    }

    pub fn stop(&mut self) {
        self.status = EntryStatus::Stopped;
    }

    pub fn add_tag(&mut self, tag: &str) {
        if !tag.is_empty() {
            self.tags.push(tag.into());
        }
    }
}

pub struct ComponentRegistry {
    entries: Vec<ComponentEntry>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn register(&mut self, entry: ComponentEntry) -> Result<(), ComponentError> {
        if self.entries.iter().any(|e| e.id == entry.id) {
            return Err(ComponentError::AlreadyExists(entry.id));
        }
        self.entries.push(entry);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<&ComponentEntry, ComponentError> {
        self.entries
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| ComponentError::NotFound(id.into()))
    }

    pub fn running_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| e.status == EntryStatus::Running)
            .count()
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_get_aaa() {
        // Arrange
        let mut reg = ComponentRegistry::new();
        let entry = ComponentEntry::new("item-1", "Primary Item").unwrap();

        // Act
        reg.register(entry).unwrap();

        // Assert
        assert_eq!(reg.get("item-1").unwrap().label, "Primary Item");
    }

    #[test]
    fn test_status_lifecycle_aaa() {
        // Arrange
        let mut reg = ComponentRegistry::new();
        let mut entry = ComponentEntry::new("svc-1", "Service").unwrap();
        entry.start();
        reg.register(entry).unwrap();

        // Act
        let running = reg.running_count();

        // Assert
        assert_eq!(running, 1);
    }

    #[test]
    fn test_duplicate_entry_aaa() {
        // Arrange
        let mut reg = ComponentRegistry::new();
        reg.register(ComponentEntry::new("dup", "First").unwrap())
            .unwrap();

        // Act
        let res = reg.register(ComponentEntry::new("dup", "Second").unwrap());

        // Assert
        assert!(matches!(res, Err(ComponentError::AlreadyExists(_))));
    }

    #[test]
    fn test_invalid_empty_id_aaa() {
        // Arrange / Act
        let res = ComponentEntry::new("", "Invalid");

        // Assert
        assert!(matches!(res, Err(ComponentError::InvalidConfig(_))));
    }

    #[test]
    fn test_get_nonexistent_entry() {
        // Arrange
        let reg = ComponentRegistry::new();
        // Act
        let result = reg.get("nonexistent");
        // Assert
        assert!(matches!(result, Err(ComponentError::NotFound(_))));
    }

    #[test]
    fn test_stop_entry() {
        // Arrange
        let mut entry = ComponentEntry::new("svc-1", "Service").unwrap();
        entry.start();
        // Act
        entry.stop();
        // Assert
        assert_eq!(entry.status, EntryStatus::Stopped);
    }

    #[test]
    fn test_add_tag() {
        // Arrange
        let mut entry = ComponentEntry::new("item-1", "Item").unwrap();
        // Act
        entry.add_tag("legacy");
        entry.add_tag("interpreter");
        // Assert
        assert_eq!(entry.tags.len(), 2);
    }

    #[test]
    fn test_add_empty_tag() {
        // Arrange
        let mut entry = ComponentEntry::new("item-1", "Item").unwrap();
        // Act
        entry.add_tag("");
        // Assert
        assert_eq!(entry.tags.len(), 0);
    }

    #[test]
    fn test_entry_status_lifecycle() {
        // Arrange
        let mut entry = ComponentEntry::new("svc", "Service").unwrap();
        assert_eq!(entry.status, EntryStatus::Ready);
        // Act
        entry.start();
        // Assert
        assert_eq!(entry.status, EntryStatus::Running);
        // Act
        entry.stop();
        // Assert
        assert_eq!(entry.status, EntryStatus::Stopped);
    }

    #[test]
    fn test_running_count_empty() {
        // Arrange
        let reg = ComponentRegistry::new();
        // Act / Assert
        assert_eq!(reg.running_count(), 0);
    }

    #[test]
    fn test_multiple_entries() {
        // Arrange
        let mut reg = ComponentRegistry::new();
        reg.register(ComponentEntry::new("e1", "Entry 1").unwrap())
            .unwrap();
        reg.register(ComponentEntry::new("e2", "Entry 2").unwrap())
            .unwrap();
        reg.register(ComponentEntry::new("e3", "Entry 3").unwrap())
            .unwrap();
        // Act / Assert
        assert_eq!(reg.get("e1").unwrap().label, "Entry 1");
        assert_eq!(reg.get("e2").unwrap().label, "Entry 2");
        assert_eq!(reg.get("e3").unwrap().label, "Entry 3");
    }

    #[test]
    fn test_entry_status_values() {
        // Arrange / Act
        let ready = EntryStatus::Ready;
        let running = EntryStatus::Running;
        let stopped = EntryStatus::Stopped;
        // Assert
        assert_ne!(ready, running);
        assert_ne!(running, stopped);
    }
}
