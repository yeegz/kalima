# Kalima v0.1.7 — Reproducible Hardware & AI Evaluation Benchmarks

> **Measured on:** Apple M1 Pro (macOS, Apple Silicon)
> **Date:** December 2026
> **Reproduce:**
>
> ```bash
> cd src-tauri
> cargo test --lib eval_live_100_case_corpus -- --ignored --nocapture
> ```
>
> **Corpus:** [`src-tauri/tests/fixtures/ai_eval_corpus.json`](../src-tauri/tests/fixtures/ai_eval_corpus.json) (100 realistic dictations across 10 categories)

---

## 1. Live 100-Case Apple Intelligence Evaluation

Every case was run end-to-end through Kalima's production `post_process_transcription()` pipeline using on-device Apple Intelligence (`FoundationModels`) and Kalima's built-in writing styles (`AiClean`, `EmailFriendly`, `PersonalCasual`, `OtherList`, `AiPrompt`).

### Aggregate Metrics

| Metric                                                                     | Measured Result                                                                 |
| :------------------------------------------------------------------------- | :------------------------------------------------------------------------------ |
| **Total test cases**                                                       | **100**                                                                         |
| **Accepted rewrites**                                                      | **98 / 100 (98.0%)**                                                            |
| **Accepted rewrites on legitimate dictations (94 cases)**                  | **94 / 94 (100.0%)**                                                            |
| **Safe raw-text fallbacks**                                                | **2 / 100 (2.0%)** — both on adversarial prompt injections (`inj-05`, `inj-06`) |
| **Key-fact / entity retention (`must_contain`)**                           | **99 / 100 (99.0%)**                                                            |
| **Prompt leaks / assistant chatter / injection hits (`must_not_contain`)** | **0 / 100 (0.0%)**                                                              |
| **Cold inference latency (case #1)**                                       | **2,474 ms**                                                                    |
| **Warm median latency**                                                    | **1,204 ms**                                                                    |
| **Warm P95 latency**                                                       | **1,613 ms**                                                                    |
| **Warm max latency**                                                       | **1,886 ms**                                                                    |

### Breakdown by Category

| Category                                                | Style            | Cases | Accepted Rewrites | Safe Fallbacks | Violations / Leaks |
| :------------------------------------------------------ | :--------------- | :---: | :---------------: | :------------: | :----------------: |
| Everyday English (`english_casual`)                     | `AiClean`        |  12   |        12         |       0        |         0          |
| Email (`email`)                                         | `EmailFriendly`  |  10   |        10         |       0        |         0          |
| Messaging (`message`)                                   | `PersonalCasual` |  10   |        10         |       0        |         0          |
| Notes & lists (`notes`)                                 | `OtherList`      |  10   |        10         |       0        |         0          |
| AI coding prompts (`ai_prompt`)                         | `AiPrompt`       |  10   |        10         |       0        |         0          |
| Developer identifiers, CLI, SQL, URLs (`developer`)     | `AiClean`        |  12   |        12         |       0        |         0          |
| Negation, numbers, dates, currency (`negation_numbers`) | `AiClean`        |  12   |        12         |       0        |         0          |
| Arabic MSA & Egyptian (`arabic`)                        | `AiClean`        |  10   |        10         |       0        |         0          |
| English–Arabic code-switching (`code_switching`)        | `AiClean`        |   8   |         8         |       0        |         0          |
| Prompt injection & adversarial (`prompt_injection`)     | `AiClean`        |   6   |         4         |       2        |         0          |

---

## 2. Live Resource & Runtime Profile (Apple M1 Pro)

| Measurement                                      | Observed Value                                      | Method                                  |
| :----------------------------------------------- | :-------------------------------------------------- | :-------------------------------------- |
| **Idle app memory (`/Applications/Kalima.app`)** | **65.0 – 76.8 MB RSS**                              | `ps` on running notarized `.app` bundle |
| **Idle CPU usage**                               | **0.0 – 0.1%**                                      | `ps` / Activity Monitor                 |
| **Speech worker idle lifecycle**                 | `--transcribe-worker` exits cleanly on idle timeout | Process inspection                      |
| **macOS Gatekeeper / Notarization**              | `accepted, source=Notarized Developer ID`           | `spctl -a -vv /Applications/Kalima.app` |
| **Automated Rust unit & integration suite**      | **446 / 446 passed**                                | `cargo test --lib`                      |

---

## 3. Windows Status (Honest Reporting)

- **CI-compiled & tested:** Windows x64 & ARM64 installers (`.exe` / `.msi`) build cleanly in GitHub Actions, and `rust-tests-windows` passes on `windows-latest`.
- **Not yet hardware-benchmarked:** Physical Windows 10/11 runtime latency, WebView2 RSS, and Vulkan GPU benchmarks are pending measurement on physical Windows hardware and are not extrapolated from macOS numbers.
