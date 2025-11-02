use crate::{
    common::{errors::SparseError, executor::Executor},
    debug_ck, info_ck,
    reader::IndexReader,
    warn_ck,
};
use flurry::HashMap;
use once_cell::sync::OnceCell;
use std::sync::Arc;

/// A bridge structure that provides thread-safe access to IndexReader
pub struct IndexReaderBridge {
    pub path: String,
    pub reader: IndexReader,
}

impl Drop for IndexReaderBridge {
    fn drop(&mut self) {
        info_ck!(
            "IndexReaderBridge has been dropped. index_path:[{}]",
            self.path
        );
    }
}

impl IndexReaderBridge {
    #[allow(dead_code)]
    pub fn reader_address(&self) -> usize {
        &self.reader as *const IndexReader as usize
    }

    /// Reloads the index reader to reflect any changes in the index
    ///
    /// Returns:
    /// - Ok(()): If reload is successful
    /// - Err(String): If reload fails
    pub fn reload(&self) -> Result<(), String> {
        self.reader.reload().map_err(|e| e.to_string())
    }
}

/// A thread-safe cache for IndexReaderBridge instances with shared thread pool support
pub struct IndexReaderBridgeCache {
    cache: HashMap<String, Arc<IndexReaderBridge>>,
    shared_thread_pool: OnceCell<Arc<Executor>>,
}

impl IndexReaderBridgeCache {
    /// Creates a new empty cache
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
            shared_thread_pool: OnceCell::new(),
        }
    }

    /// Stores an IndexReaderBridge in the cache
    ///
    /// Args:
    /// - key: The path to the index
    /// - value: The reader bridge to store
    ///
    /// Returns:
    /// - Ok(()): If successful
    /// - Err(String): If operation fails
    pub fn set_index_reader_bridge(
        &self,
        key: String,
        value: Arc<IndexReaderBridge>,
    ) -> Result<(), String> {
        let pinned = self.cache.pin();
        let trimmed_key = key.trim_end_matches('/').to_string();

        if pinned.contains_key(&trimmed_key) {
            warn_ck!(
                "IndexReaderBridge already exists with given key: [{}], it has been overwritten.",
                trimmed_key
            );
        }

        pinned.insert(trimmed_key, value);
        Ok(())
    }

    /// Retrieves an IndexReaderBridge from the cache
    ///
    /// Args:
    /// - key: The path to the index
    ///
    /// Returns:
    /// - Ok(Arc<IndexReaderBridge>): The cached reader bridge
    /// - Err(String): If the reader doesn't exist
    pub fn get_index_reader_bridge(&self, key: String) -> Result<Arc<IndexReaderBridge>, String> {
        let pinned = self.cache.pin();
        let trimmed_key = key.trim_end_matches('/').to_string();
        pinned.get(&trimmed_key).cloned().ok_or_else(|| {
            format!(
                "IndexReaderBridge doesn't exist with given key: [{}]",
                trimmed_key
            )
        })
    }

    /// Removes an IndexReaderBridge from the cache
    ///
    /// Args:
    /// - key: The path to the index
    ///
    /// Returns:
    /// - Ok(()): If successful
    /// - Err(SparseError): If operation fails
    pub fn remove_index_reader_bridge(&self, key: String) -> crate::Result<()> {
        let pinned = self.cache.pin();
        let trimmed_key = key.trim_end_matches('/').to_string();

        if !pinned.contains_key(&trimmed_key) {
            let message = format!(
                "IndexReaderBridge doesn't exist, can't remove it with given key [{}]",
                trimmed_key
            );
            debug_ck!("{}", message);
            return Err(SparseError::Error(message));
        }

        pinned.remove(&trimmed_key);
        Ok(())
    }

    /// Gets or initializes a shared thread pool for index searching
    ///
    /// Args:
    /// - num_threads: Number of threads in the pool
    ///
    /// Returns:
    /// - Ok(Arc<Executor>): The thread pool executor
    /// - Err(String): If initialization fails or thread count is invalid
    pub fn get_shared_multi_thread_executor(
        &self,
        num_threads: usize,
    ) -> Result<Arc<Executor>, String> {
        if num_threads == 0 {
            return Err("threads number minimum is 1".to_string());
        }

        self.shared_thread_pool
            .get_or_try_init(|| {
                Executor::multi_thread(num_threads, "sparse-search-")
                    .map(Arc::new)
                    .map_err(|e| e.to_string())
            })
            .map(|executor| executor.clone())
    }
}
