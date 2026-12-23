//! The hand-checked dataset: schema, validation and derived counts.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};

use crate::calendar::Date;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Dataset {
    pub schema_version: u32,
    pub title: String,
    pub start_date: Date,
    pub end_date: Date,
    pub verified_on: Date,
    pub scope: String,
    pub capability: Index,
    pub labs: Vec<Lab>,
    pub releases: Vec<Release>,
}

/// Where the capability scores come from.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Index {
    pub index: String,
    pub publisher: String,
    pub url: String,
    pub data: String,
    pub license: String,
    pub retrieved_on: Date,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lab {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub id: String,
    pub date: Date,
    pub lab: String,
    pub name: String,
    pub stage: Stage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<Capability>,
    pub sources: Vec<Source>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Release,
    Preview,
}

/// The exact model name in the index, and its score once the index has one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub model: String,
    pub score: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: String,
    pub title: String,
}

impl Release {
    pub fn score(&self) -> Option<f64> {
        self.capability.as_ref()?.score
    }
}

/// Hosts that each lab publishes on. Shared hosts count only inside the lab's own organisation path.
struct Official {
    lab: &'static str,
    hosts: &'static [&'static str],
    paths: &'static [(&'static str, &'static str)],
}

const OFFICIAL: &[Official] = &[
    Official { lab: "openai", hosts: &["openai.com", "help.openai.com", "deploymentsafety.openai.com"], paths: &[] },
    Official { lab: "anthropic", hosts: &["anthropic.com", "www.anthropic.com", "platform.claude.com"], paths: &[] },
    Official {
        lab: "google",
        hosts: &["blog.google", "deepmind.google", "developers.googleblog.com", "ai.google.dev", "cloud.google.com", "gemini.google"],
        paths: &[],
    },
    Official {
        lab: "deepseek",
        hosts: &["api-docs.deepseek.com", "www.deepseek.com", "deepseek.com"],
        paths: &[("github.com", "/deepseek-ai/"), ("huggingface.co", "/deepseek-ai/")],
    },
    Official {
        lab: "meta",
        hosts: &["ai.meta.com", "about.fb.com", "www.llama.com", "llama.com", "research.meta.ai", "dev.meta.ai", "developer.meta.com"],
        paths: &[
            ("github.com", "/meta-llama/"),
            ("github.com", "/facebookresearch/llama/"),
            ("huggingface.co", "/meta-llama/"),
            ("huggingface.co", "/meta-models/"),
        ],
    },
];

pub fn is_official_source(lab: &str, url: &str) -> bool {
    let (Some(official), Some((host, path))) = (OFFICIAL.iter().find(|o| o.lab == lab), split_https(url)) else {
        return false;
    };
    official.hosts.contains(&host)
        || (!path.contains('%')
            && !path.contains("..")
            && official.paths.iter().any(|(h, prefix)| *h == host && path.len() > prefix.len() && path.starts_with(prefix)))
}

/// Host and path of a plain https URL. Credentials, ports and odd characters make it not plain.
fn split_https(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let plain = !host.is_empty() && host.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-');
    let printable = url.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'<' | b'>' | b'\\'));
    (plain && printable).then_some((host, path))
}

