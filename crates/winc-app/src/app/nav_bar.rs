//! 悬浮导航栏。绘制与命中共用同一组编辑区坐标。
use super::{App, Drag};
use crate::keymap::Action;
use cpui_render::Rect;

const GRIP: f32 = 22.0;
const BUTTON: f32 = 28.0;
const WIDTH: f32 = GRIP + BUTTON * 2.0 + 3.0;
const HEIGHT: f32 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Grip,
    Back,
    Forward,
}

impl Part {
    pub(crate) fn action(self) -> Option<Action> {
        match self {
            Self::Grip => None,
            Self::Back => Some(Action::GoBack),
            Self::Forward => Some(Action::GoForward),
        }
    }
}

pub(crate) struct Bar {
    pub rect: Rect,
    position: (f32, f32),
}

impl Bar {
    pub fn slot(&self, part: Part) -> Rect {
        let (offset, width) = match part {
            Part::Grip => (0.0, GRIP),
            Part::Back => (GRIP, BUTTON),
            Part::Forward => (GRIP + BUTTON, BUTTON),
        };
        Rect::new(self.rect.x + offset, self.rect.y, width, HEIGHT)
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<Part> {
        if !self.rect.contains(x, y) {
            return None;
        }
        Some(if x < self.rect.x + GRIP {
            Part::Grip
        } else if x < self.rect.x + GRIP + BUTTON {
            Part::Back
        } else {
            Part::Forward
        })
    }
}

impl App {
    pub(crate) fn dragging_navigation(&self) -> bool {
        matches!(self.pointer.drag, Drag::Navigation { .. })
    }

    pub(crate) fn navigation_bar(&self) -> Option<Bar> {
        if self.config.floating_navigation == Some(false)
            || self.editor.active().is_none()
            || self.preview.markdown.diagram.is_some()
            || self.combined_active()
            || (self.git.panel.full && self.git_panel_shown())
        {
            return None;
        }
        let area = self.layout.editor;
        let map = self.layout.minimap;
        let right = if map.w > 0.0 && map.x > area.x && map.x < area.right() {
            map.x
        } else {
            area.right()
        };
        let (left, top) = (area.x + 12.0, area.y + 12.0);
        let (dx, dy) = (
            right - 16.0 - WIDTH - left,
            area.bottom() - 16.0 - HEIGHT - top,
        );
        if dx <= 0.0 || dy <= 0.0 {
            return None;
        }
        // 以可移动距离为分母，窗口缩放或切换缩略图后仍保持靠边位置。
        let position = if let Drag::Navigation { grab } = self.pointer.drag {
            let (x, y) = self.pointer.mouse;
            (
                ((x - grab.0 - left) / dx).clamp(0.0, 1.0),
                ((y - grab.1 - top) / dy).clamp(0.0, 1.0),
            )
        } else {
            self.state.navigation_position.unwrap_or((1.0, 1.0))
        };
        let rect = Rect::new(
            (left + position.0 * dx).round(),
            (top + position.1 * dy).round(),
            WIDTH,
            HEIGHT,
        );
        Some(Bar { rect, position })
    }

    pub(crate) fn navigation_enabled(&self, part: Part) -> bool {
        let Some(action) = part.action() else {
            return true;
        };
        let forward = part == Part::Forward;
        let log = &self.git.log;
        let history = if forward { &log.forward } else { &log.back };
        self.action_available(action)
            && (self.jumps.navigation.can_go(forward)
                || (self.log_focused() && !history.is_empty()))
    }

    pub(super) fn press_navigation(&mut self, part: Part) {
        if let Some(action) = part.action() {
            if self.navigation_enabled(part) {
                self.run_action(action);
            }
        } else if let Some(bar) = &self.hits.navigation_bar {
            let (x, y) = self.pointer.mouse;
            self.pointer.drag = Drag::Navigation {
                grab: (x - bar.rect.x, y - bar.rect.y),
            };
            self.update_cursor_icon();
        }
        self.request_redraw();
    }

    pub(super) fn finish_navigation_drag(&mut self) {
        if let Some(bar) = self.navigation_bar() {
            self.update_state(move |state| state.navigation_position = Some(bar.position));
        }
    }
}
