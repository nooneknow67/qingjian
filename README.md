<p align="center">
  <img src="assets/icon/qingjian-fork.png" alt="Qingjian Translate 图标" height="108">
</p>

<h1 align="center">Qingjian Translate（青简翻译输入法）</h1>

<p align="center"><strong>离线拼音输入，选词上屏目标语言译文。</strong></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="License: GPL-3.0-or-later"></a>
  <a href="https://github.com/nooneknow67/qingjian/releases"><img src="https://img.shields.io/badge/platform-Windows%2010%2F11-blue" alt="Windows 10/11"></a>
</p>

> **本项目是对开源输入法[青简 Qingjian](https://github.com/qingjian-team/qingjian) 的二次开发，不是青简官方版本。** 上游项目名、商标与图标归青简团队所有；本版本由 jeray.zhao（jeray.z@qq.com）维护，源码仓库：https://github.com/nooneknow67/qingjian

## 这版做了什么

在原版拼音输入之上，加入「打中文、上屏译文」的离线辅助输入链路：

- **译文上屏**：拼音打出中文候选，选词后可上屏目标语言译文而不是汉字（例：`nihao` 选「你好」上屏 `hello`）；可在设置或右键菜单切回原版上屏汉字。
- **四级译文兜底**：个人释义表 → 内置口语对照表 → 随包词典 → 离线机器翻译（MT），逐级查找。
- **离线机器翻译**：内置 fxtranslate + Mozilla 中英 intgemm 模型，整句/短语翻译全程本地运行，不联网；其他目标语言（ja/es/de/vi）目录与接口已预留。
- **多译文二次选择**：一个词有多条译法时，先出译法列表再选一条上屏。
- **口语对照词表**：内置高频口语中→英对照（代词、常用动词、语气疑问词等）。
- **模式可切换**：右键任务栏图标或设置「通用」页在「上屏译文 / 上屏汉字」之间切换；目标语言跟随配置。

## 下载与构建

| 项 | 说明 |
|---|---|
| 安装包 | 在本仓库 [Releases](https://github.com/nooneknow67/qingjian/releases) 下载 Windows 安装包（随包含中英离线 MT 模型与基础词库） |
| 从源码构建 | 见 `FORK-RELEASE-CHECKLIST.md`；Rust 版本见 `rust-toolchain.toml`，Windows 需 MSVC 工具链 |
| 当前开发版本 | `0.4.3-dev`（基于上游提交 `5cbd2815`） |

## 数据与隐私

- 拼音转换、词库、本地模型与输入习惯学习都在本机完成，输入记录只存本机。
- 离线翻译与联想不经过服务器；开启云联想时，才会把当前输入发给你自行填写的 AI 服务商。
- 输入日志只写本机，可在设置中关闭或清空。

## 许可证与分发义务

- 本二创及衍生作品整体按 **GPL-3.0-or-later** 授权；分发二进制安装包时，必须同时公开对应源码。
- 上游与各第三方组件的许可证、版权声明、NOTICE 随包保留，见根目录 `LICENSE`、`crates/*/LICENSE.md`、`assets/` 与 `data/mt/zh-en/licenses/`。
- 第三方模型、词库、素材按其各自许可证分发，署名与共享条款一并保留。
- 更详细的出处、署名清单与发布前核对项，见 `FORK-NOTICE.md` 与 `FORK-RELEASE-CHECKLIST.md`。

## 反馈

问题或建议请到本仓库 [Issues](https://github.com/nooneknow67/qingjian/issues) 提出。
