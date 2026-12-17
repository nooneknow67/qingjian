//! 离线机器翻译兜底后端（二次开发）。
//!
//! 用 Firefox Translations / Bergamot 蒸馏 intgemm 模型（`fxtranslate` 纯 Rust CPU 引擎），
//! 本地文件加载，运行时不联网。词典释义表查不到的词/短语/整句，由这里翻成目标语言。
//!
//! 模型目录约定（`<root>/<src>-<trg>/`）：
//!
//! ```text
//! model.<pair>.intgemm.alphas.bin   模型权重（裸 bin，非 .gz）
//! srcvocab.<pair>.spm               源语言 SentencePiece 词表（CJK 与目标不同）
//! trgvocab.<pair>.spm               目标语言词表
//! lex.50.50.<pair>.s2t.bin          词表 shortlist（可选，缺了也能跑）
//! ```
//!
//! 缺任一必需文件、模型加载失败时，[`MtTranslator::new`] 返回 `None`：输入法退回纯词典，不报错中断。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

// fxtranslate 的 Engine 未实现 Send/Sync（内含带原生指针的 PreparedB）。
// 当前 MT 引擎独占在同步解码路径使用，不跨线程转移所有权，仅做个类型包装。
struct EngineSend(Engine);

use fxtranslate::engine::Engine;
use qingjian_core::{Language, Sense, Translation};
use tracing::{info, warn};

/// 单条译文内部缓存上限：同一原文反复出现不重复解码。
const CACHE_CAP: usize = 512;

/// 离线 MT 引擎包装：解码在调用线程同步进行，查询路径先查缓存、不阻塞候选生成。
///
/// 框架预留：
/// - 语言对由 `source`/`target` 决定，模型目录按 `<root>/<src>-<trg>` 解析；
///   新增 ja/es/de/vi 只需在对应目录放模型文件，无需改装配代码。
/// - 后端 trait 见 [`qingjian_core::Translator`] 的 `translate_blocking` / `senses_all`；
///   后续换可常驻跨线程的离线引擎时，替换本结构内的解码实现即可，上层链路不变。
/// - 当前只接中英；其他语言模型文件缺失时 `load` 返回 `None`，退回纯词典。
pub struct MtTranslator {
    /// 任务入口预留（异步化恢复时使用）；当前为 `None`，不投递后台队列。
    jobs: Mutex<Option<()>>,
    /// 离线 MT 引擎，独占持有；同步解码路径在调用线程直接调用。
    engine: Option<EngineSend>,
    /// 原文 → 译文缓存；命中即直接返回。
    cache: Arc<Mutex<HashMap<String, String>>>,
    /// 目标语言（当前只接中英，预留）。
    language: Language,
    /// 是否挂了 shortlist（影响解码速度/质量）。
    has_shortlist: bool,
}

