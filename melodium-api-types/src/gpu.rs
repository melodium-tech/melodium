//! GPUs a run or a container asks for.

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

impl std::fmt::Display for Gpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.count)?;
        if let Some(vendor) = &self.vendor {
            write!(f, " {vendor}")?;
        }
        if let Some(model) = &self.model {
            write!(f, " {model}")?;
        }
        write!(f, " {}", if self.count == 1 { "GPU" } else { "GPUs" })?;
        if let Some(memory) = self.memory {
            write!(f, " of at least {memory} MB")?;
            if self.count != 1 {
                write!(f, " each")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gpu_need_reads_as_a_sentence() {
        let gpu = |count, vendor: Option<&str>, model: Option<&str>, memory| Gpu {
            count,
            vendor: vendor.map(str::to_string),
            model: model.map(str::to_string),
            memory,
        };
        assert_eq!(gpu(1, None, None, None).to_string(), "1 GPU");
        assert_eq!(
            gpu(2, Some("nvidia"), Some("L4"), Some(24000)).to_string(),
            "2 nvidia L4 GPUs of at least 24000 MB each"
        );
        assert_eq!(
            gpu(1, Some("amd"), None, Some(8000)).to_string(),
            "1 amd GPU of at least 8000 MB"
        );
    }
}
