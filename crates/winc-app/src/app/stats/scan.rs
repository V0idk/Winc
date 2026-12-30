//! 在 Winc 的工具环境中统计本地项目。文件名只通过标准输入传给 cloc。
use super::{Group, Row};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use winc_backend::fs;
use winc_config::Json;
use winc_editor::shell::{Cancel, Feed, Kept, Shell, capture_background};
use winc_i18n::t;

pub(crate) const DEFAULT_DIRS: &str = ".git,.svn,.hg,.venv,node_modules,target,__pycache__";

#[derive(Default, Clone)]
pub(crate) struct Filters {
    pub suffixes: Option<String>,
    pub directories: Option<String>,
    pub include_ignored: bool,
}

impl Filters {
    pub(crate) fn set(&mut self, directories: bool, input: &str) {
        let mut items = Vec::new();
        for item in input.split([',', '，']).map(str::trim).filter(|s| !s.is_empty()) {
            let name = if directories {
                item.to_owned()
            } else {
                format!(".{}", item.trim_start_matches('.'))
            };
            if !items.contains(&name) {
                items.push(name);
            }
        }
        let value = Some(items.join(","));
        if directories {
            self.directories = value;
        } else {
            self.suffixes = value.filter(|s| s != super::DEFAULT_EXCLUSIONS);
        }
    }

    fn excludes_file(&self, path: &Path) -> bool {
        let Some(list) = &self.suffixes else {
            // 未编辑时由 cloc 应用其内置的非代码文件规则。
            return false;
        };
        let Some(name) = path.file_name() else {
            return false;
        };
        let name = name.to_string_lossy();
        list.split(',').any(|ext| {
            !ext.is_empty()
                && name.get(name.len().saturating_sub(ext.len())..)
                    .is_some_and(|tail| tail.eq_ignore_ascii_case(ext))
        })
    }

    fn excludes_dir(&self, path: &Path, git: bool) -> bool {
        let defaults = if git { "" } else { DEFAULT_DIRS };
        let list = self.directories.as_deref().unwrap_or(defaults);
        !list.is_empty() && path.iter().any(|part| {
            list.split(',').any(|dir| part.to_string_lossy().eq_ignore_ascii_case(dir))
        })
    }
}

pub(crate) fn in_git(root: &Path) -> bool {
    root.ancestors().any(|p| fs::exists(p.join(".git")))
}

fn git_files(
    root: &Path,
    dirs: &BTreeSet<&Path>,
    filters: &Filters,
    shell: &Shell,
    cancel: &Cancel,
) -> Result<Option<Vec<u8>>, String> {
    let Some(git) = shell.find("git") else {
        return Ok(None);
    };
    let mut cmd = shell.command(&git);
    cmd.current_dir(root).args(["ls-files", "-z", "--cached", "--others"]);
    if !filters.include_ignored {
        cmd.arg("--exclude-standard");
    }
    let result = capture_background(
        cmd.args(["--", "."]),
        Feed::Once(vec![]),
        cancel,
        Kept::Whole,
        |_, _| {},
    );
    if let Some(error) = result.failure {
        return if in_git(root) {
            Err(error)
        } else {
            Ok(None)
        };
    }
    let mut list = Vec::new();
    let mut seen = BTreeSet::new();
    for name in result.stdout.split_terminator('\0') {
        if cancel.is_cancelled() {
            return Ok(Some(Vec::new()));
        }
        if name.contains(['\r', '\n']) || !seen.insert(name) {
            continue;
        }
        if !dirs.is_empty() && !Path::new(name).ancestors().any(|p| dirs.contains(p)) {
            continue;
        }
        let relative = Path::new(name);
        if filters.excludes_file(relative)
            || relative.parent().is_some_and(|dir| filters.excludes_dir(dir, true))
        {
            continue;
        }
        let path = root.join(name);
        if fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) {
            list.extend_from_slice(b"./");
            list.extend_from_slice(name.as_bytes());
            list.push(b'\n');
        }
    }
    Ok(Some(list))
}

pub(crate) fn run(
    root: &Path,
    folders: &[PathBuf],
    filters: &Filters,
    shell: &Shell,
    cancel: &Cancel,
) -> Result<Vec<Group>, String> {
    let mut batches = BTreeMap::<&Path, BTreeSet<&Path>>::new();
    if folders.is_empty() {
        batches.entry(root).or_default();
    }
    for dir in folders {
        if winc_backend::is_remote(dir) || winc_editor::wsl::locate_here(dir).is_some() {
            return Err(t!("stats-local").to_string());
        }
        if let Ok(relative) = dir.strip_prefix(root) {
            batches.entry(root).or_default().insert(relative);
        } else {
            // 附加工作区可位于另一个仓库，按自身的 Git 规则扫描。
            batches.entry(dir.as_path()).or_default();
        }
    }
    let mut groups = BTreeMap::<String, Group>::new();
    for (base, mut dirs) in batches {
        if cancel.is_cancelled() {
            return Ok(Vec::new());
        }
        if dirs.contains(Path::new("")) {
            dirs.clear();
        }
        for mut group in scan_root(base, &dirs, filters, shell, cancel)? {
            if base != root {
                for row in &mut group.files {
                    row.name = base.join(&row.name).to_string_lossy().replace('\\', "/");
                }
            }
            let target = groups.entry(group.summary.name.clone()).or_insert_with(|| Group {
                summary: Row { name: group.summary.name.clone(), ..Row::default() },
                files: Vec::new(),
            });
            target.summary.add(&group.summary);
            target.files.append(&mut group.files);
        }
    }
    Ok(groups.into_values().collect())
}