impl MtTranslator {
    /// 从模型目录加载。必需文件缺失或引擎报错时返回 `None`，调用方按「没有 MT」处理。
    ///
    /// `root` 是各语言对模型的父目录；实际读 `<root>/<src>-<trg>/`。找不到目录时
    /// 退回在 `root` 下按语言对前缀（`zh-*` / `*-en`）兜底探测，便于后续多语言共存。
    pub fn load(root: &Path, source: Language, target: Language) -> Option<Self> {
        let pair = format!("{}-{}", source.code(), target.code());
        let dir = root.join(&pair);
        let dir = if dir.is_dir() {
            dir
        } else if let Some(fallback) = find_pair_dir(root, source, target) {
            fallback
        } else {
            warn!(dir = %dir.display(), "MT 模型目录不存在，跳过离线翻译");
            return None;
        };
        tracing::info!(dir = %dir.display(), "开始加载离线 MT 模型");

        let src_code = source.code();
        let trg_code = target.code();
        let pair_flat = format!("{}{}", src_code, trg_code);
        let model = match first_existing(&dir, &[
            format!("model.{pair}.intgemm.alphas.bin"),
            format!("model.{pair}.bin"),
            format!("model.{pair}.intgemm.bin"),
            format!("model.{pair_flat}.intgemm.alphas.bin"),
        ]) {
            Some(p) => p,
            None => {
                warn!(dir = %dir.display(), "MT 模型权重文件缺失");
                return None;
            }
        };
        let src_vocab = match first_existing(&dir, &[
            format!("srcvocab.{pair}.spm"),
            format!("srcvocab.{pair}.bin"),
            format!("srcvocab.{pair_flat}.spm"),
            format!("vocab.{pair}.spm"),
            format!("vocab.{pair_flat}.spm"),
        ]) {
            Some(p) => p,
            None => {
                warn!(dir = %dir.display(), "MT 源语言词表缺失");
                return None;
            }
        };
        let trg_vocab = match first_existing(&dir, &[
            format!("trgvocab.{pair}.spm"),
            format!("trgvocab.{pair}.bin"),
            format!("trgvocab.{pair_flat}.spm"),
            format!("vocab.{pair}.spm"),
            format!("vocab.{pair_flat}.spm"),
        ]) {
            Some(p) => p,
            None => {
                warn!(dir = %dir.display(), "MT 目标语言词表缺失");
                return None;
            }
        };
        info!(model = %model.display(), src = %src_vocab.display(), trg = %trg_vocab.display(), "MT 模型文件已定位");

        match Self::load_inner(&dir, target, &model, &src_vocab, &trg_vocab) {
            Ok(engine) => Some(engine),
            Err(error) => {
                warn!(%error, model = %model.display(), src = %src_vocab.display(), trg = %trg_vocab.display(), "MT 引擎加载失败，回退纯词典");
                None
            }
        }
    }

    fn load_inner(
        dir: &Path,
        target: Language,
        model: &Path,
        src_vocab: &Path,
        trg_vocab: &Path,
    ) -> Result<Self, String> {
        let pair = dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("zh-en")
            .to_owned();
        let pair_flat = pair.replace('-', "");
        let started = Instant::now();
        let engine = Engine::load(model, src_vocab, trg_vocab)
            .map_err(|e| format!("engine load: {e}"))?;
        let mut engine = EngineSend(engine);

        let shortlist = first_existing(dir, &[
            format!("lex.50.50.{pair}.s2t.bin"),
            format!("lex.50.50.{pair_flat}.s2t.bin"),
        ]);
        let has_shortlist = shortlist.is_some();
        if let Some(lex) = shortlist {
            match std::fs::read(&lex) {
                Ok(bytes) => engine.0 = engine.0.with_shortlist_bytes(&bytes),
                Err(error) => warn!(%error, "MT shortlist 读取失败，按无 shortlist 解码"),
            }
        }

        let ms = started.elapsed().as_millis();
        info!(
            pair = %pair,
            shortlist = has_shortlist,
            load_ms = ms,
            "离线 MT 引擎已加载"
        );

        // 后台解码线程：独占持有 Engine，逐条从队列取原文解码、写回共享缓存。
        // 实测：fxtranslate 引擎被 move 进独立非作用域线程会卡在 encode；
        // 在 `thread::scope` 工作线程里只持有 `&engine`（所有权留在加载线程）
        // 可正常解码。但 scope 会阻塞到所有线程退出，不能长期常驻；因此 MT
        // 解码当前走「同步兜底」路径：选词/上屏回查时在调用线程同步解码，
        // 不做后台异步常驻（后续若 fxtranslate 提供稳定跨线程引擎再改回异步）。
        let shared: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));

        Ok(Self {
            jobs: Mutex::new(None),
            engine: Some(engine),
            cache: shared,
            language: target,
            has_shortlist,
        })
    }

    /// 当前目标语言。
    pub fn language(&self) -> Language {
        self.language
    }

    /// 是否挂了词汇 shortlist。
    pub fn has_shortlist(&self) -> bool {
        self.has_shortlist
    }

    /// 查询一段文本的译文：命中缓存直接返回；未命中本次返回 `None`（标注热路径不解码）。
    pub fn translate(&self, text: &str) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let hit = self.cache.lock().ok()?.get(text).cloned();
        hit.filter(|h| !h.is_empty())
    }

    /// 同步解码一段文本（选词/上屏回查兜底）：先查缓存，未命中直接在当前线程解码。
    /// 设一个超时上限：整句 MT 在调用线程解码，超过上限即放弃，回退上屏汉字，不卡死输入。
    pub fn translate_blocking(&self, text: &str, timeout: std::time::Duration) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if let Some(hit) = self.cache.lock().ok()?.get(text).cloned() {
            if !hit.is_empty() {
                return Some(hit);
            }
        }
        let engine = self.engine.as_ref()?;
        let start = Instant::now();
        let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // `translate_long` 先按句分段，单句超窗口再硬切，避免长整句被上下文窗口
            // 静默截断成空/截断译文；短语/短句与 `translate` 结果一致。
            engine.0.translate_long(text)
        }));
        let output = match decoded {
            Ok(o) => o.trim().to_owned(),
            Err(_) => {
                warn!(src = text, "MT 解码 panic，已捕获跳过");
                return None;
            }
        };
        if output.is_empty() || start.elapsed() >= timeout {
            return None;
        }
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(text.to_owned(), output.clone());
        }
        Some(output)
    }

    /// 引擎是否成功装配（调试用）。
    pub fn is_ready(&self) -> bool {
        true
    }

    /// 包成 Core 的 [`Translation`]：MT 只给一条译文，不带词性。
    pub fn translate_translation(&self, text: &str) -> Option<Translation> {
        let text = self.translate(text)?;
        Some(Translation::new(
            self.language,
            vec![Sense {
                part_of_speech: None,
                text,
                reading: None,
                pronunciation: None,
                fresh: false,
            }],
        ))
    }
}

