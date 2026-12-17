# Qingjian Translate IME（青简二创版）

> 基于开源输入法 [青简 Qingjian](https://github.com/qingjian-team/qingjian)（GPL-3.0-or-later）二次开发的 Windows 离线拼音输入法。
> **本项目不是青简官方版本**，所有二创改动由作者 jeray.zhao（jeray.z@qq.com）负责；上游商标、图标与官方名称归青简团队所有。
> 源码仓库：https://github.com/nooneknow67/qingjian

## 这版改了什么

在原版拼音输入之上，加入「打中文、上屏目标语言译文」的离线辅助输入链路：

- **译文上屏**：拼音打出中文候选，选词后可上屏目标语言译文而不是汉字（例：`nihao` 选「你好」上屏 `hello`）；可在开关里切回原版上屏汉字。
- **四级译文兜底**：个人释义表 → 内置口语对照表 → 随包词典 → 离线机器翻译（MT），逐级查找。
- **离线机器翻译**：内置 fxtranslate + Mozilla 中英 intgemm 模型，整句/短语翻译全程本地运行，不联网；目标语言目录与合并接口已为 ja/es/de/vi 预留。
- **多译文二次选择**：一个词有多条译法时，先出译法列表再选一条上屏。
- **口语对照词表**：内置高频口语中→英对照（代词、常用动词、语气疑问词等）。
- **模式切换**：右键任务栏图标或设置「通用」页可在「上屏译文 / 上屏汉字」之间切换；目标语言跟随配置。

> 已知边界：短拼音分词歧义仍依赖本地三元模型排序；含章·通变重排模型未随包；除中英外的目标语言模型需另行下载。

## 版本

- 当前开发版本：**0.4.3-dev**（基于上游提交 `5cbd2815`，二创提交见 git 历史）。
- 版本号在各 `apps/*/Cargo.toml` 与 `Cargo.lock`；发正式版时去掉 `-dev` 后缀。

## 目录与构建

- Rust 工具链：见 `rust-toolchain.toml`；本仓库工作区配置见 `.cargo/config.toml`（编译产物目录可改到本机非系统盘）。
- 编译（Windows）：

```powershell
cargo build --release -p qingjian-windows-server -p qingjian-windows-tsf `
  -p qingjian-settings -p qingjian-clipboard-app -p qingjian-windows-settings
cargo build --release -p qingjian-windows-tsf --target i686-pc-windows-msvc
```

- 打包：`apps/windows/installer/build.ps1`（Inno Setup），脚本内读取 cargo target-dir 与 ISCC 路径；安装包输出到 target 的 `installer/`。

## 随包数据与第三方组件（许可证随包保留）

| 组件 / 数据 | 用途 | 许可证 |
|---|---|---|
| 青简上游源码 | 输入法核心、词库框架、UI 壳 | GPL-3.0-or-later（见根目录 `LICENSE`） |
| fxtranslate | 离线 MT 推理后端 | 见 `data/mt/zh-en/licenses/LICENSE-fxtranslate.txt` |
| Mozilla 中英 intgemm 模型 | 整句/短语离线翻译 | MPL-2.0（`data/mt/zh-en/licenses/`） |
| bamboo-slip / render / i18n | 绘制与多语言组件 | 各自 `crates/*/LICENSE.md` |
| emoji / 笔画码表素材 | 候选 emoji、形码辅码 | `assets/emoji`、`assets/stroke` 内许可证 |

## 许可证与分发义务（GPL-3.0-or-later）

1. 本二创及衍生作品整体按 **GPL-3.0-or-later** 授权；分发二进制安装包时，必须同时公开本仓库对应源码。
2. 保留上游与各第三方的许可证、版权声明与 NOTICE；不得删除或替换随包许可证文件。
3. 须显著标明这是对青简的修改版，并注明基于的上游版本/提交；程序名、窗口标题、关于页不得冒充青简官方。
4. 第三方模型、词库、素材按其各自许可证分发，署名与共享条款一并保留。
5. 个人本机自用不受上述公开义务约束；对外发布（免费或收费）均需遵守 GPL。

## 与上游的关系

- 上游仓库：https://github.com/qingjian-team/qingjian
- 本仓库不代表青简团队；问题反馈请先确认是二创改动引入还是上游既有行为。
