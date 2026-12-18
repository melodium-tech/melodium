#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = include_str!("../README.md")]
#![cfg_attr(feature = "mock", allow(unused))]

#[cfg(any(
    all(feature = "real", feature = "mock"),
    not(any(feature = "real", feature = "mock"))
))]
compile_error!("One of the two features 'real' or 'mock' must be enabled");

pub mod access;
pub mod api;
pub mod compose;
pub mod container;
pub mod distant;
#[cfg(feature = "real")]
mod http;
pub mod metrics;
pub mod reporting;
pub mod resources;
pub mod run;
pub mod secret;
#[cfg(feature = "real")]
mod volume;
pub mod vulnerability;

#[cfg(feature = "kubernetes")]
mod kube;

use melodium_macro::mel_package;

pub(crate) const USER_AGENT: &str = concat!("work-mel/", env!("CARGO_PKG_VERSION"));
pub(crate) static API_URL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    std::env::var("MELODIUM_API_URL")
        .unwrap_or_else(|_| "https://api.melodium.tech/0.1".to_string())
});
pub(crate) static API_TOKEN: std::sync::LazyLock<Option<String>> =
    std::sync::LazyLock::new(|| std::env::var("MELODIUM_API_TOKEN").ok());
pub(crate) static API_TAGS: std::sync::LazyLock<Option<Vec<String>>> =
    std::sync::LazyLock::new(|| {
        std::env::var("MELODIUM_API_TAGS")
            .map(|val| val.split_whitespace().map(|s| s.to_string()).collect())
            .ok()
    });

mel_package!();
