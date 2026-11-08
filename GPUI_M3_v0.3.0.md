# GPUI M3 — Position Editor & Study Workspace

> 历史阶段记录：M5 已收敛为单一 GPUI 入口；本文件中的双前端/旧 EXE 构建命令仅描述当时状态。当前启动与 RC 状态见 [README_ZH](README_ZH.md) 和 [M5 记录](docs/GPUI_M5_v0.3.0.md)。

日期：2026-10-30  
分支：`feat/v0.3.0-gpui`  
基线：`29983b4415793b9b6fa8c469b2907`

## 交付范围

- GPUI Edit/Analyze 页面复用既有 `App::workspace`、`Draft`、`Study` 与单一 UCI Controller；没有创建第二套局面、研究或引擎状态。
- Edit 接入十二种棋子、橡皮擦、移动工具、自由放置与拖动、清空/初始布局、翻转、撤销/重做、走棋方、四项易位权、吃过路兵及两个回合计数。
- 六字段 FEN 使用 GPUI Kit 单行输入组件，支持键盘输入、系统粘贴、选择及取消；语法/棋规校验仍调用原有 Draft 实现。非法 Draft 由 `ViewState::board_override` 原样绘制，不被转换成或修正为合法局面。
- Analyze 复用现有 Study：SAN 主线、首着/前着/后着/末着、游标处继续并截断旧后续、合法走棋、四种升变、易位及吃过路兵。可从 Game 或 Replay 当前局面进入，不写入对局、Replay、棋钟或训练状态。
- 提供 FEN 复制、PGN 导出和 `position-workspace-v1.json` 显式保存。离开/关闭时保留共享未保存保护；保存失败时继续保留草稿。Replay 有未保存注释时，先显示原有导出/放弃/取消选择。
- UCI 接入选择引擎、显式启停、分析/停止、MultiPV 1–3、时间/线程/Hash 设置、SAN PV、白方视角评分条及当前候选着法箭头；全部分析及取消仍走原 UCI Controller 和位置代次隔离。
- M2 首页、棋盘布局与主题未作重排。仅新增 Position Editor 首页入口、Game/Replay 的“研究当前局面”入口；旧 minifb 前端及既有 GPUI/Windows 依赖未改。

## 验证

- `cargo fmt -- --check`：通过。
- `cargo clippy --features gpui --all-targets --locked --offline -j 2 -- -D warnings`：通过。
- 针对性 GPUI 命令门禁、关闭未保存工作区、非法 Draft 视图测试：3/3 通过。
- `cargo test --features gpui --locked --offline -j 2 -- --test-threads=2`：254 passed，0 failed，0 ignored。
- `cargo build --release --features gpui --bin chess_gpui --locked --offline -j 2`：通过。
- 候选程序：`target/release/chess_gpui.exe`，36,213,248 bytes，SHA-256 `949877446805C54338ECF147D0D727DFD9E7AD039AD6F5C20771CD0720CCC84E`。
- 本轮没有启动 GUI、调用 Computer Use、下载或运行外部 UCI 引擎；上述测试为自动化/Mock 证据，不等同于本版人工验收或真实引擎性能验证。
- 未重复许可证来源审计，也未运行本地发行 VerifyOnly/打包；既有发布门禁保持原样，SeaHash 事项仍按 M2 记录单独处理。

## 简体中文人工验收清单

1. 从首页进入局面编辑器，分别放置十二种棋子；试用擦除、同格放置、拖动替换、清空、初始布局、翻转、撤销与重做。
2. 移除白王、放置重王等制造非法 Draft；确认画面忠实显示，不自动补王或改棋子；验证失败后仍可继续编辑。
3. 编辑六字段 FEN，分别尝试语法错误、语法正确但棋规非法、合法局面；通过系统输入法、选择及粘贴测试输入框。
4. 修改走棋方、K/Q/k/q、吃过路兵、半回合与完整回合字段，并确认 FEN 文本对应变化。
5. 从合法局面进入 Analyze，验证 SAN 主线以及首着/前着/后着/末着导航；在中间位置走新着并确认旧后续被替换。
6. 验证易位、吃过路兵、兵升变为后/车/象/马；检查复制 FEN 与导出 PGN。
7. 从 Game 和 Replay 当前局面建立独立研究，确认源棋局、棋钟、PGN、复盘游标与训练数据不变。
8. 切换 Edit/Analyze，保存并重启恢复工作区；尝试离开和关闭窗口，验证保存、放弃、继续编辑及写入失败时的保护。
9. 若本机已有用户自行选择的 UCI 引擎，可选择是否验证启停、分析取消、MultiPV 及过期结果隔离；不要把该步骤当作 Mock 测试或 Stockfish 兼容性结论。
10. 在 1280×720 和 640×480 检查控件可见与可操作；检查首页、对局棋盘布局及 11 种语言没有明显回归。

## 尚未迁移

GPUI 当前仍未迁移 Advanced Replay 的完整分支/注释编辑界面、PGN Library、Game Review、Opening Explorer、Offline Chess Puzzles、Opening Repertoire 及完整设置页；这些模块继续使用已有共享业务状态和旧前端实现，本次没有扩展它们。

