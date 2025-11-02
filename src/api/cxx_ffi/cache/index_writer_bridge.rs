use crate::{core::SparseRowContent, debug_ck, indexer::IndexWriter, info_ck, warn_ck, Opstamp};
use flurry::HashMap;
use std::sync::{Arc, Mutex};

/// A bridge structure that wraps IndexWriter with thread-safe access
/// and provides a simplified interface for index operations
pub struct IndexWriterBridge {
    pub path: String,
    pub writer: Mutex<Option<IndexWriter>>,
}

impl IndexWriterBridge {
    /// Commits the current changes to the index
    ///
    /// Returns:
    /// - Ok(Opstamp): The operation stamp of the commit
    /// - Err(String): Error message if commit fails or writer is not available
    pub fn commit(&self) -> Result<Opstamp, String> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;
        writer
            .as_mut()
            .ok_or_else(|| "IndexWriterBridge is not available for commit".to_string())
            .and_then(|w| w.commit().map_err(|e| e.to_string()))
    }

    /// Adds a new row to the index
    ///
    /// Returns:
    /// - Ok(Opstamp): The operation stamp of the add operation
    /// - Err(String): Error message if add fails or writer is not available
    pub fn add_row(&self, row: SparseRowContent) -> Result<Opstamp, String> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;
        writer
            .as_mut()
            .ok_or_else(|| "IndexWriterBridge is not available for add_document".to_string())
            .and_then(|w| w.add_document(row).map_err(|e| e.to_string()))
    }

    /// Waits for all merging threads to complete
    ///
    /// Returns:
    /// - Ok(()): If successful
    /// - Err(String): If lock error occurs
    pub fn wait_merging_threads(&self) -> Result<(), String> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;
        if let Some(writer) = writer.take() {
            let _ = writer.wait_merging_threads();
        }
        Ok(())
    }
}

impl Drop for IndexWriterBridge {
    fn drop(&mut self) {
        info_ck!("IndexW has been dropped. index_path:[{}]", self.path);
    }
}

/// A thread-safe cache for IndexWriterBridge instances
pub struct IndexWriterBridgeCache {
    cache: HashMap<String, Arc<IndexWriterBridge>>,
}

impl IndexWriterBridgeCache {
    /// Creates a new empty cache
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Retrieves an IndexWriterBridge from the cache
    ///
    /// Args:
    /// - key: The path to the index
    ///
    /// Returns:
    /// - Ok(Arc<IndexWriterBridge>): The cached writer bridge
    /// - Err(String): If the writer doesn't exist
    pub fn get_index_writer_bridge(&self, key: String) -> Result<Arc<IndexWriterBridge>, String> {
        let pinned = self.cache.pin();
        let trimmed_key = key.trim_end_matches('/').to_string();
        pinned.get(&trimmed_key).cloned().ok_or_else(|| {
            format!(
                "Index Writer doesn't exist with given key: [{}]",
                trimmed_key
            )
        })
    }

    /// Stores an IndexWriterBridge in the cache
    ///
    /// Args:
    /// - key: The path to the index
    /// - value: The writer bridge to store
    ///
    /// Returns:
    /// - Ok(()): If successful
    /// - Err(String): If operation fails
    pub fn set_index_writer_bridge(
        &self,
        key: String,
        value: Arc<IndexWriterBridge>,
    ) -> Result<(), String> {
        let pinned = self.cache.pin();
        let trimmed_key = key.trim_end_matches('/').to_string();

        if pinned.contains_key(&trimmed_key) {
            warn_ck!(
                "Index writer already exists with given key: [{}], it has been overwritten.",
                trimmed_key
            );
        }

        pinned.insert(trimmed_key, value);
        Ok(())
    }

    /// Removes an IndexWriterBridge from the cache
    ///
    /// Args:
    /// - key: The path to the index
    ///
    /// Returns:
    /// - Ok(()): If successful
    /// - Err(String): If operation fails
    pub fn remove_index_writer_bridge(&self, key: String) -> Result<(), String> {
        let pinned = self.cache.pin();
        let trimmed_key = key.trim_end_matches('/').to_string();

        if pinned.contains_key(&trimmed_key) {
            pinned.remove(&trimmed_key);
        } else {
            debug_ck!(
                "IndexWriterBridge doesn't exist, can't remove it with given key: [{}]",
                trimmed_key
            );
        }

        Ok(())
    }
}
