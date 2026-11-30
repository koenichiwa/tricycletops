#![cfg_attr(not(test), no_std)]
pub mod domain;
pub mod infra;

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod bsp;

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod services;
