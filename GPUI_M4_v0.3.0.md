# RUST CHESS v0.3.0：GPUI M4-A 候选记录

实现与回归日期：2026-11-04；候选核对与交付日期：2026-11-07（Asia/Hong_Kong）。基线为 `661403e853e580637d8876e58aefc40a1b2b7574`，分支 `feat/v0.3.0-gpui`，开始时工作树干净。M3 获得的是用户对 Edit / Analyze 布局的认可，不能视为全部交互通过。本轮仅迁移 Advanced Replay 与 PGN Library；不进入 M4-B / M4-C。

## 架构

`gpui_frontend.rs` 保留 Entity、命令和共享状态；页面拆到 `src/gpui/`：

| 模块 | 职责 |
| --- | --- |
| shell | 全局导航、渲染组合、键盘与窗口生命周期、应用入口 |
| components / modal | 共享按钮、工具栏按钮、带焦点约束的确认框与原有模态界面 |
| board | Game / Study / Replay 共用棋盘、素材和绘制 |
| home / game / position / settings | 原 M2/M3 页面；保持现有设计，增加实际复盘和馆藏入口 |
| replay | 复盘工具栏、变化树投影、注释 / NAG 面板与 Kit Textarea |
| library | 索引元数据列表、查询与筛选、后台进度 |
| theme | 既有中性深灰和橙色 Tokens |

没有另建 Chess、Replay 或 Library。变化树缓存仅保存 `(NodeId, RAV 层级)`，在动作后更新，不解析 PGN；棋盘局面来自原 Replay 节点。馆藏渲染只读取原索引的 Entry，虚拟列表只构建可见行。未修改已保存数据的 schema、文件名规则或内容哈希语义。

## 接入范围

- 首页可打开严格验证的 PGN，也可进入馆藏；对局工具栏可进入当前对局复盘。
- 主线及任意嵌套 RAV 全节点展示，按稳定 NodeId 选择；变化缩进、SAN、NAG 和分支结果保留。可返回上级变化及原主线，First / Previous / Next / Last 使用原选定路线。
- 播放 / 暂停及 0.5×、1×、1.5×、2×、3×、4× 使用原 `Replay.tick`，在 UI 定时任务中推进，Render 不做引擎等待或文件读取。
- 注释面板显示着前 / 着后文字、NAG；编辑使用 Kit 多行输入，支持其原生 Unicode、选择、剪贴板及撤销能力，应用时调用原严格验证。注释文本同步到原 Editor，离开 / 关闭继续走既有未导出保护。
- PGN 导出保留变化、注释、NAG 与原始结果；馆藏复盘可按原规则保存回原条目、加入副本或导出副本。未选择馆藏条目时保存回原条目按钮禁用。
- 馆藏支持文本查询（沿用 512 UTF-8 字节限制）、结果 / 收藏筛选、四种既有排序、收藏切换、指定棋谱复盘、导出、选定移除确认及检查 / 恢复。返回列表复用原 LibraryState，查询、筛选和选中 ID 不重置。
- 长馆藏列表及变化树使用 GPUI 的 `uniform_list`，输入、按钮和焦点机制使用锁定的 GPUI Kit 组件。1280×720 使用棋盘与 264 像素侧栏、16 像素间隔；640×480 默认棋盘，工具栏可切换到变化 / 注释面板。

## 导入和生命周期

原馆藏导入没有取消入口。本轮在同一 `Library.import` 流程中加入协作取消：仍使用原 `pgn.import_collection`、32 MiB / 200 盘限制和同一 `Library.add` 去重 / 提交逻辑。每盘写入前检查取消；已经提交的合法前缀保留，后续棋局不再写入。取消以明确的报告反馈，不伪称回滚全部导入。

导入期间限制页面切换；关闭请求先取消并等待接收结果，再进入关闭保护。结果归属检查防止替换当前馆藏状态；LibraryState 丢弃时也发出取消。没有第二个 UCI Controller。POC 的馆藏目录指向进程独立临时目录，正常模式继续使用既有 `library-v1` 路径规则。

Replay 棋盘不接收落子事件，视图使用 `replay_view`，不会把研究节点写入真实 Game 或工作区。Game Review 的原主线身份与 Replay 分支的单点 UCI 限制留在原业务层，未改计算或控制协议。

## 验证与候选

实际日志保存在忽略的 `target/m4-qa/`：

