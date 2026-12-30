//! 代码统计面板。总览、逐文件视图和排序共用同一次后台扫描。
pub(crate) mod scan;
use super::{App, Drag, UserEvent};
use cpui_render::Rect;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use winc_editor::EntryKind;
use winc_editor::shell::Cancel;
use winc_i18n::t;
use winc_theme::ISLAND_GAP;

pub(crate) const ROW: f32 = 26.0;
pub(crate) const HEADER: f32 = 34.0;
const MIN: f32 = HEADER + ROW * 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Column {
    Name,
    Files,
    #[default]
    Code,
    Comments,
    Blank,
    Lines,
    MinLines,
    MaxLines,
    AvgLines,
    Size,
    MinSize,
    MaxSize,
    AvgSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Vertical,
    Horizontal,
    Divider,
    Body,
    Refresh,
    FollowSelection,
    Hide,
    Overview,
    Group(usize),
    File(usize),
    Sort(Column),
}
impl Hit {
    pub(crate) fn clickable(self) -> bool {
        !matches!(
            self,
            Self::Divider | Self::Body | Self::Vertical | Self::Horizontal
        )
    }
}

#[derive(Default, Debug)]
pub(crate) struct Row {
    pub name: String,
    pub files: u64,
    pub code: u64,
    pub comments: u64,
    pub blank: u64,
    pub size: u64,
    pub min_size: u64,
    pub max_size: u64,
    pub min_lines: u64,
    pub max_lines: u64,
}

impl Row {
    fn add(&mut self, row: &Self) {
        if self.files == 0 || row.min_lines < self.min_lines {
            self.min_lines = row.min_lines
        }
        if self.files == 0 || row.min_size < self.min_size {
            self.min_size = row.min_size
        }
        self.max_lines = self.max_lines.max(row.max_lines);
        self.max_size = self.max_size.max(row.max_size);
        self.files += row.files;
        self.code += row.code;
        self.comments += row.comments;
        self.blank += row.blank;
        self.size += row.size;
    }

    pub(crate) fn value(&self, col: Column) -> f64 {
        let lines = self.code + self.comments + self.blank;
        (match col {
            Column::Name => 0,
            Column::Files => self.files,
            Column::Code => self.code,
            Column::Comments => self.comments,
            Column::Blank => self.blank,
            Column::Lines => lines,
            Column::Size => self.size,
            Column::MinLines => self.min_lines,
            Column::MaxLines => self.max_lines,
            Column::MinSize => self.min_size,
            Column::MaxSize => self.max_size,
            Column::AvgLines => return lines as f64 / self.files.max(1) as f64,
            Column::AvgSize => return self.size as f64 / self.files.max(1) as f64,
        }) as f64
    }
}

#[derive(Debug)]
pub(crate) struct Group {
    pub summary: Row,
    pub files: Vec<Row>,
}

#[derive(Default)]
pub(crate) struct Panel {
    pub open: bool,
    pub card: Rect,
    pub hits: Vec<(Rect, Hit)>,
    pub groups: Vec<Group>,
    pub selected: Option<usize>,
    pub total: Row,
    pub sort: Column,
    pub ascending: bool,
    pub x: f32,
    pub y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub message: String,
    pub loading: Option<Cancel>,
    root: Option<PathBuf>,
    pub follow: bool,
    pub folders: Vec<PathBuf>,
    refresh_at: Option<Instant>,
    generation: u64,
    height: Option<f32>,
}
impl Panel {
    pub(crate) fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        let r = self.card;
        if r.h > 0.0 && Rect::new(r.x, r.y - ISLAND_GAP, r.w, ISLAND_GAP).contains(x, y) {
            return Some(Hit::Divider);
        }
        r.contains(x, y).then(|| {
            self.hits
                .iter()
                .find(|(area, _)| area.contains(x, y))
                .map_or(Hit::Body, |(_, hit)| *hit)
        })
    }

    pub(crate) fn scroll(&mut self, dx: f32, dy: f32) {
        self.x = (self.x - dx).clamp(0., self.max_x);
        self.y = (self.y - dy).clamp(0., self.max_y);
    }

    fn order(&mut self) {
        self.y = 0.;
        let (col, asc) = (self.sort, self.ascending);
        let compare = |a: &Row, b: &Row| {
            let order = if col == Column::Name {
                a.name.cmp(&b.name)
            } else {
                a.value(col).total_cmp(&b.value(col))
            };
            (if asc { order } else { order.reverse() }).then_with(|| a.name.cmp(&b.name))
        };
        if let Some(i) = self.selected {
            self.groups[i].files.sort_by(compare);
        } else {
            self.groups.sort_by(|a, b| compare(&a.summary, &b.summary));
        }
    }

    fn select(&mut self, selected: Option<usize>) {
        self.selected = selected;
        self.x = 0.;
        if selected.is_some()
            && !matches!(
                self.sort,
                Column::Name
                    | Column::Code
                    | Column::Comments
                    | Column::Blank
                    | Column::Lines
                    | Column::Size
            )
        {
            self.sort = Column::Code;
            self.ascending = false;
        }
        self.order();
    }

    fn close(&mut self) {
        if let Some(token) = self.loading.take() {
            token.cancel();
        }
        self.refresh_at = None;
        self.folders.clear();
        self.open = false;
        self.groups.clear();
        self.selected = None;
        self.hits.clear();
    }
}

