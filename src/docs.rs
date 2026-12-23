//! Numbers that the documents quote from the dataset, kept between `<!-- name:start -->` and `<!-- name:end -->`.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::data::{Dataset, tenths};

const DOCUMENTS: [&str; 2] = ["README.md", "docs/methodology.md"];

/// Each block with its place: the README is written in Japanese, the methodology in English.
fn blocks(data: &Dataset) -> [(&'static str, &'static str, String); 5] {
    let years = data.years();
    let unscored: Vec<String> = data.releases.iter().filter(|r| r.score().is_none()).map(|r| format!("{} ({})", r.name, r.date)).collect();
    let (total, missing) = (data.releases.len(), unscored.len());
    let labs: Vec<String> = data.labs.iter().map(|lab| format!("{} {}", lab.name, data.models_of(&lab.id))).collect();
    let table = |header: &str, to: &str| {
        let rows = years.iter().map(|y| {
            let label = if y.partial { format!("{}{to}{}", y.start, y.end) } else { y.year.to_string() };
            format!("| {label} | {} | {} | {} |", y.observed_days, y.models, y.days_per_model.map_or("–".into(), tenths))
        });
        format!("{header}\n| --- | ---: | ---: | ---: |\n{}", rows.collect::<Vec<_>>().join("\n"))
    };
    let recent = |days: i32| {
        let models = data.models_in_window(data.end_date, days);
        format!("{models}モデル（{}日に1モデル）", tenths(f64::from(days) / models as f64))
    };
    [
        (
            "README.md",
            "summary",
            format!(
                "**{total}モデル（{}〜{}）**を公式出典付きで収録しています。内訳は{}。ECIスコアがあるのは{}モデル、未採点は{missing}モデルです。",
                data.start_date,
                data.end_date,
                labs.join(" / "),
                total - missing
            ),
        ),
        ("README.md", "years", table("| 期間 | 日数 | モデル数 | 1モデルあたりの日数 |", "〜")),
        ("README.md", "recent", format!("観測終了日までの365日では{}、直近90日では{}です。", recent(365), recent(90))),
        ("docs/methodology.md", "unscored", format!("{missing} of {total} models have no score: {}.", unscored.join(", "))),
        ("docs/methodology.md", "years", table("| Observation | Days | Models | Days per model |", " to ")),
    ]
}

/// Brings the documents under `root` up to date and returns those that were not. `write` decides whether they are saved.
pub fn sync(data: &Dataset, root: &Path, write: bool) -> Result<Vec<&'static str>> {
    let blocks = blocks(data);
    let mut stale = Vec::new();
    for document in DOCUMENTS {
        let path = root.join(document);
        let before = fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let mut after = before.clone();
        for (_, name, text) in blocks.iter().filter(|b| b.0 == document) {
            after = replace(&after, name, text).with_context(|| format!("{document} has no block named {name}"))?;
        }
        if after != before {
            stale.push((document, path, after));
        }
    }
    // Nothing is written unless every block has its place.
    if write {
        for (_, path, text) in &stale {
            fs::write(path, text)?;
        }
    }
    Ok(stale.into_iter().map(|(document, ..)| document).collect())
}

fn replace(document: &str, name: &str, text: &str) -> Option<String> {
    let (start, end) = (format!("<!-- {name}:start -->\n"), format!("\n<!-- {name}:end -->"));
    let from = document.find(&start)? + start.len();
    let to = from - 1 + document[from - 1..].find(&end)?;
    Some(format!("{}{text}{}", &document[..from], &document[to..]))
}

pub fn check(data: &Dataset, root: &Path) -> Result<()> {
    let stale = sync(data, root, false)?;
    ensure!(stale.is_empty(), "out of date: {}; run `frontier docs`", stale.join(", "));
    Ok(())
}