| 检查 | 实际结果 |
| --- | --- |
| 默认 feature 完整库测试 | 251 项通过，0 失败、0 忽略；包含原 Replay / PGN / Library / UCI / 关闭保护测试 |
| GPUI feature Release 完整回归 | 257 项通过，0 失败、0 忽略；binary harness 和文档测试也通过 |
| Clippy | `--all-targets --features gpui -j 2 -- -D warnings` 通过；仅有缓存硬链接回退到复制的环境提示 |
| 格式 / 差异 | `cargo fmt --all --check`、`git diff --check` 通过 |
| GPUI Release 入口 | 最终增量构建返回 0，标准输出 `target/release/chess_gpui.exe` 已生成；前次因用户进程占用而复制失败，未终止该进程，恢复任务时确认已退出后重试成功 |
| 独立候选 | 将本次 `target/release/deps/chess_gpui.exe` 复制到 `target/release/chess_gpui-m4a.exe`，SHA-256 一致；未终止用户进程 |
| 静态 Windows 检查 | 独立候选只有一份有效 Common Controls v6 Manifest，Windows 激活上下文解析通过 |

新增三项回归覆盖：嵌套树投影保留全部稳定 ID 与层级、编辑模态拦截后台导航、Replay 视图及未导出退出保护不改真实 Game / 棋钟，以及取消导入保留合法已提交前缀。没有复制棋规或 PGN 解析来建立测试替身。旧 minifb 入口参与全目标 Clippy 与 Rust harness 构建，旧渲染和数据格式未删除或改写。

Release 着色器编译曾在沙箱中因 HLSL include 文件读取失败而中断；同一离线命令在沙箱外重试后通过。未修改上游依赖，未运行 `cargo clean`，构建和测试均使用 `-j 2`。

候选完整路径：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_gpui.exe`。另保留相同内容的独立文件 `target/release/chess_gpui-m4a.exe`。

- 大小：36,482,560 字节。
- SHA-256：`ac1dfde81bfe39fc63e653feb83be9bc7fcce364db2b7cabbc284fbed256e08e`。
- 标准输出与独立候选 SHA-256 一致；均为本轮 M4-A 产物。

```powershell
# 隔离配置和馆藏目录，仍可通过文件对话框显式打开测试 PGN
.\target\release\chess_gpui.exe --poc
```

移除 `--poc` 为正常数据模式。PGN 和馆藏往返测试使用忽略的 `target/` 夹具；没有覆盖真实用户馆藏或存档。GUI、IME、文件对话框与视觉交互的人工验收尚未执行，不能由构建或单元测试代替。

本记录随本地 M4-A 提交保存；最终回复提供完整提交哈希，可用 `git log -1 --format="%H %s"` 和 `git status --short --branch` 核对。

## 人工验收

1. 导入含嵌套 RAV、着前 / 着后注释、多个 NAG、非标准 FEN 起点和黑方先行的 PGN；切换节点、上级变化和主线，确认棋盘、编号及结果一致。
2. 导航并以各速度播放 / 暂停；切换变化后确认播放路线正确，原 Game 的局面及棋钟未变。
3. 在 Textarea 选择、粘贴和输入多语言长注释；编辑 NAG。分别取消、应用、离开、关闭、导出失败、放弃及取消离开，确认修改保留。
4. PGN 导出后重新导入，核对变化、注释、NAG、结果。馆藏搜索、筛选、排序、收藏，打开 / 返回并核对原列表状态；保存回馆藏及导出副本。
5. 多盘导入时观察进度并取消，检查已完成前缀及错误报告；移除确认 / 取消，确认原 PGN 源文件不受影响。
6. 1280×720 与 640×480 下检查工具栏、虚拟列表、变化 / 注释切换、长文字、Tab / Shift+Tab / Esc 和窗口关闭。

这些 GUI 项目没有自动点击、截图或模拟人工执行。文件对话框、IME、选择、焦点和实际观感仍需要人工验收。

## 未迁移范围

Game Review、优势曲线、Replay 的完整 UCI 面板、Opening Explorer、Puzzle、Repertoire 的 GPUI 页面继续留待后续阶段；本轮不显示它们的占位入口。原 minifb 功能保留。SeaHash 许可证未决项独立保留，未重新审计或绕过正式发行门禁。未创建 ZIP、Push、合并 main、Tag、PR 或 Release。
