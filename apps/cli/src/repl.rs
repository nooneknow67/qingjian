//! 交互模式：拼音 → 候选；数字 → 上屏；`:raw` 把上一次输入原样上屏（相当于回车）；`:q` 退出。

use std::io::{self, BufRead, Write};

use qingjian_core::{Candidate, CandidateKind, Engine, Query};

use crate::display;
use crate::error::CliError;

/// 二次选择暂存：被选中的词候选 + 已展开的全量译法。
struct SensePick {
    candidate: Candidate,
    senses: Vec<String>,
}

pub fn run(engine: &mut Engine, limit: usize) -> Result<(), CliError> {
    eprintln!(
        "输入拼音查询候选，输入序号上屏；多义词再输入序号选译法（Esc/回车回退）；:raw 原样上屏；:del N 删候选；:q 退出。"
    );
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut last: Option<Query> = None;
    let mut sense_pick: Option<SensePick> = None;
    loop {
        print!("> ");
        stdout.flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == ":q" || line == ":quit" {
            break;
        }
        // 二次选择进行中：数字选译法，Esc/回车退回候选窗。
        if let Some(pick) = sense_pick.take() {
            match line.parse::<usize>() {
                Ok(n) if n >= 1 && n <= pick.senses.len() => {
                    let sense = n - 1;
                    println!("上屏: {}", engine.commit_translation(&pick.candidate, sense).unwrap_or_else(|| pick.candidate.text.clone()));
                    continue;
                }
                _ => {
                    println!("已退回候选");
                    continue;
                }
            }
        }
        if line == ":raw" {
            last = None;
            println!("原样上屏: {}", engine.take_raw());
            continue;
        }
        if let Some(index) = line
            .strip_prefix(":del ")
            .and_then(|rest| rest.trim().parse::<usize>().ok())
        {
            forget(engine, last.as_ref(), index);
            continue;
        }
        if let Ok(index) = line.parse::<usize>() {
            sense_pick = commit(engine, last.take(), index);
            continue;
        }
        last = display::show(engine, line, limit);
    }
    Ok(())
}

/// 删掉上一次查询的第 `index` 个（从 1 数）候选：用户词整个删、词库词清学习。
fn forget(engine: &mut Engine, last: Option<&Query>, index: usize) {
    match last.and_then(|q| q.candidates.items.get(index.wrapping_sub(1))) {
        Some(candidate) => {
            let forgotten = engine.forget(candidate);
            println!("删除 {}: {forgotten:?}", candidate.text);
        }
        None => println!("没有第 {index} 个候选"),
    }
}

/// 把上一次查询的第 `index` 个（从 1 数）候选上屏。
/// 词/短语有多条译法时不直接上屏，先展开译法列表，返回暂存供二次选择；
/// 整句/生成整句只有单条译文，直接上屏。
fn commit(engine: &mut Engine, last: Option<Query>, index: usize) -> Option<SensePick> {
    let candidate = last.and_then(|q| q.candidates.items.into_iter().nth(index.wrapping_sub(1)));
    let Some(candidate) = candidate else {
        println!("没有第 {index} 个候选");
        return None;
    };
    // 整句/生成整句不参与二次选择。
    if matches!(candidate.kind, CandidateKind::Sentence | CandidateKind::Generated) {
        println!("上屏: {}", engine.commit_maybe_translation(&candidate));
        return None;
    }
    // 取全量译法：候选已标注的那份 + 回查全量。
    let full = candidate
        .translation
        .clone()
        .or_else(|| engine.candidate_translation(&candidate.text));
    let Some(translation) = full else {
        println!("上屏: {}", engine.commit_maybe_translation(&candidate));
        return None;
    };
    let senses: Vec<String> = translation
        .senses()
        .iter()
        .map(|s| s.text.clone())
        .collect();
    if senses.len() <= 1 {
        println!("上屏: {}", engine.commit_maybe_translation(&candidate));
        return None;
    }
    println!("  「{}」的译法：", candidate.text);
    for (n, sense) in senses.iter().enumerate() {
        println!("    {}. {sense}", n + 1);
    }
    Some(SensePick { candidate, senses })
}
