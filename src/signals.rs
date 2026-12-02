// Copyright (C) 2026 Jorge Andre Castro
// license  "MIT OR Apache-2.0"

//! Global asynchronous signals for sharing BMP280 data.
//!
//! Uses `CriticalSectionRawMutex`: safe to access from interrupts.

#![forbid(unsafe_code)]

#[cfg(all(feature = "time-riscv", feature = "time-arm"))]
compile_error!("Features \"time-riscv\" and \"time-arm\" are mutually exclusive.");

#[cfg(all(feature = "sync-riscv", feature = "sync-arm"))]
compile_error!("Features \"sync-riscv\" and \"sync-arm\" are mutually exclusive.");

#[cfg(feature = "time-riscv")]
extern crate hazard3_time;

#[cfg(feature = "time-riscv")]
use hazard3_time::Timer;

#[cfg(feature = "time-arm")]
extern crate embassy_time;

#[cfg(feature = "time-arm")]
use embassy_time::Timer;

#[cfg(feature = "sync-riscv")]
extern crate hazard3_sync as embassy_sync;

#[cfg(feature = "sync-arm")]
extern crate embassy_sync;

use crate::Bmp280Data;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};

/// Latest published measurement (compensated temperature and pressure).
pub static BMP280_SIGNAL: Signal<CriticalSectionRawMutex, Bmp280Data> = Signal::new();