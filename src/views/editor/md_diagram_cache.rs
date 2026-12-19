//! The diagram blocks of one editor tab and their pictures, redrawn when
//! the text changes.

use crate::diagram::fence::{find_blocks, Block};
use crate::diagram::picture::Picture;

/// Blocks and pictures of the text at `revision`.
#[derive(Default)]
pub struct DiagramCache {
    revision: Option<u64>,
    drawn: Vec<(Block, Picture)>,
}

impl DiagramCache {
    /// Bring the cache to `revision`; `text` is read only when it changed.
    pub fn sync(&mut self, revision: u64, text: impl FnOnce() -> String) {
        if self.revision == Some(revision) {
            return;
        }
        self.revision = Some(revision);
        let text = text();
        let lines: Vec<&str> = text.lines().collect();
        self.drawn = find_blocks(&text)
            .into_iter()
            .map(|block| {
                let body = lines[block.open() + 1..block.close()].join("\n");
                let picture = Picture::draw(block.kind(), &body);
                (block, picture)
            })
            .collect();
    }

    /// The block with `line` among its lines and its picture.
    pub fn at(&self, line: usize) -> Option<(&Block, &Picture)> {
        self.drawn.iter().find(|(b, _)| b.contains(line)).map(|(b, p)| (b, p))
    }

    /// Every block and its picture, in order.
    pub fn blocks(&self) -> &[(Block, Picture)] {
        &self.drawn
    }

    /// Number of blocks.
    pub fn len(&self) -> usize {
        self.drawn.len()
    }

    pub fn is_empty(&self) -> bool {
        self.drawn.is_empty()
    }
}

#[cfg(test)]
#[path = "md_diagram_cache_tests.rs"]
mod tests;
