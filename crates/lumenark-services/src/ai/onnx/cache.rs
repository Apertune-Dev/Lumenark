//! Bounded reuse of prepared ONNX pipelines.
//!
//! Cache keys cover the exact model bytes and every input that changes model
//! preparation. Health checks deliberately bypass this cache.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use lumenark_ai::{AiCapability, AiError, InferenceRuntime, ModelAdapter};

use crate::ai::onnx::runtime::{
    PreparedModel, ResolvedRuntime, RuntimeChoice, prepare_bytes, resolve_runtime,
};

pub(crate) const PREPARED_MODEL_CACHE_CAPACITY: usize = 4;

#[derive(Clone, Debug, PartialEq)]
struct CacheKey {
    capability: AiCapability,
    path: PathBuf,
    content_hash: blake3::Hash,
    adapter: ModelAdapter,
    width: u32,
    height: u32,
    runtime: ResolvedRuntime,
}

struct CacheEntry {
    key: CacheKey,
    prepared: Arc<PreparedModel>,
}

#[derive(Default)]
pub(crate) struct ModelCache {
    entries: VecDeque<CacheEntry>,
    #[cfg(test)]
    hits: usize,
    #[cfg(test)]
    misses: usize,
}

impl ModelCache {
    fn get(&mut self, key: &CacheKey) -> Option<Arc<PreparedModel>> {
        let index = self.entries.iter().position(|entry| &entry.key == key)?;
        let entry = self.entries.remove(index)?;
        let prepared = Arc::clone(&entry.prepared);
        self.entries.push_back(entry);
        #[cfg(test)]
        {
            self.hits += 1;
        }
        Some(prepared)
    }

    fn insert(&mut self, key: CacheKey, prepared: Arc<PreparedModel>) {
        if let Some(index) = self.entries.iter().position(|entry| entry.key == key) {
            drop(self.entries.remove(index));
        }
        self.entries.push_back(CacheEntry { key, prepared });
        while self.entries.len() > PREPARED_MODEL_CACHE_CAPACITY {
            drop(self.entries.pop_front());
        }
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        #[cfg(test)]
        {
            self.hits = 0;
            self.misses = 0;
        }
    }
}

pub(crate) fn clear_cache(cache: &Mutex<ModelCache>) {
    lock_cache(cache).clear();
}

/// Return a cached pipeline or prepare and cache the exact supplied bytes.
/// Preparation is serialized; inference runs after the cache lock is released.
pub(crate) fn prepare_cached(
    cache: &Mutex<ModelCache>,
    capability: AiCapability,
    path: &Path,
    bytes: &[u8],
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
    choice: RuntimeChoice,
) -> Result<Arc<PreparedModel>, AiError> {
    let runtime = resolve_runtime(choice)?;
    let mut key = CacheKey {
        capability,
        path: path.to_path_buf(),
        content_hash: blake3::hash(bytes),
        adapter: adapter.clone(),
        width,
        height,
        runtime: runtime.clone(),
    };
    let mut cache = lock_cache(cache);
    if let Some(prepared) = cache.get(&key) {
        return Ok(prepared);
    }
    #[cfg(test)]
    {
        cache.misses += 1;
    }
    let prepared = Arc::new(prepare_bytes(
        path,
        bytes,
        adapter,
        width,
        height,
        runtime.choice,
    )?);
    key.runtime = ResolvedRuntime {
        choice: match prepared.runtime {
            InferenceRuntime::Cpu => RuntimeChoice::Cpu,
            InferenceRuntime::Wgpu => RuntimeChoice::Wgpu,
        },
        adapter_identity: prepared.adapter_identity.clone(),
    };
    cache.insert(key, Arc::clone(&prepared));
    Ok(prepared)
}

fn lock_cache(cache: &Mutex<ModelCache>) -> MutexGuard<'_, ModelCache> {
    cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
