# 第三方声明

本项目在 GPL-3.0-or-later 协议下发布，同时使用以下第三方组件。各组件仍保留
其自身的版权与许可证。

| 组件 | 版本 | 许可证 | 来源 |
| --- | --- | --- | --- |
| shakmaty | 0.27 | GPL-3.0+ | https://github.com/niklasf/shakmaty |
| pleco | 0.5 | MIT | https://github.com/pleco-rs/Pleco |
| chasolver | 3.0.0 | MIT | https://github.com/miguel-ambrona/chasolver |
| chess | 3.2.0 | MIT | https://github.com/jordanbray/chess |
| minifb | 0.27 | MIT OR Apache-2.0 | https://github.com/emoon/minifb |
| png | 0.17 | MIT OR Apache-2.0 | https://github.com/image-rs/image-png |
| ab_glyph | 0.2 | Apache-2.0 | https://github.com/alexheretic/ab-glyph |
| winapi | 0.3 | MIT/Apache-2.0 | https://github.com/retep998/winapi-rs |

## 素材

棋子素材来自开源项目：

- CBurnett 棋子：Colin M.L. Burnett，GPLv2+，来源为
  [lichess-org/lila](https://github.com/lichess-org/lila)
- Merida 棋子：Armando Hernandez Marroquin，GPLv2+
- Chessnut 棋子：Alexis Luengas，Apache-2.0
- RhosGFX 棋子：RhosGFX，CC0-1.0
- Fantasy 棋子：Maurizio Monge，MIT
- 完整版权表见 [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md)

## 特别说明

- `pleco` 本身采用 MIT 协议，其算法来自 Stockfish，感谢 Stockfish 作者。
- v0.1.1 的建议高亮交互参考了 Lichess Chessground 的开源棋盘设计思路；本项目未复制或链接其代码。
- v0.1.2 的新增界面主题参考 Microsoft Visual Studio Code 官方内置主题；VS Code 源码采用 MIT 许可证。
- 六套棋盘皮肤为本项目自行定义的纯色调色板，未复制 Lichess 的 AGPL 棋盘纹理。
- 运行时使用 Windows 系统字体渲染拉丁、西里尔及中日韩文字，字体不随项目分发。

## v0.3.0 GPUI 开发候选依赖

- 可选 `gpui` 前端采用 `gpui-kit =0.8.1`，其 GPUI 核心及平台初始化来自同批 `gpui-pre =0.3.10` / `gpui-pre-platform =0.3.10`。Kit 是 Longbridge 的第三方组件库，底层 GPUI 来自 Zed；没有同时链接另一版本的 GPUI 核心，也没有启用 GPUI Fast、WebView 或 JavaScript Shell。
- GPUI、Kit、Base 与 Component 的代码采用 Apache-2.0。Kit 默认图标包另含 Lucide 的 ISC 声明及其 Feather 衍生图标的 MIT 声明，不能仅以图标包 Cargo 元数据中的 Apache-2.0 替代这些素材许可。收集器保留原始 `LICENSE-LUCIDE`。
- 新旧前端的 Windows 运行及构建依赖由 `cargo metadata --locked --offline --all-features --filter-platform x86_64-pc-windows-msvc` 的可达图共同收集，共 497 个第三方包，实际版本及原始许可字节见 [依赖索引](LICENSES/dependencies/INDEX.md)。缺少上游原文时仍须核实来源，不自动忽略或仅复制其他项目的 MIT 版权声明。
- **SeaHash 4.1.0 许可原件仍待人工审查，VerifyOnly 保持阻断。** 精确发布包与对应官方源码均只有 MIT 声明，未取得独立版权/许可原件。标准 MIT 模板仅供参考，不作为验收通过依据。证据及其他补充原件说明见 [GPUI 许可核实记录](LICENSES/upstream/GPUI_LICENSE_REVIEW.md)。当前为本地开发候选，不创建发行包。
- GPUI 客户端继续复用既有棋子 PNG、品牌 Logo 与 Windows 系统字体；没有引入或分发 Kit 演示项目的字体。


v0.1.4 使用 CHA-Solver 判定超时后是否存在合作将死序列；它只参与规则结算，AI 对弈仍由 Pleco 提供。新增组件版权及 MIT 许可全文见 [CHA-Solver](LICENSES/chasolver-MIT.txt) 与 [chess](LICENSES/chess-MIT.txt)。


## v0.2.0 棋谱与存档依赖

- `pgn-reader 0.26.0`：GPL-3.0-or-later；直接依赖既有 `shakmaty 0.27`，未引入第二套 shakmaty。
- `serde` / `serde_json`：MIT OR Apache-2.0；`sha2`：MIT OR Apache-2.0。实际锁定版本、作者许可全文及传递依赖见 [依赖索引](LICENSES/dependencies/INDEX.md) 和 `LICENSES/dependencies/manifest.json`。
- 索引包含锁定的 Windows 构建/运行依赖；保留所有可用 LICENSE、NOTICE、COPYRIGHT 文件，Unicode 的 AND 许可条件亦随包保留。构建工具只在打包时使用，运行程序不依赖 Python。
- 上游缺失文件的处理在索引逐项标记：failure_derive 使用同版本 failure 工作区许可；mucow 原发布包只带 MIT OR Apache-2.0 声明，本包选择 Apache-2.0 并附标准许可全文和原始声明，不冒称为上游独立文件。
- **Pleco 0.5.0 已核实**：锁定发布包的源码提交为 `7122ae552507abd3853c5ad6ed37cc36637a0831`，该提交的 `pleco/LICENSE` 与 2017 年历史原件逐字节相同，版权为 `Copyright (c) 2017 Stephen Fleischman`。原件见 [MIT 全文](LICENSES/dependencies/pleco-0.5.0/LICENSE-MIT)，来源 URL、提交、Git blob、SHA-256 及适用性见 [核实记录](LICENSES/dependencies/pleco-0.5.0/pleco-0.5.0-provenance.json)。2022 年更新只改版权行，未用于替换此版本原件。当前上游仓库根目录 GPL 与此历史库版本的 MIT 分开核实，RUST CHESS 的 GPL-3.0-or-later 不变。

## v0.2.1 外部分析

UCI 通信使用 Rust 标准库，不新增 Rust 依赖。发行包不包含 Stockfish 或其他外部引擎、NNUE 文件、模拟测试引擎及用户引擎配置；用户自行取得外部引擎并遵循其许可。RUST CHESS 保持 GPL-3.0-or-later。第三方文件按原始字节保留，Git 禁止 LICENSES 全树的行尾转换，严格 SHA-256 校验继续生效。

## Lichess chess-openings reference data

- Source: https://github.com/lichess-org/chess-openings
- Fixed commit: `a6189a30dc273ccb21fc2536a9a2fefd5592a67a`
- Attribution: Lichess Contributors.
- License: **CC0-1.0**; original text in `LICENSES/chess-openings-CC0-1.0.txt`.
- Original `a.tsv` through `e.tsv` provide ECO codes, English names and reference SAN routes. They are embedded in the executable for offline use. They provide classifications, **not engine evaluations or global match statistics**. Original bytes/URLs/SHA-256 are recorded in `LICENSES/chess-openings-provenance.json`; source copies remain in `data/chess-openings/` in the repository.
- Runtime match counts and W/D/L come exclusively from the user's local PGN Library, not from this reference dataset. RUST CHESS's application code remains GPL-3.0-or-later.


## v0.2.7 Lichess 离线战术题数据（CC0-1.0）

- 来源：[Lichess 官方数据库](https://database.lichess.org/#puzzles) 及其 [Lichess 官方 Hugging Face 镜像](https://huggingface.co/datasets/Lichess/chess-puzzles)。
- Lichess Contributors，CC0-1.0。镜像固定提交 `461725966ea46898ec6481372a6326de3281bfbd`，实际选入 512 道真题；保留原始 PuzzleId、来源行、选择规则及 SHA-256。
- 原始固定版本数据卡见 `data/chess-puzzles/UPSTREAM_README.md`。正式 CC0 1.0 全文原样见 [LICENSES/chess-puzzles-CC0-1.0.txt](LICENSES/chess-puzzles-CC0-1.0.txt)，出处/哈希见 [provenance](LICENSES/chess-puzzles-provenance.json)。正文复用 Lichess 已分发的标准 CC0 原件，题库 CC0 声明独立核实于固定数据卡。
- Viewer 无 revision 响应头，因此以提取前后仓库 HEAD、每批实际响应哈希、最终不可变题库字节及源行记录核对，不声称单一 revision 查询参数具有额外快照保证。
- 数据内嵌 EXE；运行时离线。题目 Rating 不属于玩家等级分，参考答案不是本程序重新计算的引擎建议。不含 Stockfish 或其他外部引擎，不暗示 Lichess 官方背书本项目；应用自身仍为 GPL-3.0-or-later。
