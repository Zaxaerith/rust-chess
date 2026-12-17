# RUST CHESS

<p align="center"><img src="docs/media/banner.svg" alt="RUST CHESS" width="100%"></p>

<p align="center"><img src="assets/app-icon.png" alt="Rust Chess application icon" width="48"> <strong>Rust 原生桌面国际象棋客户端，支持对局、研究与分析。</strong></p>

<p align="center">
  <a href="https://github.com/Zaxaerith/rust-chess/releases/latest"><img alt="Published release" src="https://img.shields.io/github/v/release/Zaxaerith/rust-chess?style=flat-square"></a>
  <a href="https://github.com/Zaxaerith/rust-chess/actions/workflows/build.yml"><img alt="CI" src="https://github.com/Zaxaerith/rust-chess/actions/workflows/build.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="Code license: GPL-3.0-or-later" src="https://img.shields.io/badge/code%20license-GPL--3.0--or--later-506779?style=flat-square"></a>
  <img alt="Rust" src="https://img.shields.io/badge/language-Rust-b7410e?style=flat-square&amp;logo=rust">
  <img alt="Target platform" src="https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4?style=flat-square">
  <img alt="GPUI" src="https://img.shields.io/badge/frontend-GPUI-60766b?style=flat-square">
</p>
<p align="center"><a href="https://github.com/Zaxaerith/rust-chess/releases/latest"><strong>下载已发布版本</strong></a> · <a href="https://github.com/Zaxaerith/rust-chess/releases">发行记录</a> · <a href="https://github.com/Zaxaerith/rust-chess/issues">反馈问题</a></p>
<p align="center">GPUI · PGN/FEN · UCI 分析 · 局面编辑 · 习题训练</p>

GitHub 已发布 v0.3.0；下文保留源码内的历史 RC 交付说明，下载包以 Releases 为准。

---

[English](README.md)

Rust Chess 是 Rust 原生桌面国际象棋客户端。**v0.3.0 当前为未发布 RC**，GPUI 已成为唯一正式前端。M0–M4 界面迁移已结束，M4-A/B/C 已获用户人工验收，收敛后的正式 EXE 仍需本轮 RC 验收。[M5 交付记录](docs/GPUI_M5_v0.3.0.md)。

## 编译与运行

目标为 Windows 11 x64、Rust stable MSVC 和 Windows SDK。固定 GPUI Kit **0.8.1** / **gpui-pre 0.3.10**，不再使用双前端 feature。可在带 SDK rc.exe/fxc.exe 的 Visual Studio Developer PowerShell 中编译；通过 RC 选择 SDK 资源编译器，也保留原 windres/WINDRES 路径。

```powershell
$env:RC = (Get-Command rc.exe -ErrorAction Stop).Source
cargo build --release --locked --bin chess_rust -j 2
# 用户手动启动，使用既有设置和存档
.\target\release\chess_rust.exe
# 可选隔离模式：默认设置、临时模块数据
.\target\release\chess_rust.exe --poc
```

默认 `cargo run --locked -j 2` 同样启动 GPUI，无需 `--features gpui`，不再存在 chess_gpui 构建目标。本地产物继续叫 **chess_rust.exe**，经授权的云端发行包内仍叫 **rust-chess.exe**。根目录及 target 中的历史 EXE 不代表当前构建。棋子 PNG、品牌图形、开局数据和题库内嵌；不捆绑任何外部引擎。

## 工作区与功能

- **对局**：双人/Pleco 执白或执黑、五档难度、合法点击与拖动、四种升变、易位、吃过路兵、动画、悔棋、预走棋、走棋确认、提示、棋钟和终局。工具栏提供 PGN/FEN、Replay 与 UCI。
- **局面编辑/研究**：十二棋子工具、擦除、自由 Setup 草稿、翻转、128 快照撤销与重做、六字段 FEN 与明确验证。严格合法后进入独立研究主线，最多 4096 半回合；导航及另走一着只替换研究后续。工作区显式保存、恢复进入 Edit，FEN/PGN 导出与未保存保护沿用原语义。
- **高级复盘/馆藏**：稳定节点 ID 的嵌套 RAV 树、注释/NAG、Unicode 编辑、首尾导航、0.5×–4× 播放、完整 PGN 往返；馆藏搜索/筛选/排序/收藏、多盘导入/取消、保存注释和移除确认。复盘不修改真实对局。
- **UCI/整盘复盘**：用户明确选择本地引擎并启用；时间/Threads/Hash、MultiPV 1–3、SAN PV、白方评分/Mate/Bound、箭头和优势条。共享唯一持久 Controller，整盘和单点互斥。Review 分析原主线 P0…PN，支持进度、暂停/继续/取消、缓存证据、质量分类和曲线跳转；默认 500ms/局面，GPUI 最多 160 半回合。优势不是胜率，证据不足保留 Unrated；非主线 RAV 仍禁用单点分析。
- **Opening Explorer**：固定的 Lichess CC0 ECO 原数据，实际路径/规范局面/转置识别、搜索、后续着法、关联馆藏；后台统计构建/取消和缓存。W/D/L 仅使用本地有结果棋局，参考条目不冒充样本，保留每盘前 40 半回合和每局面首次到达计数。
- **离线战术**：512 道固定 Lichess CC0 题、12 主题和难度/模式筛选，原预置第一着及应答、提示/查看/重试/跳过、只读答案导航、CSV 用户题包、取消和进度保存。
- **个人开局库**：白黑库、共享前缀/分支/多答案、棋盘路线编辑与 ECO、Opening/Library 来源路线、JSON 备份/导入/合并和保存保护。沿用到期/新卡/自由/错题训练、提示/整线/重试、近期正确率、UTC Leitner 1–5 级与 1/3/7/14/30 天间隔。最多 24 库、总计 1000 路线、每线 80 半回合。
- **完整设置**：10 主题、6 棋盘、5 棋子、11 语言，全部原有对局、显示、棋盘、行为及棋钟选项。原生输入支持 Unicode、选择、剪贴板和 IME。1280×720 棋盘优先；窄窗口可切换上下文面板、滚动操作。

