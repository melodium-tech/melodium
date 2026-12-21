//! The API of Cadence.CI, as the engine names its types: the ones of `melodium-api-types`.

use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use uuid::Uuid;

pub use melodium_api_types::{
    Arch, ExecutionRunContainerRequest as Container,
    ExecutionRunDistributionResponse as DistributionResponse, ExecutionRunLocalEnd as LocalEnd,
    ExecutionRunLocalLaunched as LocalLaunched, ExecutionRunModeRequest as ModeRequest,
    ExecutionRunRequest as Request, ExecutionRunRequestConfig as RequestConfig,
    ExecutionRunResponse as Response, ExecutionRunResult as DistributionResult,
    ExecutionRunServiceContainerRequest as ServiceContainer, ExecutionRunVolume as Volume,
    ExecutionRunVolumeMount as VolumeMount, Gpu, Os, OsFamily, ServiceMode, Source, SourceOrigin,
    System, SystemRequest,
};

/// How to reach the machine of a distributed run, and what the engine decides about the
/// connection. Only the first four fields are exchanged with the API.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Access {
    pub id: Uuid,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
    pub key: Uuid,
    #[serde(skip)] // Default to false
    pub disable_tls: bool,
    /// Whether plain TCP may be used with addresses other than loopback ones.
    #[serde(skip)] // Default to false
    pub allow_plain_tcp: bool,
}

impl From<melodium_api_types::ExecutionRunDistributionAccess> for Access {
    fn from(access: melodium_api_types::ExecutionRunDistributionAccess) -> Self {
        Access {
            id: access.id,
            addresses: access.addresses,
            port: access.port,
            key: access.key,
            disable_tls: false,
            allow_plain_tcp: false,
        }
    }
}

impl From<Access> for melodium_api_types::ExecutionRunDistributionAccess {
    fn from(access: Access) -> Self {
        melodium_api_types::ExecutionRunDistributionAccess {
            id: access.id,
            addresses: access.addresses,
            port: access.port,
            key: access.key,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> Request {
        Request {
            config: None,
            id: None,
            organization_id: None,
            edition: None,
            version: "0.11.2".to_string(),
            mode: ModeRequest::Direct,
            max_duration: None,
            memory: None,
            cpu: None,
            storage: None,
            arch: None,
            system: SystemRequest(None),
            gpu: None,
            volumes: vec![],
            containers: vec![],
            service_containers: vec![],
            tags: vec![],
            group_id: None,
            parent_id: None,
            local_exec: false,
            source: None,
            cache_scope: None,
        }
    }

    #[test]
    fn source_serialization() {
        let mut request = request();
        let json = serde_json::to_value(&request).unwrap();
        assert!(json.get("source").is_none());

        request.source = Some(Source {
            repository: Some("https://gitlab.com/melodium/melodium.git".to_string()),
            revision: Some("1f316f6c".to_string()),
            reference: None,
            path: None,
            origin: SourceOrigin::Program,
        });
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(
            json["source"],
            serde_json::json!({
                "repository": "https://gitlab.com/melodium/melodium.git",
                "revision": "1f316f6c",
                "origin": "program"
            })
        );
        let unknown: Source = serde_json::from_str(r#"{"origin": "satellite"}"#).unwrap();
        assert_eq!(unknown.origin, SourceOrigin::Unknown);
    }

    #[test]
    fn os_serialization() {
        let mut request = request();
        request.system = SystemRequest(Some(System::Os(Os {
            family: OsFamily::Linux,
            distribution: Some("nixos".to_string()),
            version: Some("25.05".to_string()),
        })));

        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(
            json["os"],
            serde_json::json!({"family": "linux", "distribution": "nixos", "version": "25.05"})
        );
        assert!(json.get("image").is_none());
        assert!(json.get("system").is_none());
    }

    #[test]
    fn image_serialization() {
        let mut request = request();
        request.system = SystemRequest(Some(System::Image("nixos-ci".to_string())));

        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["image"], "nixos-ci");
        assert!(json.get("os").is_none());
    }

    #[test]
    fn system_omitted_when_unset() {
        let json = serde_json::to_value(request()).unwrap();
        assert!(json.get("os").is_none());
        assert!(json.get("image").is_none());
    }

    #[test]
    fn system_roundtrip() {
        for system in [
            None,
            Some(System::Image("nixos-ci".to_string())),
            Some(System::Os(Os {
                family: OsFamily::Windows,
                distribution: None,
                version: Some("2022".to_string()),
            })),
        ] {
            let mut original = request();
            original.system = SystemRequest(system.clone());
            let back: Request =
                serde_json::from_value(serde_json::to_value(&original).unwrap()).unwrap();
            assert_eq!(back.system.0, system);
        }
    }

    #[test]
    fn os_and_image_together_refused() {
        let mut json = serde_json::to_value(request()).unwrap();
        json["os"] = serde_json::json!({"family": "linux"});
        json["image"] = serde_json::json!("nixos-ci");
        assert!(serde_json::from_value::<Request>(json).is_err());
    }

    #[test]
    fn gpu_serialization() {
        let mut request = request();
        let json = serde_json::to_value(&request).unwrap();
        assert!(json.get("gpu").is_none());

        request.gpu = Some(Gpu {
            count: 1,
            vendor: Some("nvidia".to_string()),
            model: Some("L4".to_string()),
            memory: Some(24000),
        });
        request.containers.push(Container {
            name: "torch".to_string(),
            image: "pytorch/pytorch".to_string(),
            pull_secret: "{}".to_string(),
            pull_secret_name: None,
            memory: 8000,
            cpu: 2000,
            storage: 20000,
            arch: None,
            mounts: vec![],
            gpu: Some(Gpu {
                count: 2,
                vendor: None,
                model: None,
                memory: None,
            }),
        });
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(
            json["gpu"],
            serde_json::json!({"count": 1, "vendor": "nvidia", "model": "L4", "memory": 24000})
        );
        assert_eq!(
            json["containers"][0]["gpu"],
            serde_json::json!({"count": 2, "vendor": null, "model": null, "memory": null})
        );

        let back: Request = serde_json::from_value(json).unwrap();
        assert_eq!(back.gpu, request.gpu);
        assert_eq!(back.containers[0].gpu, request.containers[0].gpu);
    }

    #[test]
    fn gpu_display() {
        let mut gpu = Gpu {
            count: 1,
            vendor: None,
            model: None,
            memory: None,
        };
        assert_eq!(gpu.to_string(), "1 GPU");
        gpu.count = 2;
        gpu.model = Some("L4".to_string());
        assert_eq!(gpu.to_string(), "2 L4 GPUs");
        gpu.count = 1;
        gpu.memory = Some(16000);
        assert_eq!(gpu.to_string(), "1 L4 GPU of at least 16000 MB");
        gpu.count = 2;
        gpu.vendor = Some("nvidia".to_string());
        gpu.memory = Some(24000);
        assert_eq!(
            gpu.to_string(),
            "2 nvidia L4 GPUs of at least 24000 MB each"
        );
    }

    #[test]
    fn unknown_os_family() {
        let os: Os = serde_json::from_str(r#"{"family": "plan9"}"#).unwrap();
        assert_eq!(os.family, OsFamily::Unknown);
        assert_eq!(os.distribution, None);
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
