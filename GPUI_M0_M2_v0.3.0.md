# RUST CHESS v0.3.0：GPUI M0–M2 候选交付记录

> 历史阶段记录：M5 已收敛为单一 GPUI 入口；本文件中的双前端/旧 EXE 构建命令仅描述当时状态。当前启动与 RC 状态见 [README_ZH](README_ZH.md) 和 [M5 记录](docs/GPUI_M5_v0.3.0.md)。

日期：2026-10-29（Asia/Hong_Kong）。本轮交付范围为技术验证、共享应用层提取和基础原生客户端；M3、M4 尚未开始。源码测试和编译结果不代替真实窗口人工验收。

**人工验收更正**：最初候选 `dc2f7ba638e44f45d090f98e7e19dd23505c26f6` 在 Windows 启动时因缺少 `TaskDialogIndirect` 入口点、窗口出现前退出，未通过启动验收。下方历史编译与无窗口测试结果不能视为运行成功。后续 Manifest 修复及其验证边界见第 11 节。

**后续人工反馈**：用户已确认 `ed0cc9a3ef9fbbc7ea824490f9c0bd6ec30778a4` 的启动修复生效，首页、棋盘、字体与品牌素材正常显示。本轮针对视觉设计返工，范围及新候选验证见第 12 节；新布局仍待用户亲自验收。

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
| `src/native_adapter.rs` | 将原生事件映射到原 App，处理恢复、保存和关闭意图；保留无窗口交互回归 |
| `src/gpui_layout.rs` | 统一窗口、棋盘与棋谱几何；渲染、拖动命中和布局回归使用同一计算 |
| `src/legacy.rs` | 旧 minifb 窗口、事件转换、输入回调和原 Win32 关闭保护 |
| `src/gpui_frontend.rs` | GPUI Entity、统一样式、布局、棋盘和页面；计时任务在渲染函数外轮询共享后台状态 |
| `src/main.rs` / `src/bin/chess_gpui.rs` | 旧前端 / 新前端启动器 |

shakmaty、Pleco、棋钟结算、悔棋、升变、预走棋、终局判定、autosave 与 UCI 控制器继续使用原实现。Position Draft、Study、Replay、训练及其文件格式没有迁移成第二套系统。旧前端继续保留。

## 3. 并存与启动方式

在仓库根目录执行；以下为本轮已生成的视觉候选，供人工启动。本轮自动验收没有打开窗口。

```powershell
# 隔离技术验证：只使用内存默认配置，不读写用户配置或存档
.\target\release\chess_gpui-visual.exe --poc

# 新 GPUI 客户端：使用原设置、autosave 及数据目录规则
.\target\release\chess_gpui-visual.exe

# 旧 minifb 客户端（Cargo 默认入口）
.\target\release\chess_rust.exe
```

常规增量构建仍为 `cargo build --release --locked -j 2 --features gpui --bin chess_gpui`，标准输出仍叫 `chess_gpui.exe`。本次旧客户端窗口占用标准路径，已编译的新产物以 `chess_gpui-visual.exe` 单独交付；标准路径尚为旧版，具体构建结果见第 12 节。

`--poc` 不调用配置加载、存档初始化或 UCI 初始化；设置操作只修改内存，棋局仍复用 App。普通模式遵循原 `RUST_CHESS_DATA_DIR` 覆盖规则，启动时先询问是否恢复未完成对局；有效旧存档由既有机制备份，损坏或未知格式文件不会被静默覆盖。

## 4. 已实现页面与交互