impl App {
    pub(crate) fn stats_enabled(&self) -> bool {
        self.config.code_stats_enabled.unwrap_or(true)
    }

    fn stats_root(&self) -> Option<&Path> {
        self.editor
            .root()
            .or_else(|| self.editor.active()?.path.as_deref()?.parent())
    }

    pub(in crate::app) fn toggle_stats(&mut self) {
        if self.stats.open {
            self.stats.close()
        } else if self.stats_enabled() {
            self.stats.open = true;
            self.refresh_stats();
        }
        self.relayout();
        self.request_redraw();
    }

    // 单选时保留合并目录行里点中的那一级。多选可能只剩一项，当前行也可能刚被取消。
    fn stats_folders(&self) -> Vec<PathBuf> {
        let Some(ws) = self.editor.workspace.as_ref().filter(|_| self.stats.follow) else {
            return Vec::new();
        };
        let Some(index) = ws.selected else {
            return Vec::new();
        };
        if !ws.multi_selected() && ws.is_selected(index) {
            return ws.selected_entry()
                .filter(|e| e.kind == EntryKind::Dir)
                .and_then(|_| ws.current_path())
                .map(Path::to_owned)
                .into_iter()
                .collect();
        }
        let mut folders = Vec::new();
        let mut i = 0;
        let rows = ws.rows();
        while let Some(entry) = rows.get(i) {
            if entry.kind == EntryKind::Dir && ws.is_selected(i) {
                folders.push(entry.path.clone());
                // 选中父目录后跳过其整棵子树。
                i = entry.end.max(i + 1);
            } else {
                i += 1;
            }
        }
        folders
    }

    pub(in crate::app) fn stats_tick(&mut self, now: Instant) -> Option<Instant> {
        if !self.stats.open || !self.stats.follow {
            return None;
        }
        let folders = self.stats_folders();
        if folders != self.stats.folders {
            self.stats.folders = folders;
            self.stats.refresh_at = Some(now + Duration::from_millis(180));
            // 在等待连续多选结束期间，也不接受上次扫描的结果。
            self.cancel_stats();
            self.stats.message = t!("stats-loading").to_string();
            self.stats.hits.clear();
            self.request_redraw();
        }
        let at = self.stats.refresh_at?;
        if now < at {
            return Some(at);
        }
        self.refresh_stats();
        None
    }

    fn cancel_stats(&mut self) {
        if let Some(cancel) = self.stats.loading.take() {
            cancel.cancel();
            self.stats.generation += 1;
        }
    }

    fn refresh_stats(&mut self) {
        self.cancel_stats();
        self.stats.refresh_at = None;
        self.stats.folders = self.stats_folders();
        self.stats.hits.clear();
        self.stats.root = self.stats_root().map(Path::to_owned);
        self.stats.generation += 1;
        let id = self.stats.generation;
        let Some(root) =
            self.stats.root.clone().filter(|p| {
                !winc_backend::is_remote(p) && winc_editor::wsl::locate_here(p).is_none()
            })
        else {
            self.stats.message = t!("stats-local").to_string();
            return;
        };
        self.stats.message = t!("stats-loading").to_string();
        let Some(proxy) = self.link.proxy.clone() else {
            return;
        };
        let folders = self.stats.folders.clone();
        let shell = self.format.formatter.shell().clone();
        let cancel = Cancel::default();
        self.stats.loading = Some(cancel.clone());
        std::thread::spawn(move || {
            let result = scan::run(&root, &folders, &shell, &cancel);
            let _ = proxy.send_event(UserEvent::StatsReady(id, result));
        });
    }

