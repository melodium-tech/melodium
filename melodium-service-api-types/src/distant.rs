use crate::{Uuid};
use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, Ipv6Addr};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Access {
    pub address_v4: Ipv4Addr,
    pub address_v6: Ipv6Addr,
    pub port: u16,
    pub key: Uuid,
}
