//! The program as its user sees it, on a small invented dataset. Needs FFmpeg, like the program itself.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use expect_test::expect;

/// An empty folder with the dataset where the program looks for it.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("data")).unwrap();
    fs::copy("tests/fixture.json", folder.join("data/releases.json")).unwrap();
    folder
}

/// Runs the program and returns the transcript: the command, everything it printed, and its exit code unless that is 0.
fn frontier(folder: &Path, arguments: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_frontier")).args(arguments.split_whitespace()).current_dir(folder).output().unwrap();
    let [out, err] = [&output.stdout, &output.stderr].map(|bytes| String::from_utf8(bytes.clone()).unwrap());
    let code = if output.status.success() { String::new() } else { format!("[{}]\n", output.status.code().unwrap()) };
    format!("$ frontier {arguments}\n{out}{err}{code}")
}

#[test]
fn check() {
    let folder = folder("check");
    expect![[r#"
        $ frontier check
        10 models from 2024-01-01 to 2025-06-30, 8 with a score
        OpenAI       2
        Anthropic    2
        Google       2
        DeepSeek     2
        Meta         2
        2024         4  a model every 91.5 days
        2025         6  a model every 30.2 days, so far
        $ frontier check --data nowhere.json
        Error: cannot read nowhere.json

        Caused by:
            No such file or directory (os error 2)
        [1]
    "#]]
    .assert_eq(&(frontier(&folder, "check") + &frontier(&folder, "check --data nowhere.json")));
}

#[test]
fn scores() {
    let folder = folder("scores");
    let export = "\u{feff}Rank,Model,eci,Comment\r\n\
        1,Alder 1,120.5,unchanged\r\n\
        2,\"Birch 1 (May 2024)\",118.006,\"rounded, with a \"\"comma\"\"\"\r\n\
        3,Dogwood 1,,no number any more\r\n\
        4,Elm 1,133.337,its first score\r\n\
        5,Alder 2,139,\r\n6,Birch 2,141.5,\r\n7,Dogwood 2,136,\r\n8,Cedar 2,150,\r\n9,Elm 2,144.75,\r\n\
        10,Somebody else,99,\r\n";
    fs::write(folder.join("export.csv"), export).unwrap();
    fs::write(folder.join("other.csv"), "Model,eci\nSomebody else,99\n").unwrap();
    fs::write(folder.join("columns.csv"), "Model,score\nAlder 1,120.5\n").unwrap();

    let refused = ["scores other.csv", "scores columns.csv", "scores export.csv --retrieved-on yesterday"].map(|run| frontier(&folder, run)).concat();
    let before = fs::read_to_string(folder.join("data/releases.json")).unwrap();
    assert_eq!(before, fs::read_to_string("tests/fixture.json").unwrap());
    let accepted = frontier(&folder, "scores export.csv --retrieved-on 2025-08-01");
    let after = fs::read_to_string(folder.join("data/releases.json")).unwrap();
    let changes: String = before.lines().zip(after.lines()).filter(|(a, b)| a != b).map(|(a, b)| format!("-{a}\n+{b}\n")).collect();
    expect![[r#"
        $ frontier scores other.csv
        Error: the export has no model of this dataset; nothing was saved
        [1]
        $ frontier scores columns.csv
        Error: the ECI CSV has no eci column
        [1]
        $ frontier scores export.csv --retrieved-on yesterday
        error: invalid value 'yesterday' for '--retrieved-on <YYYY-MM-DD>': invalid ISO date: yesterday

        For more information, try '--help'.
        [2]
        $ frontier scores export.csv --retrieved-on 2025-08-01
        birch-1: 118.00 -> 118.01
        dogwood-1: 131.25 -> none
        elm-1: none -> 133.34
        8 scores, 3 changed
        not in the export: Dogwood 1
        not mapped to the index: Cedar 1
        -    "retrievedOn": "2025-07-01"
        +    "retrievedOn": "2025-08-01"
        -        "score": 118.0
        +        "score": 118.01
        -        "score": 131.25
        +        "score": null
        -        "score": null
        +        "score": 133.34
    "#]]
    .assert_eq(&(refused + &accepted + &changes));
}

#[test]
fn documents() {
    let folder = folder("documents");
    let block = |name: &str| format!("<!-- {name}:start -->\nout of date\n<!-- {name}:end -->\n");
    fs::create_dir_all(folder.join("docs")).unwrap();
    fs::write(folder.join("README.md"), format!("Before\n\n{}\nBetween\n\n{}{}\nAfter\n", block("summary"), block("years"), block("recent"))).unwrap();
    fs::write(folder.join("docs/methodology.md"), block("unscored")).unwrap();
    let missing = frontier(&folder, "docs");
    fs::write(folder.join("docs/methodology.md"), block("unscored") + "<!-- years:start -->\n<!-- years:end -->\n").unwrap();
    let runs = ["docs --check", "docs", "docs --check", "docs"].map(|run| frontier(&folder, run)).concat();
    let written = ["README.md", "docs/methodology.md"].map(|file| format!("== {file}\n{}", fs::read_to_string(folder.join(file)).unwrap())).concat();
    expect![[r#"
        $ frontier docs
        Error: docs/methodology.md has no block named years
        [1]
        $ frontier docs --check
        Error: out of date: README.md, docs/methodology.md; run `frontier docs`
        [1]
        $ frontier docs
        updated README.md
        updated docs/methodology.md
        $ frontier docs --check
        $ frontier docs
        == README.md
        Before

        <!-- summary:start -->
        **10モデル（2024-01-01〜2025-06-30）**を公式出典付きで収録しています。内訳はOpenAI 2 / Anthropic 2 / Google 2 / DeepSeek 2 / Meta 2。ECIスコアがあるのは8モデル、未採点は2モデルです。
        <!-- summary:end -->

        Between

        <!-- years:start -->
        | 期間 | 日数 | モデル数 | 1モデルあたりの日数 |
        | --- | ---: | ---: | ---: |
        | 2024 | 366 | 4 | 91.5 |
        | 2025-01-01〜2025-06-30 | 181 | 6 | 30.2 |
        <!-- years:end -->
        <!-- recent:start -->
        観測終了日までの365日では7モデル（52.1日に1モデル）、直近90日では2モデル（45.0日に1モデル）です。
        <!-- recent:end -->

        After
        == docs/methodology.md
        <!-- unscored:start -->
        2 of 10 models have no score: Cedar 1 (2024-05-01), Elm 1 (2025-01-15).
        <!-- unscored:end -->
        <!-- years:start -->
        | Observation | Days | Models | Days per model |
        | --- | ---: | ---: | ---: |
        | 2024 | 366 | 4 | 91.5 |
        | 2025-01-01 to 2025-06-30 | 181 | 6 | 30.2 |
        <!-- years:end -->
    "#]].assert_eq(&(missing + &runs + &written));
}

#[test]
fn stills() {
    let folder = folder("stills");
    let runs = ["still 2025-03-03 --draft", "still 30 --portrait --draft --out frames", "still noon"].map(|run| frontier(&folder, run));
    expect![[r#"
        $ frontier still 2025-03-03 --draft
        output/landscape-18.019.png
        $ frontier still 30 --portrait --draft --out frames
        frames/portrait-30.000.png
        $ frontier still noon
        error: invalid value 'noon' for '<WHEN>...': neither a time in seconds nor a date

        For more information, try '--help'.
        [2]
    "#]]
    .assert_eq(&runs.concat());
}

#[test]
fn films() {
    let folder = folder("films");
    let built = frontier(&folder, "build --draft --out preview");
    let mut files: Vec<_> = fs::read_dir(folder.join("preview")).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap() + "\n").collect();
    files.sort();
    // Sizes, loudness and likeness depend on the version of FFmpeg.
    let verified = frontier(&folder, "verify --draft");
    let verified: String = verified.lines().map(|line| line.split(": ").next().unwrap().to_string() + "\n").collect();

    let full_size = frontier(&folder, "verify");
    let data = fs::read_to_string(folder.join("data/releases.json")).unwrap();
    fs::write(folder.join("data/renamed.json"), data.replace("Alder 1", "Alder One")).unwrap();
    let other_film =
        frontier(&folder, "film --portrait --draft --out preview/frontier-portrait.mp4 --data data/renamed.json") + &frontier(&folder, "verify --draft");
    fs::write(folder.join("preview/captions.vtt"), "WEBVTT\n").unwrap();
    let other_text = frontier(&folder, "verify --draft");
    let other_format = frontier(&folder, "score --out score.mp3");
    expect![[r#"
        $ frontier build --draft --out preview
        Manrope.ttf
        OFL.txt
        captions.vtt
        frontier-landscape.mp4
        frontier-portrait.mp4
        index.html
        poster-landscape.png
        poster-portrait.png
        preview.gif
        releases.json
        soundtrack.m4a
        sources.csv
        stats.json
        $ frontier verify --draft
        soundtrack.m4a
        frontier-landscape.mp4
        frontier-portrait.mp4
        preview.gif
        $ frontier verify
        Error: preview/poster-landscape.png has the wrong size
        [1]
        $ frontier film --portrait --draft --out preview/frontier-portrait.mp4 --data data/renamed.json
        $ frontier verify --draft
        Error: frontier-portrait.mp4 was made from other data: 10 models through 2025-06-30, data a39984e13e3cafdf
        [1]
        $ frontier verify --draft
        Error: captions.vtt is out of date
        [1]
        $ frontier score --out score.mp3
        Error: score.mp3: the score is written as .wav or .m4a
        [1]
    "#]]
    .assert_eq(&[built, files.concat(), verified, full_size, other_film, other_text, other_format].concat());
}
