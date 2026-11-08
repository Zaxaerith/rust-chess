# RUST CHESS v0.3.0：GPUI M4 候选记录

> 历史阶段记录：M5 已收敛为单一 GPUI 入口；本文件中的双前端/旧 EXE 构建命令仅描述当时状态。当前启动与 RC 状态见 [README_ZH](README_ZH.md) 和 [M5 记录](docs/GPUI_M5_v0.3.0.md)。

当前交付阶段为 M4-B；2026-11-08 的 Windows 退出修复候选见最后一节，早期 EXE 元数据仅记录当时状态。本轮用户已明确确认 M4-A 人工验收通过；以下先保留 M4-A 当时的构建与交付记录。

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


## M4-B 候选（2026-11-07）

本节继承 M4-A 的本地提交 `3e69cd5c1da2b4c629d47c300ac7b239c0e28093`。用户已经人工确认 M4-A 的变化树、注释/NAG、PGN 往返、馆藏操作和布局正常；上文的“尚待人工验收”是当时交付记录。本节只迁移 Game Review、Game / Replay UCI 与 Opening Explorer，未进入 M4-C。开始时分支 `feat/v0.3.0-gpui`、工作树干净。

### 模块与连接

- 新增 `src/gpui/analysis.rs`：从 Study 提取并扩展同一分析面板，供 Game、Study、Replay 使用。时间、Threads、Hash、MultiPV、引擎选择和生命周期均调用原 action；SAN 使用 `poll_analysis` 已验证并缓存的 `variations`，Render 不再解析 PV。
- 新增 `src/gpui/review.rs`：Replay 的整盘复盘标签、进度、证据、优势曲线和节点导航。曲线复用原 `review_chart::value / point / hit`，使用 GPUI 原生 Canvas 绘制，没有第二个复盘棋盘或评分算法。
- 新增 `src/gpui/opening.rs`：原 Opening 状态的棋盘、工具栏、搜索、候选着法及统计、关联棋局、后台进度。使用原 `opening_list_len`、Book 和 Stats；虚拟列表只读取现有内存投影，不读 PGN 文件。
- `NativeAdapter` 正常启动读取既有 `analysis.cfg`（不会自动执行引擎），定时轮询原 `poll_review` 和 `poll_opening`。Opening 使用共用只读棋盘。窗口关闭时协作取消馆藏/开局任务，轮询完成后才进入原有未保存保护；不强制终止用户进程。
- 从设置恢复对局通过原 `Record::Resume`，先清理保留的 Replay，避免单点 UCI 误用其历史。新增面板命令同样受原有编辑、未保存和关闭模态作用域约束。

没有修改 GPUI Kit 0.8.1 / gpui-pre 0.3.10、Cargo 依赖、Manifest、UCI 协议、评分阈值、开局 CC0 数据或现有 schema。minifb 业务和渲染入口保留。

### 实际接入范围

**整盘复盘**：在 Replay 标签进入。支持开始、暂停、继续、取消，以及失败后重新开始/读取合法缓存；呈现引擎、P0…PN 进度、已完成范围、预算、缓存及引擎错误。默认 500 ms/局面，GPUI 范围按钮限定为 40 / 80 / 160 半回合，最多 161 个局面；旧前端预算控件保持原样。P0 与最终 PN、终局判断、N+1 调度及缓存均由原 Job 处理。

曲线是白方视角的启发式优势，界面明确说明不是胜率。缺失或非 Exact 分数保留曲线缺口，Mate 标记采用不同点尺寸；低深度、Mate、上下界与不完整证据仍按原 Quality / Reason 保留 Unrated。点击曲线或已分析 P 节点调用原 Review Jump，恢复原主线身份后跳转。当前着法展示 Best / Good / Inaccuracy / Mistake / Blunder / Unrated 分类、实战与建议、前后评分、深度、损失及证据原因；逐点可查看最佳 SAN、耗时和终局信息。

