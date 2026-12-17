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

/// 无直连模型时的中转枢纽语言：`zh→en→<target>`。
const HUB: Language = Language::English;

/// 离线 MT 引擎包装：解码在调用线程同步进行，查询路径先查缓存、不阻塞候选生成。
///
/// 框架预留：
/// - 语言对由 `source`/`target` 决定；`zh→en` 这类有直连模型的走单腿，
///   没有直连模型时经枢纽 `en` 走两段 pivot（`zh→en→de`）。
/// - 后端 trait 见 [`qingjian_core::Translator`] 的 `translate_blocking` / `senses_all`；
///   后续换可常驻跨线程的离线引擎时，替换本结构内的解码实现即可，上层链路不变。
pub struct MtTranslator {
    /// 任务入口预留（异步化恢复时使用）；当前为 `None`，不投递后台队列。
    jobs: Mutex<Option<()>>,
    /// 解码腿：长度 1 = 直连；长度 2 = 经枢纽中转，按顺序解码。
    legs: Vec<Leg>,
    /// 原文 → 译文缓存；命中即直接返回。
    cache: Arc<Mutex<HashMap<String, String>>>,
    /// 最终目标语言。
    language: Language,
    /// 是否任一腿挂了 shortlist（影响解码速度/质量）。
    has_shortlist: bool,
}

/// 一条可独立解码的模型腿（直连或中转的一段）。
struct Leg {
    engine: EngineSend,
    has_shortlist: bool,
}

impl MtTranslator {
    /// 从模型目录装配。优先 `<root>/<src>-<trg>` 直连；没有则经枢纽 `en` 走两段中转。
    pub fn load(root: &Path, source: Language, target: Language) -> Option<Self> {
        // 1) 直连：<src>-<trg>
        let direct = root.join(format!("{}-{}", source.code(), target.code()));
        if let Some(leg) = Leg::from_dir(&direct, source, target) {
            return Some(Self::assemble(vec![leg], target));
        }

        // 2) 枢纽中转：<src>-<hub> 再 <hub>-<target>；目标就是枢纽时无需中转。
        if target != HUB {
            let first = Leg::from_dir(
                &root.join(format!("{}-{}", source.code(), HUB.code())),
                source,
                HUB,
            );
            let second = Leg::from_dir(
                &root.join(format!("{}-{}", HUB.code(), target.code())),
                HUB,
                target,
            );
            if let (Some(first), Some(second)) = (first, second) {
                info!(
                    src = source.code(),
                    hub = HUB.code(),
                    trg = target.code(),
                    "离线 MT 走枢纽中转"
                );
                return Some(Self::assemble(vec![first, second], target));
            }
        }

        warn!(
            root = %root.display(),
            "{}-{} 无直连模型，枢纽中转腿也不齐，跳过离线翻译",
            source.code(),
            target.code()
        );
        None
    }

    fn assemble(legs: Vec<Leg>, target: Language) -> Self {
        let has_shortlist = legs.iter().any(|leg| leg.has_shortlist);
        Self {
            jobs: Mutex::new(None),
            legs,
            cache: Arc::new(Mutex::new(HashMap::new())),
            language: target,
            has_shortlist,
        }
    }

    /// 当前目标语言。
    pub fn language(&self) -> Language {
        self.language
    }

    /// 是否挂了词汇 shortlist。
    pub fn has_shortlist(&self) -> bool {
        self.has_shortlist
    }
}

impl Leg {
    /// 从单个语言对目录装配一条腿；目录或缺文件、引擎报错均返回 `None`。
    fn from_dir(dir: &Path, src: Language, trg: Language) -> Option<Leg> {
        if !dir.is_dir() {
            return None;
        }
        let pair = format!("{}-{}", src.code(), trg.code());
        let flat = pair.replace('-', "");
        let started = Instant::now();

        let model = first_existing(dir, &[
            format!("model.{pair}.intgemm.alphas.bin"),
            format!("model.{pair}.bin"),
            format!("model.{pair}.intgemm.bin"),
            format!("model.{flat}.intgemm.alphas.bin"),
        ])?;
        let src_vocab = first_existing(dir, &[
            format!("srcvocab.{pair}.spm"),
            format!("srcvocab.{pair}.bin"),
            format!("srcvocab.{flat}.spm"),
            format!("vocab.{pair}.spm"),
            format!("vocab.{flat}.spm"),
        ])?;
        let trg_vocab = first_existing(dir, &[
            format!("trgvocab.{pair}.spm"),
            format!("trgvocab.{pair}.bin"),
            format!("trgvocab.{flat}.spm"),
            format!("vocab.{pair}.spm"),
            format!("vocab.{flat}.spm"),
        ])?;
        info!(dir = %dir.display(), model = %model.display(), "MT 模型文件已定位");

        let engine = Engine::load(model, src_vocab, trg_vocab)
            .map_err(|e| warn!(error = %e, "MT 引擎加载失败"))
            .ok()?;
        let mut engine = EngineSend(engine);

        let shortlist = first_existing(dir, &[
            format!("lex.50.50.{pair}.s2t.bin"),
            format!("lex.50.50.{flat}.s2t.bin"),
        ]);
        let has_shortlist = shortlist.is_some();
        if let Some(lex) = shortlist {
            match std::fs::read(&lex) {
                Ok(bytes) => engine.0 = engine.0.with_shortlist_bytes(&bytes),
                Err(error) => warn!(%error, "MT shortlist 读取失败，按无 shortlist 解码"),
            }
        }

        info!(pair = %pair, shortlist = has_shortlist, load_ms = started.elapsed().as_millis(), "离线 MT 腿已加载");
        Some(Leg { engine, has_shortlist })
    }
}

impl MtTranslator {
    /// 查询一段文本的译文：命中缓存直接返回；未命中本次返回 `None`（标注热路径不解码）。
    pub fn translate(&self, text: &str) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let hit = self.cache.lock().ok()?.get(text).cloned();
        hit.filter(|h| !h.is_empty())
    }

    /// 同步解码一段文本（选词/上屏回查兜底）：先查缓存，未命中在当前线程按腿串联解码。
    /// 设一个总超时上限：整句 MT 超过上限即放弃，回退上屏汉字，不卡死输入。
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
        let start = Instant::now();
        let mut current = text.to_owned();
        for leg in &self.legs {
            if start.elapsed() >= timeout {
                return None;
            }
            let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // `translate_long` 先按句分段，单句超窗口再硬切，避免长整句被上下文窗口
                // 静默截断成空/截断译文；短语/短句与 `translate` 结果一致。
                leg.engine.0.translate_long(&current)
            }));
            current = match decoded {
                Ok(o) => o.trim().to_owned(),
                Err(_) => {
                    warn!(src = text, "MT 解码 panic，已捕获跳过");
                    return None;
                }
            };
            if current.is_empty() {
                return None;
            }
        }
        if start.elapsed() >= timeout {
            return None;
        }
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(text.to_owned(), current.clone());
        }
        Some(current)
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