    pub(in crate::app) fn receive_stats(&mut self, id: u64, result: Result<Vec<Group>, String>) {
        let s = &mut self.stats;
        if !s.open || s.generation != id {
            return;
        }
        s.loading = None;
        s.message.clear();
        let old = s.selected.map(|i| s.groups[i].summary.name.clone());
        s.groups = match result {
            Ok(rows) => rows,
            Err(error) => {
                s.message = error;
                vec![]
            }
        };
        if s.groups.is_empty() && s.message.is_empty() {
            s.message = t!("stats-empty").to_string()
        }
        s.total = Row {
            name: t!("stats-total").to_string(),
            ..Row::default()
        };
        for group in &s.groups {
            s.total.add(&group.summary)
        }
        let selected = s
            .groups
            .iter()
            .position(|g| Some(&g.summary.name) == old.as_ref());
        s.select(selected);
        s.hits.clear();
        self.request_redraw();
    }

    pub(in crate::app) fn press_stats(&mut self, hit: Hit, x: f32, y: f32) {
        let s = &mut self.stats;
        match hit {
            Hit::Hide => return self.toggle_stats(),
            Hit::Refresh => self.refresh_stats(),
            Hit::FollowSelection => {
                s.follow = !s.follow;
                self.refresh_stats();
            }
            Hit::Horizontal | Hit::Vertical => {
                let Some((thumb, _)) = s.hits.iter().find(|(_, h)| *h == hit) else {
                    return;
                };
                let horizontal = hit == Hit::Horizontal;
                let (start, initial, max, travel) = if horizontal {
                    (x, s.x, s.max_x, s.card.w - thumb.w)
                } else {
                    (y, s.y, s.max_y, s.card.h - HEADER - 2. * ROW - thumb.h)
                };
                self.pointer.drag = Drag::StatsScroll {
                    horizontal,
                    start,
                    initial,
                    ratio: max / travel.max(1.),
                };
            }
            Hit::Divider => {
                self.pointer.drag = Drag::StatsDivider {
                    start: y,
                    size: s.card.h,
                }
            }
            Hit::Overview => s.select(None),
            Hit::Group(i) if i < s.groups.len() => s.select(Some(i)),
            Hit::File(i) => {
                if let Some(index) = s.selected
                    && let Some(file) = s.groups[index].files.get(i)
                    && let Some(root) = &s.root
                {
                    let path = root.join(&file.name);
                    self.open_path(&path);
                }
            }
            Hit::Sort(col) => {
                s.ascending = if s.sort == col {
                    !s.ascending
                } else {
                    col == Column::Name
                };
                s.sort = col;
                s.order();
            }
            _ => {}
        }
        self.request_redraw();
    }

    pub(in crate::app) fn drag_stats(&mut self, height: f32) {
        let room = self.stats.card.bottom()
            - self.layout.editor.y
            - super::terminal::EDITOR_MIN
            - ISLAND_GAP;
        self.stats.height = Some(height.clamp(MIN, room.max(MIN)).round());
        self.relayout();
        self.request_redraw();
    }

    pub(in crate::app) fn place_stats(&mut self) {
        self.stats.card = Rect::default();
        if !self.stats.open {
            return;
        }
        if !self.stats_enabled() || self.stats.root.as_deref() != self.stats_root() {
            self.stats.close();
            return;
        }
        let l = &mut self.layout;
        let room = l.editor.h - super::terminal::EDITOR_MIN - ISLAND_GAP;
        if room < MIN || self.git.panel.full {
            return;
        }
        let h = self.stats.height.unwrap_or(300.).clamp(MIN, room);
        self.stats.card = Rect::new(l.editor.x, l.editor.bottom() - h, l.editor.w, h);
        for r in [&mut l.editor, &mut l.gutter, &mut l.text] {
            r.h = (r.h - h - ISLAND_GAP).max(0.)
        }
    }
}
