//! 二次开发内置高频口语对照（zh→en）：兜底在随包 `.qj` 表之上、MT 之下。
//!
//! 只收最容易被 MT 直译偏掉的代词、常用动词、语气/疑问词与短口语短语；多义项最多两条，
//! 配合候选二次选择。后续接其他目标语言时，这里按语言分表即可，上层 trait 不变。
//!
//! 条目格式与 TSV 释义表一致：`词\t[词性. ]译文`，`#` 注释行。

use qingjian_core::Language;

use crate::Glossary;

/// 内置高频 zh→en 对照，`\t` 分列；解析失败不阻断启动，退回随包表 + MT。
pub(crate) const SPOKEN_ZH_EN: &str = include_str!("spoken-zh-en.tsv");

/// 把内置口语对照解析成一张随包释义表；空表/解析失败时返回空表。
pub fn spoken_glossary() -> Glossary {
    spoken_glossary_for(Language::English)
}

/// 按目标语言取内置口语对照表。当前仅内置 zh→en；其他语言返回空表，
/// 走随包释义表 + MT 兜底，后续新增 `spoken-zh-<code>.tsv` 在此分表即可，上层不变。
pub fn spoken_glossary_for(language: Language) -> Glossary {
    match language {
        Language::English => match Glossary::parse(Language::English, SPOKEN_ZH_EN) {
            Ok(glossary) => glossary,
            Err(error) => {
                tracing::warn!(%error, "内置中英口语对照表解析失败，跳过");
                Glossary::empty(Language::English)
            }
        },
        other => Glossary::empty(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qingjian_core::Translator;

    #[test]
    fn spoken_entries_parse_and_look_up_common_words() {
        let glossary = spoken_glossary();
        assert!(!glossary.is_empty());
        let nihao = glossary.translate("你好").expect("你好 应有对照");
        let first = nihao.senses()[0].text.as_str();
        assert!(first.starts_with("hello"), "首选应是 hello，实际 {first}");
        assert!(glossary.translate("我").is_some());
        assert!(glossary.translate("没有").is_some());
    }
}
