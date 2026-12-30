# Winc 本地功能维护指南

日常开发和使用在 `codex/winc-local-features` 分支上进行。现有的 `origin` 指向 fork `V0idk/Winc`，`upstream` 指向原始仓库 `DEEIX-AI/Winc`。这一分支最初从本地 `dev` 和当时的 `origin/dev` 共同指向的提交开始。

当前基线提交为 `e2c77179d10ae502584a6c91bba498b08682b755`。2026-12-30 从 `d3707ddcd` 同步了上游的 1,563 个提交，同步前的分支保存在 `backup/winc-local-features-20261230-201818`。

## 本地功能与提交

| 功能 | 当前提交 ID | 保留的行为 |
| --- | --- | --- |
| 源码编辑器的 Git 删除标记 | `f10021af2a85c9f7418bb5d3119018405768e4f1` | 删除位置在行号栏、缩略图和概览标尺使用主题的 Git 删除色，默认主题为红色。变更卡片标题色与标记一致。 |
| Markdown 预览缩略图、Git 变更卡片与手型光标 | `a1e4a9abb9d4b25ba954670b5ed287160458571c` | `editor.minimap` 同时控制 Markdown 单独预览中的源码缩略图，设置中搜索 Markdown 可以找到该项。点击定位、拖动滚动与预览同步，左侧原文行号栏和右侧概览显示 Git 变更。单独预览开启缩略图时不会画出分栏对照光标，分栏的对照光标与行号分开。单独预览和分栏预览中，点击行号旁的 Git 标记会打开现有卡片。支持上一处、下一处、回滚和查看差异，回滚可撤销。源码、单独预览和分栏预览中，鼠标悬停在可点击的行号栏 Git 标记上时显示手型。 |
| Markdown 预览搜索标记 | `9b549422e58d8dc24b7619ce074001c95f490645` | 搜索标记与滚动条共用预览的完整轨道。开启缩略图后，正文变窄，标记仍在缩略图右侧的滚动条上。 |
| 悬浮导航栏 | `f0c40066835cfb1c6edd8b9c5e8db9d0057865b9` | 在「设置 → 外观」中切换 `editor.floatingNavigation`，默认显示。编辑区右下角的两个箭头复用后退和前进命令。六点手柄可拖动，松开后按可移动范围的比例把位置写入 `navigationPosition`。背景默认不透明度 40%，悬停或拖动时完全显示。 |
| 悬浮导航栏箭头对比度 | `05991421eb103ca78571e458fc665f79dd292e08` | 箭头独立于背景绘制，使用主题正文色，悬停时使用强调色。禁用箭头使用 52% 不透明度，线宽为 1.8 逻辑像素。 |
| 悬浮导航栏淡化 | `5dbf1c2e03e8fa95aa6e26f6cd89ca2426db9f75` | 半透明时只画胶囊底色和边框，悬停与拖动时再绘制阴影，避免阴影遮罩透出。 |
| 手动启动代码统计 | `9f2c0b3c6597c20b4a43f84eeccfcfcf46e1585a` | 打开或重新打开面板只显示提示，文件夹和刷新按钮才会启动扫描。忽略上次关闭前发起的扫描返回的结果。 |
| 目录排除并集与直接选择 | `cdf0ff6232d0362841ec049a23a2d621af38155b` | 默认和自定义目录合并去重。显式选中的目录作为扫描起点，子目录和后缀仍按规则过滤，重叠选区只计一次。 |
| 代码统计选区与临时黑名单 | `23de74e1ac55cddeebb76dfea2461a99252e6cb4`、`f24e2c45e587524def0f26580d9bdb17410ee729` | 第二个提交将选区统计改为手动触发。文件夹按钮统计当前选区，圆形刷新按钮统计项目。支持独立的目录和后缀黑名单，Git 忽略规则可以开关。 |
| Windows GNU 构建默认图标 | `1fb022c094677687d3beb2c18636095bd2ac8278` | 从本机已安装的 `C:\all\software\winc\winc.exe` 提取的四种尺寸与仓库的 `crates/winc-app/assets/winc.ico` 逐字节一致。GNU 构建用 MinGW 的 `windres` 将同一资源转换成 COFF 并嵌入 EXE，MSVC 使用项目原有的资源链接流程。构建读取仓库内的图标。 |
| 调整钉住的 Markdown 标题列表宽度（上游） | `cce6656cc1397556354016b155818fcbf7c5960f` | 拖动钉住列表右侧的分隔线调整宽度，松开后以 `markdownTocWidth` 写入运行状态。正文保留所需宽度，窗口恢复变宽时沿用已保存的列表宽度。 |
| 内置代码统计面板与可选 cloc 报告插件 | `41828e8e885742db341b8a0eefed3b6976cd5742` | 状态栏柱状图打开底部面板。按后缀汇总行数和大小，点击后缀查看文件，点击文件打开源码。支持排序、刷新、滚动和拖动调高，开关在「设置 → 模块 → 代码统计」。`plugins/cloc` 通过插件表单选择后缀，生成 Markdown 报告。已安装的旧插件仍会显示文字按钮，可在「设置 → 插件」停用。 |

