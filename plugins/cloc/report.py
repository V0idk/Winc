"""Winc choice discovery and Markdown reports for a local project."""

from collections import Counter, defaultdict
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


ALL = "全部后缀"
NO_SUFFIX = "无后缀"
EXCLUDED = {".git", ".hg", ".svn", ".venv", "node_modules", "target", "__pycache__"}


def project_files():
    """Prefer Git's working tree list, including untracked, non-ignored files."""
    git = shutil.which("git")
    if git:
        result = subprocess.run(
            [git, "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "."],
            capture_output=True,
        )
        if result.returncode == 0:
            names = result.stdout.decode("utf-8", errors="surrogateescape").split("\0")
            for name in dict.fromkeys(names):
                if not name:
                    continue
                path = Path(name)
                if path.is_file() and not path.is_symlink():
                    yield path
            return
        if Path(".git").exists() or any((p / ".git").exists() for p in Path.cwd().parents):
            raise RuntimeError(result.stderr.decode("utf-8", errors="replace").strip())

    for folder, dirs, files in os.walk("."):
        dirs[:] = [name for name in dirs if name not in EXCLUDED]
        for name in files:
            path = Path(folder, name)
            if path.is_file() and not path.is_symlink():
                yield path


def suffix(path):
    return path.suffix.casefold() or NO_SUFFIX


def choices(paths):
    counts = Counter(map(suffix, paths))
    for ext in sorted(counts, key=lambda k: (-counts[k], k)):
        if ext.isprintable() and ext == ext.strip():
            yield f"{ext}\t{ext} · {counts[ext]} 个文件"


@dataclass
class Counts:
    files: int = 0
    code: int = 0
    comment: int = 0
    blank: int = 0

    def add(self, other):
        self.files += other.files
        self.code += other.code
        self.comment += other.comment
        self.blank += other.blank

    def row(self, label):
        total = self.code + self.comment + self.blank
        return f"| {label} | {self.files:,} | {self.code:,} | {self.comment:,} | {self.blank:,} | {total:,} |"


def count(paths):
    # Keep filenames out of command arguments, including when cloc is an npm .cmd.
    program = shutil.which("cloc")
    if not program:
        raise RuntimeError("找不到 cloc，请检查 PATH。")
    names = "".join(f"./{path.as_posix()}\n" for path in paths)
    result = subprocess.run(
        [program, "--quiet", "--by-file", "--json", "--skip-uniqueness", "--timeout=30", "--list-file=-"],
        input=names.encode("utf-8", errors="surrogateescape"),
        capture_output=True,
    )
    # cloc 2.06 can return success with incomplete counts on timeout.
    if result.returncode or b"exceeded timeout" in result.stderr:
        message = result.stderr or result.stdout
        raise RuntimeError(message.decode("utf-8", errors="replace").strip() or "cloc 统计失败。")
    if not result.stdout.strip():
        return {}
    data = json.loads(result.stdout)
    return {
        Path(name): Counts(1, item["code"], item["comment"], item["blank"])
        for name, item in data.items()
        if name not in ("header", "SUM")
    }


def markdown(text):
    # Prevent project names and paths from creating links or table cells.
    return re.sub(r"([\\|*_\[\]<>!&~`])", r"\\\1", text)


def report(paths, extension):
    all_files = extension in ("", ALL)
    selected = [
        path for path in paths
        if (all_files or suffix(path) == extension)
        and "\n" not in str(path) and "\r" not in str(path)
    ]
    files = count(selected) if selected else {}
    title = ALL if all_files else extension
    print(f"# {markdown(Path.cwd().name)} · {markdown(title)}")
    if not files:
        print("\ncloc 未识别到匹配的源文件。")
        return

    rows = defaultdict(Counts)
    total = Counts()
    for path, counts in files.items():
        label = suffix(path) if all_files else path.as_posix()
        rows[label].add(counts)
        total.add(counts)

    print(f"\n**{total.code:,}** 行代码 · {total.files:,} 个文件 · {total.comment:,} 行注释 · {total.blank:,} 行空白\n")
    first = "后缀" if all_files else "项目相对路径"
    print(f"| {first} | 文件数 | 代码 | 注释 | 空行 | 总行数 |")
    print("| :--- | ---: | ---: | ---: | ---: | ---: |")
    for label, counts in sorted(rows.items(), key=lambda pair: (-pair[1].code, pair[0])):
        print(counts.row(markdown(label)))
    print(total.row("**合计**"))


if __name__ == "__main__":
    try:
        if sys.argv[1:] == ["list"]:
            for choice in choices(project_files()):
                print(choice)
        elif sys.argv[1:2] == ["report"]:
            report(project_files(), sys.argv[2] if len(sys.argv) > 2 else ALL)
        else:
            sys.exit("用法：report.py list 或 report.py report [后缀]")
    except (OSError, RuntimeError, ValueError) as error:
        sys.exit(f"cloc · {error}")
