# Kalima model benchmarks on the M1 Pro

Updated 08 Dec 2026, 11:45 MYT. **Both benchmark jobs exited successfully. See row statuses for coverage and individual failures.**

- Accuracy has **329 complete scores across 102 languages**. The 369 model–language pairs include 329 complete, 1 partial score, 34 no test clips, 5 runner error.
- Speed has **163 complete runs**. The 163 planned runs include 163 complete.
- Across both checks, 20 models have a complete measurement.

[Accuracy by model and language](local-model-accuracy.csv) · [Speed by model, backend and pass](local-model-speed.csv)

## English and Arabic on the same samples

The tables show scored models on the same 200-clip test subset per language. Lower word error rate is better. A blank cell means the model has no complete score in this run.

| Model                            |  English WER (95% CI) |   Arabic WER (95% CI) |
| -------------------------------- | --------------------: | --------------------: |
| cohere-transcribe-2.0            |    3.26% (2.59–4.00%) |    7.91% (6.35–9.48%) |
| cohere-transcribe-2.0-nano       |    3.94% (3.13–4.75%) |   9.34% (7.62–10.97%) |
| cohere-transcribe-arabic-07-2026 |                     — |  10.39% (8.50–12.36%) |
| granite-speech-5.0-470m-turboctc |    5.24% (4.25–6.21%) |                     — |
| nemotron-3.5-asr-streaming-0.6b  |                     — | 14.64% (12.51–16.67%) |
| omnilingual-ctc-1b-int8          | 11.35% (10.08–12.74%) | 15.51% (13.61–17.49%) |
| omnilingual-ctc-300m-int8        | 18.45% (16.66–20.18%) | 23.34% (21.06–25.62%) |
| parakeet-unified-en-0.6b         |    3.73% (3.00–4.46%) |                     — |
| Qwen3-ASR-1.7B                   |    2.78% (2.22–3.44%) |                     — |

## Lowest measured error by language

Each row is the lowest error rate among the complete results on that language’s subset. The number of compared models varies. Close estimates can have overlapping confidence intervals.