2026-12-05 同步保留上游 `97e8ab45` 增大的删除三角和差异视图的对比度改进。Markdown 预览的标记位置与点击范围按新尺寸调整，源码和预览仍使用主题的 Git 删除色。

2026-12-07 同步将 Markdown 预览缩略图接入上游新的行缓存，保留源码行到预览位置的映射。Git 标记的手型和标题列表的拖动光标适配到上游统一的鼠标光标逻辑。

2026-12-11 同步沿用上游调整后的测试组织，保留了标题列表拖动测试和独立的宽度读写测试。设置搜索继续通过缩略图说明中的 Markdown 匹配。

2026-12-12 在 `f87e1c15` 基线上将 12 个本地提交整理为 5 个功能提交和 1 个维护文档提交。整理前的分支保存在 `backup/winc-local-features-20261212-172347-before-squash`。对比备份确认只有本指南的提交表和整理记录发生变化，源码、测试、资源和插件文件保持一致。

2026-12-12 同步时，Git 变更卡片采用上游的 `text::CellRule` 计算字符显示宽度，同时保留源码和 Markdown 预览各自的卡片定位逻辑。通过 `git range-diff` 和去除上下文的补丁对比，确认 5 个功能提交全部保留。

2026-12-13 同步保留上游的 Git 日志悬停交互和布局保存逻辑，合入本地的 Git 标记手型光标与 Markdown 标题列表宽度保存。上游精简测试后，仅在本地 Markdown 回归测试中保留所需的像素比较函数。中英文文案沿用上游变更并追加代码统计面板的条目。

2026-12-14 同步时，Git 变更卡片沿用上游的宽字符排版和字形绘制接口，保留删除标记配色及源码、预览各自的卡片定位。Markdown 预览同时保留上游查找标记缓存和本地钉住标题列表的拖动宽度设置。

2026-12-16 同步至 0.3.601。差异视图沿用上游的自定义配色，编辑器和预览的删除标记仍使用 Git 删除色。预览缩略图按原文行使用上游的新折行缓存，保留代码块换行选项和分栏裁剪。钉住的标题列表按新版拖动把手的实际宽度为正文留出空间，避免重复计算行号宽度。

2026-12-18 同步至 0.3.798。缩略图及统计面板布局已迁入上游拆出的 `app/lifecycle/window/layout.rs`，标题列表拖拽绘制迁入 `view/preview/markdown/outline.rs`。保留上游的图片缩放手型光标及差异、日志页的缩略图限制。

2026-12-20 同步时在 `app/editor/editing.rs` 中保留上游的 `LIVE_WRAP_CHARS` 和本地的 `MinimapScroll`，分别用于窗口缩放时的换行和缩略图滚动定位。

