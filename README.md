<p align="center">
  <img src="assets/icon/qingjian-fork.png" alt="Qingjian Translate 图标" height="108">
</p>

<h1 align="center">Qingjian Translate（青简翻译输入法）</h1>

<p align="center"><strong>**离线拼音翻译：打中文，出外语。**</strong></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="License: GPL-3.0-or-later"></a>
  <a href="https://github.com/nooneknow67/qingjian/releases"><img src="https://img.shields.io/badge/platform-Windows%2010%2F11-blue" alt="Windows 10/11"></a>
</p>

> **本项目是对开源输入法[青简 Qingjian](https://github.com/qingjian-team/qingjian) 的二次开发，不是青简官方版本。** 上游项目名、商标与图标归青简团队所有；本版本由 jeray.zhao（jeray.z@qq.com）维护，源码仓库：https://github.com/nooneknow67/qingjian

## 这版做了什么

在原版拼音输入之上，加入「打中文、上屏译文」的离线辅助输入链路：

- **译文上屏**：拼音打出中文候选，选词后可上屏目标语言译文而不是汉字（例：`nihao` 选「你好」上屏 `hello`）；可在设置或右键菜单切回原版上屏汉字。
- **离线机器翻译**：内置 fxtranslate + Mozilla intgemm 模型，整句/短语翻译全程本地运行，不联网；英语直连，德语经英语枢纽中转，ja/es/vi 目录与接口已预留。
- **多译文二次选择**：一个词有多条译法时，先出译法列表再选一条上屏。
- **口语对照词表**：内置高频口语中→英对照（代词、常用动词、语气疑问词等）。
- **模式可切换**：右键任务栏图标或设置「通用」页在「上屏译文 / 上屏汉字」之间切换；目标语言跟随配置。

## 适用平台与客户端

| 平台 | 状态 | 说明 |
|---|---|---|
| **Windows 10 / 11（x64）** | ✅ 已发布可用 | 随包同时提供 32 位 TSF DLL，兼容 32 位进程 |
| macOS | ⚠️ 仅保留上游源码壳 | 未接入二创的译文上屏 / 离线翻译链路，未联调、未打包 |
| Linux（IBus） | ⚠️ 仅保留上游源码壳 | 同上，未适配 |
| Android | ⚠️ 仅保留上游源码壳 | 同上，未适配 |
| CLI 命令行 | ⚠️ 源码可编译 | 含译文开关逻辑，不是面向普通用户的客户端 |

**Windows 端客户端组件（同一套）**

- TSF 输入法 DLL：挂到系统语言栏，接收拼音按键与候选选择
- 常驻后台 `qingjian-server.exe`：联想、词典、离线翻译、候选窗与状态条
- 任务栏「中/英」图标右键菜单：切换「上屏译文 / 上屏汉字」
- 设置界面 `qingjian-settings.exe`：目标语言、译文开关、词库与模型等配置
- 剪贴板辅助 `qingjian-clipboard.exe`

## 支持的翻译语言

输入源（主语言）**只有中文拼音**，不支持以外文作为输入上屏语言；译文方向为 **中 → 外**。

| 目标语言 | 代码 | 框架可选 | 整句离线翻译 | 随包词 / 短语词典 |
|---|---|---|---|---|
| 英语 | `en` | ✅ | ✅ 内置 zh-en intgemm 模型，全程本地离线 | ✅ 完整（内置口语对照表 + 释义表） |
| 日语 | `ja` | ✅ | ❌ 模型未下载（接口与目录已预留） | ❌ 需在设置内下载释义表 |
| 西班牙语 | `es` | ✅ | ❌ 模型未下载（接口与目录已预留） | ❌ 需在设置内下载释义表 |
| 越南语 | `vi` | ✅ | ❌ 模型未下载（接口与目录已预留） | 🟡 随包带部分越语词表 |
| 德语 | `de` | ✅ | ✅ 经枢纽中转 zh→en→de 两段离线模型（无中德直连模型，准确度低一档、整句耗时约两段相加） | 🟡 内置高频中→德口语对照表 |
| 关闭译文 | `off` | ✅ | — | 只上屏汉字 |

- **整句翻译**：中英为直连模型；德语经英语枢纽两段中转；其他语言整句翻译跳过，由词典兜底。
- **词 / 短语翻译**：走词典与内置口语对照表，不依赖整句模型；英语覆盖最完整。
- **反向（外 → 中）**：外文释义表仅作为候选旁注显示，不能直接用外文输入上屏。

## 下载与构建

| 项 | 说明 |
|---|---|
| 安装包 | 在本仓库 [Releases](https://github.com/nooneknow67/qingjian/releases) 下载 Windows 安装包（随包含中英离线 MT 模型与基础词库） |
| 从源码构建 | 见 `FORK-RELEASE-CHECKLIST.md`；Rust 版本见 `rust-toolchain.toml`，Windows 需 MSVC 工具链 |
| 当前开发版本 | `0.4.6-dev`（基于上游提交 `5cbd2815`） |
| 升级后生效 | 输入法 DLL 在每个应用进程内加载，安装时已打开的应用仍运行旧版 DLL，右键菜单/图标可能还是旧样式；重启这些应用，或注销后重新登录（或重启电脑），所有窗口才加载新版。这是 Windows 对已加载 DLL 的锁定机制，并非菜单代码分叉 |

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
