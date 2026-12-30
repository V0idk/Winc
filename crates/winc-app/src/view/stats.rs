//! 与终端共用窗口的代码统计面板。固定首列、表头和合计，只绘制可见行。
use super::*;
use crate::app::stats::{Column, HEADER, Hit, ROW, Row};

pub(super) fn chart(frame: &mut Frame<'_>, (x, y): (f32, f32), color: Color, clip: Rect) {
    for (dx, h) in [(-5., 6.), (-1., 12.), (3., 9.)] {
        frame.rect_clipped(Rect::new(x + dx, y + 6. - h, 2., h), 1., color, clip);
    }
}

fn header(app: &App, frame: &mut Frame<'_>, hits: &mut Vec<(Rect, Hit)>) {
    let s = &app.stats;
    let p = &app.palette;
    let card = s.card;
    let bar = Rect::new(card.x, card.y, card.w, HEADER);
    let mut right = bar.right() - 6.;
    for hit in [Hit::Hide, Hit::Refresh, Hit::Selection, Hit::Exclusions, Hit::Directories, Hit::GitIgnore] {
        let slot = Rect::new(right - 24., bar.y + 5., 24., 24.);
        let hover = app.pointer.hover == Hover::Stats(hit);
        let active = (hit == Hit::Selection && !s.folders.is_empty())
            || (hit == Hit::Exclusions && s.filters.suffixes.as_deref().is_some_and(|v| {
                !v.is_empty() && v != crate::app::stats::DEFAULT_EXCLUSIONS
            }))
            || (hit == Hit::Directories && s.filters.directories.is_some())
            || (hit == Hit::GitIgnore && !s.filters.include_ignored);
        draw_button(frame, p, slot, bar, hover, active);
        let color = if active { p.accent } else if hover { p.text } else { p.text_muted };
        match hit {
            Hit::Hide => icons::collapse(frame, center(slot), icons::Direction::Down, color, bar),
            Hit::Directories => icons::gear(frame, center(slot), color, bar),
            Hit::GitIgnore => icons::branch_small(frame, center(slot), color, bar),
            Hit::Exclusions => icons::filter(frame, center(slot), color, bar),
            Hit::Selection => icons::folder_small(frame, center(slot), color, bar),
            _ => icons::refresh(frame, center(slot), color, bar),
        }
        hits.push((slot, hit));
        right -= 28.;
    }
    chart(frame, (bar.x + 18., center(bar).1), p.accent, bar);
    let mut x = ui_text_small(frame, app, bar.x + 32., bar, t!("stats-title"), p.text, bar) + 14.;
    if s.idle {
        return;
    }
    if right - x > 140.0 {
        let label = match s.folders.as_slice() {
            [] => t!("stats-all").to_string(),
            [dir] => winc_editor::display_name(dir).to_string(),
            dirs => t!("stats-folders", count = dirs.len()),
        };
        let text = ellipsize(frame, &label, app.fonts.ui_small, (right - x - 90.0).min(160.0));
        x = ui_text_small(frame, app, x, bar, &text, p.accent, bar) + 12.0;
    }
    // 当前后缀排在总览旁，窄窗口也能看出正在查看哪个后缀。
    let tabs = std::iter::once((Hit::Overview, t!("stats-overview"), s.selected.is_none())).chain(
        s.selected
            .into_iter()
            .chain((0..s.groups.len()).filter(|&i| Some(i) != s.selected))
            .map(|i| {
                let g = &s.groups[i];
                (
                    Hit::Group(i),
                    g.summary.name.as_str(),
                    s.selected == Some(i),
                )
            }),
    );
    for (hit, name, active) in tabs {
        let text = ellipsize(frame, name, app.fonts.ui_small, 100.);
        let width = frame.measure(Font::ui(app.fonts.ui_small), &text) + 20.;
        if x + width > right {
            break;
        }
        let slot = Rect::new(x, bar.y + 5., width, 24.);
        if active {
            frame.rect_clipped(slot, RADIUS_ROW, p.selected_inactive, bar)
        } else {
            draw_button(
                frame,
                p,
                slot,
                bar,
                app.pointer.hover == Hover::Stats(hit),
                false,
            )
        }
        ui_text_small(
            frame,
            app,
            x + 10.,
            slot,
            &text,
            if active { p.accent } else { p.text_muted },
            bar,
        );
        hits.push((slot, hit));
        x += width + 3.;
    }
}

