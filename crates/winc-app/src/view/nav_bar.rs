//! 编辑区悬浮导航栏。
use super::*;
use crate::app::nav_bar::Part;

pub(super) fn draw(app: &mut App, frame: &mut Frame<'_>) {
    app.hits.navigation_bar = app.navigation_bar();
    let Some(bar) = &app.hits.navigation_bar else {
        return;
    };
    let p = &app.palette;
    let dragging = app.dragging_navigation();
    let active = dragging || matches!(app.pointer.hover, Hover::Navigation(_));
    frame.with_opacity(if active { 1.0 } else { 0.4 }, |frame| {
        draw_card(frame, p, bar.rect, bar.rect.h / 2.0, p.popup_bg);
        let (gx, gy) = center(bar.slot(Part::Grip));
        let grip = if dragging || app.pointer.hover == Hover::Navigation(Part::Grip) {
            p.accent
        } else {
            p.text_muted
        };
        for x in [gx - 1.0, gx + 3.0] {
            for y in [gy - 5.0, gy, gy + 5.0] {
                frame.rounded(Rect::new(x - 1.25, y - 1.25, 2.5, 2.5), 1.25, grip);
            }
        }
    });

    // 箭头独立于背景绘制，避免禁用色与悬浮栏的透明度叠加。
    for (part, sign) in [(Part::Back, -1.0), (Part::Forward, 1.0)] {
        let slot = bar.slot(part);
        let (x, y) = center(slot);
        let color = if !app.navigation_enabled(part) {
            p.text.alpha(0.52)
        } else if !dragging && app.pointer.hover == Hover::Navigation(part) {
            frame.rounded(slot.inset(1.0, 3.0), 13.0, p.hover);
            p.accent
        } else {
            p.text
        };
        let tip = x + sign * 6.0;
        frame.stroke(
            &[
                Stroke::Line(x - sign * 6.0, y, tip, y),
                Stroke::Line(x + sign, y - 5.0, tip, y),
                Stroke::Line(x + sign, y + 5.0, tip, y),
            ],
            1.8,
            color,
            slot,
        );
    }
}
