# GPUI M5 / v0.3.0 RC 本地交付

日期：2026-11-08（Asia/Hong_Kong）。状态：**本地门禁通过，RC 等待用户人工验收**。不标记为正式发布完成，不包含云端执行或 ZIP 验证结果。

## 基线与授权边界

- 分支 `feat/v0.3.0-gpui`，开始 HEAD `b310a4235da97eb97b40c0138cb56f3f3874c7fe`，工作树干净。
- 保留退出修复 `062987cc7b53b018b09d58c91485714add4d694f` 及其后全部提交；已发布 v0.2.9 基线 `81b0498a3a5d25b044e5cb706eb716416ca33e49` 仍为祖先。未重置分支、改动 Tag/Release 或历史发行资产。
- 用户明确确认 M0–M4 迁移结束；M4-A/B/C、持久化和正常进程退出已通过人工验收。本轮只收敛正式入口、许可及 RC 工程，没有扩展功能或重做训练/评分算法。
- Cargo 包版本设为 0.3.0，用于本地 RC 及后续获授权的发行；CHANGELOG 明确为未发布 RC。GPUI Kit 0.8.1 / gpui-pre 0.3.10 不变。保留包的 checksum 无变化，没有引入新的第三方版本。

## 唯一正式前端

`src/main.rs` 直接调用既有 GPUI 入口，保留 --poc；默认 cargo run、本地 chess_rust.exe 和未来发行 rust-chess.exe 使用同一程序。删除旧 src/legacy.rs 和 src/bin/chess_gpui.rs，移除可选 gpui feature 和 minifb 依赖；Cargo.lock 不再包含 minifb 及其专有平台依赖。

旧 src/render.rs、font.rs、close_guard.rs 以及 *_ui.rs 的像素绘制部分隔离到 src/test_support，仅 `#[cfg(test)]` 编译。没有可执行旧窗口启动器或 legacy feature。这样保留全部原离屏及关闭适配测试，不以删除测试掩盖回归。原 ab_glyph / 直接 PNG 解码依赖移到 dev-dependencies；png 同时仍可能经 GPUI 的其他路径成为传递依赖，清单按实际图计算。

assets.rs 保留共享 PieceSet 和原 PNG 字节；标签/事件仍保留在现有 *_ui.rs，Settings、UiAction、Screen、ViewState、棋钟格式等共享类型/函数未复制。旧快照专用字段和逐字符键盘适配只在测试中编译；原动作词汇及翻译/配色保留，个别由原生等价操作替代的历史枚举有明确的局部 dead_code 说明。没有对 App 或 GPUI 页面进行大规模重写。

Windows 资源继续使用 assets/windows-resource.rc 编译为 .res，保留 GPUI 自带的唯一 Manifest；/MANIFEST:NO 绑定至新的正式 chess_rust 入口。新增可选 RC 环境变量支持 SDK rc.exe；未指定时仍使用既有 windres/WINDRES。最终构建实际使用 Windows SDK x64 rc.exe，保留图标和 Common Controls v6 / PerMonitorV2。

窗口退出逻辑没有改写：on_window_should_close 始终否决原生重复销毁，原保存保护、任务取消/回收完成后由唯一 ticker 移除窗口，LastWindowClosed 负责事件循环退出。没有 process::exit 或强制丢弃内容的超时器。

## SeaHash 与正式门禁

SeaHash 4.1.0 仍由 gpui-pre 0.3.10 引入，身份和算法没有替换。其原发布 Cargo.toml.orig 声明 MIT、作者 ticki / Tom Almeida，源码提交保持 `94b632aeac099031c373599313d5b5f0acbbaec0`；缺少独立上游 LICENSE 的事实仍明确记录。

同版本 Debian rust-seahash 4.1.0-1 copyright 提供上游版权归属及完整 MIT 授权/免责条款。实际取得的 Debian 原始归档 SHA-256 与 Cargo.lock 相同：

`1c107b6f4780854c8b126e228ea8869f4d7b71260f962fefb57b996b8959ba6b`