fn columns(detail: bool, width: f32, size: f32) -> Vec<(Column, &'static str, f32)> {
    use Column::*;
    let mut cols = vec![(
        Name,
        if detail {
            t!("stats-path")
        } else {
            t!("stats-extension")
        },
        if detail {
            (width - 500.).max(210.)
        } else {
            88.
        },
    )];
    if !detail {
        cols.push((Files, t!("stats-files"), 63.))
    }
    cols.extend([
        (Code, t!("stats-code"), 69.),
        (Comments, t!("stats-comments"), 70.),
        (Blank, t!("stats-blank"), 61.),
        (Lines, t!("stats-lines"), 69.),
    ]);
    if !detail {
        cols.extend([
            (MinLines, t!("stats-min-lines"), 66.),
            (MaxLines, t!("stats-max-lines"), 66.),
            (AvgLines, t!("stats-avg-lines"), 66.),
        ])
    }
    cols.push((Size, t!("stats-size"), 82.));
    if !detail {
        cols.extend([
            (MinSize, t!("stats-min-size"), 82.),
            (MaxSize, t!("stats-max-size"), 82.),
            (AvgSize, t!("stats-avg-size"), 82.),
        ])
    }
    for col in &mut cols {
        col.2 *= (size / 12.).max(1.);
    }
    let extra = (width - cols.iter().map(|c| c.2).sum::<f32>()).max(0.) / cols.len() as f32;
    for col in &mut cols {
        col.2 += extra
    }
    cols
}

fn value(row: &Row, col: Column) -> String {
    let v = row.value(col);
    match col {
        Column::Size | Column::AvgSize | Column::MinSize | Column::MaxSize => {
            for (factor, unit) in [(1073741824., "GiB"), (1048576., "MiB"), (1024., "KiB")] {
                if v >= factor {
                    return format!("{:.1} {unit}", v / factor);
                }
            }
            format!("{v:.0} B")
        }
        Column::AvgLines => format!("{v:.1}"),
        _ => format!("{v:.0}"),
    }
}

