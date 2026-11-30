#![forbid(unsafe_code)]
//! SigmaOS Mailspring integration: email identity and thread management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MailspringError {
    #[error("identity not found: {0}")]
    IdentityNotFound(String),
    #[error("invalid email: {0}")]
    InvalidEmail(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailIdentity {
    pub id: String,
    pub name: String,
    pub email: String,
}
impl MailIdentity {
    pub fn new(id: &str, name: &str, email: &str) -> Result<Self, MailspringError> {
        if !email.contains('@') {
            return Err(MailspringError::InvalidEmail(email.into()));
        }
        Ok(Self {
            id: id.into(),
            name: name.into(),
            email: email.into(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailThread {
    pub id: String,
    pub subject: String,
    pub unread: bool,
    pub starred: bool,
}
impl MailThread {
    pub fn new(id: &str, subject: &str) -> Self {
        Self {
            id: id.into(),
            subject: subject.into(),
            unread: true,
            starred: false,
        }
    }
    pub fn mark_read(&mut self) {
        self.unread = false;
    }
    pub fn star(&mut self) {
        self.starred = true;
    }
}

pub struct MailspringManager {
    identities: Vec<MailIdentity>,
    threads: Vec<MailThread>,
}
impl MailspringManager {
    pub fn new() -> Self {
        Self {
            identities: vec![],
            threads: vec![],
        }
    }
    pub fn add_identity(&mut self, i: MailIdentity) {
        self.identities.push(i);
    }
    pub fn add_thread(&mut self, t: MailThread) {
        self.threads.push(t);
    }
    pub fn unread_count(&self) -> usize {
        self.threads.iter().filter(|t| t.unread).count()
    }
    pub fn starred_threads(&self) -> Vec<&MailThread> {
        self.threads.iter().filter(|t| t.starred).collect()
    }
}
impl Default for MailspringManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_identity_aaa() {
        // Arrange
        let mut mgr = MailspringManager::new();
        let i = MailIdentity::new("work", "Alice", "alice@work.com").unwrap();
        // Act
        mgr.add_identity(i);
        // Assert
        assert_eq!(mgr.identities.len(), 1);
    }
    #[test]
    fn test_unread_count_aaa() {
        // Arrange
        let mut mgr = MailspringManager::new();
        mgr.add_thread(MailThread::new("t1", "Hello"));
        let mut t2 = MailThread::new("t2", "Re: Hello");
        t2.mark_read();
        mgr.add_thread(t2);
        // Act
        let count = mgr.unread_count();
        // Assert
        assert_eq!(count, 1);
    }
    #[test]
    fn test_star_thread_aaa() {
        // Arrange
        let mut t = MailThread::new("t3", "Important");
        // Act
        t.star();
        // Assert
        assert!(t.starred);
    }
    #[test]
    fn test_invalid_email_identity_aaa() {
        // Arrange / Act
        let result = MailIdentity::new("bad", "Bad User", "not-email");
        // Assert
        assert!(matches!(result, Err(MailspringError::InvalidEmail(_))));
    }

    #[test]
    fn test_thread_default_state_aaa() {
        // Arrange / Act
        let t = MailThread::new("t1", "Subject");
        // Assert
        assert!(t.unread);
        assert!(!t.starred);
    }

    #[test]
    fn test_mark_read_clears_unread_flag_aaa() {
        // Arrange
        let mut t = MailThread::new("t2", "S");
        // Act
        t.mark_read();
        // Assert
        assert!(!t.unread);
    }

    #[test]
    fn test_unread_count_tracks_multiple_threads_aaa() {
        // Arrange
        let mut mgr = MailspringManager::new();
        mgr.add_thread(MailThread::new("t1", "S1"));
        let mut read = MailThread::new("t2", "S2");
        read.mark_read();
        mgr.add_thread(read);
        // Act / Assert
        assert_eq!(mgr.unread_count(), 1);
    }

    #[test]
    fn test_identity_email_preserved_aaa() {
        // Arrange / Act
        let i = MailIdentity::new("work", "Alice", "alice@corp.com").unwrap();
        // Assert
        assert_eq!(i.email, "alice@corp.com");
        assert_eq!(i.name, "Alice");
    }

    #[test]
    fn test_starred_filter_after_starring_aaa() {
        // Arrange
        let mut mgr = MailspringManager::new();
        let mut t = MailThread::new("t3", "Important");
        t.star();
        mgr.add_thread(t);
        // Act / Assert
        assert_eq!(mgr.starred_threads().len(), 1);
    }
}