**单点 UCI**：Game 顶栏入口，Replay 的 UCI 标签，Study 沿用原入口。可显式选择本地可执行文件、启用/关闭、开始/停止，配置时间/线程/Hash/MultiPV；展示状态、路径、降级警告、错误、深度、白方评分、Mate/Bound、最多三路完整可滚动 SAN PV，选择候选后共用棋盘显示原优势条和箭头。

所有操作使用原持久 Controller，Game Review 拥有引擎时禁止手工搜索和参数调整；RAV 分支禁用单点搜索并显示原限制说明。导航、导入、切换变化、Study 改根或离开后，沿用请求序号、context、revision、FEN/stamp 和 `stop / bestmove / isready` 边界清理过期结果。未下载、安装、自动启动或运行真实外部引擎。

**开局浏览器**：首页和馆藏可进入；初始/上一步/下一步导航、ECO/名称搜索、参考路线选择、真实路径/转置匹配、同局面候选名称、后续着法按原统计排序、关联棋局与 Replay 返回均接入。馆藏 W/D/L 只针对有结果样本计算比例，未完成、非标准 FEN、无样本和参考条目单独标明；参考条目不充作比赛样本。后台构建、进度、取消、缓存命中、过期及错误使用原 worker；前 40 半回合、每盘首次到达、Legal EP 键、快照身份和原子提交机制未改。

1280×720 采用棋盘及紧凑上下文侧栏，沿用 16px 间隔。640×480 时 Game UCI 可切换为整页面板，Replay 和 Opening 用面板切换；新面板、长 PV/名称/路径和顶栏可滚动。长开局行使用虚拟列表、四行摘要及完整提示。实际窗口观感、缩放及焦点仍需用户验收。

`--poc` 保持默认设置、无真实 autosave 和引擎自动启动；馆藏/开局缓存使用进程临时目录。正常模式沿用用户目录和全部已有格式。测试数据仅在忽略的 `target/` 中，未覆盖真实用户数据。

### M4-B 自动化记录

日志位于忽略的 `target/m4b-qa/`。

- 新增三项 NativeAdapter 测试：定时调度 Review、暂停/继续/互斥与手工 PV 的 RAV 隔离；Opening 统计轮询、关联 Replay 返回及关闭取消等待；恢复真实对局时移除旧 Replay 分析目标。另增加一项 GPUI 绑定测试，覆盖在 Review 标签内替换 PGN 后，原业务层重置的面板标志应与保留标签重新一致；隐藏手工分析时清理旧搜索。扩大现有模态测试的命令覆盖，没有复制棋规、PGN 或 UCI 状态机。
- 受影响测试：3 项通过、0 失败、0 忽略。
- 最终完整 GPUI Release 回归：261 项通过，0 失败、0 忽略；GPUI / minifb binary harness 与文档测试均通过。包括新增的换谱标签绑定回归及全部既有 Mock UCI 测试。
- 严格 Clippy：`--locked --offline --all-targets --features gpui -j 2 -- -D warnings` 通过（仅有缓存硬链接回退到复制的环境提示）；`cargo fmt --all --check` 和 `git diff --check` 通过。
- Windows Release：`cargo build --release --locked --offline --features gpui --bin chess_gpui -j 2` 返回 0。构建前未发现运行中的 GPUI 用户进程，标准输出正常生成，未结束任何用户进程。
- 最终 EXE 资源/激活上下文检查通过：一份 RT_MANIFEST #1（语言 1033），Common Controls `6.0.0.0`、公钥标记 `6595b64144ccf1df`，Windows 成功解析 v6 程序集；同时保留图标资源。

第一次适配测试编译曾遭遇沙箱中的 Windows 页面文件/mmap 和全局互斥量错误；在沙箱外使用相同离线命令重试后完成编译。随后修正了一项 Mock PV 夹具的起始局面，三个适配测试通过。未执行 cargo clean，Cargo 始终使用 `-j 2`。没有进行真实 GUI 操作、截图或外部引擎试玩。

### M4-B 交付文件