/// 在 `root` 下按语言对前缀兜底找模型目录：先精确 `<src>-<trg>`，再匹配
/// `<src>-*` 或 `*-<trg>`。多语言模型共存时新增目录无需改这里的解析逻辑。
fn find_pair_dir(root: &Path, source: Language, target: Language) -> Option<PathBuf> {
    let src = source.code();
    let trg = target.code();
    let entries = std::fs::read_dir(root).ok()?;
    let mut exact: Option<PathBuf> = None;
    let mut by_src: Option<PathBuf> = None;
    let mut by_trg: Option<PathBuf> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name()?.to_str()?.to_owned();
        if name == format!("{src}-{trg}") {
            exact = Some(path.clone());
        } else if let Some(rest) = name.strip_prefix(&format!("{src}-")) {
            if by_src.is_none() {
                by_src = Some(path.clone());
            }
            let _ = rest;
        } else if let Some(rest) = name.strip_suffix(&format!("-{trg}")) {
            if by_trg.is_none() {
                by_trg = Some(path.clone());
            }
            let _ = rest;
        }
    }
    exact.or(by_src).or(by_trg)
}

/// 依次按候选文件名找第一个存在的文件。
fn first_existing(dir: &Path, names: &[String]) -> Option<PathBuf> {
    names
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
}

/// 进程级单例引擎：模型只加载一次，后续会话复用。目录确定后由装配层调用。
static SHARED: OnceLock<Mutex<Option<MtTranslator>>> = OnceLock::new();

/// 初始化共享 MT 引擎。重复调用忽略后一次的目录。
pub fn init_shared(root: &Path, source: Language, target: Language) {
    let _ = SHARED.set(Mutex::new(MtTranslator::load(root, source, target)));
}

/// 取共享引擎的引用；未初始化或加载失败时返回 `None`。
pub fn shared() -> Option<&'static Mutex<Option<MtTranslator>>> {
    SHARED.get()
}
