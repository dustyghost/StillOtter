//! Transactional editing and bounded history independent of UI event callbacks.
use crate::domain::*;
#[derive(Clone, Debug)]
pub enum Edit {
    SetAllLocked(bool),
    SetLocked {
        id: String,
        locked: bool,
    },
    Move {
        id: String,
        to: Point,
    },
    Transform {
        id: String,
        center: Point,
        size: Point,
        angle: f32,
    },
    Filters {
        id: String,
        value: Filters,
    },
    Clip {
        id: String,
        points: Option<Vec<Point>>,
    },
    Add(Vec<Reference>),
    Arrange(Vec<(String, Point)>),
    Remove(String),
    Front(String),
    Back(String),
    Rename(String),
}
pub struct Editor {
    pub board: Board,
    undo: Vec<Board>,
    redo: Vec<Board>,
    pub revision: u64,
    pub dirty: bool,
}
impl Editor {
    pub fn new(board: Board) -> Self {
        Self {
            board,
            undo: vec![],
            redo: vec![],
            revision: 0,
            dirty: false,
        }
    }
    pub fn execute(&mut self, edit: Edit) -> Result<(), String> {
        let mut next = self.board.clone();
        let front = matches!(&edit, Edit::Front(_));
        match edit {
            Edit::SetAllLocked(locked) => {
                if next.images.iter().all(|image| image.locked == locked) {
                    return Ok(());
                }
                for image in &mut next.images {
                    image.locked = locked;
                }
            }
            Edit::Add(items) => next.images.extend(items),
            Edit::Arrange(centers) => {
                let mut seen = std::collections::HashSet::new();
                for (id, center) in centers {
                    if !seen.insert(id.clone()) {
                        return Err("Duplicate arranged image".into());
                    }
                    let image = next
                        .images
                        .iter_mut()
                        .find(|i| i.id == id)
                        .ok_or("Image no longer exists")?;
                    if image.locked {
                        return Err("Unlock the image before moving it".into());
                    }
                    image.center = center;
                }
            }
            Edit::Remove(id) => next.images.retain(|i| i.id != id),
            Edit::Rename(name) => next.name = name,
            Edit::Front(id) | Edit::Back(id) => {
                if let Some(n) = next.images.iter().position(|i| i.id == id) {
                    let i = next.images.remove(n);
                    if front {
                        next.images.push(i)
                    } else {
                        next.images.insert(0, i)
                    }
                }
            }
            e => {
                let id = match &e {
                    Edit::SetLocked { id, .. }
                    | Edit::Move { id, .. }
                    | Edit::Transform { id, .. }
                    | Edit::Filters { id, .. }
                    | Edit::Clip { id, .. } => id,
                    _ => unreachable!(),
                };
                let i = next
                    .images
                    .iter_mut()
                    .find(|i| &i.id == id)
                    .ok_or("Image no longer exists")?;
                match e {
                    Edit::SetLocked { locked, .. } => i.locked = locked,
                    Edit::Move { .. } | Edit::Transform { .. } if i.locked => {
                        return Err("Unlock the image before transforming it".into());
                    }
                    Edit::Move { to, .. } => i.center = to,
                    Edit::Transform {
                        center,
                        size,
                        angle,
                        ..
                    } => {
                        i.center = center;
                        i.size = size;
                        i.angle = angle
                    }
                    Edit::Filters { value, .. } => i.filters = value,
                    Edit::Clip { points, .. } => i.clip = points,
                    _ => unreachable!(),
                }
            }
        }
        next.updated = now();
        next.validate()?;
        self.undo.push(self.board.clone());
        if self.undo.len() > 40 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.board = next;
        self.mark_changed();
        Ok(())
    }
    pub fn mark_changed(&mut self) {
        self.revision += 1;
        self.dirty = true;
        self.board.updated = now()
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) {
        if let Some(b) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.board, b));
            self.mark_changed()
        }
    }
    pub fn redo(&mut self) {
        if let Some(b) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.board, b));
            self.mark_changed()
        }
    }
}