pub(super) fn draw(app: &mut App, frame: &mut Frame<'_>) {
    let card = app.stats.card;
    if card.h <= 0. {
        return;
    }
    let p = &app.palette;
    frame.surface(card, p.editor_bg);
    let mut hits = Vec::new();
    header(app, frame, &mut hits);
    let top = card.y + HEADER;
    if !app.stats.message.is_empty() {
        frame.rect(Rect::new(card.x, top, card.w, 1.), p.separator);
        let line = app.stats.message.lines().next().unwrap_or_default();
        let text = ellipsize(frame, line, app.fonts.ui_small, card.w - 32.);
        ui_text_small(frame, app, card.x + 16., card, &text, p.text_muted, card);
        app.stats.hits = hits;
        return;
    }
    let s = &mut app.stats;
    let count = s
        .selected
        .map_or(s.groups.len(), |i| s.groups[i].files.len());
    let cols = columns(s.selected.is_some(), card.w - 10., app.fonts.ui_small);
    let width = cols.iter().map(|c| c.2).sum::<f32>();
    let body = Rect::new(card.x, top + ROW, card.w, card.h - HEADER - 2. * ROW);
    s.max_x = (width + 10. - body.w).max(0.).round();
    s.max_y = (count as f32 * ROW - body.h).max(0.);
    s.scroll(0., 0.);
    let s = &app.stats;
    let size = app.fonts.ui_small;
    let first = (s.y / ROW) as usize;
    let end = (first + (body.h / ROW).ceil() as usize + 1).min(count);
    let detail = s.selected.map(|i| &s.groups[i]);
    let total = detail.map_or(&s.total, |g| &g.summary);
    // 表头和合计共用列坐标，横向滚动时后缀或路径始终可见。
    let mut draw_row = |y: f32, data: Option<&Row>, index: Option<usize>| {
        let row = Rect::new(card.x, y, card.w, ROW);
        let clip = if index.is_some() {
            row.intersect(body)
        } else {
            row
        };
        if let Some(i) = index {
            let hit = if detail.is_some() {
                Hit::File(i)
            } else {
                Hit::Group(i)
            };
            if app.pointer.hover == Hover::Stats(hit) {
                frame.rect(clip, p.hover)
            } else if i % 2 == 1 {
                frame.rect(clip, p.text.alpha(0.028))
            }
            hits.push((clip, hit));
        } else {
            frame.rect(
                row,
                if data.is_none() {
                    p.text.alpha(0.05)
                } else {
                    p.selected_inactive
                },
            );
        }
        let mut x = card.x;
        for &(col, title, w) in &cols {
            let cell = Rect::new(x, y, w, ROW);
            let mut visible =
                cell.intersect(clip)
                    .intersect(Rect::new(card.x, y, (card.w - 9.).max(0.), ROW));
            if col != Column::Name {
                visible = visible.intersect(Rect::new(card.x + cols[0].2, y, card.w, ROW));
            }
            x += w;
            if col == Column::Name {
                x -= s.x
            }
            if visible.w <= 0. {
                continue;
            }
            let mut color = p.text;
            let text = if let Some(data) = data {
                if col == Column::Name {
                    if index.is_some() {
                        color = p.accent;
                    }
                    let name = if index.is_none() && detail.is_some() {
                        format!("{}  ·  {}   ({})", data.name, t!("stats-total"), data.files)
                    } else {
                        data.name.clone()
                    };
                    ellipsize(frame, &name, size, w - 18.).into_owned()
                } else {
                    value(data, col)
                }
            } else {
                let hit = Hit::Sort(col);
                hits.push((visible, hit));
                color = if s.sort == col || app.pointer.hover == Hover::Stats(hit) {
                    p.accent
                } else {
                    p.text_muted
                };
                if col == s.sort {
                    format!("{title} {}", if s.ascending { "↑" } else { "↓" })
                } else {
                    title.to_owned()
                }
            };
            let left = if col == Column::Name {
                cell.x + 12.
            } else {
                cell.right() - 8. - frame.measure(Font::ui(size), &text)
            };
            ui_text_small(frame, app, left, row, &text, color, visible);
        }
    };
    draw_row(top, None, None);
    for i in first..end {
        let row = detail.map_or_else(|| &s.groups[i].summary, |g| &g.files[i]);
        draw_row(body.y + i as f32 * ROW - s.y, Some(row), Some(i));
    }
    draw_row(body.bottom(), Some(total), None);
    if s.max_y > 0. {
        let h = (body.h * body.h / (body.h + s.max_y)).max(18.);
        let y = body.y + (body.h - h) * s.y / s.max_y;
        hits.insert(0, (Rect::new(card.right() - 10., y, 10., h), Hit::Vertical));
        frame.rect_clipped(
            Rect::new(card.right() - 7., y, 5., h),
            2.5,
            p.text_dim,
            body,
        );
    }
    if s.max_x > 0. {
        let w = body.w * body.w / (body.w + s.max_x);
        let x = body.x + (body.w - w) * s.x / s.max_x;
        hits.insert(
            0,
            (Rect::new(x, card.bottom() - 8., w, 8.), Hit::Horizontal),
        );
        frame.rect_clipped(
            Rect::new(x, card.bottom() - 5., w, 4.),
            1.,
            p.text_dim,
            card,
        );
    }
    app.stats.hits = hits;
}
