//! Native panels and orchestration; model edits go through Editor.
mod canvas;
mod design;
mod jobs;
mod panels;
mod smoke;
mod workspace;
use crate::{
    commands::{Edit, Editor},
    dialogs::{self, Kind},
    domain::*,
    imaging,
    persistence::{self, Library},
    viewport::{Drag, Viewport},
};
use eframe::egui::{
    self, Color32, Key, PointerButton, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions,
    Vec2,
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};
#[derive(Clone)]
enum Action {
    New(String),
    Open(PathBuf),
    Close,
    Import(PathBuf),
    Delete(persistence::Entry),
}
enum Message {
    Choice(Kind, Result<Vec<PathBuf>, String>),
    Arranged {
        id: String,
        revision: u64,
        result: Result<crate::arrangement::Layout, String>,
    },
    Added(Result<Vec<Reference>, String>),
    Loaded(Result<Board, String>, bool),
    Saved {
        result: Result<(), String>,
        id: String,
        revision: u64,
        board: Board,
    },
    Exported {
        result: Result<(), String>,
        revision: u64,
    },
    Library(Result<Library, String>),
    Deleted(Result<crate::trash::Receipt, String>),
    Restored(Result<persistence::Entry, String>),
}
pub struct Studio {
    pub editor: Option<Editor>,
    pub view: Viewport,
    selected: Option<String>,
    library: Option<Library>,
    library_open: bool,
    focus_mode: bool,
    textures: HashMap<String, (String, TextureHandle, imaging::AlphaMask)>,
    previews: HashMap<String, TextureHandle>,
    tx: Sender<Message>,
    rx: Receiver<Message>,
    busy: bool,
    saving: Option<(String, u64)>,
    status: String,
    error: Option<String>,
    last_edit: Instant,
    pending: Option<Action>,
    backup_revision: Option<u64>,
    drag: Option<Drag>,
    draft: Option<Reference>,
    lasso: bool,
    filter_draft: Option<Filters>,
    arranging: bool,
    canvas_rect: Rect,
    fit_next: bool,
    name_dialog: Option<bool>,
    name_text: String,
    help: bool,
    smoke: bool,
    frames: u32,
    quit_after_save: bool,
    delete_target: Option<persistence::Entry>,
    undo_delete: Option<crate::trash::Receipt>,
}
impl Studio {
    pub fn new(cc: &eframe::CreationContext<'_>, smoke: bool) -> Self {
        Self::with_context(&cc.egui_ctx, smoke)
    }
    pub fn with_context(ctx: &egui::Context, smoke: bool) -> Self {
        design::apply(ctx);
        let (tx, rx) = mpsc::channel();
        let mut s = Self {
            editor: None,
            view: Viewport::default(),
            selected: None,
            library: None,
            library_open: true,
            focus_mode: false,
            textures: HashMap::new(),
            previews: HashMap::new(),
            tx,
            rx,
            busy: true,
            saving: None,
            status: "Opening local library…".into(),
            error: None,
            last_edit: Instant::now(),
            pending: None,
            backup_revision: None,
            drag: None,
            draft: None,
            lasso: false,
            filter_draft: None,
            arranging: false,
            canvas_rect: Rect::NOTHING,
            fit_next: true,
            name_dialog: None,
            name_text: String::new(),
            help: false,
            smoke,
            frames: 0,
            quit_after_save: false,
            delete_target: None,
            undo_delete: None,
        };
        let tx = s.tx.clone();
        let root = if smoke || cfg!(test) {
            Ok(std::env::temp_dir().join(format!("stillotter-smoke-{}", id())))
        } else {
            crate::platform::library_path()
        };
        std::thread::spawn(move || {
            let _ = tx.send(Message::Library(root.and_then(Library::open)));
        });
        if smoke {
            s.seed_smoke_scene();
        }
        s
    }
    fn fail(&mut self, e: String) {
        self.error = Some(e);
        self.status = "Action failed — your open board is kept".into()
    }
    fn edit(&mut self, e: Edit) {
        if let Some(editor) = &mut self.editor {
            match editor.execute(e) {
                Ok(()) => {
                    self.last_edit = Instant::now();
                    self.status = "Changes waiting to save".into();
                    self.backup_revision = None;
                }
                Err(e) => self.fail(e),
            }
        }
    }
    fn selected_image(&self) -> Option<Reference> {
        self.editor
            .as_ref()?
            .board
            .images
            .iter()
            .find(|i| Some(&i.id) == self.selected.as_ref())
            .cloned()
    }
    fn set_selection(&mut self, id: Option<String>) {
        self.commit_filters();
        self.selected = id;
        self.lasso = false;
        self.draft = None;
        self.drag = None;
    }
    fn commit_filters(&mut self) {
        if let (Some(f), Some(i)) = (self.filter_draft.take(), self.selected_image()) {
            if f != i.filters {
                self.edit(Edit::Filters { id: i.id, value: f })
            }
        }
    }
    fn toggle_focus(&mut self) {
        if self
            .editor
            .as_ref()
            .is_none_or(|e| e.board.images.is_empty())
        {
            return;
        }
        self.commit_filters();
        self.drag = None;
        self.draft = None;
        self.lasso = false;
        self.focus_mode = !self.focus_mode;
        self.library_open = false;
        self.fit_next = true;
    }
    pub fn ui(&mut self, ctx: &egui::Context) {
        self.poll(ctx);
        if self.smoke {
            self.prepare_smoke_library(ctx);
        }
        if !ctx.input(|i| i.focused) && self.drag.is_some() {
            if let Some(i) = self.draft.take() {
                self.edit(Edit::Transform {
                    id: i.id,
                    center: i.center,
                    size: i.size,
                    angle: i.angle,
                });
            }
            self.drag = None;
            self.lasso = false;
            self.commit_filters();
        }
        self.frames += 1;
        ctx.request_repaint_after(Duration::from_millis(100));
        if !self.focus_mode {
            egui::TopBottomPanel::top("top")
                .frame(
                    egui::Frame::new()
                        .fill(design::PANEL)
                        .inner_margin(egui::Margin::symmetric(14, 8)),
                )
                .show(ctx, |ui| self.header_ui(ui));
            egui::TopBottomPanel::bottom("status")
                .frame(
                    egui::Frame::new()
                        .fill(design::PANEL)
                        .inner_margin(egui::Margin::symmetric(14, 4)),
                )
                .show(ctx, |ui| self.status_ui(ui));
            if !self.library_open
                && self
                    .editor
                    .as_ref()
                    .is_some_and(|e| !e.board.images.is_empty())
            {
                egui::SidePanel::right("studio")
                    .exact_width(if ctx.available_rect().width() < 900. {
                        204.
                    } else {
                        246.
                    })
                    .frame(
                        egui::Frame::new()
                            .fill(design::PANEL)
                            .inner_margin(egui::Margin::same(14)),
                    )
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| self.inspector(ui));
                    });
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(design::CANVAS))
            .show(ctx, |ui| {
                if self.library_open {
                    self.library_ui(ui)
                } else {
                    self.canvas_ui(ui)
                }
            });
        self.dialog_ui(ctx);
        self.keyboard(ctx);
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty()
            && !self.busy
            && !self.quit_after_save
            && self.delete_target.is_none()
        {
            let paths: Vec<_> = dropped.into_iter().filter_map(|f| f.path).collect();
            if paths.len() == 1 && paths[0].extension().is_some_and(|s| s == "moodboard") {
                self.action(Action::Import(paths[0].clone()))
            } else {
                self.add_paths(paths)
            }
        }
        if !self.busy
            && self.saving.is_none()
            && self.editor.as_ref().is_some_and(|e| e.dirty)
            && Instant::now().saturating_duration_since(self.last_edit) > Duration::from_secs(30)
            && self.drag.is_none()
            && self.filter_draft.is_none()
        {
            self.save()
        }
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            self.commit_filters();
            if let Some(i) = self.draft.take() {
                self.edit(Edit::Transform {
                    id: i.id,
                    center: i.center,
                    size: i.size,
                    angle: i.angle,
                });
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self
                .editor
                .as_ref()
                .is_some_and(|e| e.dirty && self.backup_revision != Some(e.revision))
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.commit_filters();
            self.quit_after_save = true;
            self.save();
        }
        self.ui(ctx);
        if self.smoke {
            self.smoke_frame(ctx);
        }
    }
}

#[cfg(test)]
mod tests;
