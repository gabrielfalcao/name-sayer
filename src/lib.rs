#![allow(unused)]
pub(crate) mod errors;
pub use errors::{Error, Exit, Result};
pub mod dispatch;
pub use dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};

#[doc(hidden)] pub mod core;
#[doc(inline)] pub use core::{glob_to_regex, setup_logger};

#[doc(hidden)] pub mod client;
#[doc(inline)] pub use client::{PrintProvider, query};

#[doc(hidden)] pub mod server;
#[doc(inline)] pub use server::{DEFAULT_BLOCKING_IP, DNSServer};

#[doc(hidden)] pub mod resolver;
#[doc(inline)] pub use resolver::ConfigResolver;

#[doc(hidden)] pub mod models;
#[doc(inline)] pub use models::{BlockedAddress, validate_blocked_address};

#[doc(hidden)] pub mod upstream;
use std::{
    io::{self, Read},
    sync::LazyLock,
};

use flate2::read::GzDecoder;
use lazy_mut::LazyMut;
#[doc(inline)]
pub use upstream::{
    ALL_UPSTREAM_SERVERS,
    UPSTREAM_SERVERS,
    UpstreamServer,
    upstream_servers_to_ipv4_addr_vec,
    upstream_servers_to_struct,
};

fn gunzip_bytes(compressed_data: &[u8]) -> io::Result<Vec<u8>> {
    let mut decoder = GzDecoder::new(compressed_data);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed)?;
    Ok(decompressed)
}