pub(crate) fn cache_stats(cache: &Mutex<ModelCache>) -> (usize, usize, usize) {
    let cache = lock_cache(cache);
    (cache.entries.len(), cache.hits, cache.misses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::onnx::fixtures::write_identity;
    use lumenark_ai::ColorEncoding;

    fn adapter() -> ModelAdapter {
        ModelAdapter {
            encoding: ColorEncoding::Linear,
            input_range: [-16.0, 16.0],
            output_range: [-16.0, 16.0],
            ..ModelAdapter::default()
        }
    }

    fn identity_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
        write_identity(path)?;
        std::fs::read(path)
    }

    fn prepare_with(
        cache: &Mutex<ModelCache>,
        path: &Path,
        bytes: &[u8],
        adapter: &ModelAdapter,
        width: u32,
        height: u32,
    ) -> Result<Arc<PreparedModel>, AiError> {
        prepare_cached(
            cache,
            AiCapability::Denoise,
            path,
            bytes,
            adapter,
            width,
            height,
            RuntimeChoice::Cpu,
        )
    }

    fn cache_key(runtime: ResolvedRuntime) -> CacheKey {
        CacheKey {
            capability: AiCapability::Denoise,
            path: PathBuf::from("identity.onnx"),
            content_hash: blake3::hash(b"identity"),
            adapter: adapter(),
            width: 2,
            height: 2,
            runtime,
        }
    }

    #[test]
    fn runtime_choice_and_adapter_identity_are_part_of_the_key() {
        let cpu = cache_key(ResolvedRuntime {
            choice: RuntimeChoice::Cpu,
            adapter_identity: None,
        });
        let first_gpu = cache_key(ResolvedRuntime {
            choice: RuntimeChoice::Wgpu,
            adapter_identity: Some("same name, device 1".to_string()),
        });
        let second_gpu = cache_key(ResolvedRuntime {
            choice: RuntimeChoice::Wgpu,
            adapter_identity: Some("same name, device 2".to_string()),
        });

        assert_ne!(cpu, first_gpu);
        assert_ne!(first_gpu, second_gpu);
    }

    #[test]
    fn identical_requests_share_the_prepared_model() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("identity.onnx");
        let bytes = identity_bytes(&path).unwrap();
        let cache = Mutex::new(ModelCache::default());

        let first = prepare_with(&cache, &path, &bytes, &adapter(), 2, 2).unwrap();
        let second = prepare_with(&cache, &path, &bytes, &adapter(), 2, 2).unwrap();

        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(cache_stats(&cache), (1, 1, 1));
    }

    #[test]
    fn changed_content_cannot_reuse_a_stale_model() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("identity.onnx");
        let bytes = identity_bytes(&path).unwrap();
        let cache = Mutex::new(ModelCache::default());
        let first = prepare_with(&cache, &path, &bytes, &adapter(), 2, 2).unwrap();

        let invalid = prepare_with(&cache, &path, b"not ONNX", &adapter(), 2, 2);
        assert!(invalid.is_err());
        let restored = prepare_with(&cache, &path, &bytes, &adapter(), 2, 2).unwrap();

        assert!(Arc::ptr_eq(&first, &restored));
        assert_eq!(cache_stats(&cache), (1, 1, 2));
    }

    #[test]
    fn adapter_and_input_shape_are_part_of_the_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("identity.onnx");
        let bytes = identity_bytes(&path).unwrap();
        let cache = Mutex::new(ModelCache::default());
        let first_adapter = adapter();
        let second_adapter = ModelAdapter {
            input_range: [-8.0, 8.0],
            ..first_adapter.clone()
        };

        let first = prepare_with(&cache, &path, &bytes, &first_adapter, 2, 2).unwrap();
        let other_adapter = prepare_with(&cache, &path, &bytes, &second_adapter, 2, 2).unwrap();
        let other_shape = prepare_with(&cache, &path, &bytes, &second_adapter, 3, 3).unwrap();

        assert!(!Arc::ptr_eq(&first, &other_adapter));
        assert!(!Arc::ptr_eq(&other_adapter, &other_shape));
        assert_eq!(cache_stats(&cache), (3, 0, 3));
    }

    #[test]
    fn cache_is_bounded_and_uses_lru_eviction() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("identity.onnx");
        let bytes = identity_bytes(&path).unwrap();
        let cache = Mutex::new(ModelCache::default());
        let adapter = adapter();

        let first = prepare_with(&cache, &path, &bytes, &adapter, 2, 2).unwrap();
        let second = prepare_with(&cache, &path, &bytes, &adapter, 3, 3).unwrap();
        prepare_with(&cache, &path, &bytes, &adapter, 4, 4).unwrap();
        prepare_with(&cache, &path, &bytes, &adapter, 5, 5).unwrap();
        let first_hit = prepare_with(&cache, &path, &bytes, &adapter, 2, 2).unwrap();
        assert!(Arc::ptr_eq(&first, &first_hit));

        prepare_with(&cache, &path, &bytes, &adapter, 6, 6).unwrap();
        let second_reloaded = prepare_with(&cache, &path, &bytes, &adapter, 3, 3).unwrap();
        let first_still_cached = prepare_with(&cache, &path, &bytes, &adapter, 2, 2).unwrap();

        assert!(!Arc::ptr_eq(&second, &second_reloaded));
        assert!(Arc::ptr_eq(&first, &first_still_cached));
        assert_eq!(cache_stats(&cache), (4, 2, 6));
    }
}