- 首页：保留 Rust Chess 名称及马头齿轮素材，正文只提供开始 / 继续对局；设置置于顶部。移除开发说明及未迁移功能入口。
- 对局：原素材棋盘、双方信息、棋钟、合法落点、选中与上一步高亮、点击及拖动落子、四种升变、走棋确认、翻转、悔棋和新局；原 App 提供 AI、动画、预走棋及终局状态。
- 右侧棋谱：展示原有 SAN，较窄窗口折叠；宽窗口可以切换面板。
- 基础设置：双人 / Pleco、难度、10 套主题、6 种棋盘配色、5 套棋子、11 种语言，以及棋钟、坐标、落点、动画、走棋确认和预走棋开关。
- 存档与生命周期：原 autosave、显式恢复、启动替换确认、保存 / 放弃 / 取消。保存失败保留当前棋局与待执行意图；GPUI 窗口关闭事件只在关闭条件满足后放行。
- 布局使用逻辑像素。本轮返工后，1280×720 下棋盘边长为 528；640×480 下折叠面板，棋盘边长为 288。窗口可调整大小，首页和设置支持滚动。

这些是源码实现与无窗口状态测试覆盖的功能。实际图像、鼠标手感、焦点与窗口关闭体验仍需人工确认。

## 5. 迁移范围与已知限制

现有 11 种语言的主要按钮、状态和选项标签已复用；本轮新增的说明和部分确认文字仅提供中文 / 英文。尚未完成全部新增文字的 11 语言翻译。字体使用 Windows 的 Microsoft YaHei UI；本轮没有文本输入框，中文输入、选择、剪贴板和 IME 将在 M3 使用成熟输入组件迁移并验收。

以下功能继续由旧前端提供，尚未迁移到 GPUI：

- M3：完整 Position Editor、非法 Setup 草稿、12 棋子工具、六字段 FEN、编辑撤销重做、独立 Study 主线、导航、FEN/PGN 导出、工作区显式保存恢复及 UCI 研究隔离。
- M4：Analysis Board / MultiPV、Game Review 与曲线、Advanced Replay、PGN Library、Opening Explorer、Puzzle、Repertoire，以及剩余完整设置和语言覆盖。

M2 的棋谱列表不包含高级复盘或变化树编辑。未删除旧 minifb 前端，也不将基础客户端描述为 v0.3.0 全功能迁移完成。

## 6. 自动化、构建与许可证结果

本表记录最初 M0–M2 候选阶段的检查；启动失败后的最小修复检查另列于第 11 节。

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

- GPUI 视觉候选：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_gpui-visual.exe`，30,727,168 字节。
- SHA-256：`284763a94a4f2e0284420578cd0dcb2642c7f2387ee16ff44abaeb5790ff2637`。
- 旧前端：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_rust.exe`，12,897,280 字节；SHA-256：`6fe51592507c44ff657ffbdfe93e4212ab71ef50730245a13ac9bca511e6c8c6`。
- 两个 EXE 均为 Windows x64 MSVC Release 构建；最初 GPUI 候选人工启动失败，当前文件已包含第 11 节的 Manifest 修复，真实窗口启动及观感仍等待用户复测。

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

## 11. Windows 启动失败：Common Controls v6 Manifest 修复

用户人工运行 `chess_gpui.exe --poc` 报“无法定位程序输入点 TaskDialogIndirect”，窗口未出现。对最初 EXE 的检查确认：PE 导入表直接引用 `comctl32.dll!TaskDialogIndirect`，有效资源目录只有图标类型 3 / 14，没有可访问的 RT_MANIFEST 类型 24；`mt.exe -inputresource:…;#1` 返回 31，提示找不到资源类型。本机默认 System32 ComCtl32 的文件版本为 5.82，不导出该函数，WinSxS v6 则导出该函数。进一步核实，锁定的 GPUI 实际已经提供正确 Manifest，但项目 windres 的 COFF `.rsrc` 图标对象遮蔽了依赖的资源目录，导致上游 Manifest 的字节虽然进入文件，却不能被 Windows 作为应用 Manifest 读取。问题发生在装载阶段，与 POC 参数或棋局初始化无关。

