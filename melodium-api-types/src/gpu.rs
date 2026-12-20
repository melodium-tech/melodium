use serde::{Deserialize, Serialize};

/// GPUs needed by the engine of a run, or by one of its containers.
///
/// GPUs are dedicated to whoever declares them, and all the GPU needs of one run must fit one machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Gpu {
    /// Number of GPUs, at least 1.
    pub count: u32,
    /// Vendor, for example `nvidia`, compared case-insensitively.
    pub vendor: Option<String>,
    /// Model, for example `L4`, compared case-insensitively.
    pub model: Option<String>,
    /// Minimum memory of each GPU, in megabytes.
    pub memory: Option<u32>,
}
