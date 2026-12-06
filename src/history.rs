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

    /// Number of edits currently applied; also the index of the present state.
    pub fn position(&self) -> usize {
        self.undo.len()
    }

    /// One label per edit, oldest first, including edits that are currently undone.
    pub fn steps(&self) -> Vec<String> {
        let mut steps: Vec<String> = self.undo.iter().map(|s| s.label.clone()).collect();
        steps.extend(self.redo.iter().rev().map(|s| s.label.clone()));
        steps
    }

    /// Move to the state after `target` edits and return the snapshot to apply.
    /// `target == 0` is the state before the first recorded edit.
    pub fn jump_to(
        &mut self,
        target: usize,
        current: &LayerStack,
        selection: &Selection,
    ) -> Option<Snapshot> {
        let target = target.min(self.undo.len() + self.redo.len());
        if target == self.undo.len() {
            return None;
        }

        let mut stack = current.clone();
        let mut sel = selection.clone();
        let mut label = String::new();

        while self.undo.len() > target {
            let previous = self.undo.pop()?;
            label = previous.label.clone();
            self.redo.push(Snapshot {
                label: previous.label.clone(),
                stack,
                selection: sel,
            });
            if self.redo.len() > self.limit {
                self.redo.remove(0);
            }
            stack = previous.stack;
            sel = previous.selection;
        }

        while self.undo.len() < target {
            let next = self.redo.pop()?;
            label = next.label.clone();
            self.undo.push(Snapshot {
                label: next.label.clone(),
                stack,
                selection: sel,
            });
            if self.undo.len() > self.limit {
                self.undo.remove(0);
            }
            stack = next.stack;
            sel = next.selection;
        }

        Some(Snapshot {
            label,
            stack,
            selection: sel,
        })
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

#[cfg(test)]
mod tests {
    use super::History;
    use crate::document::LayerStack;
    use crate::selection::Selection;

    fn stack_filled(value: u8) -> LayerStack {
        let mut stack = LayerStack::new(2, 2);
        stack.layers[0].pixels_mut().fill(value);
        stack
    }

    #[test]
    fn jumping_moves_back_and_forward() {
        let mut history = History::default();
        let selection = Selection::new(2, 2);
        let mut stack = stack_filled(0);
        for step in 1..=3u8 {
            history.push(format!("Step {step}"), &stack, &selection);
            stack = stack_filled(step);
        }

        assert_eq!(history.position(), 3);
        assert_eq!(history.steps().join(", "), "Step 1, Step 2, Step 3");

        let back = history.jump_to(1, &stack, &selection).expect("jump back");
        assert_eq!(back.stack.layers[0].pixels[0], 1);
        assert_eq!(history.position(), 1);
        assert_eq!(history.redo_label(), Some("Step 2"));

        let forward = history
            .jump_to(3, &back.stack, &selection)
            .expect("jump forward");
        assert_eq!(forward.stack.layers[0].pixels[0], 3);
        assert_eq!(history.position(), 3);
        assert!(history
            .jump_to(3, &forward.stack, &selection)
            .is_none());
    }
}
