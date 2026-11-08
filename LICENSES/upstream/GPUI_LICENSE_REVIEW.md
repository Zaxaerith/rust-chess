# GPUI 依赖许可核实记录（M5 / 2026-11-08）

核实日期：2026-10-29。范围为 Cargo.lock 锁定、全部应用 feature 启用后的 Windows x64 MSVC 可达依赖图。应用自身之外共 497 个包，保留原有依赖原件，并补充 GPUI 依赖；不创建发行包。

`gpui-frontend-provenance.json` 固定 22 个需要补充工作区原件或审查证据的包，逐项记录 crate 校验和、发布源码提交、原文 URL、SHA-256 和 Git blob。收集器内固定该证据文件的 SHA-256；正常运行离线核验，不从网络自动取得或替换许可。

## 已核实的特殊情况

- `gpui-kit 0.8.1` 与 `gpui-kit-assets 0.8.1` 使用同一发布提交 `99576db58ec8103417c41a092e891b4022d24e7e` 的仓库根目录 Apache-2.0 原件。图标包中原有 `LICENSE-LUCIDE` 另外保留，包含 Lucide ISC 与 Feather MIT，不能由 Apache 许可替代。
- AccessKit、lyon、profiling、rust-i18n、taffy、pulp 与 zune 中遗漏在 `.crate` 里的独立许可，取自各自 `.cargo_vcs_info.json` 对应提交。zune 同名不同版本分别匹配，不以另一版本的原件代替。
- `windows-capture 1.5.0` 原包使用英式名称 `LICENCE`；现收集器同时识别 `LICENSE` 与 `LICENCE`，直接保留包内原始字节。
- `simd_helpers 0.1.0` 发布源码为 `ca1a2f84aa386d758e98f8a609d990263932fb85`。作者在直接后继提交 `82040194cd05affb060bf94d6f19f82a771d07fb` 只添加 `LICENSE`，其他源码未变，原件版权为 `Copyright (c) 2019 Luca Barbato`。`simd_helpers-0.1.0-license-commit.json` 保存官方提交响应，收集器核验唯一父提交与唯一变更文件，不能换成改过代码的后续版本。
- `mac 0.1.1` 原包只给出 `MIT/Apache-2.0` 双许可声明。与既有 mucow 处理一致，明确选择 Apache-2.0，保留实际 Cargo.toml 的作者和许可声明，并提供标准 Apache-2.0 全文；不声称标准全文是该项目独立创作的原件。

## 历史未决项：seahash 4.1.0（M5 已补齐同版本分发证据）

以下为 2026-10-29 阶段事实，当时状态为 manual-review-required、打包门禁失败；不作为当前状态。M5 的补充证据与验证结论见下节。

- 精确发布源码：`94b632aeac099031c373599313d5b5f0acbbaec0`。
- crates.io 发布包的 `Cargo.toml` 声明 MIT，作者为 ticki 与 Tom Almeida，但包内没有独立版权和许可原文；这些原始声明与 `.cargo_vcs_info.json` 随审计清单保留。
- 官方 GitLab 普通 raw 入口返回 HTTP 403；官方 API 可达。对精确提交的递归目录查询返回完整 17 项、无下一页，没有 LICENSE、LICENCE、COPYING、NOTICE 或 COPYRIGHT 文件。响应原件为 `seahash-4.1.0-source-tree.json`，不可变查询 URL 和哈希在 provenance 中。
- `SPDX-MIT-reference.txt` 取自 SPDX 官方固定提交 `617f1a78824394ada7525017d98c6fb215aad09b`。它是标准条款参考，含上游模板占位符，**不是 SeaHash 的版权原件，也不代表该缺口已解决**；没有杜撰年份或版权持有人。
- 需要人工确认适用于此锁定包的版权/许可原文，或从上游取得明确补充。当前本地源码及 EXE 可作为人工开发候选；`package.ps1 -SkipBuild -VerifyOnly` 必须继续阻断正式分发。

收集器会写完整审计索引和 manifest，以便审查全部 497 个包，然后因上述未决项返回非零退出码。完整清单不等同于许可验收通过；不提供 QA 豁免开关。


## M5 SeaHash 4.1.0 核实结论

