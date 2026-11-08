# Windows RC 验证与云端发行

v0.3.0 当前为未发布 RC，唯一 GUI 为 GPUI。M0–M4 迁移已结束，M4-A/B/C 人工验收已完成；M5 收敛后的正式入口仍等待用户验收。**本地候选和门禁通过不代表已获发布授权。**

## 本地验证

在 Windows x64 MSVC 环境中，保留 Cargo 缓存并使用 -j 2：

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -j 2 -- -D warnings
cargo test --release --locked -j 2 -- --test-threads=2
cargo build --release --locked --bin chess_rust -j 2
.\package.ps1 -SkipBuild -VerifyOnly
```

本地产物为 target/release/chess_rust.exe，用户手动运行。SDK 资源编译器可通过 RC 指定（Developer PowerShell 中的 rc.exe），原 windres/WINDRES 入口仍可用；必须保留单份 Common Controls v6 / PerMonitorV2 Manifest 和应用图标。

VerifyOnly 校验固定 CC0 数据、493 个锁定 Windows 运行/构建依赖的许可、回归、完整许可输入清单和最终 EXE 资源。任何未知/未决证据、文件改动或遗漏均使门禁失败；无本地 QA 豁免。脚本不创建正式 ZIP 或解压目录，非 CI 的打包请求直接拒绝。

配置兼容：settings.cfg 仍在 EXE 同目录；RUST_CHESS_DATA_DIR 只覆盖原数据根，不移动该配置。发行 ZIP 不含用户设置、autosave、馆藏、训练记录、测试程序、外部引擎或历史 EXE；更新不清理/迁移用户数据。

## 经授权的 GitHub Actions 发行

仅在用户亲自验收 RC 并另行明确授权后，由 Luna 操作 GitHub 发布。Codex 本轮不 Push、合并、Tag、创建 Release 或触发工作流。

现有 release.yml 的触发条件仍为 v* Tag，且 Tag 必须与 Cargo.toml 版本一致。云端流程：

1. Windows MSVC x64 / SDK 环境，构建唯一 target/release/chess_rust.exe。
2. package.ps1 执行同一许可证、数据和 EXE 门禁。
3. 在 CI 内打包 dist/rust-chess-0.3.0.zip，主程序仍叫 rust-chess.exe，带 README、CHANGELOG、GPL、第三方许可/证据、素材声明和 checksums.sha256。
4. verify_package.py 检查锁定图、白名单、每个文件和 SHA-256，再由工作流上传 ZIP 到 GitHub Release。

旧 ZIP/目录不得覆盖。构建工作流也执行 VerifyOnly，再上传同一正式 EXE；没有可选旧前端或第二套发布路径。云端从干净 checkout 构建的实际结果只能在获授权执行后记录，静态核对不能冒称已通过云端发行。