最终标准输出：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_gpui.exe`。

- 文件大小：36,717,056 字节。
- SHA-256：`1dafad759115ea90e657893ea682f2a81b0ab750fc95f9ed1eed9fb93b8c5931`。
- 本轮无需采用占用文件的独立候选方式。已有 `chess_gpui-m4a.exe` 仍为上阶段文件，不是 M4-B 候选。

```powershell
.\target\release\chess_gpui.exe --poc
```

去掉 `--poc` 使用正常数据目录。编译、自动化和静态 Manifest 检查不代表 M4-B 窗口交互或真实引擎人工验收通过。本节随 M4-B 本地提交保存，完整提交哈希和最终工作树状态在交付回复提供，可用 `git log -1 --format="%H %s"` / `git status --short --branch` 核对。

### M4-B 人工验收

1. 在 Replay UCI 标签选择自己的本地 UCI 引擎并显式启用，验证启用/关闭、参数、MultiPV 1–3、Mate/Bound、长 SAN、候选切换、箭头和优势条。导航、切换 RAV、导入新棋谱、离开/重入后核对旧结果隔离。
2. 在 Game 和 Study 复用上述面板；Study 改根/导航后核对隔离。RAV 分支应不能开始单点分析。
3. Replay 整盘复盘开始、暂停、继续、取消、重启，核对 N+1 个局面与终局、160 半回合范围、已完成区间、缓存恢复、未评分缺口和 Unrated 证据。点击曲线和 P 节点，应跳到原主线，真实 Game/棋钟不改变。
4. 开局搜索、参考路线、转置名称、下一着统计、未完成/无样本/非标准 FEN 提示；构建/取消统计，改变馆藏后确认过期提示。打开关联 Replay 再返回，应保留开局路径、搜索和标签状态。
5. 带未保存注释切换页面、打开其他棋谱及关闭，验证原保存/导出/放弃/取消保护；统计进行中关闭应先完成取消清理。
6. 1280×720、640×480 及 Windows DPI 缩放，核对面板切换、长文字、列表、横向顶栏滚动和中文输入。

本轮完成后停止，等待上述人工验收。Puzzle / Repertoire 等 M4-C 页面尚未迁移。SeaHash 未决许可独立保留；没有重新进行全量来源审计，没有放宽发行门禁、制作 ZIP、Push、合并、创建 Tag、PR 或 Release。


## M4-B Windows 退出修复候选（2026-11-08）

基线 `3d22e8ec4ba5800d59a9b3739f6c5ef974b2d226`，开始时工作树干净。本轮只处理窗口与进程退出生命周期，不进入 M4-C。用户反馈此前窗口消失但进程残留；本轮只读检查时未发现仍在运行的 `chess_gpui`，没有可据以确认原残留进程阻塞点的线程栈。

### 已确认的代码问题与证据边界

旧实现的 `on_window_should_close` 在授权后返回 `true`，同时轮询任务又按 `close_ready` 执行 `remove_window()`。锁定的 gpui-pre-windows 0.3.10 源码中，返回 true 会进入原生默认销毁；随后 `WM_DESTROY` 的 close 回调也会请求 GPUI 移除窗口，平台窗口 Drop 仍会调度销毁。这条路径有重复销毁风险，与 [上游 #66369](https://github.com/zed-industries/zed/issues/66369) 描述一致。旧 Shell 的显式 `cx.quit()` 又与该平台 GPUI 的默认最后窗口退出逻辑重复。

[上游 #66382](https://github.com/zed-industries/zed/issues/66382) 报告相同依赖版本在窗口移除后，主线程可能卡在 Application/AppCell 销毁阶段；其维护者仍要求完整线程栈确认原因。不能仅凭用户看到窗口消失就断言 Rust Chess 命中了该死锁。当前 [GPUI Kit Window Guide](https://gpui-kit.com/docs/window/) 的窗口生命周期建议与本地锁定版本源码一并核对；本轮 API 以本地 0.8.1 / 0.3.10 为准，没有采用文档站后续版本的新 API。

### 修复范围

1. 平台关闭回调只同步编辑缓冲并提出原 `Intent::Close`，始终返回 false；取消、未保存确认和保存失败期间窗口保留。
2. 只有授权后的定时任务可移除窗口。移除前通过 `finish_close` 非阻塞轮询当前及 retired UCI Controller，使用原 close/finished/shutdown 回收，避免把 UCI 等待留到 GPUI Entity 销毁阶段；不改协议期限或创建新控制器。
3. 移除后立即结束轮询任务；授权关闭后禁止界面继续提交新动作。使用原生 `QuitMode::LastWindowClosed` 作为唯一最后窗口退出机制，关闭观察者只记录阶段，不再次调用 `cx.quit()`。
4. 没有增加 `process::exit`、强制应用退出计时器或依赖源码补丁，没有升级框架。真实存档和所有 schema 保持原样。

各任务的检查结果：Review 仍先取消并按原规则保存合法缓存；Opening 原有关闭等待会取消并轮询到线程 join 完成；Library 原有关闭等待取消并接收导入结果。Pleco 的固定深度任务本来是无 JoinHandle 的分离线程，原 generation/receiver 失效机制阻止迟到落子，本轮未重写搜索或添加强制中止；这类线程本身不能解释正常 main 返回后进程仍长期存在。GPUI ticker 本轮改为显式停止；UCI 不再依赖 Analysis Drop 才执行回收。

### 分阶段诊断

可选环境变量 `RUST_CHESS_EXIT_LOG` 指向用户指定日志文件，未设置时不写日志。日志只追加 PID 和固定阶段名称，不记录棋局、路径或配置。父目录须已存在。

```powershell
$env:RUST_CHESS_EXIT_LOG = Join-Path $PWD 'target/m4b-exit-qa/manual-exit.log'
.\target\release\chess_gpui.exe --poc
```

关注同一个 PID 的阶段：

| 最后阶段 | 含义与下一步 |
| --- | --- |
| close_requested | 仍可能在确认、保存失败或等待导入/开局取消；窗口此时应保留 |
| close_authorized | 已授权，但尚未完成受管理的引擎清理 |
| managed_cleanup_complete | 已发出唯一窗口移除请求，继续看 GPUI 是否完成移除 |
| last_window_closed | GPUI 窗口表为空；接着应由原生 LastWindowClosed 模式退出消息循环 |
| platform_loop_stopped | Windows 消息循环已结束，进入 GPUI shutdown；若没有后续返回标志，需要进一步采集线程栈区分销毁阻塞，不能归因于窗口未关闭 |
| application_run_returned | Application::run 和其拥有对象的销毁已返回；main 随即正常返回 |

另有 `studio_dropped` 标志帮助检查 Entity 释放，顺序可能与其他销毁标志交错。阶段缺失必须先排除日志路径不可写；只有日志不能证明具体死锁。如果仍卡在 GPUI shutdown/销毁区间，应采集完整线程栈后再判断 #66382；当前没有证据授权或实现强制退出兜底。

### 本轮验证及文件

- 15 项 NativeAdapter 相关测试通过（0 失败、0 忽略），其中新增一项真实本地 Mock UCI 退出状态回归：关闭取消/保存失败保留状态与引擎；明确放弃后发送 quit 并回收；再次清理保持幂等。
- 原有 GPUI 模态拦截测试 1 项、UCI 握手/搜索期间回收测试 1 项通过。
- 格式、严格 Clippy（all-targets / gpui / -D warnings）、差异检查通过。
- 一次 GPUI Release 增量构建返回 0，未发现用户进程占用，无需独立候选文件。最终 EXE 的单份 Common Controls v6 Manifest、图标及 Windows 激活上下文检查通过。
- 日志位于忽略的 `target/m4b-exit-qa/`。Cargo 使用 `-j 2`、保留缓存；未重跑全量回归或许可证审计，未自动启动/关闭窗口、截图或运行真实外部引擎。

EXE：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_gpui.exe`；大小 36,727,808 字节；SHA-256：`3a75f9bdcc04f31d8d6a52b301fc8c1eee5a705ac465e19d638d6ca89dabeac1`。此节随独立本地修复提交保存，最终回复提供完整提交哈希。

