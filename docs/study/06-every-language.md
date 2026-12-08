# Every language: models, tiers and UI (study, 8 Dec 2026)

Scope: the owner wants every language on the planet covered, with a best recommended model per language that the user can override.
This builds on `03-languages-and-models.md` (the 101 catalog languages, three picks each) and `models.md`.

Machine-readable registry: `docs/study/06-language-registry.json` (7,038 entries, one per line).

How to read this:

- **OBSERVED** = I read it on the page or in the file (source tag in brackets).
- **INFERRED** = my reasoning, not measured.
- Source tags (**[R1]**, **[W5]** …) are listed in [Sources](#sources). Everything was read on 7–8 Dec 2026.
- Nothing was installed and no model weights were downloaded. I read four public language lists as plain text (Omnilingual's CSV and language list, the ISO 639-3 tables, Glottolog's language table and family trees, and MMS's file list from the Hugging Face API). I also ran a 15-line Swift tool that asks macOS for the CLDR names of language codes.

---

## Summary

- **The planet:** ISO 639-3 lists **7,021 living languages**. 161 of them are sign languages, which speech models can't transcribe. That leaves **6,860 spoken languages** **[R3][R4]**.
- **Tiers among those 6,860 (OBSERVED counts from the registry):**

  | Tier | What it means                                                            | Languages                                                            |
  | ---- | ------------------------------------------------------------------------ | -------------------------------------------------------------------- |
  | 1    | Measured in the app's catalog (FLEURS, Q8_0)                             | **85** (the 84 measured in `03` + Kyrgyz, measured in catalog 0.5.0) |
  | 2    | Not measured in the catalog, but a model publishes a per-language number | **1,560** (all but one from Meta's Omnilingual ASR table)            |
  | 3    | A model claims it, but there's no number                                 | **29**                                                               |
  | 4    | No speech model claims it                                                | **5,186**                                                            |
  - Tiers 1–3 cover **1,674 spoken languages (24%)**.
  - The registry also has 17 entries outside the 6,860: 14 macrolanguage, historical or constructed codes that Omnilingual uses (Oromo, Fula, Kurdish, Latin, Ancient Greek, Esperanto, Toki Pona…), plus Dogri, Konkani and Sanskrit, which ISO lists as macrolanguages.

- **One model does almost all of the long tail: Meta Omnilingual ASR.**
  - It covers **1,663** of the registry's languages, and Meta publishes a character error rate (CER) for 1,683 language/script rows **[R1][R2]**.
  - It is **Apache-2.0** **[W1]**. That makes it usable in a commercial app.
- **MMS can be skipped.** It adds nothing Omnilingual lacks except **South Azerbaijani**. Its weights are **CC-BY-NC-4.0 (no commercial use)** **[W7][W8]**.
- **The surprise is inside the existing 101.** For all **42 catalog languages graded D or F**, Omnilingual 7B reports CER of **1.6–17%**.
  - Examples: Amharic (catalog 116% WER, Omnilingual 5.7% CER), Georgian (94% vs 1.9%), Swahili (34% vs 2.8%), Bangla (55% vs 2.8%), Persian (28% vs 3.4%), Hebrew (27% vs 6.7%) **[L1][R1]**.
  - CER is not WER, and the test sets differ. Across 25 languages where both numbers are good, catalog WER runs about **3× Omnilingual CER** (range 1.1–6.4×). Even at 3×, most of these move from F to B or C. INFERRED.
- **Gaps nobody local fills:** Sesotho, Swati, Venda, South Ndebele, Tongan, Navajo, Cherokee, Greenlandic, North Sámi, Wu Chinese (Shanghainese), Swiss German and Sanskrit are in **neither** Omnilingual nor MMS **[R1][R2][R5]**.
  - Deepgram covers Venda, South Ndebele and Swiss German in the cloud **[W13]**.
- **Running it on a Mac:**
  - No GGUF, whisper.cpp or transcribe.cpp port exists yet. The transcribe.cpp request (#105) is open. The maintainer said of wav2vec2 support (#91, which Omnilingual CTC is built on) "we definitely should port it" **[W6]**.
  - Two Apache-2.0 runtimes already run the **CTC** models on Apple Silicon:
    - sherpa-onnx (int8 ONNX, 300M and 1B) **[W5]**;
    - speech-swift (MLX 300M–7B, 4/8-bit; CoreML 300M) **[W4]**.
- **Best way to cover the long tail locally (INFERRED):** port **Omnilingual CTC 1B v2** into transcribe.cpp, about 0.55–1 GB at 4/8-bit **[W4]**.
  - Show it as the Recommended pick for Tier 2 languages, and for Tier 1 languages graded D/F once it is measured on FLEURS.
  - The 7B zero-shot model (teach a new language with 10 examples) needs about 20 GB of GPU memory **[W1][W3]**. That doesn't fit a 16 GB Mac, so Tier 4 is honestly "not available yet".
- **UI:**
  - One search box that matches native name, English name, ISO code, alias and country.
  - Dialects as children of a parent (Arabic → Egyptian, Levantine, Moroccan…). Chinese script as an output setting.
  - Plain quality words with the evidence behind them. "Not tested" where there is no number.
  - Unsupported languages appear only when searched for, with a close relative suggested when there is one.

---

## 1. Models beyond the 101

### 1.1 Meta Omnilingual ASR (Nov 2025, v2 Dec 2025)

What it is (OBSERVED **[W1][W2][W3]**):

- **Coverage:** "1,600+ languages", over 500 never covered by any ASR before.
  - The code list `lang_ids.py` has **1,668** language+script codes (1,648 ISO codes). It hasn't changed since the first commit on 10 Nov 2025 **[R2]**.
  - The per-language results CSV (30 Dec 2025) has **1,683 rows**, 23 of them not in `lang_ids.py` (e.g. `npi_Deva`, `nno_Latn`, `sat_Olck`). Probably v2 additions (INFERRED) **[R1]**.
  - speech-swift says 1,672; a third-party docs site says 1,682. Use the files, not the headlines.
- **Licence:** README: "code and models are released under the Apache 2.0". The HF model cards say `apache-2.0` **[W1][W8]**.
  - **Small trap:** GitHub can't detect the repo licence (`NOASSERTION`), and `lang_ids.py` carries a "BSD-style" header. Read `LICENSE` itself before shipping (not opened).
  - The training corpus on HF is CC-BY-4.0.
- **Variants** (parameters · FP32 download · GPU memory at BF16, 30 s audio · speed on an A100):

  | Family           | 300M                          | 1B                            | 3B                           | 7B                            | Notes                                                                      |
  | ---------------- | ----------------------------- | ----------------------------- | ---------------------------- | ----------------------------- | -------------------------------------------------------------------------- |
  | CTC v2           | 325M · 1.3 GiB · ~2 GiB · 96× | 975M · 3.7 GiB · ~3 GiB · 48× | 3.1B · 12 GiB · ~8 GiB · 32× | 6.5B · 25 GiB · ~15 GiB · 16× | Encoder + one linear layer. Fast. No language input.                       |
  | LLM v2           | 1.63B · 6.1 GiB · ~5 GiB      | 2.28B · 8.5 GiB · ~6 GiB      | 4.4B · 17 GiB · ~10 GiB      | 7.8B · 30 GiB · ~17 GiB       | Encoder + text decoder. Optional language+script code. ~1× relative speed. |
  | LLM Unlimited v2 | same as LLM                   |                               |                              |                               | Any audio length (15 s segments). Accuracy said to be on par.              |
  | LLM 7B ZS        |                               |                               |                              | 7.8B · 30 GiB · ~20 GiB       | Zero-shot. Needs **exactly 10** audio+text examples of the new language.   |
  - **Limit:** CTC and LLM accept only clips **under 40 s**. The app already splits on silence (VAD), so this is manageable (INFERRED).

- **Accuracy** (paper **[W2]**):
  - FLEURS-81 test CER:

    | Model            | CER      |
    | ---------------- | -------- |
    | 300M-CTC         | 11.8     |
    | 1B-CTC           | 8.6      |
    | 3B-CTC           | 7.8      |
    | 7B-CTC           | 7.3      |
    | 300M-LLM         | 7.8      |
    | 1B-LLM           | 6.6      |
    | 7B-LLM           | **5.6**  |
    | Whisper large-v3 | **22.6** |

  - 7B-LLM beats Whisper large-v3 on 65 of 81 languages.
  - Against Google USM on FLEURS-102: 6.2 vs 6.9 CER. Against MMS: 6.2 vs 6.3.
  - Share of languages with CER < 10 for 7B-LLM: high-resource 95%, mid-resource 95%, **low-resource (< 10 h of training data) 36%**.
  - Zero-shot on 32 held-out languages: 31.0% CER without examples → **14.4% with 10 examples**.
  - "CTC models often fail due to script misprediction". The LLM variants take a language code, and with it CER drops (CV22: 11.8 → 7.9).

- **Per-language numbers** **[R1]**: the CSV is for the **7B LLM** only. It gives CER and training hours per language.
  - Median CER 2.4. 1,290 of 1,683 rows under 10 (77%; the README says 78%).
  - The test sets are Meta's own mix (MMS-lab, FLEURS, CV, their corpus). Languages with < 30 min of test data were excluded **[W2]**.
  - **No per-language numbers are published for 300M/1B/3B or CTC.** The FLEURS-81 averages above suggest CTC-1B errs about 1.5× the 7B-LLM. INFERRED.
- **Weak spots in its own table:**
  - Japanese 19.2, Cantonese 17.0, Mandarin 11.5 CER: much worse than the catalog's CJK picks.
  - Kashmiri **165.8**.
  - Min Dong Chinese 121.1.
  - Gulf Arabic 41.8, Najdi Arabic 38.9.
- **Running on Apple Silicon** (OBSERVED unless marked):
  - **sherpa-onnx** (k2-fsa, Apache-2.0): CTC 300M int8 (`model.int8.onnx` 348 MB) and CTC 1B int8, packaged 12 Nov 2025 **[W5]**.
    - One published speed: RTF 0.225 (about 4.4× real time) with 2 CPU threads. The hardware isn't named; the log shows a macOS path.
    - No LLM variants.
  - **speech-swift** (soniqo, Apache-2.0, active Dec 2026): CTC only **[W4]**.
    - MLX 300M (193 MB 4-bit / 342 MB 8-bit), 1B (549 MB / 1,006 MB), 3B (1.71 / 3.16 GB), 7B (3.55 / 6.63 GB).
    - CoreML 300M int8 (312 MB, 5 s or 10 s windows, Neural Engine).
    - "CTC does not take a language hint". No Apple Silicon speed numbers.
  - **transcribe.cpp:** no support **[W6]**.
    - #105 "Support for omnilingual-asr" (open, 22 Jul 2026).
    - #91 "Add wav2vec2 support" (open). cjpais, 20 Sep 2026: "I do think we definitely should port it."
    - Omnilingual CTC is a wav2vec2 encoder plus a linear CTC head **[W3]**, so a wav2vec2 port gets most of the way. INFERRED.
  - **GGUF / whisper.cpp / official ONNX:** none found.
  - **Speed on an M1 Pro:** not measured anywhere. INFERRED: CTC-1B is a ~1B-parameter encoder, about Canary 1B's size. Expect about 0.5–1.5 s per 30 s on Metal once ported. Low confidence.

### 1.2 Meta MMS (2023)

- **Models** **[W7][R5]**:
  - MMS-1B-all: **1,162** languages, one small adapter per language. The HF file list has 1,198 adapters for 1,159 ISO codes, some split by script or dialect (e.g. `cak-dialect_central`, `uzb-script_cyrillic`).
  - MMS-1B-L1107: 1,107 languages.
  - LID models for 126 up to **4,017** languages.
  - TTS for 1,100+ languages.
- **Licence:** "The MMS code and model weights are released under the CC-BY-NC 4.0 license" **[W7]**.
  - HF confirms `cc-by-nc-4.0` for mms-1b-all, mms-300m, mms-lid-4017 and mms-zeroshot-300m **[W8]**.
  - **Non-commercial: don't ship any of it.**
- **Coverage vs Omnilingual:** 1,158 of MMS's 1,159 codes are also in Omnilingual. The only one missing is South Azerbaijani (`azb`) **[R1][R2][R5]**.
- **Runs on a Mac?** Yes, through transformers or sherpa-onnx exports (INFERRED; not checked). It doesn't matter here, because of the licence.

### 1.3 Whisper (OpenAI)

- 99 languages, plus Cantonese in v3 (100 codes in the catalog's `whisper-large-v3`) **[L2]**.
- Already in the app. MIT (turbo) and Apache-2.0 (others, as tagged in the catalog) **[L2]**.
- 99 of its 100 are also in Omnilingual. The exception is **Sanskrit** **[R1]**.
- It is the catalog's best pick for most F-grade languages, and Omnilingual's table beats it on every one (see §2.3).

### 1.4 Cloud services (no local option unless noted)

| Service                                            | Languages                                                                                                                                                           | Per-language accuracy published?                                                | Notes                                                                                                                                                                                         |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Google Chirp 3** (STT v2)                        | "85+ languages and locales" (release notes). I counted ≥ 112 `chirp_3` locale codes (~82 languages) on the supported-languages page; the page was cut off **[W10]** | No                                                                              | Has `language_codes=["auto"]`. Cloud only. Its African coverage: af, am, ha, nso, sw, wo, xh, yo, zu (Igbo and Kinyarwanda only on older models) **[W10]**                                    |
| **Google USM**                                     | 300+ languages (research, 2023); "first step towards 1,000 languages"; API only on request **[W9]**                                                                 | Averages only                                                                   | Not a product you can call                                                                                                                                                                    |
| **Azure AI Speech**                                | "over 140 locales" for speech to text. The new LLM Speech (09-2026) model covers 50 languages / 60+ locales **[W11]** (search summary)                              | No                                                                              | Has on-prem containers (not checked)                                                                                                                                                          |
| **AssemblyAI**                                     | Universal-2: 99 languages. Newer Universal-3.x / "STT-3.7": 6–32 languages, falling back to Universal-2. The docs contradict each other **[W12]** (search summary)  | No                                                                              |                                                                                                                                                                                               |
| **Deepgram Nova-3**                                | **104** languages: 55 in one multilingual model + 49 single-language models **[W13]**                                                                               | No                                                                              | Covers long-tail languages others miss: Abkhaz, Adyghe, Kabardian, Kabyle, Eastern Mari, Bodo, Santali, Konkani, Kalenjin, Taita, Venda, Tswana, South Ndebele, Swiss German, Western Frisian |
| **ElevenLabs Scribe v2 / v3**                      | "90+" (a list of about 100 codes on the docs page) **[W14]**                                                                                                        | **Yes, as bands:** ≤5% WER (36 languages), 5–10% (21), 10–20% (18), 25–50% (19) | Its lowest band is mostly African and South Asian languages (Amharic, Igbo, Yoruba, Zulu, Xhosa, Urdu, Sindhi, Pashto…)                                                                       |
| **Apple** SpeechTranscriber / DictationTranscriber | 45 / 54 locales on this Mac (macOS 27.2.1) **[L3]**. New vs the 101: Kashmiri (`ks-IN`), Maithili (`mai-IN`), Odia (`or-IN`), plus mixed Indian (`mul-IN`)          | No                                                                              | On-device, free, already discussed in `03`                                                                                                                                                    |

### 1.5 Regional models

**Africa**

- **Intron Sahara v2:** proprietary and cloud-first. 31 → 57 → 63 African languages in 2026 press coverage. Offline enterprise deployment via NVIDIA. No open weights **[W15]**.
- **Lelapa AI Vulavula:** API covering isiZulu, Sesotho, Afrikaans, South African English and African French. Offers private on-prem deployment **[W16]**. Proprietary.
- **DONDO (Khaya AI / Ghana NLP, 2026):** 21 single-language + 5 multilingual w2v-BERT 2.0 CTC models for 27 varieties (Twi, Ewe, Ga, Fante, Dagbani, Hausa, Nigerian Pidgin, Wolof, Krio, Temne, Kikuyu, Meru, Shona…). **Apache-2.0**. Average WER about 10–13% on mostly religious read speech **[W17]**.
  - A w2v-BERT CTC port is close to the wav2vec2 work above. INFERRED.
- **NVIDIA:** no official Parakeet for African languages; the multilingual Parakeet models are European and Asian.
  - Community `akera/parakeet-tdt-salt` covers 10 East African languages (Luganda, Acholi, Lugbara, Ateso, Runyankole, Kinyarwanda, Swahili…), **CC-BY-4.0** **[W18][W8]**.
  - A Jul 2026 paper adapts Nemotron 3.5 Streaming 0.6B to Kikuyu, Dholuo and Kalenjin **[W18]**.
- Tier 1+2 already covers **598 African languages** with a number (589 of them only through Omnilingual; by Glottolog macroarea).

**India**

- **AI4Bharat IndicConformer 600M multilingual:** the 22 scheduled languages. Hybrid CTC/RNNT. **MIT**.
  - HF requires accepting terms (`gated: auto`) **[W26][W8]**.
  - No official per-language WER found. A CoreML RNNT conversion exists on HF.
  - The only language it adds over Omnilingual is **Sanskrit**. Omnilingual has Konkani and Dogri under individual codes (`gom`, `knn`, `dgo`).
- **Apple SpeechTranscriber** has 14 Indian locales + `mul-IN` **[L3]**.

**Arabic dialects**

- `03` covers MSA and the Cohere Arabic model. Omnilingual publishes per-dialect CER **[R1]** (training hours in brackets):

  | Variety                | CER           | Variety                    | CER         |
  | ---------------------- | ------------- | -------------------------- | ----------- |
  | Standard (`arb`)       | 2.4 (1,146 h) | Moroccan (`ary`)           | 4.2 (8 h)   |
  | Hijazi (`acw`)         | 4.6 (18 h)    | North Mesopotamian (`ayp`) | 7.8 (4 h)   |
  | Saidi Egyptian (`aec`) | 8.9 (2 h)     | Egyptian (`arz`)           | 9.9 (6 h)   |
  | Libyan (`ayl`)         | 10.6 (15 h)   | Levantine (`apc`)          | 11.5 (6 h)  |
  | Mesopotamian (`acm`)   | 14.7 (2 h)    | Sudanese (`apd`)           | 14.9 (7 h)  |
  | Tunisian (`aeb`)       | 20.1 (16 h)   | Algerian (`arq`)           | 28.3 (6 h)  |
  | Najdi (`ars`)          | 38.9 (14 h)   | Gulf (`afb`)               | 41.8 (15 h) |
  - Small test sets on few hours of data. Treat these as directional.
  - Not covered: Chadian, Shihhi, Baharna Arabic.

- The open Arabic leaderboard (MSA, Egyptian, Gulf, Levantine, Maghrebi) is the fair comparison. Cohere Transcribe Arabic claims the top average there (vendor claim) **[W20]**.

**Southeast Asia**

- **Typhoon ASR Real-time** (Thai, 115M FastConformer, Jan 2026): **CC-BY-4.0** **[W19][W8]**.
- **PhoWhisper** (Vietnamese): **BSD-3** **[W8]**.
- **SeaLLMs-Audio-7B** (id, th, vi, en, zh): custom "seallms" licence **[W8]**. Check before use.
- **MERaLiON-2-10B-ASR** (Singapore's languages + SEA): custom "MERaLiON Public License v3" **[W8]**, 10B parameters. Too big, and the licence needs reading.
- **Polyglot-Lion:** a Qwen3-ASR fine-tune for Singapore's four languages, trained only on public data **[W19]** (licence not checked).

**Indigenous and low-resource**

- **Omnilingual** is the main local option: Quechuan (39 varieties), Otomanguean (107), Mayan, Tupian and others; 207 North American and 158 South American languages carry a number.
- **Mozilla Common Voice** Scripted Speech v26.0 (Jun 2026) has **294 languages** **[W21]**. It is CC0 test and training data (licence INFERRED, well known). It is the natural place to measure Tier 2/3 languages ourselves.
- **Zero-shot:** Omnilingual LLM 7B ZS with 10 recordings (above). MMS zero-shot (`mms-zeroshot-300m`) is **CC-BY-NC** **[W8]**.

---

## 2. Tiers for all spoken languages

### 2.1 How the registry was built

- **Language list:** SIL ISO 639-3 code tables (current file last modified 15 Oct 2026). Every Individual + Living code: 7,021 **[R3]**.
  - Plus any code a model uses that isn't in that set: 14 macrolanguage/historical/constructed codes and 3 Indic macrolanguage codes (Dogri, Konkani, Sanskrit).
- **Families, coordinates, countries:** Glottolog 5.4 CLDF, released 10 Nov 2026 **[R4]**. Sign languages detected by Glottolog family: 161.
- **Names:**
  - English: macOS's CLDR name when there is one without a comma, else the ISO reference name.
  - Native: macOS CLDR (Foundation `Locale`) only when CLDR has data for that language. That is just **290** entries **[L4]**. Everything else is `null`, not guessed.
- **Same language, different codes:** the catalog, Whisper and Apple use macrolanguage codes (`ar`, `zh`, `fa`, `ms`, `sw`…). Omnilingual uses individual codes (`arb`, `cmn`, `zsm`, `swh`…).
  - I merged them under the individual code (`ar` → `arb`, `zh` → `cmn`, `fa` → `pes`, `ms` → `zsm`, `sw` → `swh`, `et` → `ekk`, `lv` → `lvs`, `uz` → `uzn`, `az` → `azj`, `mn` → `khk`, `ne` → `npi`, `ps` → `pbt`, `mg` → `plt`, `yi` → `ydd`, `sq` → `als`, `or` → `ory`, `no` → `nob`, `tl` → `fil`). The 639-1 code stays on the entry. INFERRED mapping.
  - Other members (Egyptian Arabic, Hakka…) stay separate entries.
- **Tier rules:**
  - **1** = measured in the catalog: the 84 measured in `03-language-picks.json` (reused, not recomputed), plus Kyrgyz (`gigaam-multilingual-v2` 5.9% WER in catalog 0.5.0, an uncurated model) **[L1][L2]**.
  - **2** = a published per-language number: Omnilingual 7B CER **[R1]**, or (for Kurdish only) an ElevenLabs band **[W14]**.
  - **3** = claimed by a model with no number: Omnilingual list without a CSV row, MMS, Whisper, IndicConformer, Apple, Deepgram, ElevenLabs without a band; or only the language's macrolanguage is supported.
  - **4** = nothing.
- **The 17 unmeasured catalog languages aren't Tier 1:** catalog languages without a measurement (Basque, Tatar, Breton, Tibetan, Yiddish…) are Tier 2 when Omnilingual has a number. Only Sanskrit stays Tier 3. They keep `in_app_catalog: true` and their `03` pick.

### 2.2 Counts

Spoken, living, individual languages (6,860):

| Tier | Count | Detail                                                                                                                                                                                                                                                                                                                                                                      |
| ---- | ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | 85    | See `03` for grades: 11 A, 19 B, 12 C, 8 D, 34 F (from `03`), plus Kyrgyz                                                                                                                                                                                                                                                                                                   |
| 2    | 1,560 | All from Omnilingual CER (7B LLM): ≤ 5: 1,075 · 5–10: 107 · 10–20: 150 · 20–30: 112 · > 30: 116                                                                                                                                                                                                                                                                             |
| 3    | 29    | 21 covered only through their macrolanguage (Oromo ×3, Fulfulde ×4, Guaraní ×3, Kalenjin ×4, Zaza ×2, Inupiaq ×2, Sardinian ×2, Southern Kurdish). 4 in Omnilingual's list with no number (Lower Sorbian, Paraguayan Guaraní, Khiamniungan Naga, Tahaggart Tamahaq). South Azerbaijani (MMS only, non-commercial). Swiss German, Venda, South Ndebele (Deepgram cloud only) |
| 4    | 5,186 | By Glottolog area: Papunesia 1,760 · Africa 1,533 · Eurasia 1,161 · North America 312 · South America 244 · Australia 170                                                                                                                                                                                                                                                   |
| —    | 161   | Sign languages (no tier)                                                                                                                                                                                                                                                                                                                                                    |

- The Tier 2 bands above count the 1,560 living individual languages. Over all 1,573 Tier 2 registry entries with a CER (adding the 13 macro/historical/constructed codes): ≤ 5: 1,083 · 5–10: 109 · 10–20: 153 · 20–30: 112 · > 30: 116.
- Kurdish (macro `kur`) is the one Tier 2 entry with only a cloud band (ElevenLabs).
- **Training data matters most:**
  - Among Tier 2 entries with ≥ 10 h of training audio, 1,007 of 1,057 have CER ≤ 10.
  - With < 10 h, only 185 of 516 do **[R1]**.
- **Coverage share by area** (Tier 1–3 / all spoken):

  | Area          | Covered     |
  | ------------- | ----------- |
  | Africa        | 609 / 2,142 |
  | Eurasia       | 370 / 1,531 |
  | Papunesia     | 319 / 2,079 |
  | North America | 207 / 519   |
  | South America | 162 / 406   |
  | **Australia** | **3 / 173** |

- **Tier 4 includes questionable entries:** 81 languages Glottolog files under "Bookkeeping" (doubtful or spurious ISO codes) and 18 "Unattested". The real gap is a little smaller than 5,186.
- **Speaker-weighted coverage** isn't computed. No open speaker-count source was used (Ethnologue is paywalled).
  - INFERRED: Tier 1–2 almost certainly covers well over 95% of the world's speakers. The 5,186 are mostly small languages.
  - Notable exceptions: Sesotho (~6M), Wu Chinese (~80M), Swati, Tongan, Navajo.

### 2.3 Tier 1 languages where the catalog is weak but Omnilingual isn't

Catalog best (WER, from `03`) vs Omnilingual 7B CER **[L1][R1]**. Remember: CER ≠ WER. The median ratio is ~3× on languages where both are good, so multiply the CER by ~3 for a rough WER (INFERRED).

| Language      | Catalog pick, WER      | Omni CER |
| ------------- | ---------------------- | -------- |
| Burmese       | whisper-medium 117.5   | 4.4      |
| Amharic       | whisper-medium 116.3   | 5.7      |
| Sindhi        | whisper-small 112.2    | 6.6      |
| Shona         | whisper turbo 110.9    | 1.9      |
| Assamese      | whisper turbo 101.2    | 5.2      |
| Lao           | whisper-large-v3 100.3 | 6.6      |
| Irish         | Fun-ASR-MLT-Nano 100.1 | 17.2     |
| Malayalam     | whisper turbo 98.8     | 5.3      |
| Yoruba        | whisper-large-v3 97.3  | 9.0      |
| Khmer         | whisper turbo 95.2     | 4.8      |
| Georgian      | whisper-large-v3 94.0  | 1.9      |
| Somali        | whisper-large-v3 91.1  | 6.1      |
| Pashto        | 89.1                   | 12.6     |
| Uzbek         | 86.3                   | 3.9      |
| Luxembourgish | 85.7                   | 5.9      |
| Hausa         | 85.7                   | 3.5      |
| Mongolian     | 85.6                   | 5.5      |
| Tajik         | 76.3                   | 2.1      |
| Lingala       | 72.2                   | 3.9      |
| Occitan       | 69.2                   | 10.2     |
| Gujarati      | 66.4                   | 2.6      |
| Telugu        | 63.0                   | 6.5      |
| Punjabi       | 57.4                   | 4.3      |
| Bangla        | 55.0                   | 2.8      |
| Javanese      | 53.8                   | 1.8      |
| Belarusian    | 43.8                   | 1.6      |
| Armenian      | 43.6                   | 1.9      |
| Nepali        | 40.4                   | 12.3     |
| Māori         | 38.8                   | 6.7      |
| Marathi       | 34.3                   | 3.7      |
| Swahili       | 34.0                   | 2.8      |
| Afrikaans     | 32.4                   | 4.7      |
| Kannada       | 32.0                   | 2.3      |
| Welsh         | 30.7                   | 4.0      |
| Serbian       | 28.5                   | 3.0      |
| Persian       | Qwen3-ASR 1.7B 28.3    | 3.4      |
| Hebrew        | 26.7                   | 6.7      |
| Urdu          | 21.8                   | 3.5      |
| Icelandic     | 21.4                   | 3.8      |
| Kazakh        | 21.3                   | 2.6      |
| Azerbaijani   | 21.1                   | 2.9      |
| Tamil         | 20.0                   | 5.2      |

- Caveats:
  - These are 7B LLM numbers on Meta's test mix. A 1B CTC on a Mac will be worse, probably ~1.5× (INFERRED from FLEURS-81 averages).
  - **This is the strongest case for adding Omnilingual: it would lift ~40 languages the app already lists from unusable to usable.**
  - It must be measured in transcribe.cpp's own FLEURS harness before it gets a real grade.
- **Where Omnilingual is not the answer:**
  - English: 3.0 CER vs Parakeet 3.99 WER, i.e. not better once the ratio is applied.
  - CJK: Japanese 19.2, Cantonese 17.0, Mandarin 11.5 CER, against catalog CER of 2.3 / 7.9 / 7.6.
  - Keep the catalog picks for every A/B/C language.

### 2.4 Tier 4 fallback (INFERRED heuristic, in the registry)

- **Macrolanguage member** (e.g. West Central Oromo, only "Oromo" is listed) → suggest the macrolanguage entry.
- **Otherwise:** take the Glottolog family tree and pick the supported language with the deepest shared ancestor. Ties go to the geographically nearest. "Supported" means Tier 1 with error < 20, or Tier 2 with CER ≤ 10.
  - Each suggestion records the ancestor's name and a `closeness` ratio (shared depth / own depth). ≥ 0.7 = close, ≥ 0.5 = moderate, else distant.
  - A second field, `tier1_alternative`, offers the closest relative that has a measured catalog grade (e.g. Hindi for an Indo-Aryan language).
- **Result for Tier 4:** 2,151 close · 1,322 moderate · 858 distant · 855 with no supported relative at all (95 isolates, Hmong-Mien 39, Sepik 34, Salishan 18…). These get zero-shot only.
- **Usefulness:** a relative only helps when the languages share spelling and most vocabulary (e.g. Swiss German → German, Tongan → Samoan is already a stretch). **Only offer "close" suggestions in the UI.** INFERRED.
- Every Tier 3/4 entry also notes `omniASR_LLM_7B_ZS + 10 example pairs`. That is the real long-term answer, but too big for a 16 GB Mac today.

---

## 3. How to present "every language" (onboarding and Models page)

### 3.1 What others do (OBSERVED)

- **Wispr Flow** **[W22]**:
  - On Mac and Windows, the search "matches English names, native names and aliases". Multi-select with no limit; variants inside a group replace each other.
  - Auto-detect exists, but only **23** of its 100+ languages can be identified from speech. Urdu, Hebrew, Tamil and others must be picked by hand.
  - **One language per dictation**, except an explicit "Hinglish" choice.
  - Labels mix English and native text ("German - Swiss (Deutsch)", "Cantonese (粵語)"). No quality tiers shown.
- **Superwhisper** **[W23]**:
  - Language is set per mode, inside voice settings.
  - "Automatic" can wrongly translate into English. The documented fix is to add a phrase in your language to Vocabulary.
  - No published language count or per-language quality found.
- **Gboard:**
  - Keyboards: "900+ language varieties across 70+ writing systems" (Google Research, 2019).
  - Voice typing: far fewer (119 varieties in 2017; "advanced voice typing" in 6) **[W24]** (search summaries).
  - Its picker UI was not checked.
- **Lesson:** nobody shows honest quality per language. Wispr is the bar for search (native + English + aliases) and for being upfront that auto-detect only works for some languages.

### 3.2 Recommendation (INFERRED)

**Onboarding, "Which languages do you speak?"**

1. Pre-fill from the Mac's preferred languages and keyboard input sources. That covers most users in one tap.
2. One search field matching:
   - native name (CLDR, when known);
   - English name;
   - ISO 639-1 / 639-3 code;
   - ISO reference name and Glottolog name as aliases;
   - macrolanguage name ("Arabic" finds every Arabic variety);
   - country names (CLDR) from Glottolog's country list.

   Ignore case and diacritics. Score exact code and name-prefix matches first.

3. Each result row:
   - **native name** large, English name small;
   - region/countries;
   - one quality line (below).

   Never show a letter grade that came from a different metric.

4. Default view = "Your languages" + "Most used", about 40 languages. Everything else appears only through search.
   - Tier 4 languages only appear when searched for, in a muted row: "No speech model yet". Show "Try {close relative}" only when `closeness = close`.

**Quality line wording (plain, from the registry):**

| Tier | Line                                                                   | Badge                                                                                                                 |
| ---- | ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| 1    | `03`'s words ("Very good: about 4 wrong words in 100 on read speech")  | Grade letter                                                                                                          |
| 2    | "Meta's test: about 3 wrong letters in 100. Not yet tested in Kalima." | **Not tested here** (no letter). Optional "est. B" only once the ×3 rule is checked against the app's own FLEURS runs |
| 3    | "Supported by {model}. No published accuracy."                         | **Not tested**                                                                                                        |
| 4    | "No speech model for this language yet."                               | No badge                                                                                                              |

- Below 20% WER (or 7% CER), add "expect to correct a lot".
- **Cloud-only** languages (Swiss German, Venda, South Ndebele): only if the app ever offers cloud; label "online only".

**Dialects, scripts, regions:**

- **Arabic:** one parent "Arabic / العربية" with children:
  - Modern Standard Arabic (Tier 1);
  - Egyptian, Levantine, Moroccan, Gulf, Hijazi, Najdi, Iraqi, Sudanese, Tunisian, Algerian, Libyan (Tier 2, each with its own number).

  Picking the parent means Standard Arabic + the Cohere model (as in `03`). Picking a dialect can route to Omnilingual once it's added.

- **Chinese:**
  - Languages are Mandarin, Cantonese, Hakka, Min Nan, Min Dong, Wu.
  - **Simplified / Traditional / HK is an output setting**, which the app already has as `ChineseScript`, not a language. Omnilingual has `cmn_Hans`/`cmn_Hant` and `yue_Hans`/`yue_Hant` rows.
- **Script choice generally:** Serbian Cyrillic/Latin, Uzbek Latin/Cyrillic, Punjabi Gurmukhi/Shahmukhi, Urdu Arabic/Latin/Devanagari (Omnilingual lists all three). Show as a small "Write in: …" setting under the language, defaulting to the most-trained script.
- **Norwegian** Bokmål and Nynorsk stay separate languages. So do Persian/Dari/Tajik and Malay/Indonesian.
- **Regions (en-GB vs en-US):** only matter for Apple's locales and spelling. Keep them as a sub-setting, not separate list rows.

**Mixed-language pairs:**

- Let the user pick up to 3 languages (Monologue does 3, Wispr unlimited).
- The engine then picks the best model that **covers all chosen languages**, pinning the dominant one. That is what `03` found works for Arabic + English.
- Show a per-pair line: "Mixing in one sentence: tested" only for known-tested pairs: Arabic+English (Cohere's test, `03`), Hindi+English (Apple `mul-IN`; Wispr's Hinglish). Everything else: "Mixing in one sentence: not tested".
- Don't promise auto-detect beyond the language-ID model's 107 languages (VoxLingua107, already in the catalog) **[L2]**.

**Models page:**

- Same search box as a filter.
- Each model card shows "{N} languages, {M} tested in Kalima".
- For a selected language, list models sorted by the registry's error, with metric and source shown ("FLEURS WER" vs "Meta CER").
- The user can always override the Recommended pick (owner requirement). Keep "Recommended for {language}" as a badge, not a lock.

---

## 4. What to add to the catalog and backend

**Data model** (catalog schema + app):

- A language key that survives the long tail: **ISO 639-3** (+ 639-1 alias) + optional **script** (ISO 15924) + optional dialect (Glottocode). Omnilingual's own format is `arz_Arab`.
- Today the app keys by 639-1 or BCP-47-ish (`ar`, `zh`, `fil`, `yue`), which runs out after ~180 languages.
- Per result:
  - `metric` (wer/cer);
  - `testSet` (FLEURS vs other);
  - `source` (catalog run, vendor card, paper);
  - `trainHours` when known.

  Without these, a CER from Meta and a WER from FLEURS get mixed, which is the trap §2.3 shows.

- A `tier` and `fallback` per language, generated at build time from a slimmed registry. Ship only codes, names, tier, best model and fallback. **Don't** ship the full ISO table: see the licence notes below.

**Models to add, with licences:**

| Model                                            | Licence                             | Why                                                                    | Status / effort                                                                                                                  |
| ------------------------------------------------ | ----------------------------------- | ---------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| **Omnilingual CTC 1B v2** (and 300M as "Faster") | Apache-2.0 (confirm `LICENSE` file) | 1,600+ languages, ~40 catalog languages from F to usable               | Needs a wav2vec2 arch in transcribe.cpp (#91/#105). Then GGUF + FLEURS sweep. 4-bit ≈ 0.55 GB, 8-bit ≈ 1 GB (MLX sizes **[W4]**) |
| Omnilingual LLM 300M/1B v2 (+ Unlimited)         | Apache-2.0                          | Takes the language code, which fixes CTC's script mistakes; better CER | Larger port (encoder + decoder). 1.6–2.3B params. Later                                                                          |
| Omnilingual LLM 7B ZS                            | Apache-2.0                          | Tier 4 by teaching with 10 recordings                                  | ~20 GB GPU memory; not for 16 GB Macs (INFERRED)                                                                                 |
| IndicConformer 600M                              | MIT (HF terms gate)                 | Second opinion for 22 Indian languages, Sanskrit                       | Conformer CTC/RNNT, close to the existing NeMo ports. No per-language numbers found                                              |
| DONDO (Khaya AI)                                 | Apache-2.0                          | West/East African varieties                                            | w2v-BERT CTC; follows the wav2vec2 port                                                                                          |
| Typhoon ASR Real-time                            | CC-BY-4.0                           | Thai streaming, 115M                                                   | FastConformer, close to Parakeet                                                                                                 |
| PhoWhisper                                       | BSD-3                               | Vietnamese                                                             | Whisper arch, already supported                                                                                                  |
| parakeet-tdt-salt                                | CC-BY-4.0                           | 10 East African languages                                              | Parakeet arch, already supported                                                                                                 |

**Don't add (licence traps):**

- **MMS (all of it: mms-1b-all, mms-300m, mms-lid-4017, mms-zeroshot-300m): CC-BY-NC-4.0, no commercial use** **[W7][W8]**. Omnilingual makes it unnecessary.
- **SeamlessM4T v2:** CC-BY-NC-4.0 **[W8]**.
- **MERaLiON** (custom public licence) and **SeaLLMs-Audio** (custom "seallms" licence): read before any use **[W8]**.
- Already in the catalog with `license: other`: Parakeet Unified EN, Nemotron 3.5 streaming, Fun-ASR(-MLT)-Nano, SenseVoice, MedASR **[L2]**. Not new, but worth a licence read if Kalima will be sold.
- No copyleft (GPL) model turned up in this study.

**Data licences for the registry itself:**

- **ISO 639-3 (SIL):** may be "incorporated into software products … commercial or non-commercial". Attribution to iso639-3.sil.org is required. **The product must not offer a way to redistribute the code set**, and the codes can't be changed or extended publicly **[W25]**. So ship a derived subset, with attribution in About.
- **Glottolog:** CC-BY-4.0 (repo licence) **[R4]**. Attribution needed if family or fallback data ships.
- **CLDR names:** read from macOS at runtime via `Locale`, so nothing to ship. Unicode licence (permissive; not re-checked).
- **Omnilingual results CSV:** in the Apache repo (INFERRED same licence).

**Backend behaviour:**

- **Language ID:** for languages outside VoxLingua107's 107, disable Auto and require a pick (as Wispr does). The Omnilingual LLM variant can also run without a language, but with more errors.
- **Benchmarks:** extend transcribe.cpp's FLEURS sweep to Omnilingual CTC for the 102 FLEURS languages. That turns 40+ F grades into real numbers.
  - For languages beyond FLEURS, use Common Voice (294 languages) or the Omnilingual corpus (CC-BY-4.0) so Tier 2 can become Tier 1.
- **Chunking:** respect the 40 s cap for Omnilingual (VAD split), like the other chunked models.

---

## 5. Not verified

- No Omnilingual model was run. All Mac speeds for it are estimates (one sherpa-onnx CPU number on unnamed hardware).
- Whether Omnilingual output includes punctuation and casing (v2 ships a "written" tokenizer, which suggests yes, but I didn't check).
- The Omnilingual `LICENSE` file text (README and HF say Apache-2.0; GitHub detection fails; one source file says BSD-style).
- Per-language numbers for IndicConformer, DONDO beyond a few examples, Deepgram, Google, Azure and Apple.
- Exact Google Chirp 3 language count (page truncated), Azure fast-transcription locales, and AssemblyAI's current model line-up (docs contradict each other).
- The macrolanguage → individual mapping (§2.1) and the Glottolog fallback heuristic are my choices, not a standard.
- The ×3 CER→WER rule comes from 25 languages and two different test sets. It is a rough guide only.

---

## 6. Registry format (`06-language-registry.json`)

A JSON array, one object per line, sorted by tier then code. Required keys are always present (`null` if unknown):

| Key                      | Meaning                                                                                                                                                                                              |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `code`                   | ISO 639-3 (individual code for merged macrolanguages, e.g. `arb`)                                                                                                                                    |
| `iso639_1`               | 2-letter code if any (`ar`)                                                                                                                                                                          |
| `name_en`, `name_native` | CLDR via macOS, or the ISO reference name; native only from CLDR, else `null`                                                                                                                        |
| `tier`                   | 1–4; `null` for sign languages                                                                                                                                                                       |
| `best_local`             | `{model, err, metric, grade?, variant?, train_hours?, source}`. Tier 1 copies `03`'s Recommended pick. Tier 2 is Omnilingual 7B (`variant` = `lang_Script` row with the most training hours)         |
| `best_cloud`             | ElevenLabs Scribe v2 band (`band`, `err: null`) when published; else Deepgram Nova-3 if supported (`err: null`); else `null`                                                                         |
| `apple_locale`           | `{speech_transcriber:[…], dictation_transcriber:[…]}` from this Mac                                                                                                                                  |
| `fallback_suggestion`    | For Tier 3/4, and Tier 2 with CER > 20: `{type: macrolanguage, related_language or zero_shot_only, code, name, common_ancestor, shared_levels, own_depth, closeness, tier1_alternative?, zero_shot}` |

Optional keys:

- `support`: which sources claim it. `mms-nc` = non-commercial only.
- `in_app_catalog`, `app_pick`, `omnilingual_7b_cer` (Tier 1), `omnilingual` (all rows when more than one), `mms_adapters`, `via_macrolanguage`.
- `licence_note`: `commercial-ok-local` when a non-MMS local model claims it.
- `iso_ref_name`, `scope`, `status`, `macrolanguage`, `glottocode`, `family`, `macroarea`, `countries`, `modality`.

`source` codes inside entries: `L1`, `L2`, `R1`, `R4`, `C1` (= W14), `C2` (= W13), as listed below.

Build script (not in the repo): `scratchpad/lang6/py/build.py`. Rerun it whenever `03`, the catalog or Omnilingual's CSV changes.

---

## Sources

Local:

- **[L1]** `docs/study/03-language-picks.json` (picks from `@handy-computer/models` 0.2.3 catalog, FLEURS Q8_0).
- **[L2]** `@handy-computer/models` 0.5.0 `catalog.json` (`models`, `results`; Kyrgyz via `gigaam-multilingual-v2-e2e-rnnt`; licence tags).
- **[L3]** `SpeechTranscriber` / `DictationTranscriber` `.supportedLocales`, printed on this Mac (macOS 27.2.1), same tool as `03`.
- **[L4]** macOS Foundation `Locale.localizedString(forLanguageCode:)` (ICU/CLDR) for 8,112 codes; native names only where `Locale.availableIdentifiers` has the language.

Registries and data files (read 8 Dec 2026):

- **[R1]** Omnilingual per-language CER CSV (commit a4b1977e, 30 Dec 2025): https://github.com/facebookresearch/omnilingual-asr/blob/main/per_language_results_table_7B_llm_asr.csv
- **[R2]** Omnilingual `lang_ids.py`: https://github.com/facebookresearch/omnilingual-asr/blob/main/src/omnilingual_asr/models/wav2vec2_llama/lang_ids.py
- **[R3]** SIL ISO 639-3 code tables (`iso-639-3.tab`, last modified 15 Oct 2026; `iso-639-3-macrolanguages.tab`): https://iso639-3.sil.org/code_tables/download_tables
- **[R4]** Glottolog CLDF v5.4 (10 Nov 2026), `cldf/languages.csv`, `cldf/classification.nex`, licence CC-BY-4.0: https://github.com/glottolog/glottolog-cldf
- **[R5]** Hugging Face API, `facebook/mms-1b-all` file list (adapter names) and card: https://huggingface.co/api/models/facebook/mms-1b-all

Web:

- **[W1]** Omnilingual ASR README (variants, sizes, VRAM, RTF, 40 s limit, Apache-2.0, 78% < 10 CER): https://github.com/facebookresearch/omnilingual-asr
- **[W2]** Omnilingual ASR paper (FLEURS-81/102 tables, resource buckets, zero-shot, conditioning): https://arxiv.org/html/2511.09690v1 ; https://ai.meta.com/research/publications/omnilingual-asr-open-source-multilingual-speech-recognition-for-1600-languages/
- **[W3]** Omnilingual model architecture notes (ZS needs exactly 10 examples; Unlimited N=15): https://github.com/facebookresearch/omnilingual-asr/blob/main/src/omnilingual_asr/models/README.md
- **[W4]** speech-swift Omnilingual guide (MLX/CoreML sizes, CTC only, no language hint): https://soniqo.audio/guides/omnilingual ; https://github.com/soniqo/speech-swift
- **[W5]** sherpa-onnx Omnilingual models (300M/1B CTC int8, RTF 0.225): https://csukuangfj.github.io/sherpa/onnx/omnilingual-asr/models.html
- **[W6]** transcribe.cpp issues #105 and #91: https://github.com/handy-computer/transcribe.cpp/issues/105 ; https://github.com/handy-computer/transcribe.cpp/issues/91
- **[W7]** MMS README (model list, 1,162 languages, LID 4,017, CC-BY-NC 4.0): https://github.com/facebookresearch/fairseq/tree/main/examples/mms
- **[W8]** Hugging Face API model cards (licence, gating): `facebook/omniASR-CTC-1B`, `facebook/omniASR-LLM-7B`, `facebook/mms-1b-all`, `facebook/mms-300m`, `facebook/mms-lid-4017`, `mms-meta/mms-zeroshot-300m`, `facebook/seamless-m4t-v2-large`, `ai4bharat/indic-conformer-600m-multilingual`, `typhoon-ai/typhoon-asr-realtime`, `vinai/PhoWhisper-large`, `SeaLLMs/SeaLLMs-Audio-7B`, `MERaLiON/MERaLiON-2-10B-ASR`, `akera/parakeet-tdt-salt`, `nvidia/parakeet-tdt-0.6b-v3` via https://huggingface.co/api/models/{id}
- **[W9]** Google USM blog: https://research.google/blog/universal-speech-model-usm-state-of-the-art-speech-ai-for-100-languages/
- **[W10]** Google Chirp 3: https://docs.cloud.google.com/speech-to-text/docs/models/chirp-3 ; supported languages: https://docs.cloud.google.com/speech-to-text/docs/speech-to-text-supported-languages (truncated read)
- **[W11]** Azure Speech language support: https://learn.microsoft.com/azure/ai-services/speech-service/language-support ; LLM Speech 09-2026: https://devblogs.microsoft.com/foundry/announcing-azure-ai-speech-llm-09-2026 (search summaries)
- **[W12]** AssemblyAI supported languages: https://www.assemblyai.com/docs/pre-recorded-audio/supported-languages (search summary)
- **[W13]** Deepgram models and languages: https://developers.deepgram.com/docs/models-languages-overview
- **[W14]** ElevenLabs speech-to-text (Scribe v2/v3, accuracy bands): https://elevenlabs.io/docs/overview/capabilities/speech-to-text
- **[W15]** Intron Sahara: https://techcabal.com/2026/03/05/intron-expands-sahara-to-57-languages/ (search summary)
- **[W16]** Lelapa AI Vulavula docs: https://docs.lelapa.ai/overview/introduction (search summary)
- **[W17]** DONDO paper: https://huggingface.co/papers/2607.21540
- **[W18]** NVIDIA / Kenyan Nemotron adaptation: https://www.alphaxiv.org/abs/2607.18912 ; Parakeet 1.1B multilingual: https://build.nvidia.com/nvidia/parakeet-1_1b-rnnt-multilingual-asr (search summaries)
- **[W19]** SeaLLMs-Audio: https://arxiv.org/abs/2511.01670 ; Typhoon ASR: https://arxiv.org/abs/2601.13044 ; Polyglot-Lion: https://arxiv.org/abs/2603.16184 (search summaries)
- **[W20]** Open Universal Arabic ASR Leaderboard: https://github.com/Natural-Language-Processing-Elm/open_universal_arabic_asr_leaderboard ; Cohere Arabic blog: https://huggingface.co/blog/CohereLabs/cohere-transcribe-arabic-07-2026-release (search summaries)
- **[W21]** Common Voice datasets (v26.0, 294 languages): https://github.com/common-voice/cv-dataset (search summary)
- **[W22]** Wispr Flow, multiple languages: https://docs.wisprflow.ai/articles/3191899797-use-flow-with-multiple-languages
- **[W23]** Superwhisper language detection: https://superwhisper.com/docs/common-issues/language-detection (search summary)
- **[W24]** Gboard internationalization (900+ varieties): https://research.google/pubs/writing-across-the-worlds-languages-deep-internationalization-for-gboard-the-google-keyboard/ ; advanced voice typing: https://support.google.com/gboard/answer/11197787 (search summaries)
- **[W25]** SIL ISO 639-3 download terms: https://iso639-3.sil.org/code_tables/download_tables
- **[W26]** AI4Bharat IndicConformer: https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual ; https://github.com/AI4Bharat/IndicConformerASR (MIT via GitHub API)