| Language | Model                           |      Error | Clips | Compared |
| -------- | ------------------------------- | ---------: | ----: | -------: |
| af       | omnilingual-ctc-1b-int8         | 14.98% WER |    35 |        3 |
| am       | omnilingual-ctc-1b-int8         | 29.91% WER |    35 |        3 |
| ar       | cohere-transcribe-2.0           |  7.91% WER |   200 |        6 |
| as       | omnilingual-ctc-1b-int8         | 15.99% WER |    35 |        3 |
| ast      | omnilingual-ctc-1b-int8         | 26.01% WER |    35 |        2 |
| az       | omnilingual-ctc-1b-int8         | 20.51% WER |    35 |        3 |
| be       | omnilingual-ctc-1b-int8         | 14.53% WER |    35 |        3 |
| bg       | canary-1b-v2                    |  6.34% WER |    35 |        4 |
| bn       | omnilingual-ctc-1b-int8         | 10.01% WER |    35 |        3 |
| bs       | whisper-large-v3                | 11.76% WER |    35 |        4 |
| ca       | whisper-large-v3                |  6.29% WER |    35 |        4 |
| ceb      | omnilingual-ctc-1b-int8         | 20.69% WER |    35 |        2 |
| ckb      | omnilingual-ctc-1b-int8         | 37.32% WER |    35 |        2 |
| cs       | canary-1b-v2                    |  9.76% WER |    35 |        4 |
| cy       | whisper-large-v3                | 29.18% WER |    35 |        3 |
| da       | canary-1b-v2                    | 12.83% WER |    35 |        4 |
| de       | whisper-large-v3                |  3.68% WER |    35 |        4 |
| el       | cohere-transcribe-03-2026       |  8.94% WER |    35 |        3 |
| en       | Qwen3-ASR-1.7B                  |  2.78% WER |   200 |        7 |
| es       | parakeet-ultra                  |  2.44% WER |    35 |        4 |
| et       | canary-1b-v2                    | 12.19% WER |    35 |        4 |
| fa       | omnilingual-ctc-1b-int8         | 19.68% WER |    35 |        3 |
| ff       | omnilingual-ctc-1b-int8         | 56.46% WER |    35 |        2 |
| fi       | whisper-large-v3                |  7.36% WER |    35 |        5 |
| fil      | omnilingual-ctc-1b-int8         | 14.49% WER |    35 |        2 |
| fr       | parakeet-ultra                  |  6.02% WER |    35 |        3 |
| ga       | omnilingual-ctc-1b-int8         | 62.36% WER |    35 |        2 |
| gl       | whisper-large-v3-turbo          | 11.16% WER |    35 |        3 |
| gu       | omnilingual-ctc-1b-int8         |  9.73% WER |    35 |        3 |
| ha       | omnilingual-ctc-1b-int8         | 23.90% WER |    35 |        3 |
| he       | whisper-large-v3                | 28.01% WER |    35 |        3 |
| hi       | nemotron-3.5-asr-streaming-0.6b |  6.94% WER |    35 |        4 |
| hr       | canary-1b-v2                    |  6.36% WER |    35 |        4 |
| hu       | parakeet-ultra                  | 12.32% WER |    35 |        3 |
| hy       | omnilingual-ctc-1b-int8         | 13.10% WER |    35 |        3 |
| id       | Fun-ASR-MLT-Nano-2512           |  4.10% WER |    35 |        4 |
| ig       | omnilingual-ctc-1b-int8         | 51.17% WER |    35 |        2 |
| is       | whisper-large-v3-turbo          | 22.06% WER |    35 |        3 |
| it       | parakeet-ultra                  |  1.61% WER |    35 |        3 |
| ja       | Fun-ASR-MLT-Nano-2512           |  2.09% CER |    35 |        4 |
| jv       | omnilingual-ctc-1b-int8         | 18.32% WER |    35 |        2 |
| ka       | omnilingual-ctc-1b-int8         | 20.86% WER |    35 |        3 |
| kam      | omnilingual-ctc-1b-int8         | 51.98% WER |    35 |        2 |
| kea      | omnilingual-ctc-1b-int8         | 21.25% WER |    35 |        2 |
| kk       | omnilingual-ctc-1b-int8         | 11.76% WER |    35 |        3 |
| km       | omnilingual-ctc-1b-int8         | 11.03% CER |    35 |        3 |
| kn       | omnilingual-ctc-1b-int8         |  7.32% WER |    35 |        3 |
| ko       | Qwen3-ASR-1.7B                  |  2.41% CER |    35 |        5 |
| ky       | omnilingual-ctc-1b-int8         | 16.09% WER |    35 |        2 |
| lb       | omnilingual-ctc-1b-int8         | 37.47% WER |    35 |        3 |
| lg       | omnilingual-ctc-1b-int8         | 42.23% WER |    35 |        2 |
| ln       | omnilingual-ctc-1b-int8         | 15.67% WER |    35 |        3 |
| lo       | omnilingual-ctc-1b-int8         | 17.01% CER |    35 |        3 |
| lt       | canary-1b-v2                    | 13.98% WER |    35 |        4 |
| luo      | omnilingual-ctc-1b-int8         | 32.64% WER |    35 |        2 |
| lv       | canary-1b-v2                    |  9.43% WER |    35 |        4 |
| mi       | omnilingual-ctc-1b-int8         | 30.55% WER |    35 |        3 |
| mk       | omnilingual-ctc-1b-int8         | 11.84% WER |    35 |        4 |
| ml       | omnilingual-ctc-1b-int8         | 10.38% WER |    35 |        3 |
| mn       | omnilingual-ctc-1b-int8         | 43.43% WER |    35 |        3 |
| mr       | omnilingual-ctc-1b-int8         | 12.91% WER |    35 |        3 |
| ms       | whisper-large-v3                |  8.23% WER |    35 |        4 |
| mt       | parakeet-ultra                  | 17.47% WER |    35 |        3 |
| my       | omnilingual-ctc-1b-int8         | 11.27% CER |    35 |        3 |
| nb       | omnilingual-ctc-1b-int8         | 13.55% WER |    35 |        3 |
| ne       | omnilingual-ctc-1b-int8         | 14.11% WER |    35 |        3 |
| nl       | whisper-large-v3                |  6.22% WER |    35 |        5 |
| nso      | omnilingual-ctc-1b-int8         | 36.41% WER |    35 |        2 |
| ny       | omnilingual-ctc-1b-int8         | 43.63% WER |    35 |        2 |
| oc       | omnilingual-ctc-1b-int8         | 45.13% WER |    35 |        3 |
| om       | omnilingual-ctc-1b-int8         | 70.64% WER |    35 |        2 |
| or       | omnilingual-ctc-1b-int8         | 19.98% WER |    35 |        2 |
| pa       | omnilingual-ctc-1b-int8         | 15.54% WER |    35 |        3 |
| pl       | whisper-large-v3                |  4.19% WER |    35 |        4 |
| ps       | omnilingual-ctc-1b-int8         | 36.81% WER |    35 |        3 |
| pt       | parakeet-ultra                  |  3.64% WER |    35 |        4 |
| ro       | canary-1b-v2                    |  7.47% WER |    35 |        4 |
| ru       | gigaam-v3-e2e-rnnt              |  5.42% WER |    35 |        4 |
| sd       | omnilingual-ctc-1b-int8         | 26.68% WER |    35 |        3 |
| sk       | canary-1b-v2                    |  6.02% WER |    35 |        4 |
| sl       | canary-1b-v2                    | 15.45% WER |    35 |        4 |
| sn       | omnilingual-ctc-1b-int8         | 22.37% WER |    35 |        3 |
| so       | omnilingual-ctc-1b-int8         | 37.02% WER |    35 |        3 |
| sr       | whisper-large-v3                | 24.59% WER |    35 |        3 |
| sv       | whisper-large-v3                | 10.26% WER |    35 |        5 |
| sw       | omnilingual-ctc-1b-int8         | 13.64% WER |    35 |        3 |
| ta       | omnilingual-ctc-1b-int8         | 14.25% WER |    35 |        3 |
| te       | omnilingual-ctc-1b-int8         |  6.89% WER |    35 |        3 |
| tg       | omnilingual-ctc-1b-int8         | 16.64% WER |    35 |        3 |
| th       | Fun-ASR-MLT-Nano-2512           |  7.84% CER |    35 |        4 |
| tr       | whisper-large-v3                |  7.37% WER |    35 |        5 |
| uk       | parakeet-ultra                  |  5.01% WER |    35 |        3 |
| umb      | omnilingual-ctc-1b-int8         | 52.80% WER |    35 |        2 |
| ur       | whisper-large-v3                | 22.11% WER |    35 |        3 |
| uz       | omnilingual-ctc-1b-int8         | 46.83% WER |    35 |        3 |
| vi       | Qwen3-ASR-1.7B                  |  5.77% WER |    35 |        4 |
| wo       | omnilingual-ctc-1b-int8         | 40.85% WER |    35 |        2 |
| xh       | omnilingual-ctc-1b-int8         | 43.16% WER |    35 |        2 |
| yo       | omnilingual-ctc-1b-int8         | 46.54% WER |    35 |        3 |
| yue      | Qwen3-ASR-1.7B                  |  5.76% CER |    35 |        4 |
| zh       | Qwen3-ASR-1.7B                  |  9.46% CER |    35 |        5 |
| zu       | omnilingual-ctc-1b-int8         | 34.12% WER |    35 |        2 |