2026-12-22 同步至 0.3.1030。缩略图定位、搜索标记和导航命令使用上游拆出的 `winc-layout`、`winc-theme` 和 `winc-keymap` 接口。代码统计按钮沿用新版状态栏的可用空间判断，保留调试入口。上游已移除内置繁体中文语言包，本地功能保留简体中文和英文文案。

2026-12-23 同步时，在 `app.rs` 的 `Drag` 枚举中保留上游三栏合并视图的 `MergeSelectSide` 和本地悬浮导航栏的 `Navigation`，两种拖动分别处理。

2026-12-30 同步至 0.4.0。上游已提供钉住标题列表的宽度调整和保存，沿用 `markdownTocWidth`，不再重放旧补丁 `da66754a5`。缩略图沿用上游按行绘制的缓存与字符宽度规则，代码统计按钮接入新版状态栏，保留插件面板和调试入口。

## 同步上游

从干净的工作区开始。先获取上游 `dev`，备份维护分支，然后把基线后的本地提交逐个重放到最新上游。其他克隆中若还没有 `upstream`，执行一次 `git remote add upstream https://github.com/DEEIX-AI/Winc.git`。

```powershell
git switch codex/winc-local-features
if ($LASTEXITCODE -ne 0) { throw '切换维护分支失败' }
git status --short
git fetch --prune upstream
if ($LASTEXITCODE -ne 0) { throw '获取上游失败' }

$base = 'e2c77179d10ae502584a6c91bba498b08682b755'
$backup = "backup/winc-local-features-$(Get-Date -Format yyyyMMdd-HHmmss)"
git branch $backup
if ($LASTEXITCODE -ne 0) { throw '创建备份分支失败' }
git log --oneline "${base}..HEAD"
git log --oneline "${base}..upstream/dev"
git rebase --onto upstream/dev $base
```

下一次同步时，把 `$base` 换成本文记录的当前基线。

### 处理冲突

1. 用 `git status`、`git diff --name-only --diff-filter=U` 和 `git rebase --show-current-patch` 查出冲突位置与正在重放的本地提交。
2. 先读最新上游实现，用上表确认本地功能的预期行为。沿用上游的接口和布局，把仍缺少的行为适配进去。变基时 `ours` 是新基线加上已重放的提交，`theirs` 是当前正在重放的旧补丁。
3. 暂存已解决的文件并执行 `git rebase --continue`。只有确认当前提交的全部行为已经由上游覆盖时，才执行 `git rebase --skip`。需要重来时用 `git rebase --abort` 回到变基前。
4. 完成后用 `git range-diff "${base}..${backup}" "upstream/dev..HEAD"` 检查功能是否遗漏。在验证通过后，用 `git rev-parse upstream/dev` 和 `git log --reverse --format='%H %s' upstream/dev..HEAD` 补写新基线与功能提交 ID。如果某项已由上游实现，在表中记录对应的上游提交。

## 验证

使用仓库的 `rust-toolchain.toml` 指定的 Rust。Windows 的 GNU 工具链需要 MinGW 提供的 `windres`，也可以通过 `WINDRES` 指定它的路径。

Windows 的 Git 集成测试按 LF 比较文件。如果本机启用了 CRLF 自动转换，在运行测试的 PowerShell 会话中设置临时的 Git 配置。

```powershell
$env:GIT_CONFIG_GLOBAL = Join-Path $env:TEMP 'winc-tests-lf.gitconfig'
Set-Content -LiteralPath $env:GIT_CONFIG_GLOBAL -Encoding ascii -Value @('[core]', '    autocrlf = false')
```

```powershell
cargo fmt --all --check
cargo test --locked -p winc-app app::snapshot::preview
cargo test --locked -p winc-app app::snapshot::editor::scrollbar
cargo clippy --locked -p winc-app -p winc --tests -- -D warnings
cargo build --release --locked -p winc -p winc-pty
```

