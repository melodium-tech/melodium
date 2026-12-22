//! CPU architectures, as runs ask for them and machines report them.

use serde::{Deserialize, Serialize};

/// CPU architecture, named as in the OCI image specification (`GOARCH` values),
/// with `wasm32` and `wasm64` for WebAssembly.
///
/// The names Rust uses (`x86_64`, `aarch64`, `i686`, `powerpc64le`, `loongarch64`, `mipsel`...) are also read,
/// but architectures are always written with the OCI names.
#[derive(Copy, Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Arch {
    /// x86-64 (`amd64`, or `x86_64`).
    #[serde(alias = "x86_64")]
    Amd64,
    /// 64-bit ARM (`arm64`, or `aarch64`).
    #[serde(alias = "aarch64")]
    Arm64,
    /// 32-bit x86 (`386`, or `x86`, `i686`, `i586`, `i386`).
    #[serde(
        rename = "386",
        alias = "x86",
        alias = "i686",
        alias = "i586",
        alias = "i386"
    )]
    I386,
    /// 32-bit ARM (`arm`, or `armv7`).
    #[serde(alias = "armv7")]
    Arm,
    /// 64-bit RISC-V (`riscv64`).
    #[serde(alias = "riscv64gc")]
    Riscv64,
    /// 64-bit little-endian POWER (`ppc64le`).
    #[serde(alias = "powerpc64le")]
    Ppc64le,
    /// 64-bit big-endian POWER (`ppc64`).
    #[serde(alias = "powerpc64")]
    Ppc64,
    /// IBM Z (`s390x`).
    S390x,
    /// 64-bit LoongArch (`loong64`).
    #[serde(alias = "loongarch64")]
    Loong64,
    /// 32-bit big-endian MIPS (`mips`).
    Mips,
    /// 32-bit little-endian MIPS (`mipsle`).
    #[serde(alias = "mipsel")]
    Mipsle,
    /// 64-bit big-endian MIPS (`mips64`).
    Mips64,
    /// 64-bit little-endian MIPS (`mips64le`).
    #[serde(alias = "mips64el")]
    Mips64le,
    /// 32-bit WebAssembly (`wasm32`).
    #[serde(alias = "wasm")]
    Wasm32,
    /// 64-bit WebAssembly (`wasm64`).
    Wasm64,
    /// An architecture this version of the types does not know.
    #[serde(other)]
    Unknown,
}

impl Arch {
    /// Architecture of the machine this build runs on.
    pub fn host() -> Arch {
        let little = cfg!(target_endian = "little");
        if cfg!(target_arch = "x86_64") {
            Arch::Amd64
        } else if cfg!(target_arch = "aarch64") {
            Arch::Arm64
        } else if cfg!(target_arch = "x86") {
            Arch::I386
        } else if cfg!(target_arch = "arm") {
            Arch::Arm
        } else if cfg!(target_arch = "riscv64") {
            Arch::Riscv64
        } else if cfg!(target_arch = "powerpc64") {
            if little {
                Arch::Ppc64le
            } else {
                Arch::Ppc64
            }
        } else if cfg!(target_arch = "s390x") {
            Arch::S390x
        } else if cfg!(target_arch = "loongarch64") {
            Arch::Loong64
        } else if cfg!(target_arch = "mips") {
            if little {
                Arch::Mipsle
            } else {
                Arch::Mips
            }
        } else if cfg!(target_arch = "mips64") {
            if little {
                Arch::Mips64le
            } else {
                Arch::Mips64
            }
        } else if cfg!(target_arch = "wasm32") {
            Arch::Wasm32
        } else if cfg!(target_arch = "wasm64") {
            Arch::Wasm64
        } else {
            Arch::Unknown
        }
    }
}

impl std::fmt::Display for Arch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Arch::Amd64 => write!(f, "amd64"),
            Arch::Arm64 => write!(f, "arm64"),
            Arch::I386 => write!(f, "386"),
            Arch::Arm => write!(f, "arm"),
            Arch::Riscv64 => write!(f, "riscv64"),
            Arch::Ppc64le => write!(f, "ppc64le"),
            Arch::Ppc64 => write!(f, "ppc64"),
            Arch::S390x => write!(f, "s390x"),
            Arch::Loong64 => write!(f, "loong64"),
            Arch::Mips => write!(f, "mips"),
            Arch::Mipsle => write!(f, "mipsle"),
            Arch::Mips64 => write!(f, "mips64"),
            Arch::Mips64le => write!(f, "mips64le"),
            Arch::Wasm32 => write!(f, "wasm32"),
            Arch::Wasm64 => write!(f, "wasm64"),
            _ => write!(f, "unknown"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_is_known() {
        assert_ne!(Arch::host(), Arch::Unknown);
    }

    #[test]
    fn arch_rust_aliases() {
        for (alias, arch) in [
            ("x86_64", Arch::Amd64),
            ("aarch64", Arch::Arm64),
            ("x86", Arch::I386),
            ("i686", Arch::I386),
            ("armv7", Arch::Arm),
            ("riscv64gc", Arch::Riscv64),
            ("powerpc64le", Arch::Ppc64le),
            ("powerpc64", Arch::Ppc64),
            ("loongarch64", Arch::Loong64),
            ("mipsel", Arch::Mipsle),
            ("mips64el", Arch::Mips64le),
            ("wasm", Arch::Wasm32),
        ] {
            assert_eq!(
                serde_json::from_value::<Arch>(serde_json::json!(alias)).unwrap(),
                arch
            );
        }
        // Written with the OCI name.
        assert_eq!(
            serde_json::to_value(Arch::Amd64).unwrap(),
            serde_json::json!("amd64")
        );
    }

    #[test]
    fn arch_names() {
        for (arch, name) in [
            (Arch::Amd64, "amd64"),
            (Arch::Arm64, "arm64"),
            (Arch::I386, "386"),
            (Arch::Arm, "arm"),
            (Arch::Riscv64, "riscv64"),
            (Arch::Ppc64le, "ppc64le"),
            (Arch::Ppc64, "ppc64"),
            (Arch::S390x, "s390x"),
            (Arch::Loong64, "loong64"),
            (Arch::Mips, "mips"),
            (Arch::Mipsle, "mipsle"),
            (Arch::Mips64, "mips64"),
            (Arch::Mips64le, "mips64le"),
            (Arch::Wasm32, "wasm32"),
            (Arch::Wasm64, "wasm64"),
        ] {
            assert_eq!(arch.to_string(), name);
            assert_eq!(serde_json::to_value(arch).unwrap(), serde_json::json!(name));
            assert_eq!(
                serde_json::from_value::<Arch>(serde_json::json!(name)).unwrap(),
                arch
            );
        }
        assert_eq!(
            serde_json::from_value::<Arch>(serde_json::json!("sparc64")).unwrap(),
            Arch::Unknown
        );
    }
}
