//! Notes — what evaluation reports besides values.

use std::cell::Cell;

/// Things evaluation reports besides values.
#[derive(Debug, Default)]
pub struct Notes {
    bad_times: Cell<usize>,
}

impl Notes {
    /// A `unixt` cell that could not be read.
    pub fn bad_time(&self) {
        self.bad_times.set(self.bad_times.get() + 1);
    }

    pub fn bad_times(&self) -> usize {
        self.bad_times.get()
    }
}
