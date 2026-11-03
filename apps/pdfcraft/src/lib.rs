//! OpenHarmony host for the native PdfCraft workbench.
#![cfg(target_env = "ohos")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

#[allow(dead_code)]
mod logging;
mod ohos;

pub use ohos::start;
