//! Markdown 预览的显示选项：正文宽度、钉住标题列表、可编辑预览的原文行号和代码块的行号。

use winc_editor::PreviewMode;

use super::*;

#[test]
fn the_pinned_heading_list_resizes_and_remembers_its_width() {
    use crate::app::preview::markdown::TocTarget;
    use winit::window::CursorIcon;

    let dir = sample_folder("md-resize-pinned-toc");
    let path = dir.join("NOTES.md");
    std::fs::write(&path, "# 第一节\n\n正文\n\n## 第二节\n\n## 第三节\n").unwrap();
    let mut app = app_with(&path, false);
    paint(&mut app);
    app.set_preview_mode(PreviewMode::Preview);
    app.set_text_width(winc_config::TextWidth::Full);
    app.state.markdown_toc_pinned = true;
    settle(&mut app);
    let grip = |app: &App| {
        app.hits.markdown_toc.iter().find_map(|&(r, target)| {
            (target == TocTarget::Resize).then_some((r.x + r.w / 2.0, r.y + r.h / 2.0))
        })
    };
    let card = |app: &App| app.preview.markdown.toc_list.card;
    let text_width = |app: &App| app.preview.markdown.layout.as_ref().unwrap().key.width;
    let original = card(&app);
    let original_text = text_width(&app);
    let (x, y) = grip(&app).unwrap();
    let larger = (original.w + 80.0).min(app.preview.markdown.toc_list.resize_max.unwrap());
    assert!(larger > original.w + 24.0);

    app.on_mouse_move(x, y);
    assert_eq!(app.pointer.cursor_icon, CursorIcon::ColResize);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_move(x + larger - original.w, y);
    settle(&mut app);
    assert_eq!(app.pointer.cursor_icon, CursorIcon::ColResize);
    assert_eq!(card(&app).x, original.x);
    assert_eq!(card(&app).w, larger.round());
    assert!(text_width(&app) < original_text);
    assert_eq!(app.state.markdown_toc_width, None);
    app.on_mouse_up(MouseButton::Left);
    settle(&mut app);
    assert_eq!(app.state.markdown_toc_width, Some(larger.round()));

    let (x, y) = grip(&app).unwrap();
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_move(x - 32.0, y);
    app.on_mouse_up(MouseButton::Left);
    settle(&mut app);
    let saved = app.state.markdown_toc_width.unwrap();
    assert_eq!(saved, larger.round() - 32.0);
    assert_eq!(card(&app).w, saved);

    // 窗口缩小时暂时收起，恢复大小后沿用拖动过的宽度。
    app.frame.renderer = Some(offscreen(&app, (620.0, SIZE.1), SCALE));
    app.measure_fonts();
    settle(&mut app);
    assert!(grip(&app).is_none());
    assert_eq!(app.state.markdown_toc_width, Some(saved));
    app.frame.renderer = Some(offscreen(&app, SIZE, SCALE));
    app.measure_fonts();
    settle(&mut app);
    assert_eq!(card(&app).w, saved);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 只看 Markdown 预览时，状态栏的只读开关锁定预览里的编辑；换到源代码就解除。
#[test]
fn the_status_lock_freezes_the_markdown_preview() {
    let dir = sample_folder("preview-lock");
    let mut app = app_with(&dir.join("a.txt"), false);
    app.use_language(winc_syntax::find("markdown").unwrap());
    app.run(Command::Insert("# 标题\n\n正文\n".into()));
    let lock_button = |app: &mut App| {
        paint(app);
        let found = app
            .hits
            .status
            .iter()
            .find(|(_, i)| *i == StatusItem::ReadOnly);
        found.map(|(rect, _)| (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0))
    };
    app.set_preview_mode(PreviewMode::Preview);
    settle(&mut app);
    assert!(app.markdown_live());

    let at = lock_button(&mut app).expect("只看预览时也有开关");
    click(&mut app, at);
    assert!(!app.markdown_live());
    let text = app.editor.active().unwrap().text_range(0, usize::MAX);
    app.run(Command::Insert("x".into()));
    assert_eq!(app.editor.active().unwrap().text_range(0, usize::MAX), text);

    click(&mut app, at);
    assert!(app.markdown_live());

    click(&mut app, at);
    app.set_preview_mode(PreviewMode::Source);
    assert!(app.editor.active().unwrap().readonly_reason().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}
