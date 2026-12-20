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
        for (part, sign) in [(Part::Back, -1.0), (Part::Forward, 1.0)] {
            let enabled = app.navigation_enabled(part);
            let slot = bar.slot(part);
            let (x, y) = center(slot);
            if !dragging && enabled && app.pointer.hover == Hover::Navigation(part) {
                frame.rounded(slot.inset(1.0, 3.0), 13.0, p.hover);
            }
            let color = if enabled {
                p.text
            } else {
                p.text_dim.alpha(0.45)
            };
            let tip = x + sign * 6.0;
            frame.stroke(
                &[
                    Stroke::Line(x - sign * 6.0, y, tip, y),
                    Stroke::Line(x + sign, y - 5.0, tip, y),
                    Stroke::Line(x + sign, y + 5.0, tip, y),
                ],
                1.6,
                color,
                slot,
            );
        }
    });
}
