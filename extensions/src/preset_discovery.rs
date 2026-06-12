use clap_sys::factory::preset_discovery::{
    clap_preset_discovery_factory, clap_preset_discovery_indexer, clap_preset_discovery_provider,
    clap_preset_discovery_provider_descriptor,
};
use std::ffi::c_char;

/// Wrapper for `clap_preset_discovery_factory*`.
#[derive(Copy, Clone)]
pub struct PresetDiscoveryFactory {
    raw: *const clap_preset_discovery_factory,
}

impl PresetDiscoveryFactory {
    /// # Safety
    /// `raw` must be a valid pointer returned by `clap_plugin_entry.get_factory`.
    pub unsafe fn from_raw(raw: *const clap_preset_discovery_factory) -> Option<Self> {
        if raw.is_null() {
            None
        } else {
            Some(Self { raw })
        }
    }

    #[inline]
    pub fn raw(&self) -> *const clap_preset_discovery_factory {
        self.raw
    }

    #[inline]
    pub fn count(&self) -> u32 {
        unsafe {
            match (*self.raw).count {
                Some(f) => f(self.raw),
                None => 0,
            }
        }
    }

    /// Get provider descriptor by index.
    #[inline]
    pub fn get_descriptor(
        &self,
        index: u32,
    ) -> Option<&'static clap_preset_discovery_provider_descriptor> {
        unsafe {
            match (*self.raw).get_descriptor {
                Some(f) => {
                    let ptr = f(self.raw, index);
                    if ptr.is_null() { None } else { Some(&*ptr) }
                }
                None => None,
            }
        }
    }

    /// Create a provider by id.
    ///
    /// # Safety
    /// - `indexer` must point to a valid `clap_preset_discovery_indexer`.
    /// - `provider_id` must be a valid, nul-terminated C string.
    #[inline]
    pub unsafe fn create(
        &self,
        indexer: *const clap_preset_discovery_indexer,
        provider_id: *const c_char,
    ) -> Option<*const clap_preset_discovery_provider> {
        match (unsafe { *self.raw }).create {
            Some(f) => {
                let ptr = unsafe { f(self.raw, indexer, provider_id) };
                if ptr.is_null() { None } else { Some(ptr) }
            }
            None => None,
        }
    }
}
