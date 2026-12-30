//! 代码统计面板的开关、汇总与明细，以及可选的 cloc 端到端测试。
use super::*;
use crate::app::stats::{Column, Hit, scan};
use winc_editor::shell::Cancel;

fn middle(rect: Rect) -> (f32, f32) {
    (rect.x + rect.w / 2., rect.y + rect.h / 2.)
}
fn press(app: &mut App, hit: Hit) {
    let rect = app.stats.hits.iter().find(|(_, h)| *h == hit).unwrap().0;
    click(app, middle(rect));
    paint(app);
}

#[test]
fn code_stats_panel() {
    let dir = search_folder("stats-view");
    let mut app = app_with(&dir, false);
    paint(&mut app);
    let h = app.layout.editor.h;
    let button = app
        .hits
        .status
        .iter()
        .find(|(_, i)| *i == StatusItem::Stats)
        .unwrap()
        .0;
    click(&mut app, middle(button));
    assert!(app.stats.open);
    assert!(app.stats.idle && app.stats.loading.is_none());
    paint(&mut app);
    press(&mut app, Hit::Refresh);
    assert!(!app.stats.idle);
    let result = scan::parse(
        &dir,
        r#"{
        "header":{},
        "./src/main.rs":{"code":12,"comment":3,"blank":1},
        "./src/config.rs":{"code":2,"comment":1,"blank":0},
        "./Cargo.toml":{"code":9,"comment":0,"blank":2},
        "SUM":{}
    }"#,
    )
    .unwrap();
    app.receive_stats(1, Ok(result));
    paint(&mut app);
    assert!(app.layout.editor.bottom() < app.stats.card.y);
    let card = app.stats.card;
    let x = card.x + 80.;
    let y = card.y - 2.;
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_move(x, y - 40.);
    app.on_mouse_up(MouseButton::Left);
    paint(&mut app);
    assert_eq!(app.stats.card.h, card.h + 40.);
    assert_eq!(app.stats.total.files, 3);
    assert_eq!(app.stats.total.code, 23);
    assert_eq!(app.stats.total.min_lines, 3);
    assert_eq!(app.stats.total.max_lines, 16);
    assert_eq!(app.stats.total.value(Column::AvgLines), 10.);
    assert_eq!(app.stats.groups[0].summary.name, ".rs");
    press(&mut app, Hit::Sort(Column::Code));
    assert_eq!(app.stats.groups[0].summary.name, ".toml");
    press(&mut app, Hit::Group(1));
    assert_eq!(app.stats.selected, Some(1));
    assert_eq!(app.stats.groups[1].files[0].name, "src/config.rs");
    press(&mut app, Hit::File(0));
    assert!(
        app.editor
            .active()
            .unwrap()
            .path
            .as_ref()
            .unwrap()
            .ends_with("src/config.rs")
    );
    press(&mut app, Hit::Overview);
    assert_eq!(app.stats.selected, None);
    press(&mut app, Hit::Refresh);
    app.receive_stats(1, Err("stale".to_owned()));
    assert_ne!(app.stats.message, "stale");
    app.receive_stats(2, Ok(Vec::new()));
    assert!(app.stats.groups.is_empty());
    paint(&mut app);
    press(&mut app, Hit::Hide);
    assert_eq!(app.layout.editor.h, h);
    app.receive_stats(2, Err("closed".to_owned()));
    assert_ne!(app.stats.message, "closed");
    app.toggle_stats();
    app.receive_stats(2, Err("late".to_owned()));
    assert!(app.stats.idle && app.stats.loading.is_none());
    assert_ne!(app.stats.message, "late");
    app.toggle_stats();
    app.settings_toggle(Setting::CodeStatsModule);
    let (restored, warnings) = Config::parse(&app.config.to_json());
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(restored.code_stats_enabled, Some(false));
    paint(&mut app);
    assert!(!app.hits.status.iter().any(|(_, i)| *i == StatusItem::Stats));
    delete_for_test(&dir).unwrap();
}

#[test]
fn count_folder_selection_on_click() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let a = root.join("a");
    let child = a.join("child");
    let b = root.join("b");
    std::fs::create_dir_all(&child).unwrap();
    std::fs::create_dir(&b).unwrap();
    let mut app = app_with(root, false);
    app.toggle_stats();
    paint(&mut app);
    let ws = app.editor.workspace.as_mut().unwrap();
    ws.set_compact(false);
    let i = ws.row_of(&a).unwrap();
    ws.toggle(i);
    ws.select_paths(&[a.clone(), child.clone(), b.clone()]);
    assert!(app.stats.folders.is_empty() && app.stats.idle);
    press(&mut app, Hit::Selection);
    assert!(!app.stats.idle);
    assert_eq!(app.stats.folders, [a, child.clone(), b]);
    shoot(&mut app, "code-stats-selection");
    app.editor.workspace.as_mut().unwrap().select_paths(&[child.clone()]);
    paint(&mut app);
    assert_eq!(app.stats.folders.len(), 3);
    press(&mut app, Hit::Selection);
    assert_eq!(app.stats.folders, [child]);
    press(&mut app, Hit::Exclusions);
    app.bars.goto_input.as_mut().unwrap().set_text(".js,.Ts");
    app.submit_prompt();
    assert_eq!(app.stats.filters.suffixes.as_deref(), Some(".js,.Ts"));
    paint(&mut app);
    press(&mut app, Hit::Directories);
    assert_eq!(app.bars.goto_input.as_ref().unwrap().text(), scan::DEFAULT_DIRS);
    app.bars.goto_input.as_mut().unwrap().set_text("dist,out");
    app.submit_prompt();
    assert_eq!(app.stats.filters.directories, Some(format!("{},dist,out", scan::DEFAULT_DIRS)));
    paint(&mut app);
    press(&mut app, Hit::GitIgnore);
    assert!(app.stats.filters.include_ignored);
    assert_eq!(app.stats.folders.len(), 1);
    press(&mut app, Hit::Refresh);
    assert!(app.stats.folders.is_empty());
}

