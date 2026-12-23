# Event Horizon — Frontier Model Release Timeline

[![Validate and render](https://github.com/42si/frontier-model-release-timeline/actions/workflows/ci.yml/badge.svg)](https://github.com/42si/frontier-model-release-timeline/actions/workflows/ci.yml)

Frontier AIモデルの公開が年を追うごとに詰まっていく様子を、72秒の映像と音楽にするローカル生成ツールです。編集するのは1つのJSONだけで、映像・楽曲・字幕・出典一覧はすべてそこからRustのコードで作ります。業界全体を網羅したデータではありません。

<!-- summary:start -->
**131モデル（2023-01-01〜2026-12-23）**を公式出典付きで収録しています。内訳はOpenAI 38 / Anthropic 32 / Google 25 / DeepSeek 18 / Meta 18。ECIスコアがあるのは110モデル、未採点は21モデルです。
<!-- summary:end -->

[横長MP4](https://github.com/42si/frontier-model-release-timeline/raw/refs/heads/main/preview/frontier-landscape.mp4) · [縦長MP4](https://github.com/42si/frontier-model-release-timeline/raw/refs/heads/main/preview/frontier-portrait.mp4) · [楽曲](preview/soundtrack.m4a) · [全出典CSV](preview/sources.csv) · [集計方法](docs/methodology.md)

![終盤の7秒。光の輪の頂上から、モデルの公開を表す光柱が次々に噴き上がる](preview/preview.gif)

GIFは終盤7秒の無音の見本です。60fpsの動きと音楽は上のMP4で確認できます。横長1920×1080と縦長1080×1920があり、映像と字幕は英語、操作手順は日本語です。

## 映像の読み方

光の輪が暦です。1周が収録年すべての日数にあたり、頂上がいつも「今」を指します。輪は一定の速さで回り、**映像の1秒が暦の1か月**です。途中で速さは変えていません。終盤が忙しく見えるのは、公開の間隔が実際に縮んでいるからです。

- **光柱**　1本＝1モデルです。公開日が頂上に来た瞬間に噴き上がります。色は会社、高さは[Epoch AIのEpoch Capabilities Index（ECI）](https://epoch.ai/benchmarks/eci)で、先端の明るい点がスコアの位置です。未採点のモデルには先端の点がなく、上へ溶けて消えます。同じ日のモデルは0.06秒ずつずらし、横に並べます。
- **輪の明るさ**　公開があるたびに、その日付のまわりへ光が溜まります。まばらな時期は青く暗く、詰まった時期は白から金色に輝きます。まだ来ていない日付は暗いままです。
- **輪の内側**　頂上の下に年月を示します。弧と数字は隣り合う公開日の間の日数で、最後の1つは次の公開まで増え続けます。モデル名は白く現れ、中心へ落ちながら会社の色、赤へと冷えます。
- **見出しの数字**　「a new model every N days」は、365日を直近365日のモデル数で割った値です。最初の1年が揃った日から表示します。
- **結び**　年ごとの「1モデルあたりの日数」を並べ、「この間隔なら次は◯日後」と結びます。直近1年の平均をそのまま延ばした計算で、予測ではありません。

光柱の高さは、80点から収録モデルの最高点までを引き伸ばしたものです。ECIに自然なゼロはないので、高さの比には意味がなく、差だけを読んでください。ECIは多数のベンチマークを1つの尺度にまとめた指数で、各スコアには数ポイント幅の不確かさがあります。数点の差は順位の根拠になりません。

| 会社 | 光の色 | 楽器 |
| --- | --- | --- |
| OpenAI | ミント `#19D8B4` | フェルトピアノ |
| Anthropic | オレンジ `#F07F2E` | ナイロン弦 |
| Google | 青 `#5B8BFF` | ガラスの音叉 |
| DeepSeek | 黄 `#FFE14A` | マリンバ |
| Meta | ピンク `#F0249F` | ハープ |

### 年ごとの間隔

**観測日数 ÷ 選定モデル数**です。平均発表間隔や開発期間とは異なります。最後の年は途中集計です。

<!-- years:start -->
| 期間 | 日数 | モデル数 | 1モデルあたりの日数 |
| --- | ---: | ---: | ---: |
| 2023 | 365 | 12 | 30.4 |
| 2024 | 366 | 24 | 15.3 |
| 2025 | 365 | 36 | 10.1 |
| 2026-01-01〜2026-12-23 | 357 | 59 | 6.1 |
<!-- years:end -->

<!-- recent:start -->
観測終了日までの365日では59モデル（6.2日に1モデル）、直近90日では22モデル（4.1日に1モデル）です。
<!-- recent:end -->

## 再生成

[Rust](https://www.rust-lang.org/tools/install) 1.90以上と、libx264を含むFFmpegが必要です。APIキー・有料API・ブラウザは使いません。依存クレートを一度取得すれば、オフラインで描画できます。

```bash
git clone https://github.com/42si/frontier-model-release-timeline.git
cd frontier-model-release-timeline
cargo run --release -- build
```

`output/preview/` に横長・縦長のMP4、ポスター、GIF、楽曲、字幕、出典一覧ページを書き出します（Apple M5 Proで約70秒）。`output/` はGitの管理外です。

| コマンド（`cargo run --release --` に続けて） | 内容 |
| --- | --- |
| `still 12 2024-07-23` | 指定した秒や日付の静止画。`--portrait` で縦長 |
| `film` | 動画を1本。`--draft` で半分の大きさ・30fpsの下書き |
| `score --out output/score.wav` | 楽曲だけ（`.wav` か `.m4a`） |
| `build --out preview` | 同梱の公開物を作り直す |
| `verify` | `preview/` が今のデータとコードから作ったものか照合する |
| `check` | データを検証し、会社別・年別に集計する |
| `scores` | Epochの公開CSVからECIを取り込む（要ネット接続） |
| `docs` | 文書に載せた数値をデータから更新する |
| `bench` | SIMDの速度と、基準実装との画素の差を測る |

どのコマンドも `--data FILE` で別のデータを使えます。会社の数、年数、終了日が変わっても、映像・楽曲・字幕の長さと内容はデータに合わせて決まります。

## データを更新

1. [data/releases.json](data/releases.json) の `releases` に、日付順で1モデルずつ追加します。`sources` には公式発表か公式リリースノートのHTTPS URLを入れます。プレビュー公開は `"stage": "preview"` とします。
2. [選定ルール](docs/methodology.md#unit-and-inclusion)に照らして採否を確認し、`endDate` と `verifiedOn` を進めます。
3. `capability.model` にEpochの一覧にある名前を入れ、`scores` で取り込みます。その版の行がなければ `score` は `null` のままにし、別の版のスコアで代用しません。
4. `docs` で文書の数値を更新し、`cargo test` を通してから `build --out preview` で作り直します。

日付の正しさと採否は、人が一次情報で確認してください。検証コードが見るのは形式・日付順・重複・公式ドメインなどで、記事の内容は確かめません。

```json
{
  "id": "openai-gpt-4",
  "date": "2023-03-14",
  "lab": "openai",
  "name": "GPT-4",
  "stage": "release",
  "capability": { "model": "GPT-4 (Mar 2023)", "score": 122.76 },
  "sources": [{ "url": "https://openai.com/index/gpt-4-research/", "title": "GPT-4 — official announcement" }]
}
```

選定単位は「名前の違う汎用モデル1つ」です。各社の主系統を対象に、名前つきで発表された小型・高速な階層（Haiku、mini、Instant、Flash、Terra、Emberなど）と公開プレビューも含めます。予告だけの発表は、実際に使えるようになった日で数えます。同じ名前の更新、日付だけのスナップショット、計算量だけのモード、特化系・メディア・安全用、蒸留、研究試作、限定公開は除きます。具体例と判断の境界は[方法論](docs/methodology.md)に記載しています。

## 構成と検証

| パス | 役割 |
| --- | --- |
| `data/releases.json` | 編集する原本。日付・モデル名・ECI・注記・一次出典 |
| `src/data.rs` | データの検証と年別集計、ECIの取り込み |
| `src/timeline.rs` | 映像と楽曲が共有する時計 |
| `src/script.rs` | 画面と字幕が共有する文言 |
| `src/film/` | 映像。輪、光柱、星、文字、カメラ、現像 |
| `src/score/` | 楽曲。作曲、楽器、残響、マスタリング |
| `src/encode.rs` `src/publish.rs` | FFmpegへの出力、公開物の生成と照合 |
| `src/ledger.rs` `src/page.html` | 出典一覧、字幕、統計、公開ページ |
| `preview/` | 生成済みの公開物 |

どのフレームも時刻だけで決まるので、全コアで並列に描画でき、何度作っても同じ絵になります。画素の計算は4要素のSIMDで行います。同じ式を1要素ずつ計算する基準実装と比べて、この部分は約2.2倍速く、差は8ビット階調の0.03段未満です（Apple M5 Pro、`bench`）。

`cargo test` は、データの検証、時計、作曲の結果、楽曲の帯域ごとの音量、静止画、CLIの出力を期待値と比べます。意図して出力を変えたときは `UPDATE_EXPECT=1 cargo test` で期待値を更新し、差分を読んで確認してください。映像の全フレームについて、1秒に3回を超える明滅が画面の広い範囲に出ないことも確かめます。実行にはFFmpegが必要です。CIはmacOSとLinuxで同じテストを行い、同梱の `preview/` を照合します。

## オリジナルBGM

**Event Horizon / 008** は120BPMのオリジナル曲です。録音・サンプル・既存曲・音楽生成サービスは使わず、すべて計算で合成しています。映像と同じデータから作るので、公開の間隔がそのままリズムになります。

- 1秒に1回、時計が鳴ります。暦の1か月にあたり、最後まで速さも音量も変わりません。
- その横で鳴る拍は、その年のペースです。2023年は1秒に1つ、続く年は2つ、3つ、5つと増えます。
- 1モデル＝1音です。会社が楽器を、ECIが音の高さを決めます。未採点のモデルは、音程のある息の音です。
- 調は1年ごとに短3度上がり、4年で1オクターブ昇って元の調に戻ります。

仕組みと計測値は[音声ドキュメント](docs/audio.md)にあります。音圧・帯域・同期は計測で確かめましたが、制作したClaudeは音を聴けません。聴いた印象は人の耳で確認してください。

## 参考とライセンス

[MoniiiiのX投稿](https://x.com/miniii_codes/status/2103938407558947265)にある、日付の密度が増していく着想を参考にしました。元の動画・画像・音声・ロゴは含めていません。経緯は[docs/reference.md](docs/reference.md)、以前の版の記録は[docs/reviews](docs/reviews)にあります。

能力スコアはEpoch AIの[Epoch Capabilities Index](https://epoch.ai/benchmarks/eci)（[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)）です。映像の結び・字幕・出典一覧ページにクレジットを表示しています。本プロジェクトはEpoch AIおよび各社と提携・承認関係にありません。

コード・映像・音楽は[MIT](LICENSE)、同梱のManropeは[SIL Open Font License](assets/fonts/OFL.txt)です（[取得元](assets/fonts/README.md)）。リンク先の発表記事は各権利者に帰属します。