核实日期 2026-11-08，状态 `verified-distribution-evidence`。这是基于完整证据的分发审查结论，不是白名单豁免。SeaHash 仍由 gpui-pre 0.3.10 引入；没有替换算法或升级依赖。

1. **上游声明原件**：锁定发布包 Cargo.toml.orig 明确声明 MIT，作者为 ticki 与 Tom Almeida；.cargo_vcs_info.json 指向 `94b632aeac099031c373599313d5b5f0acbbaec0`。原发布包及对应源码目录缺少独立 LICENSE 的事实不变；本轮官方 raw 访问仍返回 403，先前固定目录响应原件与哈希继续保留。
2. **相同源码身份**：Debian rust-seahash `4.1.0-1` 的 `.dsc` 记载原始归档 `rust-seahash_4.1.0.orig.tar.gz` 的 SHA-256 为 `1c107b6f4780854c8b126e228ea8869f4d7b71260f962fefb57b996b8959ba6b`，与 Cargo.lock 中 crates.io seahash 4.1.0 完全一致。实际下载原始归档并核对相同字节摘要，不仅依赖版本名推测。
3. **第三方版权/条款记录**：Debian 对应版本 `debian/copyright` 明确为全部上游文件列出 `2019-2021 ticki <ticki@users.noreply.github.com>`、`2019-2021 Tom Almeida <tom@tommoa.me>` 及 MIT；同时提供完整授权、保留声明和免责条款。Debian 打包文件的版权另列，没有冒充上游作者。
4. **来源链**：Debian 打包归档 SHA-256 为 `bd8490a3aef4cf814241d9eb97527d8476ce15c6b215b976dfe280ac43998f1c`，与 `.dsc` 一致。直接来源页取得的 copyright 与归档内 `debian/copyright` 逐字节相同（SHA-256 `268296361f3ec03e3dfb8a893c35318226119c818f5e8b7866d209e24beda60f`）。保存 .dsc、3668 字节打包证据归档和原始 copyright；校验器在内存读取成员，不把第三方路径解包到磁盘。
5. **边界**：所有来源经 HTTPS 取得并固定 SHA-256，未独立验证 Debian PGP 签名，因此不声称签名已验证。Debian 版权记录属于同版本第三方分发证据，文件名明确含 debian-copyright；没有新造 `seahash LICENSE-MIT` 或把标准 MIT 模板填入虚构版权。`SPDX-MIT-reference.txt` 始终只是参考条款，单独使用不能解除门禁。

原文与可复核 URL：

- [Debian 4.1.0-1 copyright](https://sources.debian.org/src/rust-seahash/4.1.0-1/debian/copyright/)
- [Debian .dsc](https://deb.debian.org/debian/pool/main/r/rust-seahash/rust-seahash_4.1.0-1.dsc)
- [Debian 原始源码归档](https://deb.debian.org/debian/pool/main/r/rust-seahash/rust-seahash_4.1.0.orig.tar.gz)
- [Debian 打包证据归档](https://deb.debian.org/debian/pool/main/r/rust-seahash/rust-seahash_4.1.0-1.debian.tar.xz)
- [精确上游 Cargo 声明](https://gitlab.redox-os.org/redox-os/seahash/-/blob/94b632aeac099031c373599313d5b5f0acbbaec0/Cargo.toml)

本地 `seahash-4.1.0-license-evidence.json` 将来源类型、URL、版本、版权、归档/文件哈希及判断边界逐项固定；其自身 SHA-256 在收集器中固定。正式收集对锁文件 checksum/source、MIT 声明、源码提交、Cargo.toml.orig、证据文件、.dsc 归档哈希、copyright 成员逐项核验。版本、声明、版权文件、索引或归档被修改都必须失败。其余 21 个 GPUI 补充原件继续由 gpui-frontend-provenance 核验，没有放宽原件验证规则。

M5 单一 GPUI Windows 运行/构建图含 493 个第三方包（排除仅 dev 使用的历史绘制依赖）；完整清单、版权/全文、来源证据随包携带。旧依赖生成目录只在其文件仍匹配上一份索引时清除，未知或被改写文件保留并阻断白名单验证。原有 Pleco 核实继续生效，过时 QA/Pleco 未决提示和绕过开关已移除。

正式发行仍需用户 RC 验收及单独授权。许可证证据通过不代表 RC 窗口验收或 GitHub Actions 云端执行已经完成。