修复仅调整 `build.rs`：MSVC 目标沿用 windres 和原 `assets/windows-resource.rc`，输出标准 `.res` 而非 COFF `.o`，让 link.exe 将图标与 GPUI 的 Manifest 合并成一个有效资源目录；GNU 目标保留原 COFF 格式。MSVC 对 `chess_gpui` 显式使用 `/MANIFEST:NO`，复用依赖现有的 RT_MANIFEST #1，避免链接器再生成一份。没有新建第二份应用 Manifest，也未改上游源码。

最终 Manifest 来自锁定的 `gpui-pre 0.3.10/resources/windows/gpui.manifest.xml`，声明 `Microsoft.Windows.Common-Controls`、`6.0.0.0`、`6595b64144ccf1df`，并保留上游 `asInvoker`、Windows 10/11 兼容、PerMonitorV2 DPI 与 SegmentHeap 设置。

默认 feature 的 RC 图标资源已单独编译并检查；本次不重建旧 EXE，旧文件哈希保持第 7 节所列值。GPUI Kit / GPUI 版本、`Cargo.lock`、业务代码与 `--poc` 行为均未改动，没有修改系统 DLL、引入 DLL 替换或函数 Stub。

最小构建命令：

```powershell
cargo build --release --locked --offline --features gpui --bin chess_gpui -j 2
```

最终 EXE 使用 Windows SDK `mt.exe` 直接提取 Manifest，读取 XML 的 Common Controls 声明，检查 PE 资源目录，并由 Windows `CreateActCtxW` / `QueryActCtxW` 验证嵌入资源实际能够解析到 v6 程序集。检查只读取 PE 或创建查询用激活上下文，不启动棋局程序、不创建图形窗口；真实启动仍由用户人工复测。证据保存在忽略的 `target/v030-qa/startup-fix/`。

实际结果：

- 上述 GPUI Release 增量构建通过，使用 `-j 2`，未清理缓存、未重编框架依赖或旧入口。
- `mt.exe` 从最终 EXE 的 `#1` 资源提取成功；直接解析 PE 资源树确认只有类型 3 / 14 / 24，RT_MANIFEST 下只有 ID 1、单一语言 1033，未保留第二份应用 Manifest。
- 嵌入 XML 中 Common Controls 的名称、版本 `6.0.0.0`、令牌 `6595b64144ccf1df` 均匹配；DPI / 兼容性设置保留。
- Windows 激活上下文查询通过，实际解析为 `Microsoft.Windows.Common-Controls,processorArchitecture="amd64",publicKeyToken="6595b64144ccf1df",type="win32",version="6.0.26100.9711"`，位于本机 WinSxS；这是系统对 v6 声明的正常解析结果，没有替换系统文件。
- PE 导入表仍直接引用真实 `comctl32.dll!TaskDialogIndirect`；旧客户端 SHA-256 未变；格式和差异检查通过。

Manifest 的复核命令（本机 Windows SDK 路径）：

```powershell
& "C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\mt.exe" `
  "-inputresource:target/release/chess_gpui.exe;#1" `
  "-out:target/v030-qa/startup-fix/after.manifest"
```

构建及静态装载绑定检查通过，**不等于已经通过真实窗口启动验收**。请用户再次运行第 7 节 EXE 的 `--poc` 模式；出现窗口后再继续原有 M2 人工项目。

