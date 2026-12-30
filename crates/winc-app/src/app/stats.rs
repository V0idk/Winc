//! 代码统计面板。总览、逐文件视图和排序共用同一次后台扫描。
pub(crate) mod scan;
use super::{App, Drag, UserEvent};
use cpui_render::Rect;
use std::path::{Path, PathBuf};
use winc_editor::EntryKind;
use winc_editor::shell::Cancel;
use winc_i18n::t;
use winc_theme::ISLAND_GAP;

pub(crate) const ROW: f32 = 26.0;
pub(crate) const HEADER: f32 = 34.0;
// 本机 cloc 的 Not_Code_Extension 默认项。清空面板过滤条件不会改变 cloc 的语言识别。
pub(crate) const DEFAULT_EXCLUSIONS: &str = concat!(
    ".1,.2,.3,.4,.5,.6,.7,.8,.9,.a,.ad,.afm,.arc,.arj,",
    ".au,.bak,.bdf,.bmp,.bz2,.csv,.desktop,.dic,.doc,.elc,.eps,.fig,.gif,.gz,",
    ".h5,.hdf,.in,.jpg,.kdelnk,.man,.mf,.mp3,.n,.o,.o.cmd,.o.d,.pbm,.pdf,",
    ".pfb,.png,.ppt,.pptx,.ps,.sgm,.sgml,.so,.Tag,.tfm,.tgz,.tiff,.tsv,.vf,",
    ".wav,.xbm,.xls,.xlsx,.xpm,.Y,.Z,.zip,.gitattributes,.gitignore,.gitmodules",
);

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
    Selection,
    Exclusions,
    Directories,
    GitIgnore,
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
    pub idle: bool,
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
    pub filters: scan::Filters,
    pub folders: Vec<PathBuf>,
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
            // 打开时仅绑定当前项目，等用户选择统计范围后再启动扫描。
            self.stats.root = self.stats_root().map(Path::to_owned);
            self.stats.open = true;
            self.stats.idle = true;
            self.stats.message = t!("stats-idle").to_string();
        }
        self.relayout();
        self.request_redraw();
    }

    // 单选时保留合并目录行里点中的那一级。多选可能只剩一项，当前行也可能刚被取消。
    fn stats_folders(&self) -> Vec<PathBuf> {
        let Some(ws) = self.editor.workspace.as_ref() else {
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
        // 保留被显式选中的子目录，即使其父目录也被选中。
        ws.rows()
            .iter()
            .enumerate()
            .filter(|(i, entry)| entry.kind == EntryKind::Dir && ws.is_selected(*i))
            .map(|(_, entry)| entry.path.clone())
            .collect()
    }

    fn refresh_stats(&mut self) {
        self.stats.idle = false;
        if let Some(token) = self.stats.loading.take() {
            token.cancel();
        }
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
        let extra: Vec<_> = self.editor.workspace.iter()
            .flat_map(|ws| ws.folders().skip(1))
            .map(Path::to_owned)
            .collect();
        let filters = self.stats.filters.clone();
        let shell = self.format.formatter.shell().clone();
        let cancel = Cancel::default();
        self.stats.loading = Some(cancel.clone());
        std::thread::spawn(move || {
            let result = scan::run(&root, &extra, &folders, &filters, &shell, &cancel);
            let _ = proxy.send_event(UserEvent::StatsReady(id, result));
        });
    }

    pub(in crate::app) fn receive_stats(&mut self, id: u64, result: Result<Vec<Group>, String>) {
        let s = &mut self.stats;
        if !s.open || s.idle || s.generation != id {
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
            Hit::Refresh => {
                s.folders.clear();
                self.refresh_stats();
            }
            Hit::Selection => {
                self.stats.folders = self.stats_folders();
                self.refresh_stats();
            }
            Hit::GitIgnore => s.filters.include_ignored = !s.filters.include_ignored,
            Hit::Exclusions | Hit::Directories => {
                let mut field = crate::field::TextField::default();
                let directories = hit == Hit::Directories;
                let text = if directories {
                    s.filters.directories.as_deref().unwrap_or(scan::DEFAULT_DIRS)
                } else {
                    s.filters.suffixes.as_deref().unwrap_or(DEFAULT_EXCLUSIONS)
                };
                field.set_text(text);
                self.open_prompt(super::PromptKind::StatsExclusions { directories }, field);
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