- 用有新增、修改和删除的 Markdown 文件检查源码模式、单独预览和分栏预览。确认删除位置可见、行号无遮挡、缩略图可点击和拖动、预览卡片能回滚和打开差异。
- 确认鼠标悬停在可点击的 Git 标记上时显示手型。拖动钉住的标题列表右边缘验证左右调整、松手记住宽度，以及缩小窗口后再恢复宽度。
- Windows 构建后检查 `winc.exe` 的图标组。当前项目图标包含 16、32、48 和 256 像素四种尺寸。
- 2026-12-05 同步在 Windows x64 GNU 上验证。应用、核心、编辑器、配置、预览和图标测试共 2,036 项通过，29 项按测试配置跳过。格式检查、Clippy 和 Release 构建均通过。新 EXE 的四个图标与项目资源及先前记录的安装版图标摘要一致。
- 手型光标和标题列表宽度改动在 Windows x64 GNU 上通过了应用和配置的 1,088 项测试，以及格式检查和 Clippy。回归测试覆盖了悬停手型、双向调整宽度和窗口大小恢复后的宽度保留。
- 2026-12-07 同步在 Windows x64 GNU 上通过格式检查、Clippy 和应用及配置测试（1,118 项通过，22 项按配置跳过）。Release 构建生成 `target/upstream-8bdb32b7/release/winc.exe` 和同目录的 `winc-pty.exe`。主程序内嵌的四种尺寸图标与仓库资源逐字节一致。
- 2026-12-09 同步在 Windows x64 GNU 上通过格式检查、Clippy 和应用及配置测试（1,149 项通过，22 项按配置跳过）。Release 构建生成 `target/release/winc.exe` 和同目录的 `winc-pty.exe`。主程序内嵌的四种尺寸图标与仓库资源逐字节一致。
- 2026-12-11 同步在 Windows x64 GNU 上通过格式检查、Clippy 和应用及配置测试（812 项通过，6 项按配置跳过）。Release 构建生成 `target/release/winc.exe` 和同目录的 `winc-pty.exe`。主程序内嵌的四种尺寸图标与仓库资源逐字节一致。

- 2026-12-12 同步至 `6000427d` 后，Windows x64 GNU 上的格式检查和 Clippy 均通过。应用、配置和国际化模块共 823 项测试通过，7 项按配置跳过。另单独运行真实 cloc 仓库扫描测试并通过。此次只同步源码，未更新 Release 产物。