原有“投降/和棋确认”仅是可持久化设置，基线业务没有投降/提和命令；GUI 迁移没有新造该玩法。

## 既有配置与数据

不自动迁移、清理或改变 schema。`settings.cfg` 保持 **EXE 同目录**，键名和默认值不变。在原目录替换 EXE 可继续使用该配置；将本地 EXE 重命名为发行名不会改变配置文件名，移动目录则读取新目录中的 settings.cfg。

其余数据沿用 `%LOCALAPPDATA%\RUST CHESS`，尊重 `RUST_CHESS_DATA_DIR`：

| 数据 | 原格式 |
| --- | --- |
| 当前对局 | autosave-v1.json，SHA-256 包装及棋钟历史 |
| 编辑/研究 | position-workspace-v1.json，显式保存、Edit 恢复 |
| 馆藏 | library-v1 索引和托管 PGN |
| 战术 | puzzles-v1/user.json、puzzle-progress-v1.json |
| 开局库 | repertoires-v1.json、repertoire-progress-v1.json，内容/进度分离 |
| 分析/复盘/开局统计 | analysis.cfg、review-cache-v1、opening-stats-v1 |

环境变量 **不隔离 settings.cfg**。保存失败保留待写内容；损坏/未知格式文件原样保留。离开/关闭使用保存、放弃、取消确认；研究、复盘、训练不修改真实 Game，离开 Game 暂停棋钟。外部引擎每会话需明确启用。PGN/FEN、容量限制与持久化身份继续由原共享模块处理。

## 验证与发行

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -j 2 -- -D warnings
cargo test --release --locked -j 2 -- --test-threads=2
cargo build --release --locked --bin chess_rust -j 2
.\package.ps1 -SkipBuild -VerifyOnly
```

本地不生成正式 ZIP 或发行解压目录。VerifyOnly 核实固定数据、依赖许可证证据、完整输入清单及最终 EXE 的 Common Controls v6 Manifest、PerMonitorV2 DPI 和图标。未知/未决证据阻断打包，没有 QA 许可豁免。

经用户 RC 验收和后续明确授权，才由 Luna 负责 GitHub Actions 云端发行。工作流构建 target/release/chess_rust.exe，打包为 rust-chess.exe，随附声明和校验清单并验证 ZIP。本轮不授权 Push、Tag 或触发工作流。详见 [RELEASE.md](RELEASE.md)。

正式程序只有 GPUI。历史像素绘制/Win32 关闭适配检查保留在 `src/test_support`，仅测试编译，不能启动第二前端。ab_glyph 和原直接 PNG 解码依赖归入 dev-dependencies，minifb 已从 Cargo.lock 移除。Rust/Mock/静态证据与人工 GUI 结果分别记录。

## 架构与许可

main.rs 启动 GPUI；app.rs、native_adapter.rs、ui_model.rs 保留共享状态与事件。src/gpui 按 Shell、棋盘、工作区和组件拆分。棋规仍由 shakmaty、对局 AI 由 Pleco 提供，PGN/FEN、UCI、存档和训练算法保持原实现。

应用采用 **GPL-3.0-or-later**，见 [LICENSE](LICENSE)。[第三方声明](THIRD_PARTY_NOTICES.md)、[素材归属](assets/ATTRIBUTION.md)、[依赖许可清单](LICENSES/dependencies/INDEX.md)。SeaHash 同版本 Debian 版权/完整 MIT 证据与上游文件、标准 MIT 参考条款分开标明，见[核实记录](LICENSES/upstream/GPUI_LICENSE_REVIEW.md)。

[M0–M2](GPUI_M0_M2_v0.3.0.md)、[M3](GPUI_M3_v0.3.0.md)、[M4](GPUI_M4_v0.3.0.md) 为历史交付记录，其中双前端及旧 EXE 启动说明已由本 README 替代。
