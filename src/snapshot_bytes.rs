//! SnapshotBytes — how much memory an undo snapshot holds, so undo history
//! can be bounded by memory instead of by step count.

use std::mem::size_of;

/// Approximate heap and inline bytes held by one snapshot.
pub trait SnapshotBytes {
    fn snapshot_bytes(&self) -> usize;
}

impl SnapshotBytes for String {
    fn snapshot_bytes(&self) -> usize {
        size_of::<String>() + self.capacity()
    }
}

impl<T: SnapshotBytes> SnapshotBytes for Vec<T> {
    fn snapshot_bytes(&self) -> usize {
        let unused = self.capacity() - self.len();
        size_of::<Vec<T>>() + unused * size_of::<T>() + self.iter().map(T::snapshot_bytes).sum::<usize>()
    }
}

impl<T: SnapshotBytes> SnapshotBytes for Option<T> {
    fn snapshot_bytes(&self) -> usize {
        self.as_ref().map_or(size_of::<Option<T>>(), |v| v.snapshot_bytes())
    }
}

impl<A: SnapshotBytes, B: SnapshotBytes> SnapshotBytes for (A, B) {
    fn snapshot_bytes(&self) -> usize {
        self.0.snapshot_bytes() + self.1.snapshot_bytes()
    }
}