- 2026-12-13 同步至 `816dbdb0d` 后，Windows x64 GNU 上通过格式检查和 Clippy。应用、配置、国际化和终端辅助程序共 370 项测试通过，7 项按配置跳过。另行运行真实 cloc 仓库扫描测试并通过。Release 产物 `winc.exe` 和 `winc-pty.exe` 已更新至 `target/release`，两份文件均已核对 SHA-256，主程序图标与项目资源一致。
- 2026-12-14 同步至 `cbe1dd5d6` 后，Windows x64 GNU 上通过格式检查和 Clippy。应用、配置、国际化和终端辅助程序共 396 项测试通过，7 项按配置跳过。其中的 cloc 仓库扫描测试单独运行通过，覆盖 24 种后缀、1,840 个文件。Release 产物 `winc.exe` 和 `winc-pty.exe` 已覆盖至 `target/release`，两份文件均已核对 SHA-256，主程序图标与项目资源一致。
- 2026-12-16 同步至 `856da3577` 后，Windows x64 GNU 上通过格式检查和 Clippy。应用、配置、国际化和终端辅助程序共 459 项测试通过，7 项按配置跳过。其中的 cloc 仓库扫描测试单独运行通过，覆盖 24 种后缀、1,880 个文件。Release 产物 `winc.exe` 和 `winc-pty.exe` 已覆盖至 `target/release`，两份文件均已核对 SHA-256，主程序版本为 0.3.601，内嵌图标与项目资源一致。
- 2026-12-18 同步至 `328787a7f` 后，按要求跳过测试。Windows x64 GNU 快速 Release 构建临时设置 `CARGO_PROFILE_RELEASE_LTO=off` 和 `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`。已覆盖 `target/release` 中的两个 EXE，核对 SHA-256、主程序版本 0.3.798 和内嵌图标。
- 2026-12-20 修复搜索标记位置。7 项针对搜索、缩略图、Git 标记和分栏预览的测试通过。新增的像素检查覆盖缩略图开关，并确认缩略图左侧没有残留搜索标记。快速 Release 构建已覆盖 `target/release/winc.exe`，版本仍为 0.3.798。
- 2026-12-20 新增内置悬浮导航栏。窗口布局变动时需核对缩略图、分栏和底部面板的边界，绘制与鼠标命中共用 `app/nav_bar.rs` 中的布局。按要求跳过测试，完成 Windows x64 GNU 快速 Release 构建，已覆盖 `target/release/winc.exe` 并核对文件哈希、版本及图标。
- 2026-12-20 同步至 `82a4cca5f` 并调整导航箭头。按要求跳过测试，完成 Windows x64 GNU 快速 Release 构建。已核对 `target/release` 中两个 EXE 的 SHA-256 与构建产物一致，主程序版本仍为 0.3.798，图标与项目资源一致。
- 2026-12-22 同步至 `f0e1e8558` 后按要求跳过测试，Windows x64 GNU 快速 Release 编译通过。已核对 `target/release` 中两个 EXE 的 SHA-256 与构建产物一致，主程序版本为 0.3.1030，图标与项目资源一致。
- 2026-12-23 同步至 `d3707ddcd` 后按要求跳过测试，Windows x64 GNU 快速 Release 编译通过。已核对 `target/release` 中两个 EXE 的 SHA-256 与构建产物一致，主程序版本仍为 0.3.1030，图标与项目资源一致。
- 2026-12-30 同步至 `e2c77179d` 后按要求跳过测试，Windows x64 GNU 快速 Release 编译通过。已核对 `target/release` 中两个 EXE 的 SHA-256 与构建产物一致，主程序版本为 0.4.0，图标与项目资源一致。

- 2026-12-30 新增随选择刷新并修复悬浮栏淡化。代码统计面板、文件夹多选、真实 cloc 扫描三项专项检查通过。已核对离屏截图中的导航栏底色和 Release 产物哈希，版本为 0.4.0。

- 2026-12-30 改为点击后统计，增加临时排除列表和 Git 忽略开关。面板交互、多选和真实 cloc 扫描三项检查通过，已更新 Windows x64 GNU 快速 Release。

- 2026-12-30 目录并集和直接选中例外通过 4 项代码统计检查，覆盖普通目录、Git 忽略、多选和附加工作区，快速 Release 已更新。

- 2026-12-30 取消打开面板时的全项目扫描。面板和手动选择两项检查通过，未运行真实 cloc 全项目扫描，快速 Release 已更新。

## 内置代码统计面板

点击状态栏的代码统计图标只打开面板，可先配置排除规则。关闭再打开也不会自动扫描。

在文件树中单选、Ctrl 多选或 Shift 连选文件夹，再点统计面板的文件夹图标。改变选择不会触发扫描。直接选中被排除的目录时，从该目录开始统计，忽略其本身及上级的目录排除规则。若整个选中目录被 Git 忽略，会直接枚举该目录。目录内部仍跳过默认及自定义排除的子目录，后缀黑名单仍生效。多选父子目录时，子目录交给自己的扫描起点处理，只计一次。没有选中文件夹时统计项目。点击圆形刷新图标可直接恢复项目范围。