人工复测：先用上述隔离模式启动一次，手动点 ×，确认该 PID 从任务管理器退出且记录 `application_run_returned`。再在正常模式验证有未保存内容时取消关闭能继续操作，随后保存/放弃可正常退出；有本地引擎时可在搜索期间验证同一流程。真实进程退出尚待人工验证，不能把本轮 CLI 通过当作残留问题已被实际复现并证实消失。未 Push、合并、发布或进入 M4-C。

## M4-C 候选（2026-11-08）

本轮实际起点为退出修复提交 `062987cc7b53b018b09d58c91485714add4d694f`，分支 `feat/v0.3.0-gpui`，开始时工作树干净。用户已经人工认可 M4-A、M4-B，并确认进程退出修复有效；没有重置到旧 M4-B 提交。M3 的布局已获认可，其全部交互边界仍不能视为已经人工通过。本轮交付 M4-C，停止等待人工验收，不启动 M5。

### 模块及实际迁移范围

新增 `src/gpui/puzzle.rs`、`repertoire.rs` 和 `training.rs`：分别呈现战术训练、个人开局库以及共用训练工作区/模态框。棋盘继续使用 `board.rs`，业务状态由原 App、Puzzles、RepState 和 Session 持有。Kit Input / Textarea 保留 Unicode 输入、选择、粘贴和焦点能力。宽窗口沿用棋盘、264px 侧栏和 16px 间距；窄窗口通过顶栏按钮切换棋盘/训练面板，管理页和长文本可滚动，库及路线使用虚拟列表。Shell 只增加导航、模态作用域和缓冲同步。

