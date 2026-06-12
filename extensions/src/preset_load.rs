use clack_common::extensions::{Extension, HostExtensionSide, PluginExtensionSide, RawExtension};
use clap_sys::{
    ext::preset_load::{CLAP_EXT_PRESET_LOAD, clap_host_preset_load, clap_plugin_preset_load},
    host::clap_host,
    plugin::clap_plugin,
};
use std::ffi::{CStr, c_char};

/// Plugin-side access to `clap_plugin_preset_load`.
#[derive(Copy, Clone)]
pub struct PluginPresetLoad(RawExtension<PluginExtensionSide, clap_plugin_preset_load>);

/// Host-side access to `clap_host_preset_load`.
#[derive(Copy, Clone)]
pub struct HostPresetLoad(RawExtension<HostExtensionSide, clap_host_preset_load>);

// SAFETY: This type is repr(C) and ABI-compatible with the matching extension type.
unsafe impl Extension for PluginPresetLoad {
    const IDENTIFIER: &'static CStr = CLAP_EXT_PRESET_LOAD;
    type ExtensionSide = PluginExtensionSide;

    #[inline]
    unsafe fn from_raw(raw: RawExtension<Self::ExtensionSide>) -> Self {
        Self(unsafe { raw.cast() })
    }
}

// SAFETY: This type is repr(C) and ABI-compatible with the matching extension type.
unsafe impl Extension for HostPresetLoad {
    const IDENTIFIER: &'static CStr = CLAP_EXT_PRESET_LOAD;
    type ExtensionSide = HostExtensionSide;

    #[inline]
    unsafe fn from_raw(raw: RawExtension<Self::ExtensionSide>) -> Self {
        Self(unsafe { raw.cast() })
    }
}

impl PluginPresetLoad {
    #[inline]
    pub fn as_raw(&self) -> &clap_plugin_preset_load {
        unsafe { self.0.as_ptr().as_ref() }
    }

    /// Wrapper around `clap_plugin_preset_load.from_location`.
    ///
    /// # Safety
    /// - `plugin` must be a valid `*const clap_plugin`.
    /// - `location` and `load_key` must be valid C strings (or nullable where allowed).
    #[inline]
    pub unsafe fn from_location(
        &self,
        plugin: *const clap_plugin,
        location_kind: u32,
        location: *const c_char,
        load_key: *const c_char,
    ) -> bool {
        match self.as_raw().from_location {
            Some(f) => unsafe { f(plugin, location_kind, location, load_key) },
            None => false,
        }
    }
}

impl HostPresetLoad {
    #[inline]
    pub fn as_raw(&self) -> &clap_host_preset_load {
        unsafe { self.0.as_ptr().as_ref() }
    }

    /// Wrapper around `clap_host_preset_load.on_error`.
    ///
    /// # Safety
    /// `host`, `location`, `load_key` and `msg` must be valid where non-null.
    #[inline]
    pub unsafe fn on_error(
        &self,
        host: *const clap_host,
        location_kind: u32,
        location: *const c_char,
        load_key: *const c_char,
        os_error: i32,
        msg: *const c_char,
    ) {
        if let Some(f) = self.as_raw().on_error {
            unsafe { f(host, location_kind, location, load_key, os_error, msg) };
        }
    }

    /// Wrapper around `clap_host_preset_load.loaded`.
    ///
    /// # Safety
    /// `host`, `location`, `load_key` must be valid where non-null.
    #[inline]
    pub unsafe fn loaded(
        &self,
        host: *const clap_host,
        location_kind: u32,
        location: *const c_char,
        load_key: *const c_char,
    ) {
        if let Some(f) = self.as_raw().loaded {
            unsafe { f(host, location_kind, location, load_key) };
        }
    }
}
