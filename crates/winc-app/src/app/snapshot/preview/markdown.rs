//! Markdown 预览的测试：各类块的排版、目录、链接和滚动。

use super::*;

/// 像素是否接近颜色 `c`（每个通道相差不超过 2，容许舍入）。
fn near(px: u32, c: cpui_render::Color) -> bool {
    let ch = |shift: u32, v: f32| ((px >> shift) & 0xff).abs_diff((v * 255.0).round() as u32);
    ch(16, c.r) <= 2 && ch(8, c.g) <= 2 && ch(0, c.b) <= 2
}

#[test]
fn standalone_minimap_does_not_draw_a_split_caret_in_the_number_gutter() {
    let (mut app, dir) = live_doc("md-minimap-caret", "A paragraph.\n\nAnother paragraph.\n");
    app.settings_toggle(Setting::Minimap);
    settle(&mut app);
    assert!(app.layout.minimap.w > 0.0);
    let laid = app.preview.markdown.layout.as_ref().unwrap();
    let (_, y, _) = laid
        .caret_point(app.markdown_caret_source().unwrap())
        .unwrap();
    let x = laid.left - laid.pad / 2.0;
    let y = app.preview.markdown.area.y + y - app.preview.markdown.scroll() + 2.0;
    let image = app.frame.renderer.as_ref().unwrap().snapshot().unwrap();
    let pixel = image.pixels[(y * SCALE) as usize * image.width as usize + (x * SCALE) as usize];
    assert!(near(pixel, app.palette.editor_bg));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn markdown_deletion_marks_open_the_change_card_and_can_be_reverted() {
    use crate::app::ChangeTarget;

    let first = "Restore this paragraph.\n\n";
    let second = "Remove this later paragraph.\n\n";
    let source = format!(
        "# Title\n\n{first}{}{second}Last paragraph.\n",
        "Keep a paragraph.\n\n".repeat(70)
    );
    let edited = source.replace(first, "").replace(second, "");
    for (mode, folder) in [
        (PreviewMode::Preview, "md-card-preview"),
        (PreviewMode::Split, "md-card-split"),
    ] {
        let (mut app, dir) = live_doc(folder, &source);
        app.set_preview_mode(mode);
        app.settings_toggle(Setting::UnsavedChanges);
        let end = app.editor.active().unwrap().text().end_pos();
        app.select(0, end);
        app.run(winc_editor::Command::Insert(edited.clone()));
        app.select(0, 0);
        app.scroll_markdown_to(0.0);
        settle(&mut app);

        let center = |r: Rect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mark = |app: &App| {
            let (rect, _, hunk) = app
                .hits
                .markdown_changes
                .iter()
                .find(|(_, index, _)| *index == 0)
                .unwrap();
            assert!(hunk.new.is_empty());
            assert!(rect.h >= 12.0);
            assert!(rect.right() <= app.preview.markdown.layout.as_ref().unwrap().left);
            center(*rect)
        };
        let button = |app: &App, target| {
            center(
                app.hits
                    .changes
                    .iter()
                    .find(|(_, key)| *key == target)
                    .unwrap()
                    .0,
            )
        };
        let at = mark(&app);
        app.on_mouse_move(at.0, at.1);
        assert_eq!(app.pointer.cursor_icon, winit::window::CursorIcon::Pointer);
        super::click(&mut app, at);
        settle(&mut app);
        assert!(
            app.git
                .changes
                .popup
                .is_some_and(|p| p.markdown && p.hunk == 0)
        );
        let card = app.hits.changes_card.unwrap();
        assert!(app.preview.markdown.area.contains(card.x, card.y));
        assert!(card.y >= at.1);

        let next = button(&app, ChangeTarget::Next);
        super::click(&mut app, next);
        settle(&mut app);
        assert_eq!(app.git.changes.popup.unwrap().hunk, 1);
        assert!(app.preview.markdown.scroll() > 0.0);
        let previous = button(&app, ChangeTarget::Previous);
        super::click(&mut app, previous);
        settle(&mut app);

        let revert = button(&app, ChangeTarget::Revert);
        super::click(&mut app, revert);
        settle(&mut app);
        assert_eq!(doc_text(&app), source.replace(second, ""));
        assert!(app.git.changes.popup.is_none());
        app.run(winc_editor::Command::Undo);
        settle(&mut app);
        assert_eq!(doc_text(&app), edited);

        let at = mark(&app);
        super::click(&mut app, at);
        paint(&mut app);
        let diff = button(&app, ChangeTarget::ShowDiff);
        super::click(&mut app, diff);
        app.poll_compares();
        assert!(app.editor.active().unwrap().diff.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn markdown_minimap_and_gutters_show_deletions_in_both_modes() {
    let source = format!(
        "# Title\n\nRemove this paragraph.\n\n{}",
        "Keep this paragraph.\n\n".repeat(180)
    );
    let (mut app, dir) = live_doc("md-minimap-changes", &source);
    assert_eq!(app.layout.minimap.w, 0.0);
    app.settings_toggle(Setting::Minimap);
    app.settings_toggle(Setting::UnsavedChanges);
    let doc = app.editor.active().unwrap();
    let id = doc.id;
    let from = doc.text().line_start(2);
    let to = doc.text().line_start(4);
    app.select(from, to);
    app.run(winc_editor::Command::Insert(String::new()));

    let has_delete = |app: &App, rect: Rect| {
        let rgba = app.frame.renderer.as_ref().unwrap().snapshot().unwrap();
        let (left, right) = (
            (rect.x * SCALE).ceil() as usize,
            (rect.right() * SCALE) as usize,
        );
        let rows = (rect.y * SCALE).ceil() as usize..(rect.bottom() * SCALE) as usize;
        rows.into_iter().any(|y| {
            rgba.pixels[y * rgba.width as usize + left..y * rgba.width as usize + right]
                .iter()
                .any(|&pixel| near(pixel, app.palette.git_deleted))
        })
    };
    for mode in [PreviewMode::Preview, PreviewMode::Source] {
        app.set_preview_mode(mode);
        settle(&mut app);
        let hunks = app.git.changes.hunks(id);
        assert_eq!(hunks.len(), 1);
        assert_eq!(hunks[0].new, 2..2);
        let l = app.layout;
        let gutter = if mode == PreviewMode::Preview {
            let left = app.preview.markdown.layout.as_ref().unwrap().left;
            Rect::new(l.editor.x, l.editor.y, left - l.editor.x, l.editor.h)
        } else {
            l.gutter
        };
        assert!(has_delete(&app, gutter), "{mode:?}");
        assert!(l.minimap.w > 0.0);
        assert!(has_delete(&app, l.minimap), "{mode:?}");
        let (inset, width) = crate::layout::GIT_LANE;
        let ruler = Rect::new(l.editor.right() - inset, l.editor.y, width, l.editor.h);
        assert!(has_delete(&app, ruler), "{mode:?}");
    }

    app.set_preview_mode(PreviewMode::Preview);
    settle(&mut app);
    let (_, slider, _) = app.minimap_view();
    let x = slider.x + slider.w / 2.0;
    let y = slider.bottom() + 20.0 * app.layout.minimap_row_height;
    let before = app.preview.markdown.scroll();
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Left);
    let pressed = app.preview.markdown.scroll();
    assert!(pressed > before);
    app.on_mouse_move(x, y + app.layout.minimap_row_height * 4.0);
    assert!(app.preview.markdown.scroll() > pressed);
    app.on_mouse_up(MouseButton::Left);

    app.settings_toggle(Setting::Minimap);
    paint(&mut app);
    assert_eq!(app.layout.minimap.w, 0.0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 回归（#426）：从别的编辑器复制几百行粘贴到 Markdown 文档里，只粘贴进前面几十行。剪贴板里的
/// HTML 片段被写入的程序截短（片段范围按字符计算，内容含中文时结尾提前），转换后的代码块代替了
/// 完整的纯文本。HTML 只是纯文本的开头一段时改用纯文本；完整的照常写成代码块。
#[test]
fn a_cut_short_html_copy_pastes_the_whole_text() {
    let (mut app, dir) = live_doc("md-paste-cut", "前文\n");
    put_caret(&mut app, "前文", true);
    let lines: Vec<String> = (1..=300)
        .map(|i| format!("let x{i} = \"第{i}行\";"))
        .collect();
    let text = lines.join("\n");
    let html = |count: usize| format!("<pre>{}</pre>", lines[..count].join("\n"));
    app.clipboard.copied = Some(text.clone());
    // 截短的片段没有结束标签。
    app.clipboard.copied_html = Some(html(40).trim_end_matches("</pre>").to_owned());
    app.paste();
    assert!(doc_text(&app).ends_with(&format!("{text}\n")));
    assert!(!doc_text(&app).contains("```"));

    app.run(winc_editor::Command::Insert("\n\n".into()));
    app.clipboard.copied_html = Some(html(300));
    app.paste();
    assert!(doc_text(&app).ends_with(&format!("```\n{text}\n```\n")));
    let _ = std::fs::remove_dir_all(&dir);
}
