# GPUI M0–M2 依赖许可核实记录

核实日期：2026-10-29。范围为 Cargo.lock 锁定、全部应用 feature 启用后的 Windows x64 MSVC 可达依赖图。应用自身之外共 497 个包，保留原有依赖原件，并补充 GPUI 依赖；不创建发行包。

`gpui-frontend-provenance.json` 固定 22 个需要补充工作区原件或审查证据的包，逐项记录 crate 校验和、发布源码提交、原文 URL、SHA-256 和 Git blob。收集器内固定该证据文件的 SHA-256；正常运行离线核验，不从网络自动取得或替换许可。

## 已核实的特殊情况

- `gpui-kit 0.8.1` 与 `gpui-kit-assets 0.8.1` 使用同一发布提交 `99576db58ec8103417c41a092e891b4022d24e7e` 的仓库根目录 Apache-2.0 原件。图标包中原有 `LICENSE-LUCIDE` 另外保留，包含 Lucide ISC 与 Feather MIT，不能由 Apache 许可替代。
- AccessKit、lyon、profiling、rust-i18n、taffy、pulp 与 zune 中遗漏在 `.crate` 里的独立许可，取自各自 `.cargo_vcs_info.json` 对应提交。zune 同名不同版本分别匹配，不以另一版本的原件代替。
- `windows-capture 1.5.0` 原包使用英式名称 `LICENCE`；现收集器同时识别 `LICENSE` 与 `LICENCE`，直接保留包内原始字节。
- `simd_helpers 0.1.0` 发布源码为 `ca1a2f84aa386d758e98f8a609d990263932fb85`。作者在直接后继提交 `82040194cd05affb060bf94d6f19f82a771d07fb` 只添加 `LICENSE`，其他源码未变，原件版权为 `Copyright (c) 2019 Luca Barbato`。`simd_helpers-0.1.0-license-commit.json` 保存官方提交响应，收集器核验唯一父提交与唯一变更文件，不能换成改过代码的后续版本。
- `mac 0.1.1` 原包只给出 `MIT/Apache-2.0` 双许可声明。与既有 mucow 处理一致，明确选择 Apache-2.0，保留实际 Cargo.toml 的作者和许可声明，并提供标准 Apache-2.0 全文；不声称标准全文是该项目独立创作的原件。

## 未完成：seahash 4.1.0

状态为 `manual-review-required`，**许可证打包检查保持失败**。

- 精确发布源码：`94b632aeac099031c373599313d5b5f0acbbaec0`。
- crates.io 发布包的 `Cargo.toml` 声明 MIT，作者为 ticki 与 Tom Almeida，但包内没有独立版权和许可原文；这些原始声明与 `.cargo_vcs_info.json` 随审计清单保留。
- 官方 GitLab 普通 raw 入口返回 HTTP 403；官方 API 可达。对精确提交的递归目录查询返回完整 17 项、无下一页，没有 LICENSE、LICENCE、COPYING、NOTICE 或 COPYRIGHT 文件。响应原件为 `seahash-4.1.0-source-tree.json`，不可变查询 URL 和哈希在 provenance 中。
- `SPDX-MIT-reference.txt` 取自 SPDX 官方固定提交 `617f1a78824394ada7525017d98c6fb215aad09b`。它是标准条款参考，含上游模板占位符，**不是 SeaHash 的版权原件，也不代表该缺口已解决**；没有杜撰年份或版权持有人。
- 需要人工确认适用于此锁定包的版权/许可原文，或从上游取得明确补充。当前本地源码及 EXE 可作为人工开发候选；`package.ps1 -SkipBuild -VerifyOnly` 必须继续阻断正式分发。

收集器会写完整审计索引和 manifest，以便审查全部 497 个包，然后因上述未决项返回非零退出码。完整清单不等同于许可验收通过；不提供 QA 豁免开关。