## Method and coverage

- The test host is a 16 GB Apple M1 Pro. The main run covers 18 Q8_0 GGUF models using the transcribe.cpp checkout at `fcdf11c`. The two Omnilingual CTC variants use int8 ONNX on CPU through sherpa-onnx.
- Accuracy uses the first 200 available English and Egyptian Arabic recordings per FLEURS manifest, and up to 35 per other language. Transcribe.cpp applies language-specific normalization and usually reports word error rate (WER). It reports character error rate (CER) for Chinese, Cantonese, Japanese, Korean and Thai. The intervals are bootstrap confidence intervals. [FLEURS dataset](https://huggingface.co/datasets/google/fleurs)
- Metal speed uses one warm-up and five timed iterations per sample, then repeats the pass twice. The GGUF CPU baseline uses three timed iterations on `dots`. Omnilingual uses one warm-up and five timed decodes per sample. The table records GGUF wall time per iteration and ONNX decode time. Load time is separate. Speed is audio duration divided by mean measured time.
- FLEURS measures read speech. These samples do not establish accuracy for mixed English–Arabic sentences, everyday spontaneous speech, or untested varieties. Availability in the language registry is separate from local accuracy evidence.
- No clips were available in the current FLEURS manifests for these planned language codes: ba, bo, br, eu, fo, haw, ht, la, mg, nn, sa, si, sq, su, tk, tt, yi.
- Raw scores, hypotheses and run logs are in `~/Documents/kalima-bench/results/` and `~/Documents/kalima-bench/logs/`.
