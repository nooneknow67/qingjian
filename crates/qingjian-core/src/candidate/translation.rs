use serde::{Deserialize, Serialize};

use super::language::Language;
use super::sense::Sense;

/// 候选词在单一学习语言下的翻译。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Translation {
    /// 译文所属的学习语言。
    pub language: Language,

    /// 释义，按常用程度排序，最多 [`Self::MAX_SENSES`] 条。
    senses: Vec<Sense>,
}

impl Translation {
    /// 释义上限。超出的部分在构造时丢弃，保证候选框不会退化成迷你词典。
    pub const MAX_SENSES: usize = 4;

    /// 候选窗一行最多并列显示的释义条数；多出来的译法在二次选择里展开。
    pub const DISPLAY_SENSES: usize = 2;

    pub fn new(language: Language, mut senses: Vec<Sense>) -> Self {
        senses.truncate(Self::MAX_SENSES);
        Self { language, senses }
    }

    pub fn senses(&self) -> &[Sense] {
        &self.senses
    }

    pub fn senses_mut(&mut self) -> &mut [Sense] {
        &mut self.senses
    }

    /// 候选窗并列显示的前 [`Self::DISPLAY_SENSES`] 条；二次选择用 [`Self::senses`] 全量。
    pub fn display_senses(&self) -> &[Sense] {
        &self.senses[..self.senses.len().min(Self::DISPLAY_SENSES)]
    }

    /// 可供二次选择的译法条数。
    pub fn sense_count(&self) -> usize {
        self.senses.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidate::PartOfSpeech;

    #[test]
    fn keeps_at_most_max_senses() {
        let senses = ["develop", "development", "exploit", "grow", "expand"]
            .into_iter()
            .map(|text| Sense {
                part_of_speech: Some(PartOfSpeech::Verb),
                text: text.to_owned(),
                reading: None,
                pronunciation: None,
                fresh: false,
            })
            .collect();
        let translation = Translation::new(Language::English, senses);
        assert_eq!(translation.senses().len(), Translation::MAX_SENSES);
        assert_eq!(translation.display_senses().len(), Translation::DISPLAY_SENSES);
    }
}
