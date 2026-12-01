//! Nodo's engine, shared by the desktop app and the `nodo` CLI. No UI.
//!
//! - [`model`]: networks, devices, identities, observations
//! - [`db`] / [`doc`]: the map file (SQLite) and the open map
//! - [`mapfile`]: safe copy / move, cloud-sync folders, the lock file, conflict copies
//! - [`discover`]: passive (neighbour table, mDNS, SSDP) and on-request sources (subnet scan,
//!   Tailscale, AWS, WireGuard, a server's Docker containers over SSH), each a parser tested
//!   on fixtures plus a thin runner
//! - [`containers`]: containers on the map, their incident rule and suggested checks
//! - [`identity`]: observations → devices, merge / split
//! - [`graph`] / [`layout`]: the tree to draw and its positions
//! - [`monitor`]: reachability state machine and the probing engine
//! - [`export`] / [`render`]: CSV / JSON / Mermaid, SVG / PDF
//! - [`this_computer`]: which device is the computer Nodo runs on (worked out at runtime)
pub mod agent;
pub mod background;
pub mod cidr;
pub mod cmd;
pub mod containers;
pub mod db;
pub mod discover;
pub mod doc;
pub mod export;
pub mod feed;
pub mod graph;
pub mod host_services;
pub mod identity;
pub mod layout;
pub mod links;
pub mod mac;
pub mod mapfile;
pub mod model;
pub mod monitor;
pub mod paths;
pub mod probe;
pub mod remote;
pub mod render;
pub mod services;
pub mod shell_env;
pub mod share;
pub mod sync;
pub mod time;
pub mod this_computer;
pub mod tools;
pub mod vms;
pub mod wol;
