use crate::candidate::{Language, Translation};

/// 候选翻译 annotation 的提供方。实现必须是纯查表级别的开销，不能做网络请求。
pub trait Translator: Send {
    /// 当前学习语言。
    fn language(&self) -> Language;

    /// 查不到返回 `None`，候选框那一行留空。
    fn translate(&self, text: &str) -> Option<Translation>;

    /// 释义兜底从云端写好了一条释义：记进个人释义表，下次 [`Self::translate`] 查得到。只查随包表的实现留空即可。
    fn learn(&mut self, _word: &str, _translation: Translation) {}

    /// 把个人释义表落盘；失败只记日志。
    fn flush(&mut self) {}

    /// 阻塞等待一段文本的译文（选词/上屏回查用）；缺省直接退回 [`Self::translate`]。
    /// 后台异步预翻译的后端可覆写：缓存未就绪时短暂等待，超时返回 `None`。
    fn translate_blocking(&self, _text: &str) -> Option<Translation> {
        self.translate(_text)
    }

    /// 取该词的全部候选译法（含多义词）；二次选择展开用。缺省退回 [`Self::translate`]，
    /// 词典实现可在不截断释义条数的前提下返回全量译法。
    fn senses_all(&self, text: &str) -> Option<Translation> {
        self.translate(text)
    }
}

/// 不做翻译。
#[derive(Debug, Clone, Copy, Default)]
pub struct NoTranslator;

impl Translator for NoTranslator {
    fn language(&self) -> Language {
        Language::Chinese
    }

    fn translate(&self, _text: &str) -> Option<Translation> {
        None
    }
}
