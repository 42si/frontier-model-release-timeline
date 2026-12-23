//! The published texts: source ledger, captions, statistics and the page that holds them together.

use serde::Serialize;

use crate::calendar::Date;
use crate::data::{Dataset, Release, Stage, Year, tenths};
use crate::script::Script;
use crate::timeline::{OPENING, Timeline};

/// Where the code lives.
pub const REPOSITORY: &str = "https://github.com/42si/frontier-model-release-timeline";

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// Every model with its evidence, all fields quoted.
pub fn sources_csv(data: &Dataset) -> String {
    let header = ["date", "lab", "model", "stage", "eci_model", "eci", "official_sources", "note"].map(String::from);
    let rows = data.releases.iter().map(|r| {
        [
            r.date.to_string(),
            r.lab.clone(),
            r.name.clone(),
            if r.stage == Stage::Preview { "preview" } else { "release" }.into(),
            r.capability.as_ref().map_or_else(String::new, |c| c.model.clone()),
            r.score().map_or_else(String::new, |s| s.to_string()),
            r.sources.iter().map(|s| s.url.as_str()).collect::<Vec<_>>().join(" "),
            r.note.clone().unwrap_or_default(),
        ]
    });
    std::iter::once(header).chain(rows).map(|row| row.map(|field| format!("\"{}\"", field.replace('"', "\"\""))).join(",") + "\n").collect()
}