面板工具栏的齿轮编辑排除目录名，漏斗编辑排除后缀，英文或中文逗号分隔，回车确认。目录按路径段匹配，后缀支持 `.xxx,.xxx1` 等写法。修改后下次点击统计按钮生效，重启不保留。后缀框预填本机 cloc 的 67 个非代码后缀。清空只取消 Winc 额外过滤，统计仍受 cloc 语言识别限制。分支按钮切换是否遵循 Git 忽略规则，关闭时未跟踪的忽略文件也会进入候选列表。

在本地项目中点击状态栏的柱状图。面板默认启用，对应配置 `codeStats.enabled`。Winc 直接在后台运行 PATH 中的 `cloc`，npm 版还需要 Perl。内置面板不依赖 Python 或旧插件。只统计磁盘上已保存且 cloc 识别的文件。Git 项目默认包括已跟踪和未被忽略的新增文件。Git 和普通项目均将 `.git,.svn,.hg,.venv,node_modules,target,__pycache__` 与自定义目录取并集，按目录名忽略大小写去重。清空自定义项只恢复默认目录，Git 忽略开关与目录黑名单相互独立。重复内容分别计数。

同步上游时先检查 `app/lifecycle/window.rs` 的面板布局、`view/status.rs` 的图标位置和鼠标事件分发。保留 `app/stats.rs` 的状态及取消逻辑、`app/stats/scan.rs` 的后台扫描、`view/stats.rs` 的表格绘制，以及模块开关和中英文文案。面板与终端各自占用布局空间。打开统计不应创建终端会话或独立窗口。

```powershell
cargo test --locked -p winc-app --lib app::snapshot::code_stats::code_stats_panel
$env:WINC_SNAPSHOT_DIR = Join-Path $PWD 'target/code-stats'
cargo test --locked -p winc-app --lib app::snapshot::code_stats::code_stats_checkout -- --ignored --nocapture
```

第二项需要 Git 和 cloc，将实际扫描仓库，并输出总览和明细截图。复查滚轮、Shift 加滚轮、拖动上沿、点击表头切换排序、点击后缀及文件跳转，确认收起面板后编辑区恢复高度。

2026-12-12 在 Windows x64 GNU 上通过格式检查、Clippy 和应用、配置、国际化模块的 818 项测试，7 项按配置跳过。另用 cloc 2.06 运行上述仓库扫描测试，验证中文路径、重复内容、Git 忽略规则以及 26 种后缀的总览和逐文件明细。

2026-12-12 的内置面板 Release 在 `target/code-stats/release` 生成后，已将 `winc.exe` 和 `winc-pty.exe` 替换到 `target/release`。两个目标文件的 SHA-256 分别与构建产物一致，主程序的四种尺寸图标与仓库图标资源逐字节一致。

## 旧版 cloc 报告插件的验证与打包

本地项目需要在 PATH 中提供 Python 3.10+（命令名 `python`）与 cloc。npm 版 cloc 还需要 Perl。插件独立发布，可在「设置 → 插件 → 添加插件」中选取下方生成的 ZIP。2026-12-11 基线的 `winc plugin pack` 只收录清单、说明和指定类型资源，脚本需要随包显式加入。

```powershell
.\target\release\winc.exe plugin check plugins/cloc
python -I -X utf8 plugins/cloc/report.py list
python -I -X utf8 plugins/cloc/report.py report .rs
Compress-Archive -LiteralPath 'plugins/cloc/plugin.json','plugins/cloc/report.py','plugins/cloc/OVERVIEW.md' -DestinationPath 'target/release/local.cloc-1.0.0.zip' -Force
```

2026-12-12 使用 Winc 0.2.991 和 cloc 2.06 验证。解包后清单检查为零错误、零警告，离屏测试通过状态栏打开面板，选择 `.py` 并生成 Markdown 明细。另验证了项目汇总、中文路径、无后缀文件、重复内容及 Git 忽略规则。
