# Dataset and calculation policy

This is a manually curated launch calendar for **OpenAI, Anthropic, Google (PaLM 2 and Gemini), DeepSeek and Meta**, observed from 2023-01-01 through **2026-12-23**, inclusive. The expanded edition was researched on 2026-10-19 and the October 20–December 23 window on 2026-12-23. It is not a live feed, an exhaustive industry inventory, or a benchmark-based definition of the frontier. Other labs are outside this edition's scope; lab order is OpenAI, Anthropic, Google, DeepSeek, Meta.

## Unit and inclusion

One record is one differently named general-purpose language/reasoning model, and one model is one beam of light. Models announced together count separately, each with its own score. Dates use the publisher's first public calendar date, internally UTC midnight; later API/GA access is not counted again. When an announcement promises future availability (Claude 3 Haiku, Claude 3.5 Haiku, Gemini Ultra 1.0), use the actual public release.

Include each lab's main families, explicitly announced main revisions, and separately named small/fast tiers: mini, nano, Haiku, Instant, Flash, Flash-Lite, Lite, Scout, Terra, Luna, Glimmer and Ember. Google includes PaLM 2 as its main family before Gemini. DeepSeek V2-Lite is an explicitly named small general-purpose V2 tier with Chat and public weights. Public trials, experimental releases and previews are included as `stage: "preview"`. Parameter-count-only sizes (LLaMA 7B–65B, Llama 2/3/3.1/3.2/3.3, DeepSeek LLM 7B/67B) remain one record using the largest publicly released size.

Exclude these categories, as reconciled in the [selection audit, sections 2 and 7.3](reviews/2026-10-20-per-model.md):

- Same-name updates, routine dated snapshots and extra availability channels: GPT-3.5 Turbo adds API access to pre-window ChatGPT; GPT-4V/Turbo vision and 32k/16k extend input/context; Claude 1.1–1.3 and Instant 1.1 are unannounced API revisions. Gemini Pro Vision is an input endpoint; Flash-8B is a later parameter size. GPT-5.6 August, GPT-6 October, the version of GPT-6.2 tuned for the Chat tab and dated Gemini refreshes do not add named models.
- Hidden routing/fallback models: GPT-5 non-reasoning `gpt-5-main`, GPT-5 Instant Mini and GPT-5.3 Instant Mini were not announced as named choices. GPT-5.1/5.2 Instant were explicitly named, so they are included.
- Compute-only modes: o1/o3-pro, GPT-5 Pro, Deep Think, max, Ultrafast and V3.2-Speciale. Gemini 2.0 Flash Thinking is described by Google as Thinking Mode (要確認: mode-versus-model boundary).
- Specialists, media and safety: Codex, Coder, Math, Prover, VL/VL2, OCR, V4-Flash-Vision-Exp, Muse Code, image/audio/video, Code Llama and Llama Guard. General models that accept images still qualify.
- Other-model distillations, research prototypes and device-only models: R1-Distill, MoE 16B, Gemini Nano; Gemini Diffusion is an application-only research demo. Named general-purpose Lite tiers qualify under the revised rule.
- Auxiliary open-weight families of primarily closed-model labs: gpt-oss, Gemma. Muse Spark Open adds weights for existing Spark rather than a new model. Weight availability alone is neither required nor sufficient.
- Restricted or unreleased models: Mythos, Cyber, Rosalind, GPT-Ada, Behemoth, Gemini 3.5 Pro. Gemini 4 Argon and Carbon count from their public rollouts, not from the earlier access for Fairwind Program partners.

DeepSeek main revisions V3-0324, R1-0528, V4 Pro-0813, V4.1 Flash-1017 and V4.1 Flash-1214 retain the prior substantive-retraining boundary. V3.1-Terminus is officially an update; V4-Flash-0731 is API-only re-post-training with Pro and app unchanged. A date suffix alone is insufficient. This remains a curated, editable sample, rather than an industry-wide definition of frontier capability.

## Notable date and counting decisions