impl Dataset {
    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("{} is not a valid dataset", path.display()))
    }

    pub fn parse(json: &str) -> Result<Self> {
        let data: Self = serde_json::from_str(json)?;
        data.validate()?;
        Ok(data)
    }

    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)? + "\n")
    }

    /// Tells one state of the data from another (64-bit FNV-1a of its JSON).
    pub fn fingerprint(&self) -> Result<String> {
        let hash = self.to_json()?.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, byte| (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3));
        Ok(format!("{hash:016x}"))
    }

    pub fn lab(&self, id: &str) -> &Lab {
        self.labs.iter().find(|lab| lab.id == id).expect("validated: every release names a listed lab")
    }

    fn validate(&self) -> Result<()> {
        ensure!(self.schema_version == 3, "unsupported schemaVersion {}", self.schema_version);
        text(&self.title, "title", 600)?;
        text(&self.scope, "scope", 600)?;
        let index = &self.capability;
        for (value, field) in [(&index.index, "index"), (&index.publisher, "publisher"), (&index.license, "license")] {
            text(value, &format!("capability.{field}"), 80)?;
        }
        for (url, field) in [(&index.url, "url"), (&index.data, "data")] {
            ensure!(split_https(url).is_some_and(|(host, _)| host == "epoch.ai"), "capability.{field} must be an https://epoch.ai URL");
        }
        ensure!(self.start_date <= self.end_date, "startDate must not follow endDate");
        ensure!(self.start_date == Date::new_year(self.start_date.year()), "startDate must be January 1: one lap of the ring is whole calendar years");
        ensure!(self.verified_on >= self.end_date, "verifiedOn must cover endDate");
        ensure!(self.end_date.year() - self.start_date.year() < 8, "the film supports at most 8 calendar years");

        ensure!((2..=5).contains(&self.labs.len()), "the film supports two through five labs");
        let mut labs = HashSet::new();
        for lab in &self.labs {
            ensure!(OFFICIAL.iter().any(|o| o.lab == lab.id) && labs.insert(lab.id.as_str()), "unsupported or duplicate lab: {}", lab.id);
            text(&lab.name, "lab name", 40)?;
            ensure!(parse_color(&lab.color).is_some(), "{}: color must be six hex digits", lab.id);
        }

        ensure!(!self.releases.is_empty(), "at least one release is required");
        let (mut ids, mut launches) = (HashSet::new(), HashSet::new());
        let mut previous = self.start_date;
        for release in &self.releases {
            let id = &release.id;
            ensure!(is_slug(id) && ids.insert(id.as_str()), "invalid or duplicate id: {id}");
            text(&release.name, &format!("{id}: name"), 80)?;
            ensure!(labs.contains(release.lab.as_str()), "{id}: unknown lab {}", release.lab);
            ensure!((self.start_date..=self.end_date).contains(&release.date), "{id}: date outside the observation window");
            ensure!(release.date >= previous, "{id}: releases must be in chronological order");
            previous = release.date;
            ensure!(launches.insert((&release.lab, release.date, &release.name)), "{id}: duplicate lab, date and model");
            if let Some(note) = &release.note {
                text(note, &format!("{id}: note"), 600)?;
            }
            if let Some(capability) = &release.capability {
                text(&capability.model, &format!("{id}: capability.model"), 80)?;
                ensure!(capability.score.is_none_or(|s| s > 0.0 && s < 1000.0), "{id}: capability.score must be null or between 0 and 1000");
            }
            ensure!(!release.sources.is_empty(), "{id}: missing sources");
            for source in &release.sources {
                text(&source.title, &format!("{id}: source title"), 600)?;
                ensure!(is_official_source(&release.lab, &source.url), "{id}: not an official source for {}: {}", release.lab, source.url);
            }
        }
        Ok(())
    }

    /// Copies every mapped release's score from Epoch's CSV export.
    pub fn apply_scores(&mut self, csv: &str, retrieved_on: Date) -> Result<ScoreReport> {
        let rows = parse_csv(csv);
        let header = rows.first().ok_or_else(|| anyhow!("the ECI CSV is empty"))?;
        let column = |name: &str| header.iter().position(|h| h == name).ok_or_else(|| anyhow!("the ECI CSV has no {name} column"));
        let (model, eci) = (column("Model")?, column("eci")?);
        let scores: HashMap<&str, f64> = rows[1..]
            .iter()
            .filter_map(|row| Some((row.get(model)?.as_str(), row.get(eci)?.parse::<f64>().ok().filter(|s| s.is_finite())?)))
            .map(|(name, score)| (name, (score * 100.0).round() / 100.0))
            .collect();
        let mut report = ScoreReport::default();
        for release in &mut self.releases {
            let Some(capability) = &mut release.capability else {
                report.unmapped.push(release.name.clone());
                continue;
            };
            let score = scores.get(capability.model.as_str()).copied();
            match score {
                Some(_) => report.found += 1,
                None => report.missing.push(capability.model.clone()),
            }
            if score != capability.score {
                report.changed.push((release.id.clone(), capability.score, score));
            }
            capability.score = score;
        }
        self.capability.retrieved_on = retrieved_on;
        self.validate()?;
        Ok(report)
    }
}

#[derive(Debug, Default)]
pub struct ScoreReport {
    pub found: usize,
    pub changed: Vec<(String, Option<f64>, Option<f64>)>,
    pub missing: Vec<String>,
    pub unmapped: Vec<String>,
}

fn text(value: &str, field: &str, max: usize) -> Result<()> {
    ensure!(!value.trim().is_empty() && value.chars().count() <= max, "{field} must contain 1 to {max} characters");
    Ok(())
}

