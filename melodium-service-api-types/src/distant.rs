//! How to reach a machine.

use crate::Uuid;
use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, Ipv6Addr};

/// How to reach a machine: its addresses, its port and the key it accepts.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Access {
    /// Its IPv4 address.
    pub address_v4: Ipv4Addr,
    /// Its IPv6 address.
    pub address_v6: Ipv6Addr,
    /// The port to reach it on.
    pub port: u16,
    /// The key it accepts.
    pub key: Uuid,
}