/// WebVTT: the film's own sentences, and between them one cue a month with its models and their scores.
pub fn captions(data: &Dataset, timeline: &Timeline) -> String {
    let script = Script::new(data);
    let mut cues: Vec<(f64, f64, String)> = script.opening.iter().zip(OPENING).map(|(line, (from, to))| (from, to, line.clone())).collect();

    let month = |r: &Release| (r.date.ymd().0, r.date.ymd().1);
    for models in data.releases.chunk_by(|a, b| month(a) == month(b)) {
        let (year, number) = month(&models[0]);
        let first = Date::from_ymd(year, number, 1).expect("first of a month");
        let next = first.plus_days(31);
        let next = Date::from_ymd(next.ymd().0, next.ymd().1, 1).expect("first of a month");
        let names: Vec<String> = models.iter().map(|r| format!("{} ({})", r.name, r.score().map_or("no ECI".into(), |s| format!("ECI {s:.0}")))).collect();
        cues.push((
            timeline.time_of(first),
            timeline.time_of(next).min(timeline.stop),
            format!("{} {year}: {}", MONTHS[number as usize - 1], names.join(", ")),
        ));
    }

    let ending = &timeline.ending;
    let [question, answer] = ending.closing;
    let figures: Vec<String> = data.years().iter().filter_map(|y| Some(format!("{}: {}", y.year, y.days_per_model?.round()))).collect();
    cues.push((ending.years, question - 0.2, format!("Days per model. {}", figures.join(", "))));
    for (line, (from, to)) in script.closing.iter().zip([(question, answer), (answer, ending.title)]) {
        cues.push((from, to - 0.05, line.clone()));
    }
    cues.push((ending.title + 0.5, timeline.duration, format!("{}. {}.", script.title, script.credits.join(". "))));

    let stamp = |time: f64| {
        let ms = (time * 1000.0).round() as u64;
        format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
    };
    let cues: Vec<String> = cues.iter().map(|(from, to, text)| format!("{} --> {}\n{text}\n", stamp(*from), stamp(*to))).collect();
    format!("WEBVTT\n\n{}", cues.join("\n"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Statistics {
    start_date: Date,
    end_date: Date,
    models: usize,
    scored: usize,
    labs: Vec<LabCount>,
    years: Vec<Year>,
    /// The windows that end on the last day.
    trailing: Vec<Trailing>,
}

#[derive(Serialize)]
struct LabCount {
    lab: String,
    models: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Trailing {
    days: i32,
    models: usize,
    days_per_model: Option<f64>,
}

pub fn statistics(data: &Dataset) -> String {
    let trailing = [30, 90, 365].map(|days| {
        let models = data.models_in_window(data.end_date, days);
        Trailing { days, models, days_per_model: (models > 0).then(|| f64::from(days) / models as f64) }
    });
    let statistics = Statistics {
        start_date: data.start_date,
        end_date: data.end_date,
        models: data.releases.len(),
        scored: data.releases.iter().filter(|r| r.score().is_some()).count(),
        labs: data.labs.iter().map(|lab| LabCount { lab: lab.id.clone(), models: data.models_of(&lab.id) }).collect(),
        years: data.years(),
        trailing: trailing.into(),
    };
    serde_json::to_string_pretty(&statistics).expect("plain values") + "\n"
}

/// The page next to the films: player, figures and the ledger as a table.
pub fn page(data: &Dataset) -> String {
    let link = |url: &str, text: &str| format!(r#"<a href="{}">{}</a>"#, escape(url), escape(text));
    let years: String = data
        .years()
        .iter()
        .map(|y| {
            let label = if y.partial { format!("{}, so far", y.year) } else { y.year.to_string() };
            let pace = y.days_per_model.map_or("–".into(), tenths);
            format!("<tr><th scope=\"row\">{label}</th><td>{}</td><td>{}</td><td>{pace}</td></tr>\n", y.observed_days, y.models)
        })
        .collect();
    let labs: String = data
        .labs
        .iter()
        .map(|lab| format!("<li><i style=\"background:{}\"></i>{} <span>{}</span></li>\n", lab.color, escape(&lab.name), data.models_of(&lab.id)))
        .collect();
    let ledger: String = data
        .releases
        .iter()
        .rev()
        .map(|r| {
            let lab = data.lab(&r.lab);
            let preview = if r.stage == Stage::Preview { " <small>preview</small>" } else { "" };
            let note = r.note.as_ref().map_or_else(String::new, |n| format!("<p>{}</p>", escape(n)));
            let sources: Vec<String> = r.sources.iter().map(|s| link(&s.url, &s.title)).collect();
            format!(
                "<tr><td>{}</td><td><i style=\"background:{}\"></i>{}</td><td>{}{preview}{note}</td><td>{}</td><td>{}</td></tr>\n",
                r.date,
                lab.color,
                escape(&lab.name),
                escape(&r.name),
                r.score().map_or("–".into(), tenths),
                sources.join("<br>")
            )
        })
        .collect();
    let index = &data.capability;
    let scored = data.releases.iter().filter(|r| r.score().is_some()).count();
    fill(
        include_str!("page.html"),
        &[
            ("title", escape(&data.title)),
            ("models", data.releases.len().to_string()),
            ("span", data.span()),
            ("end", data.end_date.to_string()),
            ("scope", escape(&data.scope)),
            ("years", years),
            ("labs", labs),
            ("ledger", ledger),
            ("scored", scored.to_string()),
            ("index", link(&index.url, &index.index)),
            ("index-data", link(&index.data, "CSV export")),
            ("publisher", escape(&index.publisher)),
            ("license", escape(&index.license)),
            ("retrieved", index.retrieved_on.to_string()),
            ("repository", REPOSITORY.into()),
        ],
    )
}

/// Replaces every `{{name}}`. A name without a value, or a value without a place, is a mistake in the template.
fn fill(template: &str, values: &[(&str, String)]) -> String {
    let mut page = template.to_string();
    for (name, value) in values {
        let place = format!("{{{{{name}}}}}");
        assert!(template.contains(&place), "the page has no {place}");
        page = page.replace(&place, value);
    }
    assert!(!template.split("{{").skip(1).any(|rest| !values.iter().any(|(name, _)| rest.starts_with(&format!("{name}}}}}")))), "unfilled place in the page");
    page
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use expect_test::{expect, expect_file};

    use super::*;
    use crate::data::fixture;

    #[test]
    fn every_model_with_its_sources() {
        expect![[r#"
            "date","lab","model","stage","eci_model","eci","official_sources","note"
            "2024-02-10","openai","Alder 1","release","Alder 1","120.5","https://openai.com/alder-1",""
            "2024-05-01","anthropic","Birch 1","release","Birch 1 (May 2024)","118","https://www.anthropic.com/news/birch-1",""
            "2024-05-01","google","Cedar 1","preview","","","https://blog.google/cedar-1 https://ai.google.dev/changelog","A ""preview"", without a score."
            "2024-11-20","deepseek","Dogwood 1","release","Dogwood 1","131.25","https://huggingface.co/deepseek-ai/dogwood-1",""
            "2025-01-15","meta","Elm 1","release","Elm 1","","https://ai.meta.com/blog/elm-1",""
            "2025-03-03","openai","Alder 2","release","Alder 2","139","https://openai.com/alder-2",""
            "2025-03-03","anthropic","Birch 2","release","Birch 2","141.5","https://www.anthropic.com/news/birch-2",""
            "2025-03-03","deepseek","Dogwood 2","release","Dogwood 2","136","https://github.com/deepseek-ai/dogwood",""
            "2025-06-21","google","Cedar 2","release","Cedar 2","150","https://blog.google/cedar-2",""
            "2025-06-30","meta","Elm 2","release","Elm 2","144.75","https://ai.meta.com/blog/elm-2",""
        "#]]
        .assert_eq(&sources_csv(&fixture()));
    }

    #[test]
    fn subtitles() {
        let data = fixture();
        expect![[r#"
            WEBVTT

            00:00:00.300 --> 00:00:02.500
            Five labs. Two years. 10 frontier models.

            00:00:02.500 --> 00:00:05.800
            One second is one month.

            00:00:05.018 --> 00:00:05.970
            February 2024: Alder 1 (ECI 120)

            00:00:07.973 --> 00:00:08.990
            May 2024: Birch 1 (ECI 118), Cedar 1 (no ECI)

            00:00:14.014 --> 00:00:14.999
            November 2024: Dogwood 1 (ECI 131)

            00:00:16.016 --> 00:00:17.034
            January 2025: Elm 1 (no ECI)

            00:00:17.953 --> 00:00:18.971
            March 2025: Alder 2 (ECI 139), Birch 2 (ECI 142), Dogwood 2 (ECI 136)

            00:00:20.974 --> 00:00:21.959
            June 2025: Cedar 2 (ECI 150), Elm 2 (ECI 145)

            00:00:24.000 --> 00:00:27.300
            Days per model. 2024: 92, 2025: 30

            00:00:27.500 --> 00:00:29.950
            At this pace, the next one is 52 days away.

            00:00:30.000 --> 00:00:33.950
            It may already be here.

            00:00:34.500 --> 00:00:40.000
            TEST RIG. 10 frontier AI models, 2024–2025. Dates: official announcements. Beam height: Epoch Capabilities Index (ECI), Epoch AI, CC BY 4.0.
        "#]]
        .assert_eq(&captions(&data, &Timeline::new(&data)));
    }

    #[test]
    fn page_and_statistics() {
        expect_file!["../tests/ledger/index.html"].assert_eq(&page(&fixture()));
        expect_file!["../tests/ledger/stats.json"].assert_eq(&statistics(&fixture()));
    }

    #[test]
    fn one_year_one_day() {
        let mut data = fixture();
        data.labs.truncate(2);
        data.releases.truncate(1);
        data.end_date = data.start_date;
        let script = Script::new(&data);
        expect![[r#"
            Two labs. One year. 1 frontier model.
            One second is one month.
            At this pace, the next one is 1 day away.
            It may already be here.
            TEST RIG
            1 frontier AI model, 2024
            Dates: official announcements
            Beam height: Epoch Capabilities Index (ECI), Epoch AI, CC BY 4.0"#]]
        .assert_eq(&[&script.opening[..], &script.closing, &[script.title], &script.credits].concat().join("\n"));
    }
}