fn is_slug(id: &str) -> bool {
    !id.is_empty() && id.split('-').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// `#RRGGBB` as sRGB components from 0 to 1.
pub fn parse_color(hex: &str) -> Option<[f32; 3]> {
    let digits = hex.strip_prefix('#').filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some([16, 8, 0].map(|shift| ((value >> shift) & 0xff) as f32 / 255.0))
}

/// RFC 4180 rows, without blank lines.
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut field, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\n' | '\r' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(c),
        }
    }
    row.push(field);
    rows.push(row);
    rows.retain(|r| r.iter().any(|f| !f.is_empty()));
    rows
}

/// One decimal, halves rounded up as readers do: 15.25 is 15.3.
pub fn tenths(value: f64) -> String {
    format!("{:.1}", (10.0 * value).round() / 10.0)
}

/// One calendar year of the observation window.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Year {
    pub year: i32,
    pub start: Date,
    pub end: Date,
    pub observed_days: i32,
    pub models: usize,
    pub partial: bool,
    pub days_per_model: Option<f64>,
}

impl Dataset {
    pub fn years(&self) -> Vec<Year> {
        (self.start_date.year()..=self.end_date.year())
            .map(|year| {
                let last_day = Date::new_year(year + 1).plus_days(-1);
                let start = self.start_date.max(Date::new_year(year));
                let end = self.end_date.min(last_day);
                let observed_days = end.days_since(start) + 1;
                let models = self.releases.iter().filter(|r| r.date.year() == year).count();
                let days_per_model = (models > 0).then(|| f64::from(observed_days) / models as f64);
                Year { year, start, end, observed_days, models, partial: end < last_day, days_per_model }
            })
            .collect()
    }

    /// Days per model over the last 365 days, or over the whole window if it is shorter.
    pub fn pace(&self) -> f64 {
        let days = (self.end_date.days_since(self.start_date) + 1).min(365);
        f64::from(days) / self.models_in_window(self.end_date, days).max(1) as f64
    }

    /// The calendar years covered, as in `2023–2026`.
    pub fn span(&self) -> String {
        let (first, last) = (self.start_date.year(), self.end_date.year());
        if first == last { first.to_string() } else { format!("{first}–{last}") }
    }

    pub fn models_of(&self, lab: &str) -> usize {
        self.releases.iter().filter(|r| r.lab == lab).count()
    }

    /// Models first available in the `days` days that end with `date`.
    pub fn models_in_window(&self, date: Date, days: i32) -> usize {
        self.releases.iter().filter(|r| r.date <= date && r.date > date.plus_days(-days)).count()
    }
}

#[cfg(test)]
pub fn fixture() -> Dataset {
    Dataset::parse(include_str!("../tests/fixture.json")).expect("a valid fixture")
}

#[cfg(test)]
mod tests {
    use expect_test::expect;
    use serde_json::{Value, json};

    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixture.json");

    #[test]
    fn saving_changes_nothing() {
        for json in [FIXTURE, include_str!("../data/releases.json")] {
            assert!(Dataset::parse(json).unwrap().to_json().unwrap() == json);
        }
    }