**离线战术**：首页入口；原内置 512 题、12 类主题及全部主题、5 档难度、原三种选择模式；提示、查看答案、重试、跳过/下一题、答案只读前后导航和主题开关；状态、计时、错误、辅助与累计记录；CSV 用户题包导入、进度、取消和错误报告。初始 FEN、预置第一着、对手应答、四种升变、易位和 EP 全部交给原 `puzzle_session` / shakmaty。没有改动官方数据或来源哈希。答案不会自动暴露在作答面板中，原详情操作仍可显式查看完整信息。

**个人开局库**：白/黑库新建、选择、重命名、库注释、删除确认、备份导出和导入；导入可明确选择独立库或按原规则合并。编辑页接入棋盘点击/拖动/升变、路线选择、首步/前步/后步、共享前缀、分支、路线名称/注释、保存、删除和 ECO。Opening Explorer 和 PGN Library 增加原有“加入路线”操作，按目标库颜色、来源及前缀规则添加，保留返回来源。

训练沿用到期/新卡/自由/错题模式、多答案、预设对手应答、分阶段提示、整线展示、重试、下一项和有限补练。训练状态、近期正确率、待保存进度和统计直接使用原投影；Leitner 1–5 级、UTC 日、1/3/7/14/30 天及同会话/同日防刷规则未改。内容仍最多 24 个库、总计 1000 条路线、每条 80 半回合、8 MiB，按当前业务源码执行。内容与进度保持分离、schema_version=1，坏文件保留和原子写入规则不变。

**完整设置**：保留双人/Pleco 及五档难度、10 套主题、6 种棋盘、5 套棋子、11 语言，补齐原分辨率、刷新率、执黑翻转及全部 24 个 PreferenceItem（含棋盘/棋子选择和 22 个 BoardPreferences）。显示、行为、棋钟分组可滚动，选项使用原索引和 UiAction，不改变默认值。窗口初始大小/分辨率调整、轮询刷新率、符号记谱、坐标、沉浸/Zen 面板、目标标记、拖动放大、高亮、动画、棋钟位置/十分之一秒、加时权限等连接原设置与业务行为。NativeAdapter 在定时更新中调用原 tick_clock，训练和复盘期间不消耗真实对局棋钟。

新增 `src/preference_ui.rs`，从旧 render 提取设置标签、选项、选中值、记谱及棋钟格式，两个前端共享；没有建立另一套设置模型。新增 `src/i18n/desktop.rs`，按现有 Language 体系补齐其余八种语言的设置及保存确认翻译，保留简/繁/英和原训练词条。缺少新词条时使用可见英文兜底，不产生空标签。主题/棋子素材名称、规范主题 ID 和用户内容保留原名称。

