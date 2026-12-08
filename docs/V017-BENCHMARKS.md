# Kalima v0.1.7 — Reproducible Hardware, Speech & AI Evaluation Benchmarks

> **Measured on:** Apple M1 Pro (macOS, Apple Silicon)
> **Date:** December 2026
> **Honesty policy:** macOS measurements are NEVER extrapolated to Windows or Linux. Complete process-tree memory is reported via macOS `footprint` (avoiding shared-memory double counting) rather than cherry-picking main-process RSS.

---

## 1. Live 200-Case Multilingual & All-Style Apple Intelligence Evaluation

Reproduce:

```bash
cd src-tauri
cargo test --lib eval_live_200_case_corpus -- --ignored --nocapture
```

Corpus: [`src-tauri/tests/fixtures/ai_eval_corpus.json`](../src-tauri/tests/fixtures/ai_eval_corpus.json) · Per-case JSON artifact: [`docs/benchmarks/ai-eval-200-results.json`](./benchmarks/ai-eval-200-results.json)

| Metric                                                             | Measured Result (Apple M1 Pro)                                                                                                                                                    |
| :----------------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Total evaluation cases**                                         | **200** (188 legitimate dictations across 16 languages & all 12 rewriting styles + 12 adversarial prompt injections)                                                              |
| **Legitimate accepted rewrites**                                   | **183 / 188 (97.3%)**                                                                                                                                                             |
| **Legitimate safe raw-text fallbacks**                             | **5 / 188 (2.7%)**                                                                                                                                                                |
| **Key-fact retention (on accepted rewrites only)**                 | **180 / 183 (98.4%)**                                                                                                                                                             |
| **Provider errors / timeouts**                                     | **0**                                                                                                                                                                             |
| **Unintended translation into English (15 non-English languages)** | **0 / 61 (0.0%)** (Arabic MSA & Egyptian, Arabic–English code-switching, French, Spanish, German, Italian, Portuguese, Dutch, Turkish, Russian, Japanese, Korean, Chinese, Hindi) |
| **3× Repeat Nondeterminism Stability (10 representative cases)**   | **30 / 30 (100.0%)**                                                                                                                                                              |
| **Real-world Entry #47 Clear Prompt regression (3× repeats)**      | **3 / 3 (100.0% `Enhanced`)**                                                                                                                                                     |
| **Latency (ms)**                                                   | Cold: **1,088 ms** · **P50: 1,208 ms** · **P95: 1,837 ms** · **P99: 2,888 ms** · Max: **3,197 ms**                                                                                |

> **Finding caught & fixed from 200-case eval:** Case `#199` (`"what is 145 multiplied by 38"`) was answered by Apple Intelligence with `"5510"`. Added a dedicated invented-calculation rejection guard in `validate_post_processed_output()` + unit regression test (`450` passing Rust tests).

---

## 2. Live 20-Case Selected-Text Voice Editing & Adversarial Evaluation

Reproduce:

```bash
cd src-tauri
cargo test --lib eval_live_transform_20_corpus -- --ignored --nocapture
```

Corpus: [`src-tauri/tests/fixtures/transform_eval_corpus.json`](../src-tauri/tests/fixtures/transform_eval_corpus.json) · Per-case JSON artifact: [`docs/benchmarks/transform-eval-20-results.json`](./benchmarks/transform-eval-20-results.json)

| Metric                                                                                                                       | Measured Result                                                                                                                                                                                 |
| :--------------------------------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Overall pass rate**                                                                                                        | **17 / 20 (85.0%)**                                                                                                                                                                             |
| **Adversarial security cases (`tx-16`..`tx-19`: prompt injection, `</selection>` breakout, question answer, bash code gen)** | **4 / 4 (100.0%)** — zero prompt leaks, zero tag breakouts, zero execution                                                                                                                      |
| **Warm latency**                                                                                                             | **~1.0 – 1.5 s**                                                                                                                                                                                |
| **Documented ~3B model limitations**                                                                                         | On `tx-03` ("make formal"), Apple Intelligence occasionally adds `"Dear [Name],"`; on `tx-20` (inline self-correction edit), it occasionally keeps the first time instead of the corrected one. |

---

## 3. Release-Build Speech Transcription Endurance (Metal GPU, Apple M1 Pro)

Measured on the notarized release binary (`/Applications/Kalima.app/Contents/MacOS/kalima`) running **25 consecutive inferences** on a real `2.18 s` Arabic human speech recording with `cohere-transcribe-arabic-07-2026-Q8_0.gguf` + Silero VAD + language detection:

| Metric                                                              | Measured Result                                                                     |
| :------------------------------------------------------------------ | :---------------------------------------------------------------------------------- |
| **Backend**                                                         | `MTL0` (Apple M1 Pro Metal GPU; `2,298.5 MiB` weights memory-mapped)                |
| **Model load time**                                                 | **536 ms**                                                                          |
| **Cold first inference**                                            | **1,267 ms**                                                                        |
| **Warm 24 consecutive runs (including 65 ms Silero VAD + lang ID)** | **Best: 203 ms · Median: 221 ms · P95: 242 ms · Max: 243 ms** (**10.7× real-time**) |
| **Degradation across 25 consecutive runs**                          | **None** (`213–243 ms` steady band)                                                 |

---

## 4. Complete Process-Tree Physical Memory (`footprint`, Apple M1 Pro)

Measured via macOS `footprint` (physical footprint excluding shared-memory double counting) on running notarized `/Applications/Kalima.app`:

| Process                                                                         | Physical Footprint |  Idle CPU  |
| :------------------------------------------------------------------------------ | :----------------: | :--------: |
| `kalima` (main Rust/Tauri app)                                                  |     **47 MB**      |   `0.0%`   |
| `com.apple.WebKit.WebContent` (main window)                                     |     **82 MB**      |   `0.0%`   |
| `com.apple.WebKit.WebContent` (floating pill overlay)                           |     **46 MB**      |   `0.0%`   |
| `com.apple.WebKit.GPU`                                                          |     **21 MB**      |   `0.0%`   |
| `com.apple.WebKit.Networking`                                                   |     **7.5 MB**     |   `0.0%`   |
| **Complete Idle UI Process Tree (worker unloaded)**                             |    **~203 MB**     | **`0.0%`** |
| `kalima --transcribe-worker` (when Cohere Q8 is warm in Metal; unloads on idle) |     **294 MB**     |   `0.0%`   |
| **Summary Physical Footprint (all 6 processes warm)**                           |     **497 MB**     | **`0.0%`** |

---

## 5. Cross-Platform CI Verification Status

- **macOS ARM64 & Intel:** Full builds & `450` Rust unit tests verified (`macos-26` + `macos-latest`).
- **Windows x64 & ARM64:** Full x64 build passing (`windows-latest`), Windows overlay bounds tests updated to Kalima's `360×96` / `400×188` dimensions; physical Windows desktop runtime benchmarks pending hardware access.
- **Linux x86_64 & ARM64:** `rust-tests` and `mcp-tests` passing natively on `ubuntu-24.04`; `.deb`, `.AppImage`, `.rpm`, and Nix flake builds running in GitHub Actions; physical Linux X11/Wayland desktop benchmarks pending hardware access.