| Event | Decision and primary evidence |
| --- | --- |
| GPT-4 / Claude | Both were publicly introduced on 2023-03-14 and count separately. Claude's initial access was through partners and requests; the date is its public introduction, not universal availability. [OpenAI](https://openai.com/index/gpt-4-research/), [Anthropic](https://www.anthropic.com/news/introducing-claude) |
| Claude 3.5 Sonnet | Use 2024-06-20, when the [official API release log](https://platform.claude.com/docs/en/release-notes/overview#june-20th-2024) records availability. The [news article](https://www.anthropic.com/news/claude-3-5-sonnet) currently shows June 21; this discrepancy is preserved in the data note. |
| Claude 3.5 Sonnet v2 | “v2” is this dataset's label for the [explicitly announced October 22 upgrade](https://www.anthropic.com/news/3-5-models-and-computer-use), avoiding ambiguity with June. |
| o1-preview / o1 | Distinct public model names and releases, on September 12 and December 5, 2024. The pro compute mode is not counted separately. [Preview](https://openai.com/index/introducing-openai-o1-preview/), [production availability](https://openai.com/index/introducing-chatgpt-pro/) |
| Claude 3 / Claude 4 | Simultaneously announced Opus and Sonnet variants are separate models of one announcement. [Claude 3](https://www.anthropic.com/news/claude-3-family), [Claude 4](https://www.anthropic.com/news/claude-4) |
| GPT-5.5 | April 23 ChatGPT/Codex rollout is the event; April 24 API availability is not a second event. [Announcement](https://openai.com/index/introducing-gpt-5-5/) |
| GPT-5.6 | July 9 general release is the event; earlier closed evaluation is excluded. Sol/Terra/Luna are separate models within one announcement. [Announcement](https://openai.com/index/gpt-5-6/) |
| Fable / Mythos | Only public Fable is included on June 9, September 1 and November 9, 2026; restricted Mythos access does not add events. [Official log](https://platform.claude.com/docs/en/release-notes/overview) |
| Gemini 1.0 | Use the 2023-12-06 announcement, when Pro reached Bard and Nano reached Pixel 8 Pro; API access on December 13 is in the note, not a second event. [Announcement](https://blog.google/innovation-and-ai/technology/ai/google-gemini-ai/) |
| Gemini Ultra 1.0 / 1.5 Pro | Ultra was announced on December 6 but first released on 2024-02-08. Gemini 1.5 Pro uses its 2024-02-15 limited-preview introduction, following the Claude precedent for request-based access; the April public preview and May GA are not counted again. [Ultra](https://blog.google/products-and-platforms/products/gemini/bard-gemini-advanced-app/), [1.5 Pro](https://blog.google/innovation-and-ai/products/google-gemini-next-generation-model-february-2024/) |
| Gemini 3 Pro | Marked preview: the developer post and API name it `gemini-3-pro-preview`, although the Gemini app rollout was broad. [Announcement](https://blog.google/products-and-platforms/products/gemini/gemini-3/) |
| GPT-6 Astra / Sol / 6.1 Sol | September 3, 22 and 29 rollout dates, corroborated by the dated related-article listings and update notices on the official posts. [Astra](https://openai.com/index/gpt-6-astra/), [Sol/Luna](https://openai.com/index/introducing-gpt-6-sol-and-luna/), [6.1 Sol](https://openai.com/index/introducing-gpt-6-1-sol/) |
| GPT-6.2 Astra / Sol | November 17, 2026, stage `release`: the announcement offers both to all Plus, Pro, Enterprise and Edu users and in the API. The ChatGPT release notes of the same day call them a preview in the desktop apps; the note keeps this discrepancy. [Announcement](https://openai.com/index/introducing-gpt-6-2-astra-sol/), [release notes](https://help.openai.com/en/articles/6825453-chatgpt-release-notes) |
| Gemini 4 Argon / Carbon | Use the public rollouts on October 13 and November 10, 2026. The introductions of September 30 and October 28 opened the models to Fairwind Program partners only. [API log](https://ai.google.dev/gemini-api/docs/changelog), [Carbon's introduction](https://blog.google/innovation-and-ai/models-and-research/gemini-models/introducing-gemini-4-carbon/), [Carbon's rollout](https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-4-carbon-now-available/) |

All selected model records carry primary evidence in [the source JSON](../data/releases.json). The generated [CSV ledger](../preview/sources.csv) preserves every URL and note. Titles and short notes are editorial summaries; publisher articles are not copied into this repository. Source pages may change after verification.

## Main families, access and the expanded labs

The common unit is one named main-family general-purpose model. Open weights are neither required nor sufficient. Llama and DeepSeek LLM/V/R are main families; Meta's Muse successors include Spark, Wonder and the small general-purpose tiers Glimmer and Ember. GPT-oss and Gemma are auxiliary families, while Spark Open is an extra channel for existing Spark. “Open-weight” describes availability, not an OSI license certification; no weights are bundled. Named DeepSeek V4 Pro and Flash are separate models even when launched together; routine dated refreshes remain excluded. This is an editorial boundary, so the following table records borderline decisions instead of implying a mechanical completeness guarantee.

| Candidate | Decision and reason / primary evidence |
| --- | --- |
| LLaMA, 2023-02-24 | Include, release. Researcher application-based weights were publicly introduced that day. Same first-public-introduction precedent as Claude and limited-preview Gemini 1.5 Pro; unlike a closed safety-partner evaluation. [Announcement](https://ai.meta.com/blog/large-language-model-llama-meta-ai/) |
| DeepSeek LLM, 2023-11-29 | Include grouped 7B/67B base/chat. Official GitHub first commit and Hugging Face creation both fall on Nov 29. [Repository](https://github.com/deepseek-ai/DeepSeek-LLM), [model card](https://huggingface.co/deepseek-ai/deepseek-llm-67b-chat) |
| DeepSeek V2, 2024-05-06 | Include. Repository explicitly dates release May 6; the model repository was created April 28, so creation date is not used as launch evidence on its own. [Official News section](https://github.com/deepseek-ai/DeepSeek-V2) |
| R1-Lite-Preview, 2024-11-20 | Include, preview. First publicly usable main reasoning family, on web only; API/weights were still promised. Separately named general-purpose Lite tiers are included; distillations and specialists remain excluded. **Reviewer attention (要確認): editorial family-introduction boundary.** [Announcement](https://www.deepseek.com/en/news/r1-lite-preview/), [API news](https://api-docs.deepseek.com/zh-cn/news/news1120/) |
| V2-0517 / V2-0628 / V2.5-1210 | Exclude routine dated same-family improvements. V2.5-1210 has a release post, but it describes ordinary benchmark/user-experience improvements without a new family or explicit major retraining method. **要確認: editorial major-versus-routine boundary.** [Change log](https://api-docs.deepseek.com/updates/), [1210 post](https://api-docs.deepseek.com/news/news1210/) |
| V3-0324 / R1-0528 | Include explicit major reasoning revisions, not every date snapshot. V3 uses March 24 API-log rollout; standalone news is March 25. R1 uses May 28. [V3 log](https://api-docs.deepseek.com/updates/), [V3 news](https://api-docs.deepseek.com/news/news250325/), [R1](https://www.deepseek.com/en/news/r1-0528/) |
| V3.1-Terminus, 2025-09-22 | Exclude. Official text says existing capabilities are maintained while language consistency and agent behavior are fixed/optimized. A new suffix alone is insufficient. **要確認: editorial bug-fix-versus-major boundary.** [Release](https://api-docs.deepseek.com/news/news250922/) |
| V3.2-Exp / V3.2 | Include Sept 29 preview and Dec 1 general successor; exclude same-day Speciale and retain its source as context. The general V3.2 replaced V3.2-Exp in app/web/API and supplies the exact `DeepSeek-V3.2` ECI row (145.95, dated Dec 1). Speciale is a reasoning-maxed specialist without tool calls, served only through a temporary endpoint until Dec 15 despite published weights. Treat it like Deep Think / Pro compute-maxed modes and the excluded Prover/Math specialist lines; it does not supply this event's score. **要確認 (editorial specialist-versus-main-tier boundary).** [Speciale model card](https://huggingface.co/deepseek-ai/DeepSeek-V3.2-Speciale), [preview](https://api-docs.deepseek.com/news/news250929/), [release](https://www.deepseek.com/en/news/deepseek-v3-2/) |
| V4 preview / Flash-0731 / Pro August GA | Include April 24 V4 preview and Aug 13 Pro revision; match their April/August Pro ECI rows separately. Exclude July 31 Flash-only re-post-training: same architecture and size, Flash API in public beta, Pro and app/web unchanged. The separately named April V4 Flash preview is also included; its routine July refresh is excluded. **要確認 (editorial).** [Preview](https://www.deepseek.com/en/news/v4-preview/), [July log](https://api-docs.deepseek.com/updates/), [August](https://api-docs.deepseek.com/news/news260813/) |
| V4-Flash-Vision-Exp, 2026-08-21 | Exclude vision-specific experimental adjunct: official log says pure-text abilities remain at the ordinary Flash level. Native multimodality in a main general model (Llama 3.2/4, V4.1) remains in scope. [Log](https://api-docs.deepseek.com/updates/) |
| V4.1 Flash / Flash-1017 / Flash-1214 | Include Sep 10 main new architecture; include Oct 17 explicit self-feedback reinforcement-learning revision with new weights and broad gains. Include Dec 14 on the same grounds: its own release post, new weights, and the model behind web, app and API replaced that day. Each version uses its own ECI row; Flash-1214 has none yet and does not borrow an earlier one. The Search/Fetch service is excluded. **要確認: editorial major-versus-routine boundary for 1017 and 1214.** Launch news originally planned retiring V4 Pro on Sep 14; the log retained it instead. No extra event for this service-policy correction. [Sep release](https://api-docs.deepseek.com/news/news260910/), [Oct release](https://api-docs.deepseek.com/news/news261017/), [Dec release](https://api-docs.deepseek.com/news/news261214/), [log](https://api-docs.deepseek.com/updates/) |
| DeepSeek Coder / Math / Prover / VL / Janus / OCR / R1 distilled / MoE 16B | Exclude separate specialist, research or distilled families. The [MoE 16B research prototype](https://github.com/deepseek-ai/DeepSeek-MoE) was a small efficiency/architecture demonstration, not a new main model generation. They do not establish general main-family launches. [Official organization](https://huggingface.co/deepseek-ai) |
| Llama 3.2, 2024-09-25 | Include grouped text and general multimodal LLM tiers, highest shipped 90B. These accept images but generate general language; they are not image-generation models. [Announcement](https://ai.meta.com/blog/llama-3-2-connect-2024-vision-edge-mobile-devices/) |
| Llama 4 / Behemoth, 2025-04-05 | Include Scout and Maverick separately, each with its own ECI. Exclude unreleased Behemoth; no substitution from a later or unreleased tier. [Announcement](https://ai.meta.com/blog/llama-4-multimodal-intelligence/) |
| Muse Spark 1.2, 2026-08-05 | Include main Spark revision. Although coding-focused, the same model retains general-agent capability and is publicly available via API; Muse Code product itself is excluded. **要確認: editorial distinction from a separate coding-only branch.** [Announcement](https://research.meta.ai/blog/introducing-muse-code-and-muse-spark-1-2) |
| Muse Glimmer / Ember / Image / Video / Voice; Code Llama / Llama Guard | Include Glimmer (30B, public weights, dialogue/reasoning/tools) and Ember as separately named general-purpose small tiers, with their revisions Glimmer 1.5 and Ember 1.1; exclude the specialist/media/safety lines. [Glimmer](https://research.meta.ai/blog/introducing-muse-glimmer-open-agentic-model), [Glimmer 1.5](https://research.meta.ai/blog/muse-glimmer-1-5), [Ember](https://research.meta.ai/blog/muse-ember), [Ember 1.1](https://research.meta.ai/blog/muse-ember-1-1), [official research index](https://research.meta.ai/) |
| Muse Wonder, 2026-10-12 | Include Wonder and Full as separate models; both publicly available, Full through a subscription. Full is described as a larger trained base-model tier rather than a compute-only mode. Epoch lists Wonder but not Full, which stays unscored. [Announcement](https://research.meta.ai/blog/muse-wonder) |
| Muse Spark Open, 2026-10-15 | Exclude. Meta describes it as the open-weight version of existing Muse Spark, with adapted safety post-training. Releasing those weights adds an availability channel rather than a new main revision; open weights are neither required nor sufficient. This parallels the GPT-oss / Gemma exclusion now that Muse is Meta's closed main line. **要確認 (editorial).** [Announcement](https://research.meta.ai/blog/muse-spark-open), [model card](https://huggingface.co/meta-models/Muse-Spark-Open-816B-A42B) |

### Existing labs: October 3–19, 2026 audit

| Lab | Result |
| --- | --- |
| OpenAI | No qualifying additions. Exclude Oct 7 GPT-6 Sol/Luna October update as a same-name ChatGPT model update plus wider ChatGPT availability, following the exclusion of the GPT-4o updates in 2024–2025 and later availability channels. **要確認 (editorial same-name-update boundary).** Oct 8 API availability, Oct 9 Ultrafast, Oct 15 GPT-Live/Slides, Oct 16 Pro workflow improvements and restricted Rosalind remain excluded as channels, service/compute modes, media/product features or restricted specialist access. [System card](https://deploymentsafety.openai.com/gpt-6-october/), [release notes](https://help.openai.com/en/articles/6825453-chatgpt-release-notes) |
| Anthropic | Include Oct 7 Haiku 5.5 as a named small general-purpose tier under the revised rule. Other entries are pricing, SDK/Compliance API/Managed Agents or Opus fast-mode availability. [Official platform log](https://platform.claude.com/docs/en/release-notes/overview), [newsroom](https://www.anthropic.com/news) |
| Google | Add Oct 13 Gemini 4 Argon GA/public rollout. Sept 30 restricted Fairwind announcement remains excluded. API and app logs agree on Oct 13. Epoch's Sept 30 model date describes the same named model, not the public rollout date; retain that distinction in the event note. [API log](https://ai.google.dev/gemini-api/docs/changelog), [app log](https://gemini.google/release-notes/) |

Source verification of the October 19 edition used actual public HTTP GETs on 2026-10-19. After the editorial corrections, all 53 unique URLs attached to the 28 retained new records have 200 responses in `output/qa/source-http.json`. That original audit retains 62 responses, including nine URLs used only for excluded candidates or other historical checks; `output/qa/reinspection/source-selection.json` reconciles the current selection. The OpenAI October system card is retained only as evidence for an exclusion, not as a new event (the blog and Help Center were readable through web retrieval but returned scripted HTTP 403). HTTP status, final URL, SHA-256 and local responses are preserved; 200 alone does not establish a claim. Existing historical records were retained, rather than claiming a fresh full-text re-audit of all older three-lab sources.

### All labs: October 20–December 23, 2026 audit

| Lab | Result |
| --- | --- |
| OpenAI | Add GPT-6.1 Terra (Oct 26), GPT-6.2 Astra and Sol (Nov 17) and GPT-6.3 Astra (Dec 11). Exclude GPT-Ada (Dec 21): companies and researchers reach it only by applying to the Voyager program, and Epoch lists it as limited access. Exclude GPT-6 Cyber (Nov 5) and GPT-6.2 Cyber (Dec 21) for approved organizations; the GPT-6.2 version tuned for the Chat tab (Nov 23), a same-name channel; Skydive (Dec 14), a computer-use feature; GPT-Live-1.2, Images 2.6 and the law, healthcare and finance configurations. [Release notes](https://help.openai.com/en/articles/6825453-chatgpt-release-notes), [news feed](https://openai.com/news/rss.xml), [Voyager](https://openai.com/index/voyager), [GPT-6 Cyber](https://openai.com/index/introducing-gpt-6-cyber), [GPT-6.2 Cyber](https://openai.com/index/introducing-gpt-6-2-cyber), [Skydive](https://openai.com/index/meet-skydive) |
| Anthropic | Add Claude Fable 5.2 (Nov 9), Claude Opus 5.6 and Claude Sonnet 5.6 (Dec 21). Exclude Claude Mythos 5.2 (Nov 9), open only to organizations that Anthropic has verified. [Official platform log](https://platform.claude.com/docs/en/release-notes/overview) |
| Google | Add Gemini 4 Carbon (Nov 10, not the restricted introduction of Oct 28), Hydrogen (Nov 12), Neon (Nov 18) and Gemini Helium (Dec 18). Exclude live, translation and transcription models, Decision 1 and 2, Omni, Nano Banana, Genie, Lyria, speech, and Neon's configuration for cyber defenders. Retiring Argon in December is not an event either. [API log](https://ai.google.dev/gemini-api/docs/changelog), [app log](https://gemini.google/release-notes/) |
| DeepSeek | Add V4.1 Flash-1214 (Dec 14). Exclude the application APIs of Nov 13 (web search, file input, voice, safety), which serve existing models. **要確認 (editorial major-versus-routine boundary, see above).** [Release](https://api-docs.deepseek.com/news/news261214/), [log](https://api-docs.deepseek.com/updates/) |
| Meta | Add Muse Ember (Nov 9), Muse Ember 1.1 (Dec 8) and Muse Glimmer 1.5 (Dec 18). Exclude the unnamed specialized versions of existing models that serve Muse and Meta AI (Nov 6) and the media lines. [Research blog](https://research.meta.ai/blog/), [specialized versions](https://research.meta.ai/blog/specialized-models-for-muse-and-metaai) |

At the end of the update, on 2026-12-23, the logs of all five labs and Epoch's export were read once more and showed nothing newer than the dataset. Records from before October 20 kept their dates and sources; only their scores changed, and the notes of the two that have gained one.

### What this comparison adds

Retrospective ECI matching shows Llama 2 70B at 104.67 versus GPT-4 at 122.76 in July 2023 (18.09-point difference), then Llama 3.1 405B at 128.26 versus GPT-4o May at 128.58 in July 2024 (0.32). Thus the sampled open-weight main tier had largely closed that particular gap by July 2024. This is a comparison of selected released checkpoints, not all open/closed models, a causal claim or a statistically significant ranking. DeepSeek R1 (138.64) versus o1 (141.05) in January 2025 similarly narrows to 2.41 points; both of the later gaps are within or close to ECI's published uncertainty. Meta's 2026 Spark/Wonder transition also shows why company identity must not be treated as an immutable open-weight/closed-weight classification.

## Capability scores

Beam heights use the [Epoch Capabilities Index (ECI)](https://epoch.ai/benchmarks/eci) published by Epoch AI under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Scores were copied from Epoch's [CSV export](https://epoch.ai/data/eci_scores.csv) on 2026-12-23 and are stored with each record as `capability: { model, score }`. ECI combines many benchmarks onto one scale, so models from 2023 and 2026 can be compared directly. Epoch publishes an uncertainty interval several points wide for each model; a gap of a few points is not a ranking.

Epoch estimates the whole index anew with every export, so all scores come from one export and are never mixed. 97 models have a score in both the October 19 and the December 23 export: 95 scores moved and 2 stayed the same. The median change is +0.09 points, but the oldest models fell by much more: LLaMA from 110.23 to 100.72, Llama 2 from 113.84 to 104.67, GPT-4 from 125.88 to 122.76. Epoch also withdrew the rows of DeepSeek LLM 67B, Gemini 2.0 Flash (Dec 2024) and GPT-5.5 Instant. Their old values are not kept, because they belong to another scale.

Mapping rules:

- The official publisher date controls the day of the beam. Epoch CSV dates differ for the same named checkpoints: V2 May 6 vs May 7, Llama 3.2 Sept 25 vs Sept 24, Llama 4 April 5 vs April 6, V4.1 Flash Sept 10 vs Sept 9, and Argon Oct 13 public release vs Sept 30 restricted introduction. Notes preserve these differences; score matching still uses the exact version, rather than altering launch dates to match a benchmark table.

- Use the ECI entry for the model version released in that event. Dated variants must match: GPT-4 → `GPT-4 (Mar 2023)`, GPT-4 Turbo → `GPT-4 Turbo (Nov 2023)`, GPT-4o → `GPT-4o (May 2024)`, Claude 3.5 Sonnet v2 → `Claude 3.5 Sonnet (October 2024)`, Gemini 2.0 Flash → `Gemini 2.0 Flash (Dec 2024)` (the experimental release), Gemini 2.5 Pro → `Gemini 2.5 Pro (Mar 2025)`.
- Each named model uses its own exact ECI row. Same-lab/same-day models no longer share the leading model’s score. Parameter-size variants retained as one model continue using the largest released size. Never fabricate a score for an absent CSV row.
- o1 uses Epoch's `o1` entry, which was evaluated on the `o1-2024-12-17` API snapshot of the model launched on December 5.
- Never substitute a later snapshot. Gemini 1.5 Pro (February 2024 preview) has no score because Epoch only lists the May and September 2024 versions.

<!-- unscored:start -->
21 of 131 models have no score: Claude (2023-03-14), Claude Instant (2023-03-14), PaLM 2 (2023-05-10), DeepSeek LLM (2023-11-29), Gemini Ultra 1.0 (2024-02-08), Gemini 1.5 Pro (2024-02-15), DeepSeek V2-Lite (2024-05-16), DeepSeek V2.5 (2024-09-05), DeepSeek R1-Lite-Preview (2024-11-20), Gemini 2.0 Flash (2024-12-11), Gemini 2.0 Flash-Lite (2025-02-05), GPT-5.1 Instant (2025-11-12), GPT-5.2 Instant (2025-12-11), GPT-5.3 Instant (2026-03-03), GPT-5.5 Instant (2026-05-05), Muse Glimmer (2026-08-10), Muse Wonder Full (2026-10-12), DeepSeek V4.1 Flash-1214 (2026-12-14), Gemini Helium (2026-12-18), Claude Opus 5.6 (2026-12-21), Claude Sonnet 5.6 (2026-12-21).
<!-- unscored:end -->

They stand in the film as beams without a bright tip that dissolve upwards, all at the same nominal height, and in the ledger as an empty score.

`frontier scores` downloads the export and refreshes every record from the row named in `capability.model`; a row that is missing gives `null`, and the command lists it. `frontier scores FILE --retrieved-on DATE` reads a saved export instead. `retrievedOn` describes this retrospective retrieval, not what was knowable at launch. The [October 19 review](reviews/2026-10-19-update.md) keeps its own table of the scores used then.

### 要確認 / unresolved mappings and dates

- PaLM 2: the public Bard/API size versus Epoch PaLM 2-L/M/S remains **to be confirmed**. Leave unscored.
- Claude Instant 1.2: Epoch's `Claude Instant` is dated 2023-08-09, matching 1.2; exact version identity remains **to be confirmed**. The initial March Claude Instant remains unscored.
- Gemini 1.5 Flash: retain the May 14 I/O public preview date. The [API changelog](https://ai.google.dev/gemini-api/docs/changelog) also records May 10; the first-public 05-10/05-14 distinction remains **to be confirmed**. Epoch's May checkpoint is dated May 23.

Claude 3 Haiku uses March 13 availability rather than March 4 notice (Epoch March 7). Claude 3.5 Haiku uses November 4 API availability rather than the October 22 announcement/ECI date. The 26 official URLs added on 2026-10-20 were checked by Claude that day and are kept as they were.

## Metrics

For each year, intersect the calendar year with the dataset's observation window:

```text
observed_days = inclusive_end_day - inclusive_start_day + 1
days_per_model = observed_days / selected_model_count
mean_adjacent_gap = (last_model_day - first_model_day) / (model_count - 1)
```

The conclusion presents **days per model**, a density measure. It is not the mean adjacent gap, the duration of training, or a prediction of the next release. Leap years use 366 days. A zero-event year has no density estimate; zero- and one-event years have no mean-gap estimate. Same-day models contribute a zero-day adjacent gap, including models from the same lab. The film rounds it to whole days.

<!-- years:start -->
| Observation | Days | Models | Days per model |
| --- | ---: | ---: | ---: |
| 2023 | 365 | 12 | 30.4 |
| 2024 | 366 | 24 | 15.3 |
| 2025 | 365 | 36 | 10.1 |
| 2026-01-01 to 2026-12-23 | 357 | 59 | 6.1 |
<!-- years:end -->

The 2026 result is year-to-date, so it is not directly interchangeable with a completed year's cadence. The original post's “18 days” is not treated as verified evidence and is not hard-coded. The film and the statistics always recompute values from the JSON.

### Pace in the film

Two figures follow the pace while the calendar runs. Both only look at the selected models, and neither is a forecast.

- **The headline**, “a new model every N days”, is 365 divided by the number of models released in the 365 days up to the present, rounded to whole days. It appears once a full year has been observed, and it counts models released on the same day separately.
- **The glow of the rim** at a date is the number of models per 30 days around it: every release spreads its light over the neighbouring days as a normal distribution. Its standard deviation grows from 2.5 to 16.5 days while the date turns away from the top, so a new release first flares and then settles into the trend. The colour runs from blue through white to gold with this density. It is a display smoothing, not an estimate of industry activity.

The closing line, “At this pace, the next one is N days away.”, repeats the last value of the headline. It extends an average, and the line after it, “It may already be here.”, says what that average leaves out.

## Visual time

The film is one continuous shot of a ring of light. The rim is a calendar: one lap is every day of the calendar years covered (1461 days for 2023–2026), and the top is always the present. The ring turns left at a constant speed, so the past moves away from the top and dates that have not come yet stay dark. **One second of film is one month**, the average month of the years shown (30.4 days). Nothing slows down for a release and nothing speeds up towards the end.

| Part | Seconds (dataset through 2026-12-23) |
| --- | --- |
| Two opening lines over the horizon | 0–4 |
| Calendar, from 1 January of the first year to the end of the last observed day | 4–51.7 |
| The ring at rest | 51.7–54 |
| Yearly figures, one a second | 54–59.5 |
| Two closing lines | 59.5–63.5 |
| Fall through the ring, title and credits | 63.5–72 |

The camera starts on the rim, where the ring looks like a flat horizon, and pulls back until the whole ring is in view. This changes the framing only, not the clock.

- **A beam** rises from the rim at the top at the moment its release date arrives and is then carried away with that date. Models of one day rise 62.5 milliseconds apart and stand side by side, so a second model of a day is never hidden behind the first. The colour is the lab's; the legend names the labs, and a dot beside each name lights up with every release.
- **Height** runs linearly from 80 points to the highest score in the dataset. ECI has no natural zero, so the ratio of two heights means nothing; only differences can be read. The bright tip marks the exact score.
- **Arcs below the rim** span the days between two neighbouring release dates. The last one still grows when the calendar stops, because the next release is not known.
- **Names** appear below the present and fall towards the centre, turning from white through the lab's colour to red. The month and year under the top are the calendar date of the present.
- **The air** around the ring changes from blue to amber with the calendar. It carries no data.

The colours of the five labs were compared pairwise in OKLab under simulated protanopia, deuteranopia and tritanopia. The closest pair stays 13.9 apart for the first two and 10.2 for tritanopia (22.8 for normal colour vision, on a scale where black and white are 100 apart), and every colour has a contrast of at least 3:1 against black. Such simulations support the choice; they do not guarantee what every viewer sees. Colour is therefore never the only carrier: names, captions and the ledger give the lab as well.

Every frame is a function of its time alone and gathers light for half the frame interval, like a camera shutter. A test renders the whole film and counts, pixel by pixel, what brightens and darkens more than three times within a second. The area stays below the limit of [WCAG 2.2, criterion 2.3.1](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html).

The score uses the same clock; see [the score](audio.md).

## Updating and verification

Open each proposed primary source and check the model name, stated date, launch/preview status, and access distinction. Keep a note when sources disagree. Add records in the order of their dates, store differently named models separately, and move `endDate` / `verifiedOn` only after reviewing that window. Then refresh the scores with `frontier scores`, the numbers in the documents with `frontier docs`, and `preview/` with `frontier build --out preview`, and look at the opening, each year, the crowded months and the ending in both formats.

`frontier check` validates the structure, real calendar dates, their order and window, HTTPS sources on the official domains of the labs, and duplicate identifiers or names. `frontier verify` compares every published file with a fresh one: texts byte for byte, films by format, length, embedded description and pictures at six moments, the soundtrack by loudness and true peak. CI runs both, together with the tests, on Linux and macOS. None of this reads the sources or proves that the editorial sample is complete.