对照旧 Action 清单还补上已有 Pleco 提示入口，以及 `src/gpui/records.rs` 的紧凑对局 PGN/FEN 菜单（打开/导出、复制/输入 FEN）。这些操作均调用原处理器，未新增解析或存档实现。

基线有一项需如实保留：`confirm_resign_draw` 是原有可读写设置，但当前业务源码没有投降/提和的 UiAction 或实际操作。设置已迁移，不以假按钮冒充功能，也没有在 GUI 迁移中新增此类业务。

### 数据、取消与关闭保护

- 正常模式仍使用原 `settings.cfg` 键名、路径和读写规则；该文件在 EXE 目录，`RUST_CHESS_DATA_DIR` 不隔离它。没有迁移或覆盖真实用户配置。
- `--poc` 使用默认设置，设置更改仅内存生效；训练数据通过已有临时 library 根目录派生，不读取真实进度/开局库，也不自动启用外部引擎。正常模式保留全部既有目录和 schema。
- Puzzle worker 捕获启动根目录；完成后先检查取消标记及根目录身份，再发布 bank/session。离开或取消不提交迟到结果。原导入器仍负责合法性及原子文件提交；取消前已成功完成的文件提交不伪称回滚。
- Repertoire 保存/放弃/保留、待保存训练进度、输入和导入确认继续使用原状态机。原全局保护完成后恢复对应原生导航意图，避免设置导航误变成退出或绕过 POC 配置隔离。保存失败继续保留草稿与窗口。
- 退出继续采用已修复的唯一 remove_window 路径、LastWindowClosed 和原 UCI 回收；授权后用原训练 shutdown 的非阻塞轮询取消并 join 已完成 worker，清理完成才移除窗口。没有 process::exit、强制退出定时器、第二套引擎管理器或新后台任务系统。

GPUI Kit 0.8.1、gpui-pre 0.3.10、Cargo 依赖及锁文件、Windows Manifest/DPI 资源、全部数据源和存储 schema 未改。旧 minifb 入口继续保留并参与全目标检查。

### 实际验证

日志位于忽略的 `target/m4c-qa/`。所有 Cargo 命令使用 `-j 2`、固定锁文件、离线和原缓存；没有 cargo clean。

| 检查 | 实际结果 |
| --- | --- |
| M4-C 新增适配回归 | 4 项通过：Puzzle 共用 Session/进度与对局隔离、取消/换根迟到结果、Repertoire 原生导航保护与原格式持久化、24 设置项/11 语言且 POC 不写配置 |
| 定向回归 | Puzzle 17 项、Repertoire 27 项、Settings 3 项、原生退出 1 项、训练模态/升变作用域 1 项，均通过 |
| 完整 GPUI Release Rust 回归 | `cargo test --release --locked --offline --features gpui -j 2 -- --test-threads=2`：267 项通过，0 失败、0 忽略；双 binary harness 和文档测试通过 |
| 严格 Clippy | `cargo clippy --locked --offline --all-targets --features gpui -j 2 -- -D warnings` 通过；只有增量缓存硬链接回退复制的环境提示 |
| 格式与差异 | `cargo fmt --all --check`、`git diff --check` 通过 |
| Windows Release | `cargo build --release --locked --offline --features gpui --bin chess_gpui -j 2` 返回 0；未发现标准 EXE 被用户进程占用，没有结束任何进程 |
| 最终资源检查 | 唯一 RT_MANIFEST #1 / 语言 1033，Common Controls 6.0.0.0 / 6595b64144ccf1df，图标保留，Windows 激活上下文解析成功 |

新增共 5 项必要回归，没有删除、忽略旧测试或复制训练/棋规算法。完整回归包括已有的坏文件、保存失败、UTC 防刷、特殊着法、Mock UCI、跨页面状态隔离和退出保护。编译期间曾遇到沙箱内 Windows mmap/页面文件问题，使用相同离线命令在沙箱外完成；未改框架源码。未运行真实 GUI、截图或真实外部引擎，CLI 结果不能替代窗口、IME 或进程退出人工验收。

