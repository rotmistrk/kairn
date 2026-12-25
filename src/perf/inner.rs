//! The shared state behind a [`PerfLog`](super::PerfLog).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Mutex;

use super::Stat;

pub(super) struct Inner {
    pub(super) on: AtomicBool,
    pub(super) slow_us: AtomicU64,
    pub(super) stats: Mutex<BTreeMap<&'static str, Stat>>,
}
