# RUST CHESS v0.3.0：GPUI M0–M2 候选交付记录

日期：2026-10-29（Asia/Hong_Kong）。本轮交付范围为技术验证、共享应用层提取和基础原生客户端；M3、M4 尚未开始。源码测试和编译结果不代替真实窗口人工验收。

## 1. 框架与依赖来源

- 应用唯一入口依赖为 crates.io 的 `gpui-kit = "=0.8.1"`，通过可选 `gpui` feature 启用；保留 `Cargo.lock`。没有 `*` 或未固定的 Git 依赖。
- Kit 内部使用 `gpui-pre = 0.3.10`、`gpui-pre-platform = 0.3.10`；这是 GPUI 的发布快照，包元数据记录 Zed 提交 `08cbb88a152c3751a43e853425a70e9f631a5918`。Kit 源码提交为 `99576db58ec8103417c41a092e891b4022d24e7e`。
- 选择 Kit 是为了复用按钮、禁用状态、焦点及窗口 Root 等成熟能力；棋盘仍用 GPUI 原生元素构建。依照 Kit 的 `application()` → `init()` → `open_window()` 流程初始化平台与组件，没有另引入一个 GPUI 核心版本。
- 已查阅上游当前独立平台入口及示例；研究用源码位于忽略的 `target/gpui-research/zed/`（`e8e579d6eacddcbec896335d517dd7a749e9f53d`）和 `target/gpui-research/gpui-kit/`。实际构建以锁定的 crates.io 版本为准。
- 依据：[GPUI README](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md)、[GPUI Kit](https://github.com/longbridge/gpui-kit)、[Kit 文档](https://gpui-kit.com/docs/)。Kit 是第三方组件库，底层仍为 GPUI。

## 2. 核心架构修改

采用同一 package 的 library 加两个 binary，没有重写棋规或重新解析棋谱。

| 文件 | 职责 |
| --- | --- |
| `src/lib.rs` | 共享模块入口；保留原测试注册 |
| `src/app.rs` | 从旧 `main.rs` 提取的 App、业务方法、棋钟和后台任务；临时在 crate 根包含，保留既有模块访问关系 |
| `src/ui_model.rs` | 从渲染层提取 Screen、Settings、UiAction、ViewState、动画快照、逻辑按键及本地化状态文字 |
| `src/native_adapter.rs` | 将原生事件映射到原 App，处理恢复、保存和关闭意图；提供独立几何与无窗口回归 |
| `src/legacy.rs` | 旧 minifb 窗口、事件转换、输入回调和原 Win32 关闭保护 |
| `src/gpui_frontend.rs` | GPUI Entity、统一样式、布局、棋盘和页面；计时任务在渲染函数外轮询共享后台状态 |
| `src/main.rs` / `src/bin/chess_gpui.rs` | 旧前端 / 新前端启动器 |

shakmaty、Pleco、棋钟结算、悔棋、升变、预走棋、终局判定、autosave 与 UCI 控制器继续使用原实现。Position Draft、Study、Replay、训练及其文件格式没有迁移成第二套系统。旧前端继续保留。

## 3. 并存与启动方式

在仓库根目录执行；以下是供人工启动的命令，本轮自动验收没有打开窗口。

```powershell
# 增量重建两个 Windows Release 入口
cargo build --release --locked -j 2 --features gpui --bins

# 隔离技术验证：只使用内存默认配置，不读写用户配置或存档
.\target\release\chess_gpui.exe --poc

# 新 GPUI 客户端：使用原设置、autosave 及数据目录规则
.\target\release\chess_gpui.exe

# 旧 minifb 客户端（Cargo 默认入口）
.\target\release\chess_rust.exe
```

`--poc` 不调用配置加载、存档初始化或 UCI 初始化；设置操作只修改内存，棋局仍复用 App。普通模式遵循原 `RUST_CHESS_DATA_DIR` 覆盖规则，启动时先询问是否恢复未完成对局；有效旧存档由既有机制备份，损坏或未知格式文件不会被静默覆盖。

## 4. 已实现页面与交互

- 首页：保留 Rust Chess 名称及马头齿轮素材，提供开始、继续对局和设置；用明确说明列出仍在旧客户端的功能，没有大量空操作入口。
- 对局：原素材棋盘、双方信息、棋钟、合法落点、选中与上一步高亮、点击及拖动落子、四种升变、走棋确认、翻转、悔棋和新局；原 App 提供 AI、动画、预走棋及终局状态。
- 右侧棋谱：展示原有 SAN，较窄窗口折叠；宽窗口可以切换面板。
- 基础设置：双人 / Pleco、难度、10 套主题、6 种棋盘配色、5 套棋子、11 种语言，以及棋钟、坐标、落点、动画、走棋确认和预走棋开关。
- 存档与生命周期：原 autosave、显式恢复、启动替换确认、保存 / 放弃 / 取消。保存失败保留当前棋局与待执行意图；GPUI 窗口关闭事件只在关闭条件满足后放行。
- 布局使用逻辑像素。1280×720 下棋盘边长为 480；640×480 下折叠面板，棋盘边长为 220。窗口可调整大小，首页和设置支持滚动。

这些是源码实现与无窗口状态测试覆盖的功能。实际图像、鼠标手感、焦点与窗口关闭体验仍需人工确认。

## 5. 迁移范围与已知限制

现有 11 种语言的主要按钮、状态和选项标签已复用；本轮新增的说明和部分确认文字仅提供中文 / 英文。尚未完成全部新增文字的 11 语言翻译。字体使用 Windows 的 Microsoft YaHei UI；本轮没有文本输入框，中文输入、选择、剪贴板和 IME 将在 M3 使用成熟输入组件迁移并验收。

以下功能继续由旧前端提供，尚未迁移到 GPUI：

- M3：完整 Position Editor、非法 Setup 草稿、12 棋子工具、六字段 FEN、编辑撤销重做、独立 Study 主线、导航、FEN/PGN 导出、工作区显式保存恢复及 UCI 研究隔离。
- M4：Analysis Board / MultiPV、Game Review 与曲线、Advanced Replay、PGN Library、Opening Explorer、Puzzle、Repertoire，以及剩余完整设置和语言覆盖。

M2 的棋谱列表不包含高级复盘或变化树编辑。未删除旧 minifb 前端，也不将基础客户端描述为 v0.3.0 全功能迁移完成。

## 6. 自动化、构建与许可证结果

| 检查 | 实际状态 |
| --- | --- |
| 默认 Rust 测试 | 247 项通过，0 失败；原 239 项全部保留，新增 8 项适配器 / 几何回归 |
| GPUI feature 完整 Release 测试 | 249 项通过，0 失败、0 忽略；包含原 239 项、8 项适配器回归及 2 项模态命令回归 |
| GPUI feature Clippy | `--all-targets --features gpui -- -D warnings` 通过；仅有缓存不能硬链接、改用复制的环境提示 |
| 格式与源码差异检查 | `cargo fmt --all --check`、排除 `LICENSES/` 原件后的暂存差异空白检查通过；许可原件保留原始行尾、末尾空行和空白 |
| 新旧 Windows Release 构建 | `--features gpui --bins` 通过；默认 feature 的 `--bin chess_rust` 单独构建也通过 |
| 许可证 Python 回归 | 24 项通过，原 18 项全部保留，新增 6 项 |
| 依赖许可证清单 | 全部 Windows feature 可达图：497 个第三方包、1447 条文件记录，原件和固定来源证据已更新 |
| `package.ps1 -SkipBuild -VerifyOnly` | 返回 1，未通过：唯一未决为 `seahash 4.1.0` 缺独立版权/许可原文；题库与开局数据校验通过，没有生成 ZIP |

新增测试直接调用共享状态，覆盖坐标双向映射、合法点击 / 拖动、升变与确认、棋钟 / 模态隔离、恢复与备份、损坏存档 / 写失败和 POC 副作用。Mock UCI 仍使用原测试体系。

最终 Rust 命令为 `cargo test --release --locked --offline --features gpui -j 2 -- --test-threads=2`。首次回归发现折叠面板会缩小棋盘，已修复并通过原几何断言。原有 Repertoire 存档用例曾在首次整套运行中失败，未改动该用例或算法，单独复测及最终整套重跑均通过；暂未复现原因。日志保存在忽略的 `target/v030-qa/`。

Release 的 Windows SDK `fxc` 首次在沙箱中读取相对 HLSL include 失败；确认原文件存在后，以同一离线构建命令在沙箱外成功编译，未修改注册表、上游源码或构建配置。

许可证清单覆盖可选 GPUI 依赖，保留 Kit 图标的 Lucide ISC / Feather MIT，以及包内英式命名 `LICENCE`。缺失的工作区许可按发布源码提交补齐，来源和字节哈希经过核验。SeaHash 发布包及确切官方源码仅声明 MIT，没有独立原文；已保存声明、源码树和标准条款参考，但没有将参考文本冒充原件。正式打包门禁继续阻断，未使用豁免。完整证据见 [依赖许可核实记录](LICENSES/upstream/GPUI_LICENSE_REVIEW.md)。本次交付限于本地开发候选，许可证整体尚未验收通过。

未运行真实 GUI 自动化、截图、桌面点击或模拟真人试玩；未启动、下载或捆绑真实外部引擎；未执行 `cargo clean`，构建使用 `-j 2` 和现有缓存；未生成正式 ZIP。

## 7. 候选文件

- GPUI 候选：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_gpui.exe`，30,666,240 字节。
- SHA-256：`7e34d0b94abb10a65f3ac39e5380b3cc90eaf61d6a5454e426ea8adfa3f8bf62`。
- 旧前端：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_rust.exe`，12,897,280 字节；SHA-256：`6fe51592507c44ff657ffbdfe93e4212ab71ef50730245a13ac9bca511e6c8c6`。
- 两个 EXE 均为 Windows x64 MSVC Release 构建；本轮没有启动真实图形窗口，实际运行及观感等待人工验收。

包版本暂保留 `0.2.9`；`v0.3.0` 是本开发计划的目标标识，没有执行正式改版、打包或发布。

## 8. Git 状态

- 分支：`feat/v0.3.0-gpui`。
- 起点：本地 main，HEAD 为已发布的 `81b0498a3a5d25b044e5cb706eb716416ca33e49`；开始时工作区干净，无需覆盖或同步未提交内容。
- 本记录随 M0–M2 候选提交保存；交付回复列出具体提交哈希。可在本地执行 `git log -1 --format="%H %s"` 和 `git status --short --branch` 核对。
- 未 Push、合并 main、创建 Tag、PR 或 Release；未修改已发布 v0.2.9 的 Tag、Release 和发行资产。

## 9. 人工验收项目

1. 先以 `--poc` 打开，确认中文、品牌图、透明棋子及按钮显示；调整至 1280×720、640×480，并检查 Windows DPI 缩放。
2. 点击和拖动走棋，检查拖出棋盘、非法落点、改选棋子、易位、吃过路兵、四种升变、悔棋和翻转。
3. 测试双人和 Pleco 对局、棋钟、预走棋、走棋确认、终局状态与动画；检查弹窗中 Tab / Shift+Tab、Enter、Esc 和 Ctrl+Z 的作用范围。
4. 切换主题、棋盘、棋子和语言，检查长文字与窄窗口的可操作性。
5. 普通模式使用指定测试数据目录，验证恢复 / 稍后恢复、新局替换、保存失败以及关闭时保存 / 放弃 / 取消；确认取消保留窗口，写失败保留棋局。

人工确认前，不宣称真实窗口交互、IME、DPI、性能或观感已经通过。

## 10. M3 后续建议

先完成人工 M2 验收并处理基础交互问题，再迁移 Position Editor / Study。按现有 `Draft`、`Workspace` 和同一个 UCI Controller 逐项接入，优先补齐成熟 FEN 输入、非法草稿显示、保存失败与关闭保护，以及研究请求身份 / 取消边界。保持 schema_version=1、1 MiB 上限和现有导出语义；不扩展成 RAV 编辑器。SeaHash 许可原文的未决审查也应在任何正式分发前解决。

M3 验收后才进入 M4。正式版本号、旧前端替换、远端提交与发行均等待用户后续授权。
