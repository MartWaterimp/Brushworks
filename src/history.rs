//! Undo history. Snapshots share layer pixel buffers through `Arc`, so only the
//! layer that an operation actually changed costs memory.

use crate::document::LayerStack;
use crate::selection::Selection;

pub struct Snapshot {
    pub label: String,
    pub stack: LayerStack,
    pub selection: Selection,
}

pub struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    pub limit: usize,
}

impl Default for History {
    fn default() -> Self {
        History {
            undo: Vec::new(),
            redo: Vec::new(),
            limit: 48,
        }
    }
}

impl History {
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// Record the state *before* an edit.
    pub fn push(&mut self, label: impl Into<String>, stack: &LayerStack, selection: &Selection) {
        self.undo.push(Snapshot {
            label: label.into(),
            stack: stack.clone(),
            selection: selection.clone(),
        });
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|s| s.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| s.label.as_str())
    }

    pub fn undo(&mut self, current: &LayerStack, selection: &Selection) -> Option<Snapshot> {
        let snapshot = self.undo.pop()?;
        self.redo.push(Snapshot {
            label: snapshot.label.clone(),
            stack: current.clone(),
            selection: selection.clone(),
        });
        if self.redo.len() > self.limit {
            self.redo.remove(0);
        }
        Some(snapshot)
    }

    pub fn redo(&mut self, current: &LayerStack, selection: &Selection) -> Option<Snapshot> {
        let snapshot = self.redo.pop()?;
        self.undo.push(Snapshot {
            label: snapshot.label.clone(),
            stack: current.clone(),
            selection: selection.clone(),
        });
        Some(snapshot)
    }
}