.dsc、打包证据归档和归档内 copyright 的哈希及字节对应关系均已核实；校验器在内存读取 tar 成员。版权文件明确命名为 debian-copyright，审核状态为 verified-distribution-evidence，区别于上游原件。标准 SPDX MIT 模板仍仅参考，未填造版权或伪装成发布包原件。HTTPS 来源及固定 SHA-256 已核实，Debian PGP 签名未独立验证，不声称签名通过。

详细 URL、版权与完整判断见 [许可核实记录](../LICENSES/upstream/GPUI_LICENSE_REVIEW.md) 和 [SeaHash 证据索引](../LICENSES/upstream/seahash-4.1.0-license-evidence.json)。证据索引自身、Cargo checksum/source、版本/MIT 声明、源码提交、原始声明、.dsc、归档与 copyright 都有固定验证；改动或遗漏必须失败。新增回归覆盖篡改版权/证据/归档、版本/许可/源码身份和未知状态。

collect_licenses 按唯一 Windows 运行/构建可达图生成 493 包清单，排除 dev-only 路径。已索引的过时生成文件只有在旧哈希匹配时才移除；未知/改动文件保留并阻断完整白名单。正常 VerifyOnly 不重复写入字节相同的原件。Pleco 既有核实保持有效，删除过时 Pleco 未决提示和 AllowUnresolvedLicenseForLocalQA 开关，不存在 QA 门禁绕过。

## 数据兼容核对

以下 19 个共享实现与 M4-C 比较，除平台换行外字节未改：game、settings、preferences、persistence、fen、pgn、game_record、position_editor、library、repertoire、repertoire_train、repertoire_store、puzzle_data、puzzle_store、puzzle_session、uci、uci_protocol、review_cache、opening_stats。原业务状态机方法和格式继续使用已有模块；完整回归包含原有兼容、坏文件保留及原子写入测试。

| 数据 | 本轮处理与自动化证据 |
| --- | --- |
| settings.cfg | 原 EXE 同目录路径、键名与默认值不变；旧设置/边界/行为键测试及 POC 不写配置回归通过 |
| autosave-v1 | 原 SHA-256 包装、恢复/损坏保护、棋钟历史、写失败/退出确认测试通过 |
| position-workspace-v1 | 原 schema1、非法草稿恢复 Edit、研究/游标/视角、关闭及写失败保护测试通过 |
| library-v1 / PGN / FEN | 原索引/管理副本、去重身份、嵌套注释往返、合法性及返回状态测试通过 |
| Repertoire 内容/训练进度 | 原 schema1 分离文件、备份合并、UTC 间隔/同日防刷、坏文件与保存失败测试通过 |
| Puzzle 进度/用户题包 | 原 schema1、官方 512 题哈希、导入取消/换根迟到结果、训练隔离测试通过 |
| analysis.cfg / Review Cache | 原加载边界、不自动执行引擎、缓存身份/坏文件、Mock UCI 隔离及正常回收测试通过 |
| opening-stats-v1 | 原规范键/快照身份、统计和取消测试通过 |

没有自动读取或重写真实用户数据来验收兼容性，也没有新增迁移程序。正常目录仍为 %LOCALAPPDATA%\RUST CHESS / RUST_CHESS_DATA_DIR；该环境变量不隔离 settings.cfg。EXE 目录和原本地/发行 basename 保持，重命名不改变配置文件名；移动 EXE 目录则使用新目录配置。

## 实际检查记录

日志在忽略的 target/m5-qa；Cargo 始终 -j 2、保留缓存、未 cargo clean，未升级框架。源代码检查优先，未操作真实 GUI 或运行真实外部引擎。

