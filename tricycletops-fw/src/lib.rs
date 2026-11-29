#![cfg_attr(not(test), no_std)]

pub mod domain;

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod bsp;

#[cfg(any(all(target_arch = "arm", target_os = "none"), test))]
pub mod services;