#[test]
#[ignore = "requires cloc and git"]
fn explicit_folder_overrides_exclusion() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let shell = winc_editor::format::Formatter::default().shell().clone();
    let a = root.join("src");
    let b = a.join("target");
    let c = b.join("dist");
    std::fs::create_dir_all(&c).unwrap();
    std::fs::create_dir_all(a.join("dist")).unwrap();
    for dir in [&a, &b, &c, &a.join("dist")] {
        std::fs::write(dir.join("test.py"), b"x = 1\n").unwrap();
    }
    std::fs::write(b.join("omit.rs"), b"fn main() {}\n").unwrap();
    let mut filters = scan::Filters::default();
    filters.set(true, "dist, target, DIST");
    assert_eq!(filters.directories, Some(format!("{},dist", scan::DEFAULT_DIRS)));
    filters.set(false, ".rs");
    let check = |paths: &[PathBuf], expected: u64| {
        let groups = scan::run(root, &[], paths, &filters, &shell, &Cancel::default()).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].summary.files, expected);
    };
    for mode in 0..3 {
        if mode == 1 {
            let git = shell.find("git").unwrap();
            assert!(shell.command(&git).current_dir(root).args(["init", "-q"])
                .output().unwrap().status.success());
        } else if mode == 2 {
            std::fs::write(root.join(".gitignore"), b"target/\n").unwrap();
        }
        check(&[], 1);
        check(std::slice::from_ref(&b), 1);
        check(std::slice::from_ref(&c), 1);
        check(&[a.clone(), b.clone(), c.clone()], 3);
        let extra = [root.to_owned()];
        let selected = [a.clone(), b.clone(), c.clone()];
        let groups = scan::run(&root.join("other"), &extra, &selected, &filters, &shell, &Cancel::default()).unwrap();
        assert_eq!(groups[0].summary.files, 3);
    }
}

#[test]
#[ignore = "requires cloc and scans the checkout"]
fn code_stats_checkout() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let shell = winc_editor::format::Formatter::default().shell().clone();
    // 非 Git 目录与 Git 工作区分别检查，包含空格、中文路径和重复内容。
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for name in ["文件 A.py", "copy.py"] {
        winc_backend::fs::write(root.join(name), b"# note\nx = 1\n").unwrap();
    }
    let simple = scan::run(root, &[], &[], &scan::Filters::default(), &shell, &Cancel::default()).unwrap();
    assert_eq!(simple.len(), 1);
    assert_eq!(simple[0].summary.code, 2);
    assert_eq!(simple[0].summary.comments, 2);
    let dirs = [root.join("dir A"), root.join("资料")];
    for dir in &dirs {
        std::fs::create_dir(dir).unwrap();
        std::fs::write(dir.join("inside.py"), b"x = 1\n").unwrap();
    }
    let scoped = scan::run(root, &[], &dirs, &scan::Filters::default(), &shell, &Cancel::default()).unwrap();
    assert_eq!(scoped[0].summary.files, 2);
    let mut filters = scan::Filters::default();
    filters.set(true, "dir A");
    let forced = scan::run(root, &[], &dirs, &filters, &shell, &Cancel::default()).unwrap();
    assert_eq!(forced[0].summary.files, 2);
    filters.set(false, ".xxx，.PY");
    assert!(scan::run(root, &[], &dirs, &filters, &shell, &Cancel::default()).unwrap().is_empty());
    filters.set(false, "");
    filters.set(true, "");
    let git = shell.find("git").unwrap();
    assert!(
        shell
            .command(&git)
            .current_dir(root)
            .args(["init", "-q"])
            .output()
            .unwrap()
            .status
            .success()
    );
    winc_backend::fs::write(root.join(".gitignore"), b"copy.py\ndir A/inside.py\n").unwrap();
    let scoped = scan::run(root, &[], &dirs, &scan::Filters::default(), &shell, &Cancel::default()).unwrap();
    assert_eq!(scoped[0].summary.files, 1);
    assert_eq!(scoped[0].files[0].name, "资料/inside.py");
    filters.include_ignored = true;
    let all = scan::run(root, &[], &dirs, &filters, &shell, &Cancel::default()).unwrap();
    assert_eq!(all[0].summary.files, 2);
    let tracked = scan::run(root, &[], &[], &scan::Filters::default(), &shell, &Cancel::default()).unwrap();
    let py = tracked
        .iter()
        .find(|group| group.summary.name == ".py")
        .unwrap();
    assert_eq!(py.summary.files, 2);
    assert!(py.files.iter().any(|row| row.name == "文件 A.py"));
    let groups = scan::run(dir, &[], &[], &scan::Filters::default(), &shell, &Cancel::default()).unwrap();
    let mut app = app_with(dir, false);
    app.open_path(&dir.join("crates/winc-app/src/app/stats.rs"));
    app.toggle_stats();
    app.press_stats(Hit::Refresh, 0.0, 0.0);
    app.receive_stats(1, Ok(groups));
    eprintln!(
        "{} extensions, {} files, {} code",
        app.stats.groups.len(),
        app.stats.total.files,
        app.stats.total.code
    );
    assert!(
        app.stats
            .groups
            .iter()
            .any(|g| g.summary.name == ".rs" && g.files.len() > 100)
    );
    shoot(&mut app, "code-stats");
    press(&mut app, Hit::Group(0));
    shoot(&mut app, "code-stats-detail");
}