### M4-C 交付文件

标准输出：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_gpui.exe`。

- 大小：36,961,792 字节。
- SHA-256：`9229dc98cfe061da1a97bb57650ffaa356b99e8b62847d33c28417c19dfab5d3`。
- 无需独立候选文件；历史 `chess_gpui-m4a.exe` 仍是旧产物。
- 本节随本地 M4-C 提交保存，完整 Commit 与工作树状态在交付回复列出，可用 `git log -1 --format="%H %s"` / `git status --short --branch` 核对。

```powershell
.\target\release\chess_gpui.exe --poc
```

去掉 `--poc` 为正常模式；验证正常配置持久化时请留意 EXE 目录的 settings.cfg。

### v0.2.9 → GPUI 覆盖及验收状态

| 原功能 | GPUI 接入 | 人工证据 |
| --- | --- | --- |
| 基本对局、Pleco、棋钟、合法着法/升变、悔棋/预走棋、存档 | M2，共享 App；本轮补齐已有提示和 PGN/FEN 操作入口 | 既有页面已试玩；本轮设置对行为的影响待复测 |
| Position Editor / Study、FEN/PGN、独立 UCI、工作区保存 | M3 原成果保留 | 布局认可；完整交互边界尚未全部人工验收 |
| Advanced Replay / RAV / 注释/NAG / PGN Library | M4-A 原成果保留 | 用户已认可 |
| Game Review / 完整 UCI / Opening Explorer | M4-B 原成果保留 | 用户已认可 |
| Puzzle、CSV 用户题包、训练进度 | M4-C 接入原完整动作与状态 | 本轮待人工验收 |
| Repertoire 管理/编辑/来源路线/备份合并/Leitner 训练 | M4-C 接入原完整动作与状态 | 本轮待人工验收 |
| 全部现有设置、主题/棋盘/棋子/语言、显示与行为选项 | M4-C，共享原选项和格式 | 本轮待人工验收；投降/提和确认仅为基线已有保留设置 |
| Manifest/DPI、未保存保护、最后窗口正常退出 | 现有修复保留，扩展训练清理 | 退出修复此前已获用户确认；本轮仍需跨训练复测 |

没有另列“已迁移”占位按钮或声称所有界面已通过人工验收。旧 minifb 双前端继续可构建。

### 人工验收清单及 M5 待办

1. Puzzle：切换主题/难度/模式，验证初始应答、点选/拖动/四种升变、错着反馈、提示、查看/重试/跳过、只读答案导航和进度；导入自己的 CSV，验证成功、错误和取消，离开/重入无旧结果覆盖。
2. Repertoire：白黑库、中文名称与长注释、共享前缀/多答案/分支、保存/删除/取消；从 Opening/Library 添加前缀；备份独立导入和合并；训练各模式、提示/整线/重试及近期记录，正常模式重启后核对进度。
3. 设置：逐组选项、全部主题/棋盘/棋子和 11 语言，核对选中状态、文本、动画/拖动、棋钟/加时、预走棋/悔棋/升变/走棋确认及分辨率/刷新率；正常模式重启验证 settings.cfg 兼容，POC 不改真实配置。
4. 1280×720、640×480 和 Windows DPI：棋盘/侧栏切换、虚拟列表、长语言按钮、滚动、选择/粘贴、中文 IME、Tab/Esc；保证核心动作可达。
5. 跨页核对真实 Game/棋钟、Study、Replay 不被训练污染；有未保存路线/输入/进度时点 × 或离开，检查保存、放弃、取消和写入失败。导入期间关闭完成协作清理，最后窗口关闭后确认进程退出；可复用上节可选退出日志。

M5 仅记录后续建议：先完成本轮及 M3 未覆盖边界的人工验收，再评估 DPI、长文本、可访问性及性能；SeaHash 许可未决项继续作为独立发行门禁；版本号、打包、CI/正式发行须另行授权。所有关键功能完成验收后才能讨论旧前端的删除方案。本轮未执行 M5、全量许可证审计、ZIP、Push、合并、Tag、PR 或 Release。
