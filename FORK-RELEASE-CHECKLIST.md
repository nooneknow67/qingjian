# ============================================================
# 二创发布前检查清单（按 GPL-3.0 与发布惯例逐项确认）
# 勾选规则：[x] 已完成；[ ] 待处理。整理到可上传状态后再发布。
# ============================================================

## 1. 身份与命名（避免冒充官方）

- [x] 二创包名 / 产品名与上游区分：安装脚本 `apps/windows/installer/qingjian.iss` 里
      `AppName` = Qingjian Translate，`Publisher` = jeray.zhao，`WebsiteUrl` 指向作者 GitHub。
- [x] 窗口标题、设置页、关于页、托盘提示里的官方署名已替换为二创名。
- [x] 二创版名称、版本号、作者写进 `FORK-NOTICE.md`；上游名仅作为出处引用。
- [x] 图标已替换为自绘青绿底白色「青」字图标（`tools/release/make_fork_icon.py` 可重生成）。

## 2. 源码与许可证（GPL 义务）

- [x] 工作区改动已提交到 git（二创提交历史可追溯到上游基线 `5cbd2815`）。
- [x] 根目录 `LICENSE`（GPL-3.0-or-later）保留未删。
- [x] 第三方许可证随包保留：`crates/*/LICENSE.md`、`assets/emoji`、`assets/stroke`、
      `data/mt/zh-en/licenses/`、`data/mt/en-de/licenses/`。
- [ ] 对外发布二进制安装包时，同一 Release 页面必须公开对应源码（本仓库 zip 或 git 链接）。
- [ ] `FORK-NOTICE.md` 随源码与安装包一并分发；安装包内「关于 / 许可证」入口能看到它。

## 3. 随包数据（大文件不要进 git）

- [x] `.gitignore` 已忽略 `/target`、`/data`、`/logs`；模型 `.bin/.spm`、词库 `.qj*`、
      可执行文件不进源码仓库。
- [ ] MT 模型、词库、emoji 素材在 Release 里以附件或独立模型仓提供，保留各自许可证。
- [ ] 重新打包前确认 `data/mt/zh-en/` 三件套（模型、词表、短语表）与许可证齐全；
      `data/mt/en-de/` 中转腿三件套与许可证齐全（用 `tools/release/fetch-mt.py --src en --trg de` 拉取，依赖 `zstandard`）。

## 4. 构建与打包

- [x] 双架构 release 构建通过（64 位 Server/设置/剪贴板 + 32 位 TSF DLL）。
- [ ] 本地跑过 `cargo test --workspace`（排除本机不可用平台）全绿再发版。
- [ ] 打包脚本 `apps/windows/installer/build.ps1` 的 target 目录、ISCC 路径在本机可复现；
      换机器时按脚本注释调整。
- [ ] 安装包版本号与 `apps/windows/server/Cargo.toml` 一致；正式版去掉 `-dev` 后缀。

## 5. 发布到你自己的 GitHub 仓库

- [ ] 新建你个人名下的仓库（不要直接 push 到 `qingjian-team/qingjian`）。
- [ ] 本地 `origin` 改指个人仓库：
      `git remote set-url origin https://github.com/<你的账号>/<仓库名>.git`
- [ ] 推送源码；Release 里上传编译好的 `.exe` 安装包，附 `FORK-NOTICE.md` 与许可证清单。
- [ ] 上游 CI 工作流（`.github/workflows/`）依赖上游 secrets 与签名密钥，个人 fork 不配置则
      不会出签名包；先确认是否保留这些 workflow，或先停用 `release.yml` 避免误触发。

## 6. 功能自测（真实文本框，非 CLI）

- [ ] 拼音选词后上屏译文；切回汉字模式后上屏汉字。
- [ ] 多译法二次选择可选中并上屏。
- [ ] 整句走离线 MT；MT 超时回退汉字不崩。
- [ ] 右键菜单 / 设置通用页「上屏译文」开关读写配置并即时生效。
- [ ] 目标语言切换后候选译文跟随（中英直连模型、德语经英语枢纽中转随包；ja/es/vi 未随包模型）。