| 项目 | 实际结果 |
| --- | --- |
| 默认入口增量检查 | cargo check --locked --offline --all-targets -j 2 通过 |
| 完整 Rust 回归（一次最终执行） | cargo test --release --locked --offline -j 2 -- --test-threads=2：267 passed，0 failed，0 ignored；唯一 binary harness 和文档测试通过 |
| 严格 Clippy | cargo clippy --locked --offline --all-targets -j 2 -- -D warnings 通过；仅缓存硬链接回退复制的环境提示 |
| 格式/差异 | cargo fmt --all --check、git diff --check 通过 |
| 最终正式入口 Release | cargo build --release --locked --offline --bin chess_rust -j 2 返回 0，实际使用 RC 指向 SDK x64 rc.exe；新 feature 组合触发部分 GPUI 依赖编译，保留缓存完成 |
| EXE 静态资源 | tools/verify_windows_exe.py 通过：x64 PE、唯一 RT_MANIFEST #1 / 1033、Common Controls 6.0.0.0 / 6595b64144ccf1df、PerMonitorV2、图标资源，Windows 激活上下文解析通过 |
| 正式 VerifyOnly | package.ps1 -SkipBuild -VerifyOnly 返回 0；493 包、1441 个依赖文件记录、1501 个完整输入文件，package_created=false |
| 许可回归 | VerifyOnly 内 25 项 Python 测试通过；不存在未决状态或白名单豁免 |
| 包装/CI 静态链 | PowerShell AST 解析通过；Cargo 唯一 mandatory GPUI 目标、release/build 的 chess_rust 路径、复制为 rust-chess.exe、dist ZIP 路径、无旧 feature/QA 开关均核对通过 |

第一次最终 VerifyOnly 在沙箱中写入已有许可原件时遇到 Windows OSError 22；随后避免重写相同原始字节，在沙箱外以相同 SkipBuild/VerifyOnly 参数通过。没有为此重编译 Rust 或制造本地 ZIP。测试/构建也使用允许的沙箱外命令规避既有 Windows mmap/权限问题。没有终止用户进程。

GitHub Actions 文件新增 MSVC x64/SDK 资源编译器设置，预取固定 Windows 依赖以供离线证据验证；build 工作流验证后上传同一正式 EXE，release 工作流仍只在获授权的 v* Tag 上执行打包和发布。**本轮只做静态核对，没有云端执行、实际 ZIP/CRC 验证或正式发行证据。** 本地脚本拒绝非 CI 创建正式 ZIP，VerifyOnly 不创建发行目录。

## 本地 RC 文件

- 绝对路径：`C:\MYAPPLY\Code\Rust\chess\target\release\chess_rust.exe`
- 大小：36,987,904 字节。
- SHA-256：`991a88a1f10878729b3a82e6b87328516952c12e29db0476a12f370b3ab2f3d1`
- 无用户进程占用标准路径，不需要独立候选；target 中旧 chess_gpui.exe 等历史文件未删除，也不进入正式打包清单。

```powershell
# 用户人工启动；普通模式验证已有配置/存档
.\target\release\chess_rust.exe
# 可选隔离体验，不用于验证真实配置恢复
.\target\release\chess_rust.exe --poc
```

本记录随 M5 本地提交保存；完整提交 SHA 和干净工作树在交付回复列出，可用 git log -1 / git status --short --branch 核对。M0–M4 文件保留历史证据，已加当前入口说明；README/README_ZH、CHANGELOG、RELEASE、第三方声明与依赖索引同步更新。

## RC 人工验收与停止条件

1. 手动运行新的正式 chess_rust.exe，确认是已验收的 GPUI 首页；从正常目录恢复原 settings.cfg/未完成对局，核对主题、语言、棋钟与棋谱。不要用 POC 代替恢复验收。
2. 简短检查核心对局、已有馆藏/研究和 Puzzle/Repertoire 训练进度，验证正常设置保存后重启保留。不重复 M2–M4 全部功能清单，不要求重新训练或批量分析。
3. 1280×720 / 窄窗口及 Windows DPI 缩放下确认棋盘、面板和输入可用。
4. 未保存时取消关闭应保留窗口，随后保存/放弃可正常关闭；确认正式 EXE 的进程退出。可沿用 RUST_CHESS_EXIT_LOG 的阶段日志。

本轮到此停止，等待用户 RC 验收；即使本地工程与许可门禁通过，也不标记为已正式发布。验收通过后，仅由 Luna 在用户后续明确授权下操作云端 ZIP 和正式 v0.3.0 发布。Codex 没有 Push、合并 main、创建 Tag/PR/Release、触发发行工作流或公开 Pre-release。
