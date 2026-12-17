use qingjian_core::{Language, Sense, Translation, Translator};

use crate::{Glossary, MtTranslator, PersonalGlossary, spoken_glossary_for};

/// 随包释义表 + 个人释义表叠成一个译者：个人表优先（用户手改过的、云端兜底写的），查不到再查随包表；
/// 释义兜底学到的释义写进个人表，flush 时落盘。
///
/// 二次开发：词典两级都没命中时，可选挂一个离线 MT 引擎兜底整句/未收录词（[`MtTranslator`]）。
/// 内置口语对照表（[`spoken_glossary`]）夹在个人表与随包表之间，纠正 MT 对高频口语的直译偏差。
pub struct LayeredTranslator {
    /// 个人释义表。
    personal: PersonalGlossary,

    /// 内置高频口语对照。
    spoken: Glossary,

    /// 随包释义表。
    bundled: Glossary,

    /// 离线机器翻译兜底；没有模型文件时为 `None`。
    mt: Option<MtTranslator>,
}

impl LayeredTranslator {
    pub fn new(bundled: Glossary, personal: PersonalGlossary) -> Self {
        Self {
            personal,
            spoken: spoken_glossary_for(Language::English),
            bundled,
            mt: None,
        }
    }

    /// 按目标语言切换内置口语对照表（启动装配 / 热加载换语言时调用）。
    pub fn select_spoken(&mut self, language: Language) {
        self.spoken = spoken_glossary_for(language);
    }

    /// 合并一张对照表到内置口语表：同词追加译法（截断到上限）；用于后续按目标语言扩充对照。
    pub fn merge_spoken(&mut self, language: Language, source: &str) -> usize {
        let extra = match Glossary::parse(language, source) {
            Ok(glossary) => glossary,
            Err(error) => {
                tracing::warn!(%error, "合并对照表解析失败，跳过");
                return 0;
            }
        };
        let count = extra.len();
        for word in extra.words() {
            if let Some(addition) = extra.translate(word) {
                self.spoken.merge(word, addition);
            }
        }
        count
    }

    /// 挂上离线 MT 兜底引擎。
    pub fn set_mt(&mut self, mt: Option<MtTranslator>) {
        self.mt = mt;
    }

    /// 随包释义表的条数。
    pub fn len(&self) -> usize {
        self.bundled.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bundled.is_empty()
    }

    /// 个人释义表的条数。
    pub fn personal_len(&self) -> usize {
        self.personal.len()
    }
}

impl Translator for LayeredTranslator {
    fn language(&self) -> Language {
        Translator::language(&self.bundled)
    }

    fn translate(&self, text: &str) -> Option<Translation> {
        self.personal
            .translate(text)
            .or_else(|| self.spoken.translate(text))
            .or_else(|| self.bundled.translate(text))
            .or_else(|| {
                // MT 只兜底多字词/短语/整句；单字（尤其生僻字）走整句模型只会产出
                // 噪音拼音/字节占位，且逐条解码拖慢候选生成，单字留给词典/个人表。
                if text.chars().count() <= 1 {
                    return None;
                }
                self.mt.as_ref()?.translate_translation(text)
            })
    }

    fn translate_blocking(&self, text: &str) -> Option<Translation> {
        self.personal
            .translate(text)
            .or_else(|| self.spoken.translate(text))
            .or_else(|| self.bundled.translate(text))
            .or_else(|| {
                if text.chars().count() <= 1 {
                    return None;
                }
                let mt = self.mt.as_ref()?;
                const WAIT: std::time::Duration = std::time::Duration::from_millis(1000);
                let translated = mt.translate_blocking(text, WAIT)?;
                Some(Translation::new(
                    mt.language(),
                    vec![Sense {
                        part_of_speech: None,
                        text: translated,
                        reading: None,
                        pronunciation: None,
                        fresh: false,
                    }],
                ))
            })
    }

    /// 二次选择展开用：个人表优先，其次随包表全量译法；MT 兜底只给单条。
    fn senses_all(&self, text: &str) -> Option<Translation> {
        self.personal
            .translate(text)
            .or_else(|| self.spoken.senses_all(text))
            .or_else(|| self.bundled.senses_all(text))
            .or_else(|| self.translate_blocking(text))
    }

    fn learn(&mut self, word: &str, translation: Translation) {
        self.personal.insert(word, translation);
    }

    fn flush(&mut self) {
        if let Err(error) = self.personal.save() {
            tracing::warn!(%error, "个人释义表保存失败");
        }
    }
}