依据：[微软 Common Controls v6 Manifest 文档](https://learn.microsoft.com/en-us/windows/win32/controls/cookbook-overview)、[Zed 同类启动问题 #9757](https://github.com/zed-industries/zed/issues/9757)。本次未重跑 249 项 Rust 测试或许可证全量审计，未生成 ZIP，未启动 M3。

## 12. M2 视觉与布局返工

用户已人工确认第 11 节启动问题解决。本轮保留该修复与原有业务，只重排首页、对局及基础设置；未开发 M3 / M4。

首页不再使用大卡片、口号和整行按钮。72 像素原品牌 Logo 配合 30 像素名称及实际对局模式；操作按钮高 36 像素、最小宽 136 像素。有未完成对局时突出“继续”，新局为次操作；设置只在顶部出现。未迁移功能不出现在入口中。

对局以棋盘和棋谱作为一个整体居中，二者固定相隔 16 像素。玩家标签与棋钟沿棋盘两侧边缘对齐，名称来自原有棋谱标签；棋盘下为悔棋、翻转、棋谱显隐和新局工具栏。右侧直接显示着法、当前棋局状态和白黑双方 SAN 列表；空棋谱只显示简洁提示。宽度不足 960 像素时自动收起棋谱，状态移至页脚。较小棋盘上的悔棋、翻转使用 30 像素图标按钮，保留提示与可访问名称。

| 窗口逻辑尺寸 | 棋盘边长 | 棋谱 |
| --- | --- | --- |
| 1280×720 | 528 | 264 像素，间距 16 |
| 960×720 | 528 | 264 像素，间距 16 |
| 640×480 | 288 | 自动收起 |
| 1920×1080 | 888 | 264 像素，间距 16 |

上述为布局计算结果，实际观感由用户验收。

默认 Dark+ 的前端样式使用中性灰 `#202020` / `#272727`、正文 `#E5E4E0`，少量强调使用品牌橙 `#D89C54`；其余主题及棋盘色板保留。普通按钮高 30 像素，圆角 4 像素，正文 13 像素，棋钟 20 像素。按钮状态、焦点与悬停继续由 Kit 组件处理，设置页改为紧凑的选项行，选中项用描边强调。窗口标题、首页及页脚已去除技术栈和里程碑文案；临时模式仅提示“临时对局 · 不保存”等实际行为，并为该提示和空棋谱提供 11 种语言文本。

修改范围：

- `src/gpui_frontend.rs`：Tokens、按钮 / 工具栏、首页、玩家信息、棋谱、设置样式和上下文导航；注册 Kit 已有的内嵌图标资源，不改棋子 PNG。
- `src/gpui_layout.rs`：共享布局常量、棋盘与棋谱几何、原坐标映射及两项新增布局回归。绘制和鼠标命中使用同一布局计算。
- `src/lib.rs` / `src/native_adapter.rs`：注册布局模块并移动几何定义，保留全部业务方法与原有测试。

实际验证：

- 4 项 GPUI 布局 / 弹窗回归通过，覆盖居中、16 像素间距、7 种宽度 × 4 种高度、侧栏显隐，以及升变 / 确认模态隔离。
- 8 项原生适配器回归通过，覆盖双向格坐标、点击 / 拖动 / 悔棋、升变、棋钟、存档保护与 POC 隔离。合计仅运行本轮相关的 12 项，未重跑全套。
- `cargo clippy --locked --offline --features gpui --lib -j 2 -- -D warnings`、格式及差异检查通过；缓存硬链接不可用时自动复制的环境提示仍存在。
- 只执行一次 GPUI Release 增量构建。新链接产物 `target/release/deps/chess_gpui.exe` 已生成；两个正在运行的旧客户端占用 `target/release/chess_gpui.exe`，Cargo 在替换标准输出文件时返回 101（拒绝访问）。未终止进程或操作窗口，而是把已链接产物复制到第 7 节独立路径，复制前后 SHA-256 一致。这不代表该次 Cargo 命令整体返回成功。
- 对独立候选重新读取 PE 资源及创建查询用 Windows 激活上下文：仍只有一份有效 Common Controls v6 Manifest，解析成功。旧 `chess_rust.exe` 哈希未变。

日志位于 `target/v030-qa/visual-rework/`。未使用 Computer Use、截图或真实 GUI 自动化，未重新审计许可证、改变依赖或保存格式。请用户使用第 7 节的独立 EXE，人工确认品牌比例、棋盘和棋谱距离、图标、长语言文本、窄窗，以及点击 / 拖动 / 升变 / 悔棋交互；本轮停止于 M2。
