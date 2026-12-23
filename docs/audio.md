# Event Horizon / 008

An original score for the 72-second film: 120 BPM, 4/4, from D minor to a D major 6/9 chord. [src/score/](../src/score/) composes and synthesizes it from the same dataset and the same clock as the picture. There are no recordings, samples, borrowed music, external generation services or paid APIs; oscillators, decaying sines and filtered noise make every sound. Code, composition and generated sound are [MIT](../LICENSE).

The score was designed and checked without listening. Measurements establish levels, timing and spectral balance; how it feels needs human ears.

## Idea

The picture shows releases crowding together. The score lets the listener count it: a clock that never changes, beside a pulse that does.

| In the data | In the score |
| --- | --- |
| One month | One second: one tick of a small, dry clock, always equally loud |
| The mean pace of a year, in models a month | The pulse: as many notes a second, rounded to a whole number. For 2023–2026 that is 1, 2, 3 and 5 |
| One model | One note, struck with its beam |
| Its lab | The instrument |
| Its capability score | The height of the note, an octave for every 20 points, moved to the nearest tone of the chord. A new best is played at full force; other models are softer the further they lie behind the best one |
| No score yet | A breath of pitched air instead of an instrument |
| Several models on one day | A strummed chord, 62.5 ms from note to note, like their beams |

The pulse also has as many notes as it has beats: a root, then root and fifth, a triad, a ninth chord. From the triad on, an echo two octaves higher answers between the beats. Two neighbouring models with different scores never share a note, so the line always moves with the scores.

| Lab | Instrument | Place |
| --- | --- | --- |
| OpenAI | Felt piano: slightly stretched partials with a fast and a slow decay | Centre |
| Anthropic | Nylon string over a small wooden body | Right of centre |
| Google | Glass rod: two pairs of frequency-modulated sines | Left |
| DeepSeek | Deep marimba bar over its resonator | Right |
| Meta | Harp: harmonics that close like a filter | Centre |

At full force every instrument is equally loud (−20 LUFS over its first 400 ms before the mix), so no lab stands out by its instrument alone.

### Timing

The dates lead and the music follows. A note may move to the strongest beat within 30 ms of its beam, and otherwise lands on the finest subdivision nearby. A test holds every note between 45 ms before and 125 ms after its beam, the range in which viewers do not notice an offset ([ITU-R BT.1359](https://www.itu.int/rec/R-REC-BT.1359/en)).

## Form

| Seconds | Key and pulse | Harmony, with bars | Picture |
| --- | --- | --- | --- |
| 0–4 | D minor | A held chord, stars, the first tick at 3 s | Two opening lines |
| 4–16 | D minor, 1 a second | i (4) – VII (2) | 2023 |
| 16–28 | F minor, 2 a second | i (2) – VI (2) – VII (2) | 2024 |
| 28–40 | A♭ minor, 3 a second | i (2) – VI – III – iv – VII | 2025, high strings enter |
| 40–51.7 | B minor, 5 a second | i – VI – III – VII – iv – VII, one bar each | 2026, wind rises over the last nine seconds |
| 51.7–54 | | Everything stops at once; only the far end of the hall goes on | The ring comes to rest |
| 54–59.5 | Each year's key | The piano repeats 1, 2, 3 and 5 notes, a second each | Days per model of each year |
| 59.5–63.5 | | An open dominant; at 62 s one breath, the sound of a model without a score | Two closing lines |
| 63.5–66 | | Air rushes past while a low tone sinks | Fall through the ring |
| 66–72 | D major | The 6/9 chord; the clock and the stars start again as at the beginning | Title and credits |

- **It only climbs.** Every year begins a minor third higher, so four years make an octave and the piece ends in the key it began in. The last chord of each year is the suspended dominant of the next key. At every chord change each voice of the pad, the strings and the bass glides up to the next chord tone; voices fade in at the bottom and out at the top of their range, as in Shepard's staircase, so the climb never ends. A test checks that no voice ever falls.
- **The harmony quickens** with the pace: two chords in the first year, six in the fourth.
- **One long crescendo** of 9 dB runs through the calendar, and nothing is suddenly louder than what came before. The pad opens from a 240 Hz low-pass to about 2.4 kHz. The clock keeps its level and slowly drowns in what it measures.
- **The room draws in.** A hall of 6.5 seconds gives way to one of 2.6 seconds. The echo repeats at the interval of the pulse, so it shortens from year to year as well.
- **Each year is announced** by its own chord, played backwards for 3.2 seconds into the first beat, which a very low drum marks.

The number of bars, the keys, the pulse and the chords come from the dataset. Another dataset gives another score.

## Loudness and files

The master is set to −15 LUFS (EBU R 128) with true peaks held under −1.5 dBTP by a limiter with 5 ms of look-ahead. It is encoded once as 48 kHz stereo AAC at 256 kb/s, with Apple's encoder where it exists and FFmpeg's own elsewhere, and copied unchanged into both films. In the published files, `frontier verify` measured the following on 2026-12-23. FFmpeg's own meter agrees, apart from a loudness range of 11.3 LU.

| File | Integrated | True peak | Loudness range |
| --- | ---: | ---: | ---: |
| `soundtrack.m4a` and the sound of both films | −15.0 LUFS | −1.4 dBTP | 12.1 LU |

## Reproduce and check

```bash
cargo run --release -- score --out output/score.wav   # the score alone
cargo run --release -- verify                         # loudness and true peak of everything in preview/
cargo test score                                      # composition, timing, climbing voices, balance, loudness, the sudden stop
```

The tests compare the composition for a small fixed dataset note by note, and the finished sound octave by octave, on both sides and in every part of the piece, to a tenth of a decibel. They require identical samples however many threads share the work, hold the loudness within 0.1 LU of its target, and check that the music falls by more than 12 dB at the stop and ends in silence.

## History

**Long Exposure / 007** belonged to the 60-second fireworks film: 128 BPM melodic house in B♭ major with one level from the groove to the reveal, and a whistle, crack and chime for every launch. Its published masters measured −14.05 LUFS / −3.45 dBTP / 3.9 LU LRA ([review](reviews/2026-10-20-long-exposure.md)). 008 replaced it together with the picture: the new film turns at one month per second, which asked for a score that counts instead of one that grooves.

**Supernova / 006** was the 60-second score before it: 128 BPM progressive house in G minor with supersaw chords and a two-octave hook saved for the final drop. Its published masters measured −14.15 LUFS / −1.70 dBTP / 6.8 LU LRA. Its final drop stood about 10 LU above the calendar, which the project owner found too abrupt; that is why 007 replaced it.

**Deep Field / 005** was a 30-second, 16-bar score: a pumping mono bass with sparse dub chords, a short pentatonic hook at the cutoff and a 3.2-second fade. Its published masters measured −15.99 LUFS / −6.89 dBTP / 3.5 LU LRA.

Before 005: **Afterburn / 004**, **Liftoff / 003**, **Ignition / 002**, **Afterglow / 001**. The synthesizer of 001–007 was written in JavaScript and remains in the Git history up to `aa80d37`.
