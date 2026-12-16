//! Market Risk Lab core: lesson loading, local persistence, scope gating, and
//! the provider-neutral instructor interface. Independent of Tauri so it can be
//! tested as an ordinary Rust library.

pub mod demo;
#[cfg(feature = "gateway")]
pub mod gateway;
pub mod gating;
pub mod instructor;
pub mod lesson;
pub mod model;
pub mod service;
pub mod store;
