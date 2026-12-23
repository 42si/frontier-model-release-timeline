//! Renders the release calendar of frontier AI models as a film: picture, score and source ledger from one JSON file.

mod bench;
mod calendar;
mod data;
mod docs;
mod ease;
mod encode;
mod film;
mod ledger;
mod publish;
mod score;
mod script;
mod timeline;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::str::FromStr;

use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use rayon::prelude::*;

use calendar::Date;
use data::Dataset;
use film::camera::Shape;
use film::{Darkroom, Film};
use timeline::Timeline;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// The dataset
    #[arg(long, global = true, value_name = "FILE", default_value = "data/releases.json")]
    data: PathBuf,
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Validate the dataset and print what it holds
    Check,
    /// Copy the capability scores from Epoch's CSV export into the dataset
    Scores {
        /// A saved export; without it the current one is downloaded with curl
        csv: Option<PathBuf>,
        /// Day on which the export was downloaded, if not today (UTC)
        #[arg(long, value_name = "YYYY-MM-DD")]
        retrieved_on: Option<Date>,
    },
    /// Rewrite the numbers that the documents quote from the dataset
    Docs {
        /// Only report documents that are out of date
        #[arg(long)]
        check: bool,
    },
    /// Draw single frames as PNG
    Still {
        /// Film times in seconds, or calendar dates (YYYY-MM-DD)
        #[arg(required = true)]
        when: Vec<When>,
        #[arg(long)]
        portrait: bool,
        /// Half the size
        #[arg(long)]
        draft: bool,
        #[arg(long, value_name = "FOLDER", default_value = "output")]
        out: PathBuf,
    },
    /// Synthesise the score
    Score {
        /// A .wav or .m4a file
        #[arg(long, value_name = "FILE", default_value = "output/score.wav")]
        out: PathBuf,
    },
    /// Render the film with its score
    Film {
        #[arg(long)]
        portrait: bool,
        /// Half the size, half the frame rate
        #[arg(long)]
        draft: bool,
        #[arg(long, value_name = "FILE", default_value = "output/film.mp4")]
        out: PathBuf,
    },
    /// Make everything that is published: both films, posters, soundtrack, captions, ledger and page
    Build {
        #[arg(long)]
        draft: bool,
        #[arg(long, value_name = "FOLDER", default_value = "output/preview")]
        out: PathBuf,
    },
    /// Compare published files with what the current code makes of the dataset
    Verify {
        #[arg(long)]
        draft: bool,
        #[arg(long, value_name = "FOLDER", default_value = "preview")]
        out: PathBuf,
    },
    /// Measure the SIMD kernels against the plain ones
    Bench,
}

#[derive(Clone, Copy)]
enum When {
    Second(f64),
    Day(Date),
}

impl FromStr for When {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        match (text.parse(), text.parse()) {
            (Ok(date), _) => Ok(Self::Day(date)),
            (_, Ok(second)) => Ok(Self::Second(second)),
            _ => Err("neither a time in seconds nor a date".into()),
        }
    }
}

fn shape(portrait: bool) -> Shape {
    if portrait { Shape::Portrait } else { Shape::Landscape }
}

fn folder_of(file: &Path) -> Result<()> {
    Ok(fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut data = Dataset::load(&cli.data)?;
    let timeline = Timeline::new(&data);
    match cli.task {
        Task::Check => check(&data),
        Task::Scores { csv, retrieved_on } => scores(&mut data, csv.as_deref(), retrieved_on.unwrap_or_else(Date::today), &cli.data)?,
        Task::Docs { check: true } => docs::check(&data, Path::new("."))?,
        Task::Docs { check: false } => docs::sync(&data, Path::new("."), true)?.iter().for_each(|file| println!("updated {file}")),
        Task::Still { when, portrait, draft, out } => {
            fs::create_dir_all(&out)?;
            let film = Film::new(&data, &timeline, publish::format(shape(portrait), draft))?;
            when.into_par_iter().try_for_each_init(
                || Darkroom::new(film.format),
                |room, when| {
                    let time = match when {
                        When::Second(time) => time,
                        When::Day(date) => timeline.time_of(date),
                    };
                    film.frame(time, room);
                    let file = out.join(format!("{}-{time:06.3}.png", if portrait { "portrait" } else { "landscape" }));
                    encode::still(&room.light, &file)?;
                    println!("{}", file.display());
                    Ok::<(), anyhow::Error>(())
                },
            )?;
        }
        Task::Score { out } => {
            folder_of(&out)?;
            encode::sound(&score::soundtrack(&data, &timeline)?, &out)?;
        }
        Task::Film { portrait, draft, out } => {
            folder_of(&out)?;
            let sound = std::env::temp_dir().join(format!("frontier-{}.m4a", process::id()));
            encode::sound(&score::soundtrack(&data, &timeline)?, &sound)?;
            let made = publish::film(&data, &timeline, shape(portrait), draft, &sound, &out);
            fs::remove_file(&sound)?;
            made?;
        }
        Task::Build { draft, out } => publish::build(&data, &timeline, draft, &out)?,
        Task::Verify { draft, out } => publish::verify(&data, &timeline, draft, &out)?.iter().for_each(|line| println!("{line}")),
        Task::Bench => bench::run(&data, &timeline)?,
    }
    Ok(())
}

fn check(data: &Dataset) {
    let scored = data.releases.iter().filter(|r| r.score().is_some()).count();
    println!("{} models from {} to {}, {scored} with a score", data.releases.len(), data.start_date, data.end_date);
    for lab in &data.labs {
        println!("{:<10} {:>3}", lab.name, data.models_of(&lab.id));
    }
    for year in data.years() {
        let pace = year.days_per_model.map_or("no model".into(), |days| format!("a model every {} days", data::tenths(days)));
        println!("{:<10} {:>3}  {pace}{}", year.year, year.models, if year.partial { ", so far" } else { "" });
    }
}

fn scores(data: &mut Dataset, csv: Option<&Path>, retrieved_on: Date, file: &Path) -> Result<()> {
    let export = match csv {
        Some(csv) => fs::read_to_string(csv).with_context(|| format!("cannot read {}", csv.display()))?,
        None => {
            let download = Command::new("curl").args(["-fsSL", &data.capability.data]).output().context("curl does not start")?;
            ensure!(download.status.success(), "curl: {}", String::from_utf8_lossy(&download.stderr).trim());
            String::from_utf8(download.stdout)?
        }
    };
    let report = data.apply_scores(&export, retrieved_on)?;
    if report.found == 0 {
        bail!("the export has no model of this dataset; nothing was saved");
    }
    fs::write(file, data.to_json()?)?;
    let shown = |score: Option<f64>| score.map_or("none".into(), |s| format!("{s:.2}"));
    for (id, before, after) in &report.changed {
        println!("{id}: {} -> {}", shown(*before), shown(*after));
    }
    println!("{} scores, {} changed", report.found, report.changed.len());
    println!("not in the export: {}", report.missing.join(", "));
    println!("not mapped to the index: {}", report.unmapped.join(", "));
    Ok(())
}