fn scan_root(
    root: &Path,
    dirs: &BTreeSet<&Path>,
    filters: &Filters,
    shell: &Shell,
    cancel: &Cancel,
) -> Result<Vec<Group>, String> {
    let cloc = shell
        .find("cloc")
        .ok_or_else(|| t!("stats-missing").to_string())?;
    let mut cmd = shell.command(&cloc);
    cmd.current_dir(root).args([
        "--quiet",
        "--by-file",
        "--json",
        "--skip-uniqueness",
        "--timeout=30",
    ]);
    let input = match git_files(root, dirs, filters, shell, cancel)? {
        Some(files) if files.is_empty() => return Ok(vec![]),
        Some(files) => {
            cmd.arg("--list-file=-");
            files
        }
        None => {
            // 目录名和后缀来自用户输入，只在 Rust 中匹配，不拼接到命令行。
            let mut pending: Vec<_> = dirs.iter().map(|dir| dir.to_path_buf()).collect();
            if pending.is_empty() {
                pending.push(PathBuf::new());
            }
            let mut input = Vec::new();
            while let Some(dir) = pending.pop() {
                if cancel.is_cancelled() {
                    return Ok(Vec::new());
                }
                if filters.excludes_dir(&dir, false) {
                    continue;
                }
                for entry in fs::read_dir(root.join(&dir)).map_err(|e| e.to_string())? {
                    if cancel.is_cancelled() {
                        return Ok(Vec::new());
                    }
                    let entry = entry.map_err(|e| e.to_string())?;
                    let path = dir.join(entry.name);
                    if entry.kind == fs::Kind::Dir {
                        pending.push(path);
                    } else if entry.kind == fs::Kind::File && !filters.excludes_file(&path) {
                        let name = path.to_string_lossy();
                        if !name.contains(['\r', '\n']) {
                            input.extend_from_slice(b"./");
                            input.extend_from_slice(name.replace('\\', "/").as_bytes());
                            input.push(b'\n');
                        }
                    }
                }
            }
            if input.is_empty() {
                return Ok(Vec::new());
            }
            cmd.arg("--list-file=-");
            input
        }
    };
    // cloc 统计超时也可能返回成功，避免把不完整的结果显示为合计。
    let stderr = Arc::new(Mutex::new(Vec::new()));
    let errors = stderr.clone();
    let result = capture_background(
        &mut cmd,
        Feed::Once(input),
        cancel,
        Kept::Whole,
        move |pipe, bytes| {
            if pipe == 1 {
                errors.lock().unwrap().extend_from_slice(bytes);
            }
        },
    );
    if let Some(error) = result.failure {
        return Err(error);
    }
    let errors = stderr.lock().unwrap();
    let errors = String::from_utf8_lossy(&errors);
    if errors.contains("exceeded timeout") {
        return Err(errors.into_owned());
    }
    if result.stdout.trim().is_empty() {
        return Ok(vec![]);
    }
    parse(root, &result.stdout).ok_or_else(|| t!("stats-invalid").to_string())
}

pub(in crate::app) fn parse(root: &Path, text: &str) -> Option<Vec<Group>> {
    let Json::Object(files) = Json::parse(text)? else {
        return None;
    };
    let mut groups = BTreeMap::<String, Group>::new();
    for (name, data) in files {
        if matches!(name.as_str(), "header" | "SUM") {
            continue;
        }
        let path = Path::new(&name);
        let path = path.strip_prefix(".").unwrap_or(path);
        if !path.components().all(|c| matches!(c, Component::Normal(_))) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(root.join(path)) else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .map_or_else(
                || t!("stats-no-extension").to_string(),
                |s| format!(".{}", s.to_lowercase()),
            );
        let number = |key| data.get(key)?.as_number().map(|n| n as u64);
        let (code, comments, blank) = (number("code")?, number("comment")?, number("blank")?);
        let lines = code + comments + blank;
        let size = meta.len;
        let row = Row {
            name: path.to_string_lossy().replace('\\', "/"),
            files: 1,
            code,
            comments,
            blank,
            size,
            min_size: size,
            max_size: size,
            min_lines: lines,
            max_lines: lines,
        };
        let group = groups.entry(ext.clone()).or_insert_with(|| Group {
            summary: Row {
                name: ext,
                ..Row::default()
            },
            files: vec![],
        });
        group.summary.add(&row);
        group.files.push(row);
    }
    Some(groups.into_values().collect())
}
