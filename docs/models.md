# Speech models in Kalima

Kalima runs local speech-to-text models through `transcribe.cpp` and `ggml`, with Metal on macOS and Vulkan or CPU on Windows and Linux.

## How models are rated

Every curated model is rated per language on a four-step scale (**Excellent**, **Very good**, **Good**, **Fair**, **Poor**, or **Not tested**) using published FLEURS word/character error rates and our own on-device M1 Pro benchmark suite.

- Full benchmark report: [docs/study/08-local-model-benchmarks.md](study/08-local-model-benchmarks.md)
- Raw accuracy scores: [docs/study/local-model-accuracy.csv](study/local-model-accuracy.csv)
- Raw speed runs: [docs/study/local-model-speed.csv](study/local-model-speed.csv)

## Highlighted results (M1 Pro, 200-clip subset)

| Model                      | English WER | Arabic WER |
| -------------------------- | ----------: | ---------: |
| Qwen3-ASR-1.7B             |       2.78% |          — |
| cohere-transcribe-2.0      |       3.26% |      7.91% |
| parakeet-unified-en-0.6b   |       3.73% |          — |
| cohere-transcribe-2.0-nano |       3.94% |      9.34% |
| omnilingual-ctc-1b-int8    |      11.35% |     15.51% |

Kalima supports per-language model routing: you can use one multilingual model for everything, or assign specialized models per language in Settings › Languages / Models.
