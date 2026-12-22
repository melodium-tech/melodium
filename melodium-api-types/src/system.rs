//! The system a machine must run: an operating system or one image.

use serde::{Deserialize, Serialize};

/// What the worker runs on: an operating system described by its characteristics,
/// or one exact machine image. Both cannot be given at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum System {
    /// Operating system the worker must run.
    Os(Os),
    /// Name of the machine image the worker must boot from, resolved by whatever spawns the worker (never a container image).
    Image(String),
}

/// The system need of a request, `None` when the request has no specific need.
///
/// It is written as an `os` or an `image` field of the request, and a request with both is refused.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SystemFields", into = "SystemFields")]
pub struct SystemRequest(pub Option<System>);

#[derive(Serialize, Deserialize)]
struct SystemFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    os: Option<Os>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<String>,
}

impl TryFrom<SystemFields> for SystemRequest {
    type Error = String;
    fn try_from(fields: SystemFields) -> Result<Self, Self::Error> {
        match (fields.os, fields.image) {
            (None, None) => Ok(SystemRequest(None)),
            (Some(os), None) => Ok(SystemRequest(Some(System::Os(os)))),
            (None, Some(image)) => Ok(SystemRequest(Some(System::Image(image)))),
            (Some(_), Some(_)) => Err(
                "an operating system and a machine image cannot be requested together".to_string(),
            ),
        }
    }
}

impl From<SystemRequest> for SystemFields {
    fn from(request: SystemRequest) -> Self {
        match request.0 {
            None => SystemFields {
                os: None,
                image: None,
            },
            Some(System::Os(os)) => SystemFields {
                os: Some(os),
                image: None,
            },
            Some(System::Image(image)) => SystemFields {
                os: None,
                image: Some(image),
            },
        }
    }
}

impl std::fmt::Display for System {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            System::Os(os) => write!(f, "{os}"),
            System::Image(image) => write!(f, "image {image}"),
        }
    }
}

/// Operating system, described by its characteristics.
///
/// For Linux, `distribution` is the `ID` field of `/etc/os-release` (`ubuntu`, `debian`, `nixos`...)
/// and `version` its `VERSION_ID`, so they do not depend on the provider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Os {
    /// Its family.
    pub family: OsFamily,
    /// The distribution, absent when any suits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distribution: Option<String>,
    /// The version, absent when any suits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl std::fmt::Display for Os {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.family)?;
        if let Some(distribution) = &self.distribution {
            write!(f, " {distribution}")?;
        }
        if let Some(version) = &self.version {
            write!(f, " {version}")?;
        }
        Ok(())
    }
}

/// A family of operating systems.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum OsFamily {
    /// Linux.
    Linux,
    /// Windows.
    Windows,
    /// macOS.
    Macos,
    /// FreeBSD.
    Freebsd,
    /// OpenBSD.
    Openbsd,
    /// NetBSD.
    Netbsd,
    /// Solaris.
    Solaris,
    /// illumos.
    Illumos,
    /// AIX.
    Aix,
    /// IBM i.
    Ibmi,
    /// z/OS.
    Zos,
    /// A family this version of the types does not know.
    #[serde(other)]
    Unknown,
}

impl std::fmt::Display for OsFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OsFamily::Linux => write!(f, "linux"),
            OsFamily::Windows => write!(f, "windows"),
            OsFamily::Macos => write!(f, "macos"),
            OsFamily::Freebsd => write!(f, "freebsd"),
            OsFamily::Openbsd => write!(f, "openbsd"),
            OsFamily::Netbsd => write!(f, "netbsd"),
            OsFamily::Solaris => write!(f, "solaris"),
            OsFamily::Illumos => write!(f, "illumos"),
            OsFamily::Aix => write!(f, "aix"),
            OsFamily::Ibmi => write!(f, "ibmi"),
            OsFamily::Zos => write!(f, "zos"),
            _ => write!(f, "unknown"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_os_family() {
        let os: Os = serde_json::from_str(r#"{"family": "plan9"}"#).unwrap();
        assert_eq!(os.family, OsFamily::Unknown);
        assert_eq!(os.distribution, None);
    }

    #[test]
    fn display() {
        for (system, text) in [
            (
                System::Os(Os {
                    family: OsFamily::Linux,
                    distribution: None,
                    version: None,
                }),
                "linux",
            ),
            (
                System::Os(Os {
                    family: OsFamily::Linux,
                    distribution: Some("ubuntu".to_string()),
                    version: Some("24.04".to_string()),
                }),
                "linux ubuntu 24.04",
            ),
            (
                System::Os(Os {
                    family: OsFamily::Windows,
                    distribution: None,
                    version: Some("2022".to_string()),
                }),
                "windows 2022",
            ),
            (System::Image("nixos-ci".to_string()), "image nixos-ci"),
        ] {
            assert_eq!(system.to_string(), text);
        }
    }
}