    #[test]
    fn refusals() {
        let source = json!({ "url": "https://www.anthropic.com/news/birch-1", "title": "Birch 1" });
        let twin = json!({ "id": "birch-1b", "date": "2024-05-01", "lab": "anthropic", "name": "Birch 1", "stage": "release", "sources": [source] });
        let cases = [
            ("/schemaVersion", json!(2)),
            ("/title", json!(" ")),
            ("/capability/data", json!("https://epoch.example/eci.csv")),
            ("/startDate", json!("2024-01-02")),
            ("/startDate", json!("2016-01-01")),
            ("/endDate", json!("2023-12-31")),
            ("/verifiedOn", json!("2025-06-29")),
            ("/labs", json!([])),
            ("/labs/1/id", json!("openai")),
            ("/labs/1/id", json!("unknown")),
            ("/labs/1/color", json!("teal")),
            ("/releases", json!([])),
            ("/releases/1/id", json!("alder-1")),
            ("/releases/1/id", json!("Birch 1")),
            ("/releases/1/name", json!("B".repeat(81))),
            ("/releases/1/lab", json!("unknown")),
            ("/releases/1/date", json!("2024-04-31")),
            ("/releases/1/date", json!("2025-07-01")),
            ("/releases/1/date", json!("2024-02-09")),
            ("/releases/2", twin),
            ("/releases/1/stage", json!("beta")),
            ("/releases/1/capability/score", json!(0)),
            ("/releases/1/capability/rank", json!(1)),
            ("/releases/1/sources", json!([])),
            ("/releases/1/sources/0/url", json!("https://example.com/birch-1")),
        ];
        let report = cases.map(|(place, value)| {
            let mut data: Value = serde_json::from_str(FIXTURE).unwrap();
            let (parent, field) = place.rsplit_once('/').unwrap();
            match data.pointer_mut(parent).unwrap() {
                Value::Array(list) => list[field.parse::<usize>().unwrap()] = value,
                object => object[field] = value,
            }
            let error = Dataset::parse(&data.to_string()).unwrap_err().to_string();
            // Where in the file a syntax error stands is of no interest here.
            format!("{place}: {}\n", error.split(" at line ").next().unwrap())
        });
        expect![[r#"
            /schemaVersion: unsupported schemaVersion 2
            /title: title must contain 1 to 600 characters
            /capability/data: capability.data must be an https://epoch.ai URL
            /startDate: startDate must be January 1: one lap of the ring is whole calendar years
            /startDate: the film supports at most 8 calendar years
            /endDate: startDate must not follow endDate
            /verifiedOn: verifiedOn must cover endDate
            /labs: the film supports two through five labs
            /labs/1/id: unsupported or duplicate lab: openai
            /labs/1/id: unsupported or duplicate lab: unknown
            /labs/1/color: anthropic: color must be six hex digits
            /releases: at least one release is required
            /releases/1/id: invalid or duplicate id: alder-1
            /releases/1/id: invalid or duplicate id: Birch 1
            /releases/1/name: birch-1: name must contain 1 to 80 characters
            /releases/1/lab: birch-1: unknown lab unknown
            /releases/1/date: invalid ISO date: 2024-04-31
            /releases/1/date: birch-1: date outside the observation window
            /releases/1/date: birch-1: releases must be in chronological order
            /releases/2: birch-1b: duplicate lab, date and model
            /releases/1/stage: unknown variant `beta`, expected `release` or `preview`
            /releases/1/capability/score: birch-1: capability.score must be null or between 0 and 1000
            /releases/1/capability/rank: unknown field `rank`, expected `model` or `score`
            /releases/1/sources: birch-1: missing sources
            /releases/1/sources/0/url: birch-1: not an official source for anthropic: https://example.com/birch-1
        "#]]
        .assert_eq(&report.concat());
    }

    #[test]
    fn official_sources() {
        let cases = [
            ("openai", "https://openai.com/index/alder"),
            ("openai", "http://openai.com/index/alder"),
            ("openai", "https://www.anthropic.com/news/birch"),
            ("openai", "https://openai.com.example.com/index/alder"),
            ("openai", "https://openai.com@example.com/index/alder"),
            ("openai", "https://openai.com:8443/index/alder"),
            ("openai", "https://openai.com/\"><script>"),
            ("deepseek", "https://github.com/deepseek-ai/dogwood"),
            ("deepseek", "https://github.com/deepseek-ai/"),
            ("deepseek", "https://github.com/deepseek-ai-fans/dogwood"),
            ("deepseek", "https://github.com/deepseek-ai/../fans/dogwood"),
            ("deepseek", "https://huggingface.co/deepseek-ai/%2e%2e/dogwood"),
            ("meta", "https://huggingface.co/deepseek-ai/dogwood"),
            ("unknown", "https://openai.com/index/alder"),
        ];
        let verdicts = cases.map(|(lab, url)| format!("{:<4}{lab:<9} {url}\n", if is_official_source(lab, url) { "yes" } else { "no" }));
        expect![[r#"
            yes openai    https://openai.com/index/alder
            no  openai    http://openai.com/index/alder
            no  openai    https://www.anthropic.com/news/birch
            no  openai    https://openai.com.example.com/index/alder
            no  openai    https://openai.com@example.com/index/alder
            no  openai    https://openai.com:8443/index/alder
            no  openai    https://openai.com/"><script>
            yes deepseek  https://github.com/deepseek-ai/dogwood
            no  deepseek  https://github.com/deepseek-ai/
            no  deepseek  https://github.com/deepseek-ai-fans/dogwood
            no  deepseek  https://github.com/deepseek-ai/../fans/dogwood
            no  deepseek  https://huggingface.co/deepseek-ai/%2e%2e/dogwood
            no  meta      https://huggingface.co/deepseek-ai/dogwood
            no  unknown   https://openai.com/index/alder
        "#]]
        .assert_eq(&verdicts.concat());
    }
}
