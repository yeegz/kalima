class Component extends DCLogic {
  constructor(p) {
    super(p);
    // Published catalog data. Local test results are tracked separately in docs/study.
    const MD = {
      models: {
        "Fun-ASR-MLT-Nano-2512": {
          n: "Fun-ASR Nano Multilingual",
          fam: "funasr_nano",
          langs: 31,
          mb: 891,
          w: 1.2,
          e: {
            ar: 25.79,
            en: 4.9,
            fil: 15.62,
            id: 7.52,
            ja: 2.32,
            ko: 5.2,
            ms: 9.92,
            pt: 28.24,
            th: 7.99,
            vi: 8.32,
            yue: 12.72,
            zh: 8.64,
          },
        },
        "Qwen3-ASR-0.6B": {
          n: "Qwen3-ASR 0.6B",
          fam: "qwen3_asr",
          langs: 30,
          mb: 850,
          w: 1.1,
          e: {
            ar: 24.51,
            da: 36.07,
            de: 6.8,
            en: 4.23,
            es: 4.88,
            fil: 35.43,
            fr: 7.76,
            hi: 12.68,
            id: 8.49,
            it: 5.19,
            ja: 8.61,
            ko: 5.82,
            mk: 35.09,
            ms: 17.18,
            nl: 13.9,
            pl: 25.06,
            pt: 6.57,
            ru: 10.3,
            sv: 35.72,
            th: 8.81,
            tr: 16.74,
            vi: 9.32,
            yue: 7.91,
            zh: 7.57,
          },
        },
        "Qwen3-ASR-1.7B": {
          n: "Qwen3-ASR 1.7B",
          fam: "qwen3_asr",
          langs: 30,
          mb: 2185,
          w: 2.5,
          e: {
            ar: 14.91,
            cs: 22.97,
            da: 21.23,
            de: 4.25,
            el: 29.22,
            en: 3.23,
            es: 3.31,
            fa: 28.29,
            fi: 25.48,
            fil: 24.29,
            fr: 4.52,
            hi: 7.84,
            hu: 32.84,
            id: 5.37,
            it: 2.68,
            ja: 5.29,
            ko: 4.6,
            mk: 18.22,
            ms: 10.42,
            nl: 7.43,
            pl: 12.5,
            pt: 4.37,
            ro: 20.46,
            ru: 6.25,
            sv: 19.68,
            th: 6.89,
            tr: 9.46,
            vi: 6.15,
            yue: 6.13,
            zh: 7.14,
          },
        },
        SenseVoiceSmall: {
          n: "SenseVoice Small",
          fam: "sensevoice",
          langs: 5,
          mb: 253,
          w: 0.3,
          e: { en: 7.14, ja: 7.63, ko: 8.27, yue: 37.44, zh: 10.12 },
        },
        "canary-1b-v2": {
          n: "Canary 1B v2",
          fam: "canary",
          langs: 25,
          mb: 1144,
          w: 0.7,
          e: {
            bg: 9.22,
            cs: 8.56,
            da: 11.34,
            de: 4.46,
            el: 26.02,
            en: 4.47,
            es: 3.1,
            et: 12.72,
            fi: 8.86,
            fr: 5.09,
            hr: 8.4,
            hu: 13.06,
            it: 3.1,
            lt: 13.45,
            lv: 10.41,
            mt: 19.75,
            nl: 6.28,
            pl: 6.88,
            pt: 4.5,
            ro: 6.87,
            ru: 7.83,
            sk: 6.84,
            sl: 12.76,
            sv: 9.74,
            uk: 10.58,
          },
        },
        "cohere-transcribe-03-2026": {
          n: "Cohere Transcribe",
          fam: "cohere_asr",
          langs: 14,
          mb: 2411,
          w: 1.0,
          e: {
            ar: 13.6,
            de: 5.06,
            el: 8.96,
            en: 5.08,
            es: 3.97,
            fr: 5.23,
            it: 3.24,
            ja: 5.13,
            ko: 6.57,
            nl: 7.16,
            pl: 6.15,
            pt: 5.18,
            vi: 7.39,
            zh: 11.18,
          },
        },
        "cohere-transcribe-arabic-07-2026": {
          n: "Cohere Transcribe Arabic",
          fam: "cohere_asr",
          langs: 2,
          mb: 2411,
          w: 1.0,
          e: { ar: 11.06, en: 4.88 },
        },
        "gigaam-v3-e2e-rnnt": {
          n: "GigaAM v3 E2E-RNN-T",
          fam: "gigaam",
          langs: 1,
          mb: 274,
          w: 0.2,
          e: { ru: 5.35 },
        },
        "granite-speech-5.0-470m-turboctc": {
          n: "Granite Speech 5.0 470M TurboCTC",
          fam: "granite5_ctc",
          langs: 1,
          mb: 506,
          w: 0.2,
          e: { en: 4.61 },
        },
        "nemotron-3.5-asr-streaming-0.6b": {
          n: "Nemotron Streaming 3.5",
          fam: "parakeet",
          langs: 32,
          mb: 751,
          w: 0.6,
          e: {
            ar: 15.93,
            bg: 22.02,
            cs: 23,
            da: 28.51,
            de: 10.33,
            en: 7.9,
            es: 6.3,
            et: 31.84,
            fi: 21.91,
            fr: 10.78,
            hi: 8.61,
            hr: 26.21,
            hu: 32.12,
            it: 5.78,
            ja: 13.52,
            ko: 8.89,
            nb: 19.24,
            nl: 13.61,
            pl: 17.54,
            pt: 8.52,
            ro: 28.28,
            ru: 12.61,
            sk: 23.25,
            sv: 24.32,
            tr: 15.4,
            uk: 14.88,
            vi: 13.96,
            zh: 18.87,
          },
        },
        "parakeet-ultra": {
          n: "Parakeet Ultra",
          fam: "parakeet",
          langs: 25,
          mb: 740,
          w: 0.4,
          e: {
            bg: 11.04,
            cs: 11.04,
            da: 15.98,
            de: 4.58,
            el: 32.25,
            en: 4.26,
            es: 3.06,
            et: 14.44,
            fi: 11.14,
            fr: 4.66,
            hr: 11.3,
            hu: 13.09,
            it: 2.34,
            lt: 17.06,
            lv: 18.04,
            mt: 17.01,
            nl: 6.7,
            pl: 6.16,
            pt: 4.16,
            ro: 10.12,
            ru: 5.63,
            sk: 7.83,
            sl: 18.98,
            sv: 12.83,
            uk: 5.71,
          },
        },
        "parakeet-unified-en-0.6b": {
          n: "Parakeet Unified English 0.6B",
          fam: "parakeet",
          langs: 1,
          mb: 731,
          w: 0.4,
          e: { en: 3.99 },
        },
        "whisper-large-v3": {
          n: "Whisper Large v3",
          fam: "whisper",
          langs: 100,
          mb: 1669,
          w: 4.0,
          e: {
            af: 32.43,
            ar: 14.92,
            az: 21.1,
            bg: 12.82,
            bs: 13.5,
            ca: 4.97,
            cs: 10.5,
            cy: 30.67,
            da: 12.48,
            de: 4.13,
            el: 11.53,
            en: 4.03,
            es: 2.7,
            et: 18.3,
            fa: 30.11,
            fi: 7.73,
            fil: 11.82,
            fr: 5.39,
            gl: 13.27,
            he: 26.73,
            hi: 17.06,
            hr: 10.94,
            hu: 13.4,
            id: 6.08,
            is: 31.85,
            it: 2.54,
            ja: 4.81,
            kk: 33.07,
            kn: 31.99,
            ko: 4.89,
            lt: 24.55,
            lv: 19.21,
            mi: 38.78,
            mk: 15.09,
            mr: 34.3,
            ms: 7.59,
            nb: 8.19,
            nl: 5.42,
            pl: 4.69,
            pt: 3.88,
            ro: 9.2,
            ru: 4.96,
            sk: 9.25,
            sl: 19.15,
            sr: 28.49,
            sv: 7.8,
            sw: 34.57,
            ta: 20.04,
            th: 8.78,
            tr: 6.51,
            uk: 6.28,
            ur: 21.75,
            vi: 8.74,
            yue: 22.06,
            zh: 7.98,
          },
        },
        "whisper-large-v3-turbo": {
          n: "Whisper Large v3 Turbo",
          fam: "whisper",
          langs: 100,
          mb: 886,
          w: 2.4,
          e: {
            af: 36.06,
            ar: 15.48,
            az: 23.15,
            bg: 13.58,
            bs: 14.77,
            ca: 5.42,
            cs: 11.81,
            cy: 36.42,
            da: 13.6,
            de: 4.54,
            el: 13.26,
            en: 4.38,
            es: 3.12,
            et: 18.44,
            fa: 30.56,
            fi: 8.29,
            fil: 12.08,
            fr: 5.51,
            gl: 12.76,
            he: 29.71,
            hi: 18.85,
            hr: 12.54,
            hu: 15.07,
            id: 7.2,
            is: 21.39,
            it: 2.77,
            ja: 4.82,
            kk: 21.27,
            kn: 32.57,
            ko: 5.24,
            lt: 25.11,
            lv: 19.53,
            mk: 17.85,
            mr: 36.12,
            ms: 8.64,
            nb: 9.1,
            nl: 5.98,
            pl: 5.81,
            pt: 4.17,
            ro: 10.9,
            ru: 5.93,
            sk: 10.21,
            sl: 20.56,
            sr: 32.36,
            sv: 8.72,
            sw: 33.96,
            ta: 27.41,
            th: 13.15,
            tr: 6.97,
            uk: 7.31,
            ur: 23.19,
            vi: 9.48,
            yue: 34.62,
            zh: 8.5,
          },
        },
        "whisper-medium": {
          n: "Whisper Medium",
          fam: "whisper",
          langs: 99,
          mb: 832,
          w: 2.2,
          e: {
            ar: 21.9,
            az: 34.57,
            bg: 23,
            bs: 26.69,
            ca: 8.02,
            cs: 22.85,
            da: 21.17,
            de: 6.23,
            el: 20.06,
            en: 4.64,
            es: 3.8,
            et: 31.52,
            fi: 14.67,
            fil: 18.36,
            fr: 8.07,
            gl: 22.24,
            he: 33.69,
            hi: 26.09,
            hr: 21.19,
            hu: 26.07,
            id: 10.79,
            it: 4.17,
            ja: 7.35,
            ko: 5.46,
            lv: 33.58,
            mk: 24.75,
            ms: 13.23,
            nb: 13.66,
            nl: 10.4,
            pl: 8.59,
            pt: 5.07,
            ro: 24.17,
            ru: 7.3,
            sk: 18.73,
            sl: 33.98,
            sv: 12.47,
            ta: 23.72,
            th: 16.08,
            tr: 9.35,
            uk: 11.59,
            ur: 28.67,
            vi: 13.74,
            zh: 13.13,
          },
        },
        "whisper-small": {
          n: "Whisper Small",
          fam: "whisper",
          langs: 99,
          mb: 270,
          w: 0.8,
          e: {
            ar: 32.15,
            ca: 14.19,
            da: 35.52,
            de: 9.86,
            el: 33.98,
            en: 6.51,
            es: 5.92,
            fi: 26.48,
            fil: 28.52,
            fr: 13.3,
            gl: 32.72,
            hr: 36.05,
            id: 18.02,
            it: 7.97,
            ja: 12.81,
            ko: 7.7,
            ms: 21.48,
            nb: 25.53,
            nl: 18.48,
            pl: 16.82,
            pt: 7.65,
            ro: 33.88,
            ru: 11.9,
            sk: 36.05,
            sv: 23.1,
            ta: 35.35,
            th: 22.55,
            tr: 15.95,
            uk: 20.42,
            ur: 39.75,
            vi: 22.47,
            zh: 23.06,
          },
        },
      },
      picks: {
        en: {
          n: "English",
          r: "parakeet-unified-en-0.6b",
          f: "granite-speech-5.0-470m-turboctc",
          a: "Qwen3-ASR-1.7B",
        },
        de: {
          n: "German",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        es: {
          n: "Spanish",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        fr: {
          n: "French",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "parakeet-ultra",
        },
        pt: {
          n: "Portuguese",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        nl: {
          n: "Dutch",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        ru: {
          n: "Russian",
          r: "gigaam-v3-e2e-rnnt",
          f: "gigaam-v3-e2e-rnnt",
          a: "whisper-large-v3",
        },
        it: {
          n: "Italian",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "parakeet-ultra",
        },
        ja: {
          n: "Japanese",
          r: "Fun-ASR-MLT-Nano-2512",
          f: "SenseVoiceSmall",
          a: "Fun-ASR-MLT-Nano-2512",
        },
        zh: {
          n: "Mandarin (Chinese)",
          r: "Qwen3-ASR-0.6B",
          f: "SenseVoiceSmall",
          a: "Qwen3-ASR-1.7B",
        },
        pl: {
          n: "Polish",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        ar: {
          n: "Arabic",
          r: "cohere-transcribe-arabic-07-2026",
          f: "nemotron-3.5-asr-streaming-0.6b",
          a: "cohere-transcribe-arabic-07-2026",
        },
        cs: {
          n: "Czech",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        da: {
          n: "Danish",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        el: {
          n: "Greek",
          r: "cohere-transcribe-03-2026",
          f: "cohere-transcribe-03-2026",
          a: "cohere-transcribe-03-2026",
        },
        fi: {
          n: "Finnish",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        hu: {
          n: "Hungarian",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "parakeet-ultra",
        },
        ko: {
          n: "Korean",
          r: "Fun-ASR-MLT-Nano-2512",
          f: "SenseVoiceSmall",
          a: "Qwen3-ASR-1.7B",
        },
        ro: {
          n: "Romanian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        sv: {
          n: "Swedish",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "whisper-large-v3",
        },
        uk: {
          n: "Ukrainian",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "parakeet-ultra",
        },
        bg: {
          n: "Bulgarian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        et: {
          n: "Estonian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        hi: {
          n: "Hindi",
          r: "nemotron-3.5-asr-streaming-0.6b",
          f: "nemotron-3.5-asr-streaming-0.6b",
          a: "Qwen3-ASR-1.7B",
        },
        hr: {
          n: "Croatian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        sk: {
          n: "Slovak",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        vi: {
          n: "Vietnamese",
          r: "cohere-transcribe-03-2026",
          f: "nemotron-3.5-asr-streaming-0.6b",
          a: "Qwen3-ASR-1.7B",
        },
        lt: {
          n: "Lithuanian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        lv: {
          n: "Latvian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        mt: {
          n: "Maltese",
          r: "parakeet-ultra",
          f: "parakeet-ultra",
          a: "parakeet-ultra",
        },
        sl: {
          n: "Slovenian",
          r: "canary-1b-v2",
          f: "parakeet-ultra",
          a: "canary-1b-v2",
        },
        fil: {
          n: "Filipino",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        id: {
          n: "Indonesian",
          r: "Fun-ASR-MLT-Nano-2512",
          f: "Fun-ASR-MLT-Nano-2512",
          a: "Qwen3-ASR-1.7B",
        },
        ms: {
          n: "Malay",
          r: "Fun-ASR-MLT-Nano-2512",
          f: "Fun-ASR-MLT-Nano-2512",
          a: "whisper-large-v3",
        },
        th: {
          n: "Thai",
          r: "Fun-ASR-MLT-Nano-2512",
          f: "Fun-ASR-MLT-Nano-2512",
          a: "Qwen3-ASR-1.7B",
        },
        tr: {
          n: "Turkish",
          r: "whisper-large-v3-turbo",
          f: "nemotron-3.5-asr-streaming-0.6b",
          a: "whisper-large-v3",
        },
        fa: {
          n: "Persian",
          r: "Qwen3-ASR-1.7B",
          f: "Qwen3-ASR-1.7B",
          a: "Qwen3-ASR-1.7B",
        },
        mk: {
          n: "Macedonian",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        nb: {
          n: "Norwegian Bokmål",
          r: "whisper-large-v3-turbo",
          f: "nemotron-3.5-asr-streaming-0.6b",
          a: "whisper-large-v3",
        },
        af: {
          n: "Afrikaans",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        am: {
          n: "Amharic",
          r: "whisper-medium",
          f: "whisper-medium",
          a: "whisper-medium",
        },
        as: {
          n: "Assamese",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        az: {
          n: "Azerbaijani",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        ba: {
          n: "Bashkir",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        be: {
          n: "Belarusian",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        bn: {
          n: "Bangla",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        bo: {
          n: "Tibetan",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        br: {
          n: "Breton",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        bs: {
          n: "Bosnian",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        ca: {
          n: "Catalan",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        cy: {
          n: "Welsh",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        eu: {
          n: "Basque",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        fo: {
          n: "Faroese",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        gl: {
          n: "Galician",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        gu: {
          n: "Gujarati",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        ha: {
          n: "Hausa",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        haw: {
          n: "Hawaiian",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        he: {
          n: "Hebrew",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        ht: {
          n: "Haitian Creole",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        hy: {
          n: "Armenian",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        is: {
          n: "Icelandic",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        jv: {
          n: "Javanese",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        ka: {
          n: "Georgian",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        kk: {
          n: "Kazakh",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        km: {
          n: "Khmer",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        kn: {
          n: "Kannada",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        la: {
          n: "Latin",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        lb: {
          n: "Luxembourgish",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        ln: {
          n: "Lingala",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        lo: {
          n: "Lao",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        mg: {
          n: "Malagasy",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        mi: {
          n: "Māori",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        ml: {
          n: "Malayalam",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        mn: {
          n: "Mongolian",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        mr: {
          n: "Marathi",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        my: {
          n: "Burmese",
          r: "whisper-medium",
          f: "whisper-medium",
          a: "whisper-medium",
        },
        ne: {
          n: "Nepali",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        nn: {
          n: "Norwegian Nynorsk",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        oc: {
          n: "Occitan",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        pa: {
          n: "Punjabi",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        ps: {
          n: "Pashto",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        sa: {
          n: "Sanskrit",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        sd: {
          n: "Sindhi",
          r: "whisper-small",
          f: "whisper-small",
          a: "whisper-small",
        },
        si: {
          n: "Sinhala",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        sn: {
          n: "Shona",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        so: {
          n: "Somali",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        sq: {
          n: "Albanian",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        sr: {
          n: "Serbian",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        su: {
          n: "Sundanese",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        sw: {
          n: "Swahili",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        ta: {
          n: "Tamil",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        te: {
          n: "Telugu",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3-turbo",
        },
        tg: {
          n: "Tajik",
          r: "whisper-medium",
          f: "whisper-medium",
          a: "whisper-medium",
        },
        tk: {
          n: "Turkmen",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        tt: {
          n: "Tatar",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        ur: {
          n: "Urdu",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        uz: {
          n: "Uzbek",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        yi: {
          n: "Yiddish",
          r: "whisper-large-v3-turbo",
          f: "whisper-large-v3-turbo",
          a: "whisper-large-v3",
        },
        yo: {
          n: "Yoruba",
          r: "whisper-large-v3",
          f: "whisper-large-v3",
          a: "whisper-large-v3",
        },
        yue: {
          n: "Cantonese",
          r: "Qwen3-ASR-0.6B",
          f: "Qwen3-ASR-0.6B",
          a: "Qwen3-ASR-1.7B",
        },
        ga: {
          n: "Irish",
          r: "Fun-ASR-MLT-Nano-2512",
          f: "Fun-ASR-MLT-Nano-2512",
          a: "Fun-ASR-MLT-Nano-2512",
        },
      },
    };
    const nativeName = (code, name) => {
      try {
        return (
          new Intl.DisplayNames([code], { type: "language" }).of(code) || name
        );
      } catch {
        return name;
      }
    };
    this.languages = Object.entries(MD.picks).map(([code, entry]) => ({
      code,
      en: entry.n,
      native: nativeName(code, entry.n),
    }));
    this.modelData = MD;
    // How people speak each language: dialects, accents (regions) and scripts. Source: onb_varieties.json (gen_varieties.py).
    this.varieties = {
      en: {
        base: "eng",
        baseCer: 3.0,
        dialects: [],
        regions: [
          "AU",
          "CA",
          "GB",
          "IE",
          "IN",
          "NZ",
          "SG",
          "US",
          "ZA",
          "BM",
          "BR",
          "BZ",
          "CC",
          "CK",
          "CU",
          "CX",
        ],
        apple: ["AU", "CA", "GB", "IE", "IN", "NZ", "SG", "US", "ZA"],
        scripts: [],
      },
      de: {
        base: "deu",
        baseCer: 1.5,
        dialects: [],
        regions: [
          "AT",
          "CH",
          "DE",
          "BE",
          "CZ",
          "DK",
          "FR",
          "HU",
          "IT",
          "LI",
          "LU",
          "NL",
          "PL",
          "RO",
          "SI",
          "SK",
        ],
        apple: ["AT", "CH", "DE"],
        scripts: [],
      },
      es: {
        base: "spa",
        baseCer: 1.3,
        dialects: [],
        regions: [
          "CL",
          "ES",
          "MX",
          "US",
          "AD",
          "AR",
          "BO",
          "BR",
          "BZ",
          "CO",
          "CR",
          "CU",
          "DO",
          "EC",
          "FR",
          "GI",
        ],
        apple: ["CL", "ES", "MX", "US"],
        scripts: [],
      },
      fr: {
        base: "fra",
        baseCer: 2.2,
        dialects: [],
        regions: [
          "BE",
          "CA",
          "CH",
          "FR",
          "AD",
          "GF",
          "IT",
          "LU",
          "MC",
          "PM",
          "TF",
          "US",
        ],
        apple: ["BE", "CA", "CH", "FR"],
        scripts: [],
      },
      pt: {
        base: "por",
        baseCer: 2.1,
        dialects: [],
        regions: [
          "BR",
          "PT",
          "AD",
          "AR",
          "BO",
          "CO",
          "ES",
          "FR",
          "GF",
          "GY",
          "PE",
          "PY",
          "SR",
          "UY",
          "VE",
        ],
        apple: ["BR", "PT"],
        scripts: [],
      },
      nl: {
        base: "nld",
        baseCer: 1.8,
        dialects: [],
        regions: [
          "BE",
          "NL",
          "AW",
          "BQ",
          "BR",
          "CW",
          "DE",
          "GF",
          "GY",
          "SR",
          "SX",
        ],
        apple: ["BE", "NL"],
        scripts: [],
      },
      ru: {
        base: "rus",
        baseCer: 1.5,
        dialects: [],
        regions: [
          "RU",
          "BY",
          "CN",
          "EE",
          "FI",
          "GE",
          "KG",
          "KP",
          "KZ",
          "LT",
          "LV",
          "MD",
          "MN",
          "NO",
          "PL",
          "RO",
        ],
        apple: ["RU"],
        scripts: [],
      },
      it: {
        base: "ita",
        baseCer: 1.6,
        dialects: [],
        regions: ["CH", "IT", "AT", "FR", "HR", "SI", "SM", "VA"],
        apple: ["CH", "IT"],
        scripts: [],
      },
      ja: {
        base: "jpn",
        baseCer: 19.2,
        dialects: [],
        regions: ["JP"],
        apple: ["JP"],
        scripts: [],
      },
      zh: {
        base: "cmn",
        baseCer: 11.5,
        dialects: [],
        regions: ["CN", "HK", "TW", "KP", "LA", "MM", "MN", "RU", "VN"],
        apple: ["CN", "HK", "TW"],
        scripts: ["Hans", "Hant"],
      },
      pl: {
        base: "pol",
        baseCer: 1.9,
        dialects: [],
        regions: ["PL", "BY", "CZ", "DE", "LT", "RU", "SK", "UA"],
        apple: ["PL"],
        scripts: [],
      },
      ar: {
        base: "arb",
        baseCer: 2.4,
        dialects: [
          {
            code: "ary",
            en: "Moroccan Arabic",
            native: "المغربية (الدارجة)",
            cer: 4.2,
          },
          { code: "acw", en: "Hijazi Arabic", native: "الحجازية", cer: 4.6 },
          {
            code: "ayp",
            en: "North Mesopotamian Arabic",
            native: "شمال الرافدين",
            cer: 7.8,
          },
          { code: "aec", en: "Saidi Arabic", native: "الصعيدية", cer: 8.9 },
          { code: "arz", en: "Egyptian Arabic", native: "المصرية", cer: 9.9 },
          { code: "ayl", en: "Libyan Arabic", native: "الليبية", cer: 10.6 },
          { code: "apc", en: "Levantine Arabic", native: "الشامية", cer: 11.5 },
          {
            code: "acm",
            en: "Mesopotamian Arabic",
            native: "العراقية",
            cer: 14.7,
          },
          {
            code: "apd",
            en: "Sudanese Arabic",
            native: "السودانية",
            cer: 14.9,
          },
          { code: "aeb", en: "Tunisian Arabic", native: "التونسية", cer: 20.1 },
          {
            code: "arq",
            en: "Algerian Arabic",
            native: "الجزائرية",
            cer: 28.3,
          },
          { code: "ars", en: "Najdi Arabic", native: "النجدية", cer: 38.9 },
          { code: "afb", en: "Gulf Arabic", native: "الخليجية", cer: 41.8 },
          {
            code: "aao",
            en: "Algerian Saharan Arabic",
            native: "الجزائرية الصحراوية",
            cer: null,
          },
          { code: "abh", en: "Tajiki Arabic", native: "الطاجيكية", cer: null },
          { code: "abv", en: "Baharna Arabic", native: "البحرانية", cer: null },
        ],
        regions: [
          "SA",
          "AE",
          "BH",
          "DJ",
          "DZ",
          "EG",
          "ER",
          "IL",
          "IQ",
          "JO",
          "KM",
          "KW",
          "LB",
          "LY",
          "MA",
          "OM",
        ],
        apple: ["SA"],
        scripts: [],
      },
      cs: {
        base: "ces",
        baseCer: 1.9,
        dialects: [],
        regions: ["CZ", "AT", "PL", "SK"],
        apple: ["CZ"],
        scripts: [],
      },
      da: {
        base: "dan",
        baseCer: 5.0,
        dialects: [],
        regions: ["DK", "DE", "FO", "GL"],
        apple: ["DK"],
        scripts: [],
      },
      el: {
        base: "ell",
        baseCer: 2.5,
        dialects: [],
        regions: ["GR", "AL", "BG", "CY", "EG", "IT", "MK", "RO", "TR", "UA"],
        apple: ["GR"],
        scripts: [],
      },
      fi: {
        base: "fin",
        baseCer: 1.2,
        dialects: [],
        regions: ["FI", "EE", "NO", "RU", "SE"],
        apple: ["FI"],
        scripts: [],
      },
      hu: {
        base: "hun",
        baseCer: 1.6,
        dialects: [],
        regions: ["HU", "AT", "HR", "RO", "RS", "SI", "SK", "UA"],
        apple: ["HU"],
        scripts: [],
      },
      ko: {
        base: "kor",
        baseCer: 5.8,
        dialects: [],
        regions: ["KR", "CN", "KP", "RU"],
        apple: ["KR"],
        scripts: [],
      },
      ro: {
        base: "ron",
        baseCer: 1.7,
        dialects: [],
        regions: ["RO", "BG", "HU", "MD", "RS", "UA"],
        apple: ["RO"],
        scripts: [],
      },
      sv: {
        base: "swe",
        baseCer: 2.4,
        dialects: [],
        regions: ["SE", "AX", "DK", "FI", "NO"],
        apple: ["SE"],
        scripts: [],
      },
      uk: {
        base: "ukr",
        baseCer: 2.1,
        dialects: [],
        regions: ["UA", "BY", "HU", "MD", "PL", "RO", "RU", "SK"],
        apple: ["UA"],
        scripts: [],
      },
      bg: {
        base: "bul",
        baseCer: 2.3,
        dialects: [],
        regions: ["BG", "GR", "MD", "MK", "RO", "RS", "TR", "UA"],
        apple: [],
        scripts: [],
      },
      et: {
        base: "ekk",
        baseCer: 2.5,
        dialects: [{ code: "vro", en: "Võro", native: "", cer: null }],
        regions: ["EE", "LV", "RU"],
        apple: [],
        scripts: [],
      },
      hi: {
        base: "hin",
        baseCer: 3.6,
        dialects: [],
        regions: ["IN", "BD", "BT", "NP"],
        apple: ["IN"],
        scripts: [],
      },
      hr: {
        base: "hrv",
        baseCer: 2.4,
        dialects: [
          { code: "bos", en: "Bosnian", native: "bosanski", cer: 2.2 },
          { code: "srp", en: "Serbian", native: "српски", cer: 3.0 },
          { code: "cnr", en: "Montenegrin", native: "", cer: null },
        ],
        regions: ["HR", "AT", "BA", "HU", "IT", "ME", "RS", "SI"],
        apple: ["HR"],
        scripts: [],
      },
      sk: {
        base: "slk",
        baseCer: 4.5,
        dialects: [],
        regions: ["SK", "AT", "CZ", "HU", "PL", "RS", "UA"],
        apple: ["SK"],
        scripts: [],
      },
      vi: {
        base: "vie",
        baseCer: 5.4,
        dialects: [],
        regions: ["VN", "CN", "LA"],
        apple: ["VN"],
        scripts: [],
      },
      lt: {
        base: "lit",
        baseCer: 3.4,
        dialects: [],
        regions: ["BY", "LT", "LV", "PL", "RU"],
        apple: [],
        scripts: [],
      },
      lv: {
        base: "lvs",
        baseCer: 1.7,
        dialects: [{ code: "ltg", en: "Latgalian", native: "", cer: null }],
        regions: ["LV"],
        apple: [],
        scripts: [],
      },
      mt: {
        base: "mlt",
        baseCer: 3.0,
        dialects: [],
        regions: ["MT"],
        apple: [],
        scripts: [],
      },
      sl: {
        base: "slv",
        baseCer: 3.6,
        dialects: [],
        regions: ["AT", "HR", "HU", "IT", "SI"],
        apple: [],
        scripts: [],
      },
      fil: { dialects: [], regions: [], apple: [], scripts: [] },
      id: {
        base: "ind",
        baseCer: 1.8,
        dialects: [
          { code: "zsm", en: "Malay", native: "Bahasa Melayu", cer: 1.4 },
          { code: "bjn", en: "Banjar", native: "", cer: null },
          { code: "jax", en: "Jambi Malay", native: "", cer: null },
          { code: "max", en: "North Moluccan Malay", native: "", cer: null },
          { code: "min", en: "Minangkabau", native: "", cer: null },
          { code: "msi", en: "Sabah Malay", native: "", cer: null },
          { code: "mui", en: "Musi", native: "", cer: null },
          { code: "pse", en: "Central Malay", native: "", cer: null },
          { code: "urk", en: "Urak Lawoi'", native: "", cer: null },
          { code: "xmm", en: "Manado Malay", native: "", cer: null },
          { code: "btj", en: "Bacanese Malay", native: "", cer: null },
          { code: "bve", en: "Berau Malay", native: "", cer: null },
          { code: "bvu", en: "Bukit Malay", native: "", cer: null },
          { code: "coa", en: "Cocos Islands Malay", native: "", cer: null },
          { code: "dup", en: "Duano", native: "", cer: null },
          { code: "hji", en: "Haji", native: "", cer: null },
        ],
        regions: ["ID", "NL", "PH", "SA", "SG", "US"],
        apple: ["ID"],
        scripts: [],
      },
      ms: {
        base: "zsm",
        baseCer: 1.4,
        dialects: [
          { code: "ind", en: "Indonesian", native: "Indonesia", cer: 1.8 },
          { code: "bjn", en: "Banjar", native: "", cer: null },
          { code: "jax", en: "Jambi Malay", native: "", cer: null },
          { code: "max", en: "North Moluccan Malay", native: "", cer: null },
          { code: "min", en: "Minangkabau", native: "", cer: null },
          { code: "msi", en: "Sabah Malay", native: "", cer: null },
          { code: "mui", en: "Musi", native: "", cer: null },
          { code: "pse", en: "Central Malay", native: "", cer: null },
          { code: "urk", en: "Urak Lawoi'", native: "", cer: null },
          { code: "xmm", en: "Manado Malay", native: "", cer: null },
          { code: "btj", en: "Bacanese Malay", native: "", cer: null },
          { code: "bve", en: "Berau Malay", native: "", cer: null },
          { code: "bvu", en: "Bukit Malay", native: "", cer: null },
          { code: "coa", en: "Cocos Islands Malay", native: "", cer: null },
          { code: "dup", en: "Duano", native: "", cer: null },
          { code: "hji", en: "Haji", native: "", cer: null },
        ],
        regions: ["MY", "BN", "SG"],
        apple: ["MY"],
        scripts: [],
      },
      th: {
        base: "tha",
        baseCer: 4.9,
        dialects: [],
        regions: ["TH", "KH", "MM"],
        apple: ["TH"],
        scripts: [],
      },
      tr: {
        base: "tur",
        baseCer: 2.1,
        dialects: [],
        regions: [
          "TR",
          "AL",
          "AM",
          "AZ",
          "BG",
          "CY",
          "GE",
          "GR",
          "IQ",
          "IR",
          "MK",
          "SY",
        ],
        apple: ["TR"],
        scripts: [],
      },
      fa: {
        base: "pes",
        baseCer: 3.4,
        dialects: [{ code: "prs", en: "Dari", native: "", cer: null }],
        regions: ["AF", "AZ", "IQ", "IR", "TM", "TR"],
        apple: [],
        scripts: [],
      },
      mk: {
        base: "mkd",
        baseCer: 2.0,
        dialects: [],
        regions: ["AL", "BG", "GR", "MK", "RS"],
        apple: [],
        scripts: [],
      },
      nb: {
        base: "nob",
        baseCer: 5.9,
        dialects: [
          {
            code: "nno",
            en: "Norwegian Nynorsk",
            native: "norsk nynorsk",
            cer: null,
          },
        ],
        regions: ["NO"],
        apple: ["NO"],
        scripts: [],
      },
      af: {
        base: "afr",
        baseCer: 4.7,
        dialects: [],
        regions: ["BW", "MZ", "NA", "ZA", "ZM", "ZW"],
        apple: [],
        scripts: [],
      },
      am: {
        base: "amh",
        baseCer: 5.7,
        dialects: [],
        regions: ["DJ", "ET"],
        apple: [],
        scripts: [],
      },
      as: {
        base: "asm",
        baseCer: 5.2,
        dialects: [],
        regions: ["BD", "BT", "IN"],
        apple: [],
        scripts: [],
      },
      az: {
        base: "azj",
        baseCer: 0.5,
        dialects: [
          { code: "azb", en: "South Azerbaijani", native: "", cer: null },
        ],
        regions: ["AM", "AZ", "GE", "IR", "RU", "TR"],
        apple: [],
        scripts: ["Arab", "Cyrl", "Latn"],
      },
      ba: {
        base: "bak",
        baseCer: null,
        dialects: [],
        regions: ["KZ", "RU", "UA"],
        apple: [],
        scripts: [],
      },
      be: {
        base: "bel",
        baseCer: 1.6,
        dialects: [],
        regions: ["BY", "LT", "LV", "PL", "RU", "UA"],
        apple: [],
        scripts: [],
      },
      bn: {
        base: "ben",
        baseCer: 2.8,
        dialects: [],
        regions: ["IN", "BD", "NP"],
        apple: ["IN"],
        scripts: [],
      },
      bo: {
        base: "bod",
        baseCer: null,
        dialects: [],
        regions: ["BT", "CN", "IN", "NP"],
        apple: [],
        scripts: [],
      },
      br: {
        base: "bre",
        baseCer: null,
        dialects: [],
        regions: ["FR"],
        apple: [],
        scripts: [],
      },
      bs: {
        base: "bos",
        baseCer: 2.2,
        dialects: [
          { code: "hrv", en: "Croatian", native: "hrvatski", cer: 2.4 },
          { code: "srp", en: "Serbian", native: "српски", cer: 3.0 },
          { code: "cnr", en: "Montenegrin", native: "", cer: null },
        ],
        regions: ["BA", "HR", "ME", "RS"],
        apple: [],
        scripts: [],
      },
      ca: {
        base: "cat",
        baseCer: 1.4,
        dialects: [],
        regions: ["ES", "AD", "FR", "IT"],
        apple: ["ES"],
        scripts: [],
      },
      cy: {
        base: "cym",
        baseCer: 4.0,
        dialects: [],
        regions: ["AR", "GB"],
        apple: [],
        scripts: [],
      },
      eu: {
        base: "eus",
        baseCer: null,
        dialects: [],
        regions: ["ES", "FR"],
        apple: [],
        scripts: [],
      },
      fo: {
        base: "fao",
        baseCer: null,
        dialects: [],
        regions: ["DK", "FO"],
        apple: [],
        scripts: [],
      },
      gl: {
        base: "glg",
        baseCer: 1.4,
        dialects: [],
        regions: ["ES", "PT"],
        apple: [],
        scripts: [],
      },
      gu: {
        base: "guj",
        baseCer: 2.6,
        dialects: [],
        regions: ["IN", "BD", "PK"],
        apple: ["IN"],
        scripts: [],
      },
      ha: {
        base: "hau",
        baseCer: 3.5,
        dialects: [],
        regions: ["BF", "BJ", "CM", "NE", "NG", "TD"],
        apple: [],
        scripts: [],
      },
      haw: { dialects: [], regions: [], apple: [], scripts: [] },
      he: {
        base: "heb",
        baseCer: 6.7,
        dialects: [],
        regions: ["IL", "JO", "LB", "PS", "SY"],
        apple: ["IL"],
        scripts: [],
      },
      ht: {
        base: "hat",
        baseCer: null,
        dialects: [],
        regions: ["DO", "HT"],
        apple: [],
        scripts: [],
      },
      hy: {
        base: "hye",
        baseCer: 1.9,
        dialects: [],
        regions: ["AM", "AZ", "GE", "IR", "SY", "TR"],
        apple: [],
        scripts: [],
      },
      is: {
        base: "isl",
        baseCer: 3.8,
        dialects: [],
        regions: ["IS"],
        apple: [],
        scripts: [],
      },
      jv: {
        base: "jav",
        baseCer: 1.8,
        dialects: [],
        regions: ["ID", "MY"],
        apple: [],
        scripts: [],
      },
      ka: {
        base: "kat",
        baseCer: 1.9,
        dialects: [],
        regions: ["AM", "AZ", "GE", "IR", "RU", "TR"],
        apple: [],
        scripts: [],
      },
      kk: {
        base: "kaz",
        baseCer: 2.6,
        dialects: [],
        regions: ["AF", "CN", "IR", "KG", "KZ", "MN", "RU", "TJ", "TM", "UZ"],
        apple: [],
        scripts: [],
      },
      km: {
        base: "khm",
        baseCer: 4.8,
        dialects: [],
        regions: ["KH", "LA", "TH", "VN"],
        apple: [],
        scripts: [],
      },
      kn: {
        base: "kan",
        baseCer: 2.3,
        dialects: [],
        regions: ["IN"],
        apple: ["IN"],
        scripts: [],
      },
      la: {
        base: "lat",
        baseCer: null,
        dialects: [],
        regions: ["VA"],
        apple: [],
        scripts: [],
      },
      lb: {
        base: "ltz",
        baseCer: 5.9,
        dialects: [],
        regions: ["BE", "DE", "FR", "LU"],
        apple: [],
        scripts: [],
      },
      ln: {
        base: "lin",
        baseCer: 3.9,
        dialects: [],
        regions: ["CD", "CF", "CG"],
        apple: [],
        scripts: [],
      },
      lo: {
        base: "lao",
        baseCer: 6.6,
        dialects: [],
        regions: ["KH", "LA", "TH"],
        apple: [],
        scripts: [],
      },
      mg: {
        base: "plt",
        baseCer: 2.3,
        dialects: [
          { code: "bhr", en: "Bara Malagasy", native: "", cer: null },
          {
            code: "bmm",
            en: "Northern Betsimisaraka Malagasy",
            native: "",
            cer: null,
          },
          { code: "msh", en: "Masikoro Malagasy", native: "", cer: null },
          { code: "skg", en: "Sakalava Malagasy", native: "", cer: null },
          {
            code: "tdx",
            en: "Tandroy-Mahafaly Malagasy",
            native: "",
            cer: null,
          },
          { code: "tkg", en: "Tesaka Malagasy", native: "", cer: null },
          { code: "txy", en: "Tanosy Malagasy", native: "", cer: null },
          { code: "xmv", en: "Antankarana Malagasy", native: "", cer: null },
          {
            code: "bzc",
            en: "Southern Betsimisaraka Malagasy",
            native: "",
            cer: null,
          },
          { code: "xmw", en: "Tsimihety Malagasy", native: "", cer: null },
        ],
        regions: ["MG"],
        apple: [],
        scripts: [],
      },
      mi: {
        base: "mri",
        baseCer: 6.7,
        dialects: [],
        regions: ["NZ"],
        apple: [],
        scripts: [],
      },
      ml: {
        base: "mal",
        baseCer: 5.3,
        dialects: [],
        regions: ["IN"],
        apple: ["IN"],
        scripts: [],
      },
      mn: {
        base: "khk",
        baseCer: 5.5,
        dialects: [
          { code: "mvf", en: "Peripheral Mongolian", native: "", cer: null },
        ],
        regions: ["MN", "RU"],
        apple: [],
        scripts: [],
      },
      mr: {
        base: "mar",
        baseCer: 3.7,
        dialects: [],
        regions: ["IN"],
        apple: ["IN"],
        scripts: [],
      },
      my: {
        base: "mya",
        baseCer: 4.4,
        dialects: [],
        regions: ["BD", "MM", "TH"],
        apple: [],
        scripts: [],
      },
      ne: {
        base: "npi",
        baseCer: 6.5,
        dialects: [{ code: "dty", en: "Dotyali", native: "", cer: null }],
        regions: ["IN", "NP"],
        apple: ["IN"],
        scripts: [],
      },
      nn: {
        base: "nno",
        baseCer: null,
        dialects: [
          {
            code: "nob",
            en: "Norwegian Bokmål",
            native: "norsk bokmål",
            cer: 5.9,
          },
        ],
        regions: [],
        apple: [],
        scripts: [],
      },
      oc: {
        base: "oci",
        baseCer: 10.2,
        dialects: [],
        regions: ["AD", "ES", "FR", "IT", "MC"],
        apple: [],
        scripts: [],
      },
      pa: {
        base: "pan",
        baseCer: 4.3,
        dialects: [],
        regions: ["IN", "BD", "PK"],
        apple: ["IN"],
        scripts: [],
      },
      ps: {
        base: "pbt",
        baseCer: 8.8,
        dialects: [
          { code: "pbu", en: "Pashto", native: "", cer: null },
          { code: "pst", en: "Central Pashto", native: "", cer: null },
        ],
        regions: ["AF", "IR", "PK", "TJ", "TM"],
        apple: [],
        scripts: [],
      },
      sa: {
        base: "san",
        baseCer: null,
        dialects: [],
        regions: ["IN"],
        apple: [],
        scripts: [],
      },
      sd: {
        base: "snd",
        baseCer: 6.6,
        dialects: [],
        regions: ["IN", "PK"],
        apple: [],
        scripts: [],
      },
      si: {
        base: "sin",
        baseCer: null,
        dialects: [],
        regions: ["LK"],
        apple: [],
        scripts: [],
      },
      sn: {
        base: "sna",
        baseCer: 1.9,
        dialects: [],
        regions: ["BW", "ZA", "ZM", "ZW"],
        apple: [],
        scripts: [],
      },
      so: {
        base: "som",
        baseCer: 6.1,
        dialects: [],
        regions: ["DJ", "ET", "KE", "SO"],
        apple: [],
        scripts: [],
      },
      sq: {
        base: "als",
        baseCer: null,
        dialects: [
          { code: "aae", en: "Arbëreshë Albanian", native: "", cer: null },
          { code: "aln", en: "Gheg Albanian", native: "", cer: null },
          { code: "aat", en: "Arvanitika Albanian", native: "", cer: null },
        ],
        regions: ["AL", "GR", "MK"],
        apple: [],
        scripts: [],
      },
      sr: {
        base: "srp",
        baseCer: 3.0,
        dialects: [
          { code: "bos", en: "Bosnian", native: "bosanski", cer: 2.2 },
          { code: "hrv", en: "Croatian", native: "hrvatski", cer: 2.4 },
          { code: "cnr", en: "Montenegrin", native: "", cer: null },
        ],
        regions: ["AL", "BA", "BG", "HR", "HU", "ME", "MK", "RO", "RS"],
        apple: [],
        scripts: [],
      },
      su: {
        base: "sun",
        baseCer: null,
        dialects: [],
        regions: ["ID"],
        apple: [],
        scripts: [],
      },
      sw: {
        base: "swh",
        baseCer: 2.8,
        dialects: [{ code: "swc", en: "Congo Swahili", native: "", cer: null }],
        regions: ["BI", "KE", "MZ", "RW", "SO", "TZ", "UG"],
        apple: [],
        scripts: [],
      },
      ta: {
        base: "tam",
        baseCer: 5.2,
        dialects: [],
        regions: ["IN", "LK"],
        apple: ["IN"],
        scripts: [],
      },
      te: {
        base: "tel",
        baseCer: 6.5,
        dialects: [],
        regions: ["IN"],
        apple: ["IN"],
        scripts: [],
      },
      tg: {
        base: "tgk",
        baseCer: 2.1,
        dialects: [],
        regions: ["AF", "CN", "KG", "TJ", "UZ"],
        apple: [],
        scripts: [],
      },
      tk: {
        base: "tuk",
        baseCer: 0.9,
        dialects: [],
        regions: ["AF", "IQ", "IR", "PK", "TJ", "TM", "TR", "UZ"],
        apple: [],
        scripts: ["Arab", "Latn"],
      },
      tt: {
        base: "tat",
        baseCer: null,
        dialects: [],
        regions: [
          "AZ",
          "BY",
          "CN",
          "EE",
          "FI",
          "GE",
          "KZ",
          "LT",
          "LV",
          "RU",
          "UA",
        ],
        apple: [],
        scripts: [],
      },
      ur: {
        base: "urd",
        baseCer: 0.8,
        dialects: [],
        regions: ["IN", "AF", "BD", "PK"],
        apple: ["IN"],
        scripts: ["Arab", "Deva", "Latn"],
      },
      uz: {
        base: "uzn",
        baseCer: 0.5,
        dialects: [
          { code: "uzs", en: "Southern Uzbek", native: "", cer: null },
        ],
        regions: ["AF", "CN", "KG", "KZ", "TJ", "TM", "UZ"],
        apple: [],
        scripts: ["Cyrl", "Latn"],
      },
      yi: {
        base: "ydd",
        baseCer: null,
        dialects: [],
        regions: [
          "AR",
          "AU",
          "BE",
          "BY",
          "CA",
          "CR",
          "EE",
          "HU",
          "IL",
          "LT",
          "LV",
          "MD",
          "PA",
          "PL",
          "PR",
          "RO",
        ],
        apple: [],
        scripts: [],
      },
      yo: {
        base: "yor",
        baseCer: 9.0,
        dialects: [],
        regions: ["BJ", "NG"],
        apple: [],
        scripts: [],
      },
      yue: { dialects: [], regions: [], apple: [], scripts: [] },
      ga: {
        base: "gle",
        baseCer: 17.2,
        dialects: [],
        regions: ["GB", "IE"],
        apple: [],
        scripts: [],
      },
    };
    // Interface text for languages beyond English and Arabic, keyed by the English string. Source: onb_ui_strings.json.
    this.uiStrings = {
      fr: {
        " GB": " Go",
        " MB": " Mo",
        "+{n} more": "+{n} autres",
        Add: "Ajouter",
        "Add a language": "Ajouter une langue",
        "AirPods can take a moment to connect. Try the built-in microphone if the bar stays still.":
          "Les AirPods peuvent mettre un instant à se connecter. Essayez le micro intégré si la barre ne bouge pas.",
        Allow: "Autoriser",
        Allowed: "Autorisé",
        Automatic: "Automatique",
        Back: "Retour",
        "Back to speech model": "Retour au modèle vocal",
        "By language": "Par langue",
        Cancel: "Annuler",
        Change: "Modifier",
        "Change mic": "Changer de micro",
        "Choose a speech model": "Choisir un modèle vocal",
        "Click Allow in the box macOS shows.":
          "Cliquez sur Autoriser dans la fenêtre de macOS.",
        "Compare dictation": "Comparer la dictée",
        Continue: "Continuer",
        "Control other apps": "Contrôler les autres apps",
        Custom: "Personnalisé",
        "Dictation languages and speech model":
          "Langues de dictée et modèle vocal",
        "Dictation preview in Notes": "Aperçu de la dictée dans Notes",
        Dock: "Dock",
        Done: "OK",
        "Download ": "Télécharger ",
        "Download interrupted": "Téléchargement interrompu",
        "Download paused": "Téléchargement en pause",
        "Download stopped at {p}%": "Téléchargement arrêté à {p} %",
        Edit: "Modifier",
        Excellent: "Excellent",
        Fair: "Passable",
        Fast: "Rapide",
        Fastest: "Le plus rapide",
        "Getting dictation ready": "Préparation de la dictée",
        Good: "Bon",
        "Great for all {n} languages": "Excellent dans vos {n} langues",
        "Great for {g} of {n} languages": "Excellent dans {g} langues sur {n}",
        "Hands-free": "Mains libres",
        "Hear your voice while you dictate.":
          "Entendre votre voix pendant la dictée.",
        "Hide untested models": "Masquer les modèles non testés",
        Hold: "Maintenez",
        "Hold a little longer before releasing.":
          "Maintenez un peu plus longtemps avant de relâcher.",
        "Hold the key to speak. Release it to paste.":
          "Maintenez la touche pour parler. Relâchez pour coller.",
        "Hold to talk": "Maintenir pour parler",
        "Hold to try again": "Maintenir pour réessayer",
        "Hold-to-talk presets": "Raccourcis pour parler",
        "If the bar stays still, choose another microphone or check System Settings › Sound › Input.":
          "Si la barre ne bouge pas, choisissez un autre micro ou vérifiez Réglages Système › Son › Entrée.",
        "Installing your speech model": "Installation du modèle vocal",
        "Installing {m}…": "Installation de {m}…",
        "It stays as a small line you can click.":
          "Elle reste sous forme d’une petite ligne cliquable.",
        "Its icon sits in the Dock.": "Son icône est dans le Dock.",
        "Its icon sits in the menu bar.":
          "Son icône est dans la barre des menus.",
        "Kalima hears which language you speak.":
          "Kalima reconnaît la langue que vous parlez.",
        "Kalima is ready": "Kalima est prêt",
        "Kalima’s language": "Langue de Kalima",
        "Kalima’s pick": "Choix de Kalima",
        "Keep the bar on screen": "Garder la barre à l’écran",
        "Language detection": "Détection de la langue",
        Languages: "Langues",
        "Let Kalima listen and type": "Laissez Kalima écouter et écrire",
        "Listening. Release to insert the text.":
          "À l’écoute. Relâchez pour insérer le texte.",
        "Mail preview": "Aperçu de Mail",
        Main: "Principale",
        "Main: ": "Principale : ",
        "Make main": "Rendre principale",
        "Make {name} the main language": "Faire du {name} la langue principale",
        Manual: "Manuelle",
        "Matching languages": "Langues correspondantes",
        "Menu bar": "Barre des menus",
        Microphone: "Micro",
        "Microphone help": "Aide pour le micro",
        "Model download": "Téléchargement du modèle",
        Moderate: "Moyen",
        "More options": "Plus d’options",
        "Most accurate": "Le plus précis",
        "No languages match.": "Aucune langue ne correspond.",
        "No models match.": "Aucun modèle ne correspond.",
        "No published test": "Aucun test publié",
        "No published test for {langs} with this model.":
          "Aucun test publié pour {langs} avec ce modèle.",
        "None yet": "Aucune pour l’instant",
        "Not tested": "Non testé",
        "Off: it hides 2 s after you talk.":
          "Désactivé : elle disparaît 2 s après votre dictée.",
        "Open Kalima from": "Ouvrir Kalima depuis",
        Pause: "Pause",
        "Permission requests": "Demandes d’autorisation",
        Poor: "Faible",
        "Practice language": "Langue d’essai",
        "Press the new keys. Esc cancels.":
          "Appuyez sur les nouvelles touches. Échap pour annuler.",
        Ready: "Prêt",
        Recommended: "Recommandé",
        "Recommended · ": "Recommandé · ",
        "Release to insert": "Relâchez pour insérer",
        "Remove {name}": "Retirer {name}",
        Resume: "Reprendre",
        Retry: "Réessayer",
        "Right ⌘": "⌘ droite",
        "Sample inserted.": "Texte inséré.",
        "Search above to add a language.":
          "Cherchez ci-dessus pour ajouter une langue.",
        "Search models": "Chercher un modèle",
        "Setup progress": "Progression",
        "Show untested models": "Afficher les modèles non testés",
        Skip: "Passer",
        Slow: "Lent",
        "Speech model": "Modèle vocal",
        "Speech models": "Modèles vocaux",
        "Start using Kalima": "Commencer avec Kalima",
        "Step {n} of {m}": "Étape {n} sur {m}",
        "Talk. Kalima writes.": "Parlez. Kalima écrit.",
        "Tap to start. Tap again to stop.":
          "Touchez pour commencer, puis à nouveau pour arrêter.",
        "To talk": "Pour parler",
        "Try it": "Essayez",
        "Turn on Kalima in System Settings › Privacy & Security, then come back. This updates by itself.":
          "Activez Kalima dans Réglages Système › Confidentialité et sécurité, puis revenez. Cet écran se met à jour tout seul.",
        "Use your shortcut and type at the cursor.":
          "Utiliser votre raccourci et écrire au curseur.",
        "Very fast": "Très rapide",
        "Very good": "Très bon",
        "Very slow": "Très lent",
        "Waiting…": "En attente…",
        "What Kalima wrote": "Ce que Kalima a écrit",
        "What you said": "Ce que vous avez dit",
        "Writing…": "Écriture…",
        "You can keep setting up while it downloads.":
          "Vous pouvez continuer pendant le téléchargement.",
        "You pick the language before you talk.":
          "Vous choisissez la langue avant de parler.",
        "Your languages": "Vos langues",
        "Your shortcuts": "Vos raccourcis",
        "You’re set.": "C’est prêt.",
        "{e}% word error in the published test":
          "{e} % de mots erronés dans le test publié",
        "{m} is ready": "{m} est prêt",
        "{m} paused at {p}%": "{m} en pause à {p} %",
        "{n} speech models": "{n} modèles vocaux",
        "{q} for {lang}": "{q} en {lang}",
        "{s} s left": "encore {s} s",
        "⌘ Space opens Spotlight. Pick other keys, or turn off Spotlight’s shortcut in System Settings › Keyboard.":
          "⌘ Espace ouvre Spotlight. Choisissez d’autres touches, ou désactivez le raccourci de Spotlight dans Réglages Système › Clavier.",
        "How you speak": "Votre façon de parler",
        Dialect: "Dialecte",
        Accent: "Accent",
        "Write in": "Écrire en",
        "Any accent": "Tout accent",
        Any: "Tous",
        Usual: "Habituel",
        Standard: "Standard",
        "Modern Standard": "Standard moderne",
        "{n} more": "{n} de plus",
      },
      es: {
        " GB": " GB",
        " MB": " MB",
        "+{n} more": "+{n} más",
        Add: "Añadir",
        "Add a language": "Añadir un idioma",
        "AirPods can take a moment to connect. Try the built-in microphone if the bar stays still.":
          "Los AirPods pueden tardar un momento en conectarse. Prueba el micrófono integrado si la barra no se mueve.",
        Allow: "Permitir",
        Allowed: "Permitido",
        Automatic: "Automática",
        Back: "Atrás",
        "Back to speech model": "Volver al modelo de voz",
        "By language": "Por idioma",
        Cancel: "Cancelar",
        Change: "Cambiar",
        "Change mic": "Cambiar micrófono",
        "Choose a speech model": "Elige un modelo de voz",
        "Click Allow in the box macOS shows.":
          "Haz clic en Permitir en el aviso de macOS.",
        "Compare dictation": "Comparar dictado",
        Continue: "Continuar",
        "Control other apps": "Controlar otras apps",
        Custom: "Personalizado",
        "Dictation languages and speech model":
          "Idiomas de dictado y modelo de voz",
        "Dictation preview in Notes": "Vista previa del dictado en Notas",
        Dock: "Dock",
        Done: "Listo",
        "Download ": "Descargar ",
        "Download interrupted": "Descarga interrumpida",
        "Download paused": "Descarga en pausa",
        "Download stopped at {p}%": "La descarga se detuvo en el {p} %",
        Edit: "Editar",
        Excellent: "Excelente",
        Fair: "Regular",
        Fast: "Rápido",
        Fastest: "El más rápido",
        "Getting dictation ready": "Preparando el dictado",
        Good: "Bueno",
        "Great for all {n} languages": "Excelente en tus {n} idiomas",
        "Great for {g} of {n} languages": "Excelente en {g} de {n} idiomas",
        "Hands-free": "Manos libres",
        "Hear your voice while you dictate.":
          "Escuchar tu voz mientras dictas.",
        "Hide untested models": "Ocultar modelos sin probar",
        Hold: "Mantén",
        "Hold a little longer before releasing.":
          "Mantén un poco más antes de soltar.",
        "Hold the key to speak. Release it to paste.":
          "Mantén la tecla para hablar. Suéltala para pegar.",
        "Hold to talk": "Mantén para hablar",
        "Hold to try again": "Mantén para repetir",
        "Hold-to-talk presets": "Atajos para hablar",
        "If the bar stays still, choose another microphone or check System Settings › Sound › Input.":
          "Si la barra no se mueve, elige otro micrófono o revisa Ajustes del Sistema › Sonido › Entrada.",
        "Installing your speech model": "Instalando el modelo de voz",
        "Installing {m}…": "Instalando {m}…",
        "It stays as a small line you can click.":
          "Se queda como una línea pequeña que puedes pulsar.",
        "Its icon sits in the Dock.": "Su icono está en el Dock.",
        "Its icon sits in the menu bar.": "Su icono está en la barra de menús.",
        "Kalima hears which language you speak.":
          "Kalima reconoce el idioma en que hablas.",
        "Kalima is ready": "Kalima está listo",
        "Kalima’s language": "Idioma de Kalima",
        "Kalima’s pick": "Elección de Kalima",
        "Keep the bar on screen": "Mantener la barra en pantalla",
        "Language detection": "Detección de idioma",
        Languages: "Idiomas",
        "Let Kalima listen and type": "Deja que Kalima escuche y escriba",
        "Listening. Release to insert the text.":
          "Escuchando. Suelta para insertar el texto.",
        "Mail preview": "Vista previa de Mail",
        Main: "Principal",
        "Main: ": "Principal: ",
        "Make main": "Hacer principal",
        "Make {name} the main language": "Hacer del {name} el idioma principal",
        Manual: "Manual",
        "Matching languages": "Idiomas coincidentes",
        "Menu bar": "Barra de menús",
        Microphone: "Micrófono",
        "Microphone help": "Ayuda con el micrófono",
        "Model download": "Descarga del modelo",
        Moderate: "Moderado",
        "More options": "Más opciones",
        "Most accurate": "El más preciso",
        "No languages match.": "Ningún idioma coincide.",
        "No models match.": "Ningún modelo coincide.",
        "No published test": "Sin prueba publicada",
        "No published test for {langs} with this model.":
          "No hay prueba publicada de {langs} con este modelo.",
        "None yet": "Ninguno aún",
        "Not tested": "Sin probar",
        "Off: it hides 2 s after you talk.":
          "Desactivado: se oculta 2 s después de hablar.",
        "Open Kalima from": "Abrir Kalima desde",
        Pause: "Pausar",
        "Permission requests": "Solicitudes de permiso",
        Poor: "Bajo",
        "Practice language": "Idioma de práctica",
        "Press the new keys. Esc cancels.":
          "Pulsa las teclas nuevas. Esc cancela.",
        Ready: "Listo",
        Recommended: "Recomendado",
        "Recommended · ": "Recomendado · ",
        "Release to insert": "Suelta para insertar",
        "Remove {name}": "Quitar {name}",
        Resume: "Reanudar",
        Retry: "Reintentar",
        "Right ⌘": "⌘ derecha",
        "Sample inserted.": "Texto insertado.",
        "Search above to add a language.":
          "Busca arriba para añadir un idioma.",
        "Search models": "Buscar modelos",
        "Setup progress": "Progreso",
        "Show untested models": "Mostrar modelos sin probar",
        Skip: "Omitir",
        Slow: "Lento",
        "Speech model": "Modelo de voz",
        "Speech models": "Modelos de voz",
        "Start using Kalima": "Empezar a usar Kalima",
        "Step {n} of {m}": "Paso {n} de {m}",
        "Talk. Kalima writes.": "Habla. Kalima escribe.",
        "Tap to start. Tap again to stop.":
          "Pulsa para empezar y otra vez para parar.",
        "To talk": "Para hablar",
        "Try it": "Pruébalo",
        "Turn on Kalima in System Settings › Privacy & Security, then come back. This updates by itself.":
          "Activa Kalima en Ajustes del Sistema › Privacidad y seguridad y vuelve. Esta pantalla se actualiza sola.",
        "Use your shortcut and type at the cursor.":
          "Usar tu atajo y escribir en el cursor.",
        "Very fast": "Muy rápido",
        "Very good": "Muy bueno",
        "Very slow": "Muy lento",
        "Waiting…": "Esperando…",
        "What Kalima wrote": "Lo que escribió Kalima",
        "What you said": "Lo que dijiste",
        "Writing…": "Escribiendo…",
        "You can keep setting up while it downloads.":
          "Puedes seguir configurando mientras se descarga.",
        "You pick the language before you talk.":
          "Eliges el idioma antes de hablar.",
        "Your languages": "Tus idiomas",
        "Your shortcuts": "Tus atajos",
        "You’re set.": "Todo listo.",
        "{e}% word error in the published test":
          "{e} % de palabras erróneas en la prueba publicada",
        "{m} is ready": "{m} está listo",
        "{m} paused at {p}%": "{m} en pausa en el {p} %",
        "{n} speech models": "{n} modelos de voz",
        "{q} for {lang}": "{q} en {lang}",
        "{s} s left": "faltan {s} s",
        "⌘ Space opens Spotlight. Pick other keys, or turn off Spotlight’s shortcut in System Settings › Keyboard.":
          "⌘ Espacio abre Spotlight. Elige otras teclas o desactiva el atajo de Spotlight en Ajustes del Sistema › Teclado.",
        "How you speak": "Cómo hablas",
        Dialect: "Dialecto",
        Accent: "Acento",
        "Write in": "Escribir en",
        "Any accent": "Cualquier acento",
        Any: "Cualquiera",
        Usual: "Habitual",
        Standard: "Estándar",
        "Modern Standard": "Estándar moderno",
        "{n} more": "{n} más",
      },
    };
    this.state = {
      theme: null,
      step: 0,
      now: 0,
      direction: "",
      keepBar: false,
      heroStart: 0,
      langs: ["en", "ar"],
      moreOpen: false,
      query: "",
      perms: { mic: "idle", ax: "idle" },
      mic: "builtin",
      micsOpen: false,
      micHelp: false,
      menuBar: true,
      speak: {},
      speakOpen: "",
      speakMore: false,
      modelsOpen: false,
      advOpen: false,
      modelScope: "",
      mquery: "",
      fits: true,
      chosen: null,
      assignments: {},
      detection: "auto",
      practiceLanguage: "",
      dl: null,
      keys: { hold: ["fn"], free: ["fn", "Space"] },
      rec: null,
      recKeys: [],
      press: null,
      release: null,
      attempts: 0,
      shortHold: false,
      showRaw: false,
      opened: false,
    };
    this.hs = Array(10).fill(3);
  }
  componentDidMount() {
    this.reduceMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches ?? false;
    this.permissionTimers = {};
    const t0 = performance.now();
    this.setState({ heroStart: t0, now: t0 });
    const loop = (now) => {
      this.raf = requestAnimationFrame(loop);
      if (this.isAnimating(now)) this.setState({ now });
    };
    this.raf = requestAnimationFrame(loop);
    this.onKeyDown = (e) => this.keyDown(e);
    this.onKeyUp = (e) => this.keyUp(e);
    window.addEventListener("keydown", this.onKeyDown);
    window.addEventListener("keyup", this.onKeyUp);
    this.onBlur = () => this.cancelHold();
    window.addEventListener("blur", this.onBlur);
  }
  componentWillUnmount() {
    cancelAnimationFrame(this.raf);
    Object.values(this.permissionTimers).forEach(clearTimeout);
    window.removeEventListener("keydown", this.onKeyDown);
    window.removeEventListener("keyup", this.onKeyUp);
    window.removeEventListener("blur", this.onBlur);
  }
  isAnimating(now) {
    const S = this.state;
    if (!this.reduceMotion && S.step === 0 && !this.heroOver) return true;
    if (S.press !== null && (S.release === null || now - S.release < 1400))
      return true;
    if (this.barFading) return true;
    if (S.dl && !S.dl.paused && !S.dl.failed && !S.dl.finished)
      return now - S.now >= 100;
    return now - (this.lastActive || 0) < 400;
  }
  // ---------- keyboard: recording shortcuts, Space to talk on "Try it" ----------
  keyName(e) {
    const map = {
      " ": "Space",
      ArrowUp: "↑",
      ArrowDown: "↓",
      ArrowLeft: "←",
      ArrowRight: "→",
      Enter: "↩",
      Backspace: "⌫",
      Tab: "⇥",
    };
    if (map[e.key]) return map[e.key];
    return e.key.length === 1 ? e.key.toUpperCase() : e.key;
  }
  mods(e) {
    const m = [];
    if (e.ctrlKey) m.push("⌃");
    if (e.altKey) m.push("⌥");
    if (e.shiftKey) m.push("⇧");
    if (e.metaKey) m.push("⌘");
    return m;
  }
  keyDown(e) {
    const S = this.state;
    if (S.rec) {
      e.preventDefault();
      if (e.key === "Escape") {
        this.setState({ rec: null, recKeys: [] });
        return;
      }
      const mods = this.mods(e);
      if (e.code === "MetaRight" && mods.length === 1) {
        this.setState({ recKeys: ["Right ⌘"] });
        return;
      }
      if (e.key === "Fn") {
        this.setState({ recKeys: ["fn"] });
        return;
      }
      if (["Shift", "Control", "Alt", "Meta"].includes(e.key)) {
        this.setState({ recKeys: mods });
        return;
      }
      const keys = [...mods, this.keyName(e)];
      this.setState({
        keys: { ...S.keys, [S.rec]: keys },
        rec: null,
        recKeys: [],
      });
      return;
    }
    const control = e.target?.closest?.("input, textarea, button, select, a");
    if (
      S.step === 3 &&
      this.practiceEnabled &&
      this.practiceShortcut(e) &&
      (!control || control.dataset.holdToTalk)
    ) {
      e.preventDefault();
      if (!e.repeat) {
        this.practiceKey = e.code;
        this.holdStart();
      }
    }
  }
  keyUp(e) {
    const S = this.state;
    if (
      S.rec &&
      S.recKeys.length &&
      ["Shift", "Control", "Alt", "Meta", "Fn"].includes(e.key)
    ) {
      this.setState({
        keys: { ...S.keys, [S.rec]: S.recKeys },
        rec: null,
        recKeys: [],
      });
      return;
    }
    if (
      S.step === 3 &&
      this.practiceKey === e.code &&
      S.press !== null &&
      S.release === null
    ) {
      e.preventDefault();
      this.practiceKey = null;
      this.holdEnd();
    }
  }
  practiceShortcut(event) {
    if (event.key === " ") return true;
    const mods = this.mods(event);
    const modifier = ["Control", "Alt", "Meta", "Shift"].includes(event.key);
    const combo =
      event.key === "Fn"
        ? ["fn"]
        : event.code === "MetaRight" && mods.length === 1
          ? ["Right ⌘"]
          : modifier
            ? mods
            : [...mods, this.keyName(event)];
    return combo.join(" ") === this.state.keys.hold.join(" ");
  }
  cancelHold() {
    if (this.state.press !== null && this.state.release === null)
      this.setState({ press: null });
  }
  holdStart() {
    if (!this.practiceEnabled) return;
    const now = performance.now();
    this.lastActive = now;
    this.setState({
      press: now,
      release: null,
      shortHold: false,
      showRaw: false,
      now,
    });
  }
  holdEnd() {
    const S = this.state;
    if (S.press === null || S.release !== null) return;
    const now = performance.now();
    if (now - S.press < 350) {
      this.setState({ press: null, release: null, shortHold: true, now });
      return;
    }
    this.lastActive = now;
    this.setState({ release: now, now, attempts: S.attempts + 1 });
  }
  // ---------- the bar ----------
  back(p) {
    const c1 = 1.3,
      c3 = c1 + 1;
    return 1 + c3 * Math.pow(p - 1, 3) + c1 * Math.pow(p - 1, 2);
  }
  bar(phase, tp, level, dark) {
    const dt = Math.min(
      64,
      Math.max(0, this.state.now - (this.lastBarNow ?? this.state.now)),
    );
    this.lastBarNow = this.state.now;
    const clamp = (x) => Math.max(0, Math.min(1, x));
    let k = 0;
    if (phase === "talk") k = this.back(clamp(tp / 200));
    else if (phase === "work") k = 1;
    let w = 40 + 56 * k,
      h = 6 + 22 * k,
      sweepX = -36,
      sweepO = 0,
      chipO = 0;
    if (phase === "talk") chipO = clamp((tp - 120) / 120);
    if (phase === "work") {
      const e = 1 - Math.pow(1 - clamp(tp / 200), 3);
      w = 96 - 32 * e;
      h = 28 - 18 * e;
      sweepX = -36 + (w + 36) * Math.max(0, ((tp - 140) % 620) / 620);
      sweepO = tp > 140 ? 1 : 0;
      chipO = 1 - clamp(tp / 120);
    } else if (phase === "paste") {
      const e = Math.pow(clamp(tp / 130), 2);
      w = 64 - 24 * e;
      h = 10 - 4 * e;
      k = 1 - e;
    }
    const bars = [];
    for (let i = 0; i < 10; i++) {
      let goal = 3,
        o = 0;
      if (phase === "talk") {
        const wake = tp - 120 - i * 30;
        o = wake > 0 ? Math.min(1, 0.45 + wake / 120) : 0.45 * Math.min(1, k);
        const ripple = 0.5 + 0.5 * Math.cos(2 * Math.PI * (i / 10 - tp / 1100));
        goal = wake > 0 ? 3 + level(tp - i * 30) * (6 + 12 * ripple) : 3;
      } else if (phase === "work") o = Math.max(0, 1 - tp / 90);
      const tau = goal > this.hs[i] ? 70 : 140;
      this.hs[i] =
        phase === "rest"
          ? 3
          : this.hs[i] + (goal - this.hs[i]) * (1 - Math.exp(-dt / tau));
      bars.push({ h: this.hs[i].toFixed(2) + "px", o: o.toFixed(3) });
    }
    const restBg = dark ? "rgba(255,255,255,0.28)" : "rgba(20,20,22,0.35)";
    // The bar is only on screen while it is used: it hides 1.8 s after the paste
    // (Settings › Bar › "Keep the bar on screen" is off by default).
    const now = this.state.now;
    if (phase !== "rest") this.barUsed = now;
    const idle = this.barUsed == null ? Infinity : now - this.barUsed;
    const vis =
      phase === "talk"
        ? clamp(tp / 90)
        : phase !== "rest"
          ? 1
          : this.reduceMotion
            ? idle < 1800
              ? 1
              : 0
            : 1 - clamp((idle - 1800) / 260);
    this.barFading = phase === "rest" && vis > 0;
    return {
      o: vis.toFixed(3),
      s: (0.92 + 0.08 * vis).toFixed(3),
      w: w.toFixed(1) + "px",
      h: h.toFixed(1) + "px",
      bg:
        phase === "rest" || (phase === "paste" && k < 0.05)
          ? restBg
          : "#131315",
      shadow: (0.24 * Math.min(1, k)).toFixed(3),
      bars,
      sweepX: sweepX.toFixed(1) + "px",
      sweepO,
      chipO: chipO.toFixed(3),
    };
  }
  // A voice-like level: syllables inside phrases, with pauses between phrases.
  voice(t, gain) {
    const phrase = t % 3400;
    if (phrase > 2600) return 0.08 * gain;
    const syl = Math.pow(Math.max(0, Math.sin(t / 95) * 0.5 + 0.5), 1.4);
    return Math.min(
      1,
      gain * (0.25 + 0.75 * syl) * (0.75 + 0.25 * Math.sin(t / 700)),
    );
  }
  renderVals() {
    const S = this.state,
      now = S.now;
    const MD = this.modelData,
      LANGS = this.languages;
    const theme = S.theme ?? ((this.props.dark ?? false) ? "dark" : "light"),
      dark = theme === "dark";
    const clamp = (x) => Math.max(0, Math.min(1, x));
    // Kalima's interface follows the main language (the first one). English and Arabic exist so far.
    const UI = this.uiStrings,
      uiLang =
        UI[S.langs[0]] || S.langs[0] === "en" || S.langs[0] === "ar"
          ? S.langs[0]
          : "en";
    const ar = uiLang === "ar";
    const fill = (text, v) =>
      v ? text.replace(/\{(\w+)\}/g, (_, k) => v[k] ?? "") : text;
    const L = (en, a, v) =>
      fill(uiLang === "en" ? en : ar ? a : (UI[uiLang]?.[en] ?? en), v);
    const STEPS = [
      "Welcome",
      "Permissions",
      "Shortcut",
      "Try it",
      "You’re set",
    ];
    const go = (step) => {
      if (step === 4 && !modelReady) step = 3;
      if (step === S.step) return;
      const now = performance.now();
      this.lastActive = now;
      this.hs = Array(10).fill(3);
      this.setState({
        step,
        now,
        direction: step > S.step ? "forward" : "backward",
        heroStart: step === 0 ? now : S.heroStart,
        rec: null,
        recKeys: [],
        press: null,
        release: null,
      });
    };
    const next = () => go(Math.min(STEPS.length - 1, S.step + 1));

    const toggleLang = (code) => () => {
      const langs = S.langs.includes(code)
        ? S.langs.filter((id) => id !== code)
        : [...S.langs, code];
      const assignments = Object.fromEntries(
        Object.entries(S.assignments).filter(([id]) => langs.includes(id)),
      );
      this.setState({
        langs,
        chosen: null,
        assignments,
        modelScope: langs.includes(S.modelScope) ? S.modelScope : "",
      });
    };
    const chipStyle = (on) => ({
      bg: on ? "var(--ink)" : "var(--surface)",
      ink: on ? "var(--ground)" : "var(--ink)",
      ring: on ? "none" : "0 0 0 1px var(--line)",
    });
    const languageRow = (lang) => {
      const on = S.langs.includes(lang.code);
      return {
        ...lang,
        en: lang.en === lang.native ? "" : lang.en,
        on,
        toggle: toggleLang(lang.code),
        ...chipStyle(on),
      };
    };
    const langChips = S.langs.map((code) =>
      languageRow(LANGS.find((lang) => lang.code === code)),
    );
    const q = S.query.trim().toLowerCase();
    const plain = (lang) => ({
      ...lang,
      en: lang.en === lang.native ? "" : lang.en,
      tile: lang.code.split("-")[0].toUpperCase(),
    });
    const addLang = (code) => {
      if (!S.langs.includes(code)) toggleLang(code)();
      this.setState({ query: "" });
    };
    const uiNames =
      uiLang !== "en"
        ? new Intl.DisplayNames([uiLang], { type: "language" })
        : null;
    const nameOf = (code) =>
      (uiNames && uiNames.of(code)) || MD.picks[code]?.n || code;
    // ---------- how you speak: dialect, accent, script ----------
    const VAR = this.varieties;
    const regionNames = (() => {
      try {
        return new Intl.DisplayNames([uiLang], { type: "region" });
      } catch {
        return null;
      }
    })();
    const scriptNames = (() => {
      try {
        return new Intl.DisplayNames([uiLang], { type: "script" });
      } catch {
        return null;
      }
    })();
    const dialectNames = (() => {
      try {
        return new Intl.DisplayNames([uiLang], { type: "language" });
      } catch {
        return null;
      }
    })();
    const cerRate = (c) =>
      c == null
        ? { word: L("Not tested", "غير مُختبَر"), level: 0, tone: "nt" }
        : c < 3
          ? { word: L("Excellent", "ممتاز"), level: 4, tone: "ex" }
          : c < 6
            ? { word: L("Very good", "جيد جداً"), level: 3, tone: "vg" }
            : c < 10
              ? { word: L("Good", "جيد"), level: 2, tone: "gd" }
              : c < 20
                ? { word: L("Fair", "مقبول"), level: 1, tone: "fr" }
                : { word: L("Poor", "ضعيف"), level: 1, tone: "pr" };
    const dialectName = (d, parent) => {
      const n = dialectNames && dialectNames.of(d.code);
      const full =
        uiLang === "ar" && d.native
          ? d.native
          : n && n !== d.code
            ? n
            : uiLang === "en" || !d.native
              ? d.en
              : d.native;
      const p = parent && nameOf(parent);
      // Inside Arabic, "Egyptian Arabic" reads as "Egyptian".
      const short = p
        ? full
            .replace(
              new RegExp(
                "\\s*" + p.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + "\\s*",
                "i",
              ),
              " ",
            )
            .trim()
        : full;
      return short || full;
    };
    const regionName = (r) => (regionNames && regionNames.of(r)) || r;
    const scriptName = (x) => (scriptNames && scriptNames.of(x)) || x;
    const setSpeak = (code, patch) =>
      this.setState({
        speak: { ...S.speak, [code]: { ...(S.speak[code] || {}), ...patch } },
      });
    const speakFor = (code) => {
      const v = VAR[code] || {
          dialects: [],
          regions: [],
          apple: [],
          scripts: [],
        },
        mine = S.speak[code] || {};
      const dialect = v.dialects.find((d) => d.code === mine.d);
      const bits = [
        dialect ? dialectName(dialect, code) : "",
        mine.r ? regionName(mine.r) : "",
        mine.s ? scriptName(mine.s) : "",
      ].filter(Boolean);
      const has =
        v.dialects.length > 0 || v.regions.length > 1 || v.scripts.length > 0;
      const open = S.speakOpen === code;
      const first =
        v.apple && v.apple.length >= 2 ? v.apple : v.regions.slice(0, 8);
      const regionList =
        S.speakMore && open
          ? [...first, ...v.regions.filter((r) => !first.includes(r))]
          : first;
      return {
        has,
        open,
        label: bits.length ? bits.join(" · ") : L("Any accent", "أي لهجة"),
        toggle: () =>
          this.setState({ speakOpen: open ? "" : code, speakMore: false }),
        hasDialects: v.dialects.length > 0,
        hasRegions: v.regions.length > 1,
        hasScripts: v.scripts.length > 0,
        dialects: [
          {
            code: "",
            name:
              code === "ar"
                ? L("Modern Standard", "الفصحى")
                : L("Standard", "القياسية"),
            ...cerRate(v.baseCer),
            on: !mine.d,
            pick: () => setSpeak(code, { d: "" }),
          },
          ...v.dialects.map((d) => ({
            code: d.code,
            name: dialectName(d, code),
            ...cerRate(d.cer),
            on: mine.d === d.code,
            pick: () => setSpeak(code, { d: d.code }),
          })),
        ],
        regions: [
          {
            name: L("Any", "أي"),
            on: !mine.r,
            pick: () => setSpeak(code, { r: "" }),
          },
          ...regionList.map((r) => ({
            name: regionName(r),
            on: mine.r === r,
            pick: () => setSpeak(code, { r }),
          })),
        ],
        moreRegions: !S.speakMore && v.regions.length > first.length,
        showMore: () => this.setState({ speakMore: true }),
        moreLabel: L("{n} more", "{n} أخرى", {
          n: v.regions.length - first.length,
        }),
        scripts: [
          {
            name: L("Usual", "المعتاد"),
            on: !mine.s,
            pick: () => setSpeak(code, { s: "" }),
          },
          ...v.scripts.map((x) => ({
            name: scriptName(x),
            on: mine.s === x,
            pick: () => setSpeak(code, { s: x }),
          })),
        ],
      };
    };
    const yourLangs = S.langs
      .map((code) => LANGS.find((lang) => lang.code === code))
      .filter(Boolean)
      .map((lang, i) => ({
        ...plain(lang),
        speak: speakFor(lang.code),
        isMain: i === 0,
        notMain: i > 0,
        remove: toggleLang(lang.code),
        removeLabel: L("Remove {name}", "إزالة {name}", {
          name: uiLang === "en" ? lang.en : lang.native,
        }),
        makeMain: () =>
          this.setState({
            langs: [lang.code, ...S.langs.filter((code) => code !== lang.code)],
          }),
        mainLabel: L(
          "Make {name} the main language",
          "اجعل {name} اللغة الرئيسية",
          { name: uiLang === "en" ? lang.en : lang.native },
        ),
      }));
    const rank = (lang) =>
      [lang.en, lang.native].some((value) => value.toLowerCase().startsWith(q))
        ? 0
        : 1;
    const langResults =
      S.moreOpen && q
        ? LANGS.filter(
            (lang) =>
              !S.langs.includes(lang.code) &&
              [lang.code, lang.en, lang.native].some((value) =>
                value.toLowerCase().includes(q),
              ),
          )
            .sort((a, b) => rank(a) - rank(b))
            .slice(0, 40)
            .map((lang) => ({ ...plain(lang), add: () => addLang(lang.code) }))
        : [];
    const list = (xs) => new Intl.ListFormat(uiLang).format(xs);
    const langNames = list(S.langs.map(nameOf));

    // ---------- welcome hero ----------
    const WORDS = [
      [200, 220],
      [450, 160],
      [640, 300],
      [980, 140],
      [1140, 420],
      [1620, 150],
      [1820, 560],
      [2440, 520],
    ];
    const env = (x) => {
      let v = 0;
      for (const [s, d] of WORDS) {
        if (x >= s && x <= s + d)
          v = Math.max(
            v,
            Math.pow(Math.sin((Math.PI * (x - s)) / d), 0.7) *
              (0.9 + 0.1 * Math.sin(x / 38)),
          );
        else if (x > s + d)
          v = Math.max(v, 0.55 * Math.exp(-(x - s - d) / 220));
      }
      return Math.min(1, v);
    };
    const PRESS = 380,
      RELEASE = 2150,
      PASTE = 2700,
      END = 3550;
    // Four examples, one after another: the bar appears, listens, pastes, then hides before the next one.
    const HERO_ICONS = {
      notes:
        "data:image/png;base64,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",
      sms: "data:image/png;base64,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",
      mail: "data:image/png;base64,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",
      notion:
        "data:image/png;base64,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",
    };
    const EXAMPLES = [
      {
        app: "Notes",
        icon: HERO_ICONS.notes,
        text: "Can we move the review to Thursday afternoon? Bring the new designs, too.",
      },
      {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "وصلت، أنا تحت البيت. انزل لما تجهز.",
      },
      {
        app: "Mail",
        icon: HERO_ICONS.mail,
        text: "Hi Sara, the contract is signed. I’ll send the invoice tomorrow morning.",
      },
      {
        app: "Notion",
        icon: HERO_ICONS.notion,
        text: "Launch plan: نبدأ التجربة يوم الأحد, then the full release on the 20th.",
      },
    ];
    const PERIOD = END + 2300;
    const total = Math.max(0, now - S.heroStart);
    // The demo speaks your languages: one sample per chosen language (first two), plus the mixed one for English + Arabic.
    const SAMPLES = {
      en: EXAMPLES[0],
      ar: EXAMPLES[1],
      fr: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "J’arrive dans dix minutes, garde-moi une place à côté de toi.",
      },
      es: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Ya llegué, estoy abajo. Baja cuando estés lista.",
      },
      de: {
        app: "Mail",
        icon: HERO_ICONS.mail,
        text: "Hallo Jonas, der Vertrag ist unterschrieben. Die Rechnung schicke ich morgen früh.",
      },
      pt: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Cheguei, estou lá embaixo. Desce quando estiver pronta.",
      },
      it: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Sono arrivato, ti aspetto sotto casa. Scendi quando sei pronta.",
      },
      nl: {
        app: "Notes",
        icon: HERO_ICONS.notes,
        text: "Kunnen we de review naar donderdagmiddag verplaatsen? Neem de nieuwe ontwerpen mee.",
      },
      tr: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Geldim, aşağıdayım. Hazır olunca in.",
      },
      ru: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Я на месте, жду внизу. Спускайся, когда будешь готова.",
      },
      hi: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "मैं पहुँच गया हूँ, नीचे खड़ा हूँ। तैयार हो जाओ तो आ जाना।",
      },
      ur: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "میں پہنچ گیا ہوں، نیچے کھڑا ہوں۔ تیار ہو جاؤ تو آ جانا۔",
      },
      id: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Aku sudah sampai, tunggu di bawah ya. Turun kalau sudah siap.",
      },
      ms: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "Saya dah sampai, tunggu kat bawah. Turun bila dah siap.",
      },
      zh: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "我到了，在楼下等你。准备好了就下来。",
      },
      ja: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "着いたよ。下で待ってるから、準備できたら降りてきて。",
      },
      ko: {
        app: "Messages",
        icon: HERO_ICONS.sms,
        text: "도착했어, 밑에서 기다릴게. 준비되면 내려와.",
      },
    };
    const mine = S.langs
      .slice(0, 2)
      .map((c) => SAMPLES[c])
      .filter(Boolean);
    const mixed =
      S.langs.includes("en") && S.langs.includes("ar") ? [EXAMPLES[3]] : [];
    const ORDERED = mine.length ? [...mine, ...mixed] : EXAMPLES;
    const ROUND = PERIOD * ORDERED.length,
      heroOver = total >= ROUND;
    this.heroOver = heroOver;
    const restAt = mixed.length ? ORDERED.length - 1 : 0;
    const example =
      ORDERED[
        this.reduceMotion
          ? restAt
          : heroOver
            ? restAt
            : Math.floor(total / PERIOD)
      ];
    // Chinese and Japanese have no spaces: type them a few characters at a time.
    const spaced = /\s/.test(example.text),
      words = spaced ? example.text.split(" ") : example.text.match(/.{1,3}/gu);
    const elapsed = this.reduceMotion || heroOver ? END : total % PERIOD;
    const heroDone = this.reduceMotion;
    const heroPhase =
      heroDone || elapsed >= END
        ? "rest"
        : elapsed < PRESS
          ? "rest"
          : elapsed < RELEASE
            ? "talk"
            : elapsed < PASTE
              ? "work"
              : elapsed < PASTE + 150
                ? "paste"
                : "rest";
    const phaseTime = { rest: 0, talk: PRESS, work: RELEASE, paste: PASTE };
    const heroTp = elapsed - phaseTime[heroPhase];
    const wordCount =
      heroDone || elapsed >= END
        ? words.length
        : elapsed < PASTE
          ? 0
          : Math.ceil(clamp((elapsed - PASTE) / 545) * words.length);
    const heroText = words.slice(0, wordCount).join(spaced ? " " : "");
    const landing = elapsed >= PASTE && elapsed < END && !this.reduceMotion;
    const lift = Math.sin(Math.PI * clamp((elapsed - PASTE) / 380)) * 4;
    const noteTransform = landing
      ? "translateY(" + (-lift).toFixed(2) + "px)"
      : "none";

    // ---------- permissions ----------
    const allow = (id) => () => {
      if (S.perms[id] !== "idle") return;
      const now = performance.now();
      this.setState({ perms: { ...S.perms, [id]: "waiting" }, now });
      this.permissionTimers[id] = setTimeout(() => {
        this.setState({ perms: { ...this.state.perms, [id]: "granted" } });
      }, 1600);
    };
    const PERMS = [
      {
        id: "mic",
        name: L("Microphone", "الميكروفون"),
        why: L(
          "Hear your voice while you dictate.",
          "لسماع صوتك أثناء الإملاء.",
        ),
        glyph:
          "M11 3.5 C9.6 3.5 8.5 4.6 8.5 6 V11 C8.5 12.4 9.6 13.5 11 13.5 C12.4 13.5 13.5 12.4 13.5 11 V6 C13.5 4.6 12.4 3.5 11 3.5 Z M5.5 10.5 C5.5 13.5 8 16 11 16 C14 16 16.5 13.5 16.5 10.5 M11 16 V19",
        wait: L(
          "Click Allow in the box macOS shows.",
          "انقر «السماح» في النافذة التي يعرضها macOS.",
        ),
      },
      {
        id: "ax",
        name: L("Control other apps", "التحكم في التطبيقات الأخرى"),
        why: L(
          "Use your shortcut and type at the cursor.",
          "لاستخدام اختصارك والكتابة عند المؤشر.",
        ),
        glyph: "M4 6 H18 V16 H4 Z M7 9 H7.1 M10 9 H10.1 M13 9 H13.1 M7 13 H15",
        wait: L(
          "Turn on Kalima in System Settings › Privacy & Security, then come back. This updates by itself.",
          "فعّل Kalima من إعدادات النظام › الخصوصية والأمن، ثم ارجع. تتحدّث هذه الشاشة تلقائياً.",
        ),
      },
    ];
    const pstates = S.perms;
    const perms = PERMS.map((p) => ({
      ...p,
      waitLine: p.wait,
      idle: pstates[p.id] === "idle",
      waiting: pstates[p.id] === "waiting",
      granted: pstates[p.id] === "granted",
      allow: allow(p.id),
    }));
    const permsDone = pstates.mic === "granted" && pstates.ax === "granted";
    const permissionPending = perms.find((p) => p.waiting);

    // ---------- microphone ----------
    const MICS = [
      ["builtin", "MacBook Pro Microphone"],
      ["airpods", "AirPods Pro"],
      ["display", "Studio Display"],
    ];
    const micName = MICS.find(([id]) => id === S.mic)[1];
    const mics = MICS.map(([id, name]) => ({
      name,
      on: S.mic === id,
      pick: () => this.setState({ mic: id, micsOpen: false }),
    }));
    const micHint =
      S.mic === "airpods"
        ? L(
            "AirPods can take a moment to connect. Try the built-in microphone if the bar stays still.",
            "قد تحتاج AirPods لحظة للاتصال. جرّب الميكروفون المدمج إن بقي الشريط ثابتاً.",
          )
        : L(
            "If the bar stays still, choose another microphone or check System Settings › Sound › Input.",
            "إن بقي الشريط ثابتاً، اختر ميكروفوناً آخر أو راجع إعدادات النظام › الصوت › الإدخال.",
          );

    // ---------- models (real grades: FLEURS error per language from the catalog; picks from docs/study/03) ----------
    const FAM = {
      funasr_nano: "Fun-ASR",
      qwen3_asr: "Qwen3-ASR",
      sensevoice: "SenseVoice",
      canary: "NVIDIA Canary",
      cohere_asr: "Cohere",
      gigaam: "GigaAM",
      granite5_ctc: "IBM Granite",
      parakeet: "NVIDIA Parakeet",
      whisper: "OpenAI Whisper",
    };
    const gradeOf = (e) => {
      const B = [
        [5, "A"],
        [10, "B"],
        [20, "C"],
        [30, "D"],
      ].find(([u]) => e < u);
      if (!B) return "F";
      const [u, L] = B;
      return L + (e < u / Math.cbrt(4) ? "+" : e < u / Math.cbrt(2) ? "" : "-");
    };
    const spd = (w) =>
      w <= 0.45 ? 4 : w <= 1.2 ? 3 : w <= 3 ? 2 : w <= 6 ? 1 : 0;
    const MODELS = Object.entries(MD.models).map(([id, m]) => ({
      id,
      name: m.n,
      mb: m.mb,
      speed: spd(m.w),
      e: m.e,
      family:
        id === "cohere-transcribe-arabic-07-2026"
          ? "Cohere · Arabic, and English words inside it"
          : (FAM[m.fam] || m.fam) +
            " · " +
            (m.langs === 1
              ? nameOf(Object.keys(m.e)[0]) + " only"
              : m.langs + " languages"),
      g: Object.fromEntries(
        Object.entries(m.e).map(([l, x]) => [l, gradeOf(x)]),
      ),
    }));
    const byId = Object.fromEntries(MODELS.map((m) => [m.id, m]));
    const langs = S.langs.length ? S.langs : ["en"];
    const known = langs.filter((l) => MD.picks[l]);
    const pack = (assignments) => {
      const parts = [
        ...new Map(
          Object.values(assignments).map((model) => [model.id, model]),
        ).values(),
      ];
      if (parts.length === 1) return parts[0];
      return {
        id:
          "set:" +
          parts
            .map((model) => model.id)
            .sort()
            .join("+"),
        name: L("{n} speech models", "{n} نماذج كلام", { n: parts.length }),
        parts: parts.map((m) => m.name),
        mb: parts.reduce((total, model) => total + model.mb, 0),
        speed: Math.min(...parts.map((m) => m.speed)),
        family: parts.length + " speech models",
        assignments,
        e: Object.fromEntries(
          known.map((code) => [code, assignments[code]?.e[code]]),
        ),
        g: Object.fromEntries(
          known.map((code) => [code, assignments[code]?.g[code]]),
        ),
      };
    };
    const bundle = (role) => {
      const best = Object.fromEntries(
        known.map((code) => [
          code,
          byId[MD.picks[code][role]] || byId[MD.picks[code].r],
        ]),
      );
      if (!Object.values(best).every(Boolean)) return null;
      const single = [...new Set(Object.values(best))].find((model) =>
        known.every(
          (code) =>
            model.e[code] != null &&
            model.g[code][0] === best[code].g[code][0] &&
            model.e[code] <= 1.3 * best[code].e[code],
        ),
      );
      return single || pack(best);
    };
    const rec = bundle("r") || byId["whisper-large-v3-turbo"];
    const catalog = [
      ...new Map(
        [rec, bundle("f"), bundle("a"), ...MODELS]
          .filter(Boolean)
          .map((model) => [model.id, model]),
      ).values(),
    ];
    const defaultModel = catalog.find((model) => model.id === S.chosen) || rec;
    const modelsByLanguage = Object.fromEntries(
      langs.map((code) => [
        code,
        byId[S.assignments[code]] ||
          defaultModel.assignments?.[code] ||
          defaultModel,
      ]),
    );
    const chosenModel = pack(modelsByLanguage);
    const size = (mb) =>
      mb >= 1000
        ? (mb / 1000).toFixed(2).replace(/0$/, "") + L(" GB", " غ.ب")
        : mb + L(" MB", " م.ب");
    const SPEED = [
      L("Very slow", "بطيء جداً"),
      L("Slow", "بطيء"),
      L("Moderate", "متوسط"),
      L("Fast", "سريع"),
      L("Very fast", "سريع جداً"),
    ];
    const grade = (model, code) => ({
      lang: nameOf(code),
      grade: model.g[code] || "· No grade",
      title:
        model.e[code] == null
          ? "No published test"
          : model.e[code] + "% error in the published test",
    });
    // Plain words instead of letter grades: people should not need to know what an error rate is.
    const GRADE_WORDS = {
      A: "Excellent",
      B: "Very good",
      C: "Good",
      D: "Fair",
      F: "Poor",
    };
    const WORD_AR = {
      Excellent: "ممتاز",
      "Very good": "جيد جداً",
      Good: "جيد",
      Fair: "مقبول",
      Poor: "ضعيف",
      "Not tested": "غير مُختبَر",
    };
    const wordOf = (model, code) =>
      model.g[code] ? GRADE_WORDS[model.g[code][0]] : "Not tested";
    const LEVEL = {
      Excellent: [4, "ex"],
      "Very good": [3, "vg"],
      Good: [2, "gd"],
      Fair: [1, "fr"],
      Poor: [1, "pr"],
      "Not tested": [0, "nt"],
    };
    const rate = (model, code) => {
      const word = wordOf(model, code);
      return {
        word: L(word, WORD_AR[word]),
        level: LEVEL[word][0],
        tone: LEVEL[word][1],
      };
    };
    const quality = (model) =>
      langs.map((code) => ({ name: nameOf(code), ...rate(model, code) }));
    const summary = (model) => {
      const great = langs.filter((code) => rate(model, code).level >= 3).length;
      if (langs.length === 1)
        return L("{q} for {lang}", "{q} لـ{lang}", {
          q: rate(model, langs[0]).word,
          lang: nameOf(langs[0]),
        });
      const arCount = (n) =>
        n === 1
          ? "لغة واحدة"
          : n === 2
            ? "لغتين"
            : n <= 10
              ? n + " لغات"
              : n + " لغة";
      return great === langs.length
        ? L("Great for all {n} languages", "ممتاز في كل لغاتك", {
            n: langs.length,
          })
        : L(
            "Great for {g} of {n} languages",
            "ممتاز في {g} من " + arCount(langs.length),
            { g: great, n: langs.length },
          );
    };
    const PLAN_ICONS = {
      r: "M8 2.2l1.6 3.6 3.9.4-2.9 2.6.8 3.9L8 10.7l-3.4 2 .8-3.9-2.9-2.6 3.9-.4z",
      f: "M9 1.8 3.8 9h4l-1 5.2L12.2 7h-4z",
      a: "M8 2.5a5.5 5.5 0 1 1-.01 0zM8 5.5a2.5 2.5 0 1 1-.01 0zM8 7.95h.1",
    };
    const CHOICES = [
      ["r", L("Recommended", "الموصى به"), "ink"],
      ["f", L("Fastest", "الأسرع"), "amber"],
      ["a", L("Most accurate", "الأدق"), "blue"],
    ];
    const seen = new Set();
    const choices = CHOICES.map(([role, label, tone]) => [
      role,
      label,
      tone,
      role === "r" ? rec : bundle(role),
    ])
      .filter(
        ([, , , model]) => model && !seen.has(model.id) && seen.add(model.id),
      )
      .map(([role, label, tone, model]) => ({
        label,
        icon: PLAN_ICONS[role],
        tone,
        pickTag: role === "r",
        summary: summary(model),
        off: chosenModel.id !== model.id,
        size: size(model.mb),
        speed: SPEED[model.speed],
        quality: quality(model),
        id: model.id,
        on: chosenModel.id === model.id,
        pick: () => this.setState({ chosen: model.id, assignments: {} }),
      }));
    const planName =
      choices.find((choice) => choice.id === chosenModel.id)?.label ||
      L("Custom", "مخصّص");
    const scope = S.modelScope;
    const scopedPick = scope ? byId[MD.picks[scope]?.r] : null;
    const mq = S.mquery.trim().toLowerCase();
    const modelRows =
      S.modelsOpen && scope
        ? MODELS.filter(
            (model) =>
              (!S.fits || model.e[scope] != null) &&
              (!mq ||
                (model.name + " " + model.family).toLowerCase().includes(mq)),
          )
            .sort(
              (a, b) =>
                (b.id === scopedPick?.id) - (a.id === scopedPick?.id) ||
                (a.e[scope] ?? 99) - (b.e[scope] ?? 99),
            )
            .map((model) => ({
              name: model.name,
              detail:
                (model.id === scopedPick?.id
                  ? L("Recommended · ", "موصى به · ")
                  : "") +
                size(model.mb) +
                " · " +
                SPEED[model.speed],
              ...rate(model, scope),
              title:
                model.e[scope] == null
                  ? L("No published test", "لا يوجد اختبار منشور")
                  : L(
                      "{e}% word error in the published test",
                      "نسبة خطأ {e}% في الاختبار المنشور",
                      { e: model.e[scope] },
                    ),
              on: modelsByLanguage[scope]?.id === model.id,
              select: () =>
                this.setState({
                  assignments: {
                    ...Object.fromEntries(
                      langs.map((code) => [code, modelsByLanguage[code].id]),
                    ),
                    [scope]: model.id,
                  },
                  modelScope: "",
                  mquery: "",
                }),
            }))
        : [];
    const routes = langs.map((code) => ({
      language: nameOf(code),
      code: code.toUpperCase(),
      model: modelsByLanguage[code].name,
      ...rate(modelsByLanguage[code], code),
      choose: () => this.setState({ modelScope: code, mquery: "", fits: true }),
    }));
    const detectionOptions = [
      { mode: "auto", name: L("Automatic", "تلقائي") },
      { mode: "manual", name: L("Manual", "يدوي") },
    ].map((option) => ({
      ...option,
      on: S.detection === option.mode,
      pick: () => this.setState({ detection: option.mode }),
    }));
    const startDl = () => {
      const now = performance.now();
      const { id, name, mb } = chosenModel;
      this.lastActive = now;
      this.setState({
        dl: {
          id,
          name,
          mb,
          acc: 0,
          start: now,
          paused: false,
          failed: false,
          retried: false,
          finished: false,
        },
        now,
        attempts: 0,
        press: null,
        release: null,
      });
    };

    // ---------- download ----------
    let dlPct = "0%",
      dlLine = "",
      dlButton = "Pause",
      dlKey = "Pause",
      dlAction = () => {},
      installing = false;
    const D = S.dl;
    if (D) {
      const DUR = (D.mb / 45) * 1000;
      const installMs = 1450;
      let ms = D.acc + (D.paused || D.failed || D.finished ? 0 : now - D.start);
      let p = clamp(ms / DUR);
      if (
        (this.props.failDownload ?? false) &&
        !D.retried &&
        !D.failed &&
        p >= 0.62
      ) {
        setTimeout(() => {
          if (this.state.dl === D)
            this.setState({ dl: { ...D, failed: true, acc: 0.62 * DUR } });
        }, 0);
        p = 0.62;
      }
      installing = p >= 1 && !D.finished;
      if (ms >= DUR + installMs && !D.finished)
        setTimeout(() => {
          if (this.state.dl === D)
            this.setState({
              dl: { ...D, finished: true, acc: DUR + installMs },
            });
        }, 0);
      if (D.failed) p = 0.62;
      dlPct = (p * 100).toFixed(1) + "%";
      const pct = Math.floor(p * 100),
        left = Math.max(1, Math.ceil((DUR - ms) / 1000));
      if (D.finished) {
        dlLine = L("{m} is ready", "{m} جاهز", { m: D.name });
        dlKey = "Ready";
      } else if (installing) {
        dlLine = L("Installing {m}…", "جارٍ تثبيت {m}…", { m: D.name });
      } else if (D.failed) {
        dlLine = L("Download stopped at {p}%", "توقف التنزيل عند {p}%", {
          p: pct,
        });
        dlKey = "Retry";
        dlAction = () => {
          const t = performance.now();
          this.lastActive = t;
          this.setState({
            dl: {
              ...D,
              failed: false,
              retried: true,
              acc: 0.62 * DUR,
              start: t,
            },
          });
        };
      } else if (D.paused) {
        dlLine = L("{m} paused at {p}%", "{m} متوقف مؤقتاً عند {p}%", {
          m: D.name,
          p: pct,
        });
        dlKey = "Resume";
        dlAction = () => {
          const t = performance.now();
          this.lastActive = t;
          this.setState({ dl: { ...D, paused: false, start: t } });
        };
      } else {
        dlLine =
          D.name +
          " · " +
          pct +
          "% · " +
          L("{s} s left", "باقٍ {s} ث", { s: left });
        dlKey = "Pause";
        dlAction = () => this.setState({ dl: { ...D, paused: true, acc: ms } });
      }
    }
    dlButton = {
      Pause: L("Pause", "إيقاف مؤقت"),
      Resume: L("Resume", "استئناف"),
      Retry: L("Retry", "إعادة المحاولة"),
      Ready: L("Ready", "جاهز"),
    }[dlKey];
    const modelReady = !!D?.finished && D.id === chosenModel.id;
    this.practiceEnabled = modelReady;

    // ---------- shortcuts ----------
    const KEYROWS = [
      [
        "hold",
        L("Hold to talk", "اضغط مطولاً للتحدث"),
        L(
          "Hold the key to speak. Release it to paste.",
          "اضغط المفتاح مطولاً وتحدّث، ثم اتركه للصق النص.",
        ),
      ],
      [
        "free",
        L("Hands-free", "بدون يدين"),
        L(
          "Tap to start. Tap again to stop.",
          "انقر للبدء، وانقر مرة أخرى للإيقاف.",
        ),
      ],
    ];
    const keyRows = KEYROWS.map(([id, name, how]) => {
      const recording = S.rec === id;
      return {
        name,
        how,
        keys: recording ? (S.recKeys.length ? S.recKeys : ["…"]) : S.keys[id],
        action: recording ? L("Cancel", "إلغاء") : L("Change", "تغيير"),
        ring: recording
          ? "0 0 0 3px var(--accentRing), var(--raised)"
          : "var(--raised)",
        change: () =>
          this.setState({ rec: recording ? null : id, recKeys: [] }),
      };
    });
    const holdKeys = S.keys.hold.join(" ");
    const shortcutOptions = [
      { label: "Fn / Globe", keys: ["fn"] },
      { label: L("Right ⌘", "⌘ الأيمن"), keys: ["Right ⌘"] },
      { label: "Control + Option", keys: ["⌃", "⌥"] },
    ].map((preset) => ({
      ...preset,
      on: holdKeys === preset.keys.join(" "),
      pick: () =>
        this.setState({
          keys: { ...this.state.keys, hold: preset.keys },
          rec: null,
          recKeys: [],
        }),
    }));
    const clash = [S.keys.hold, S.keys.free].some(
      (k) => k.join("") === "⌘Space",
    );
    const keysHint = S.rec
      ? L(
          "Press the new keys. Esc cancels.",
          "اضغط المفاتيح الجديدة. Esc للإلغاء.",
        )
      : clash
        ? L(
            "⌘ Space opens Spotlight. Pick other keys, or turn off Spotlight’s shortcut in System Settings › Keyboard.",
            "⌘ Space يفتح Spotlight. اختر مفاتيح أخرى، أو أوقف اختصار Spotlight من إعدادات النظام › لوحة المفاتيح.",
          )
        : "";

    // ---------- try it ----------
    const samples = {
      en: [
        "hey sam can we move the design review to friday morning",
        "Hey Sam, can we move the design review to Friday morning?",
      ],
      ar: [
        "مرحبا سام هل يمكن أن ننقل مراجعة التصميم إلى صباح الجمعة",
        "مرحباً سام، هل يمكن أن ننقل مراجعة التصميم إلى صباح الجمعة؟",
      ],
      fr: [
        "salut sam on peut décaler la revue de design à vendredi matin",
        "Salut Sam, on peut décaler la revue de design à vendredi matin ?",
      ],
      es: [
        "hola sam podemos pasar la revisión de diseño al viernes por la mañana",
        "Hola, Sam. ¿Podemos pasar la revisión de diseño al viernes por la mañana?",
      ],
    };
    const sampleLanguages = langs.filter((code) => samples[code]);
    const sampleIndex =
      S.press !== null && S.release === null
        ? S.attempts
        : Math.max(S.attempts - 1, 0);
    const detectedLanguage =
      sampleLanguages[sampleIndex % sampleLanguages.length] || "en";
    const practiceLanguage =
      S.detection === "manual" && sampleLanguages.includes(S.practiceLanguage)
        ? S.practiceLanguage
        : detectedLanguage;
    const sample = samples[practiceLanguage];
    const practiceOptions = sampleLanguages.map((code) => ({
      name: nameOf(code),
      on: practiceLanguage === code,
      pick: () =>
        this.setState({
          practiceLanguage: code,
          attempts: 0,
          press: null,
          release: null,
        }),
    }));
    let tryPhase = "rest",
      tryTp = 0,
      landed = S.attempts > 0;
    if (S.press !== null && S.release === null) {
      tryPhase = "talk";
      tryTp = now - S.press;
    } else if (S.release !== null) {
      const elapsed = now - S.release;
      if (!this.reduceMotion && elapsed < 540) {
        tryPhase = "work";
        tryTp = elapsed;
        landed = false;
      } else if (!this.reduceMotion && elapsed < 670) {
        tryPhase = "paste";
        tryTp = elapsed - 540;
      }
    }
    const tryDone = landed && tryPhase !== "talk";
    const tryText = S.showRaw ? sample[0] : sample[1];
    let tryHint = "";
    if (S.shortHold)
      tryHint = L(
        "Hold a little longer before releasing.",
        "اضغط مدة أطول قليلاً قبل الترك.",
      );
    else if (tryPhase === "talk")
      tryHint = L(
        "Listening. Release to insert the text.",
        "أستمع إليك. اترك المفتاح لإدراج النص.",
      );
    else if (tryPhase === "work") tryHint = L("Writing…", "أكتب…");
    else if (tryDone) tryHint = L("Sample inserted.", "أُدرج النص.");

    // ---------- the one bar shown on this screen ----------
    let bar;
    if (S.step === 0) bar = this.bar(heroPhase, heroTp, (x) => env(x), dark);
    else if (S.step === 3 && !this.reduceMotion)
      bar = this.bar(
        tryPhase,
        tryTp,
        (x) => this.voice(x + 900, S.mic === "airpods" ? 0.68 : 1),
        dark,
      );
    else bar = this.bar("rest", 0, () => 0, dark);

    // ---------- footer ----------
    const hasDownload = D?.id === chosenModel.id;
    const CTA = [
      [
        hasDownload
          ? L("Continue", "متابعة")
          : L("Download ", "تنزيل ") + size(chosenModel.mb),
        S.langs.length > 0,
        () => {
          if (!hasDownload) startDl();
          this.setState({ moreOpen: false, modelsOpen: false });
          next();
        },
      ],
      [L("Continue", "متابعة"), permsDone, next],
      [L("Continue", "متابعة"), !S.rec, next],
      [L("Continue", "متابعة"), modelReady && tryDone, next],
      [
        S.opened
          ? L("Kalima is ready", "Kalima جاهز")
          : L("Start using Kalima", "ابدأ استخدام Kalima"),
        modelReady && !S.opened,
        () => this.setState({ opened: true }),
      ],
    ][S.step];
    const WHY = [
      'Wispr Flow’s language confirmation: your keyboard languages come preselected with one edit action. The Notes preview shows the idea before any reading. The window is one fixed square on every step, with the main button bottom right. The preview speaks your languages. Each language has "How you speak": dialect (with its tested rating, or "Not tested"), accent (Apple\'s regions first) and script, for all 101 languages, built from the language registry by gen_varieties.py.',
      "Hume’s microphone screen pairs one clear reason with one action. Kalima uses that pattern for both system permissions and finishes the check on its own.",
      "Replit on Mobbin shows one keycap per key; Whereby makes the keys large while you record. Two defaults and three presets, and a clash with Spotlight is named with its fix.",
      "Wispr Flow’s Try it step. Practice waits for the model, then one hold and release checks the microphone and pastes into Mail. The bar hides again 2 seconds after the paste.",
      "Where to reopen Kalima, and a choice between the menu bar and the Dock. The bar only shows while you talk, so this is how people find Kalima later.",
    ];
    const UI_NAMES = {
      en: "English",
      ar: "العربية",
      ...Object.fromEntries(
        Object.keys(UI).map((code) => [
          code,
          new Intl.DisplayNames([code], { type: "language" })
            .of(code)
            .replace(/^./, (c) => c.toLocaleUpperCase(code)),
        ]),
      ),
    };
    const T = Object.fromEntries(
      Object.entries({
        skip: ["Skip", "تخطَّ"],
        hero: ["Talk. Kalima writes.", "تحدّث. Kalima يكتب."],
        languages: ["Languages", "اللغات"],
        noneYet: ["None yet", "لا شيء بعد"],
        edit: ["Edit", "تعديل"],
        speechModel: ["Speech model", "نموذج الكلام"],
        change: ["Change", "تغيير"],
        permsTitle: [
          "Let Kalima listen and type",
          "اسمح لـKalima بالاستماع والكتابة",
        ],
        allow: ["Allow", "السماح"],
        waiting: ["Waiting…", "بانتظارك…"],
        allowed: ["Allowed", "مسموح"],
        shortcuts: ["Your shortcuts", "اختصاراتك"],
        presets: ["Hold-to-talk presets", "خيارات الضغط للتحدث"],
        chooseModel: ["Choose a speech model", "اختر نموذج كلام"],
        tryIt: ["Try it", "جرّبه"],
        microphone: ["Microphone", "الميكروفون"],
        mailPreview: ["Mail preview", "معاينة البريد"],
        micHelp: ["Microphone help", "مساعدة الميكروفون"],
        wrote: ["What Kalima wrote", "ما كتبه Kalima"],
        said: ["What you said", "ما قلته"],
        set: ["You’re set.", "أنت جاهز."],
        toTalk: ["To talk", "للتحدث"],
        hold: ["Hold", "اضغط مطولاً"],
        openFrom: ["Open Kalima from", "افتح Kalima من"],
        menuBar: ["Menu bar", "شريط القوائم"],
        dock: ["Dock", "Dock"],
        keepBar: ["Keep the bar on screen", "أبقِ الشريط على الشاشة"],
        keepSetting: [
          "You can keep setting up while it downloads.",
          "يمكنك متابعة الإعداد أثناء التنزيل.",
        ],
        done: ["Done", "تم"],
        add: ["Add", "إضافة"],
        noLangs: ["No languages match.", "لا توجد لغات مطابقة."],
        yourLangs: ["Your languages", "لغاتك"],
        howYouSpeak: ["How you speak", "طريقة كلامك"],
        dialect: ["Dialect", "اللهجة"],
        accent: ["Accent", "النبرة"],
        writeIn: ["Write in", "اكتب بـ"],
        main: ["Main", "الرئيسية"],
        makeMain: ["Make main", "اجعلها الرئيسية"],
        searchAbove: [
          "Search above to add a language.",
          "ابحث في الأعلى لإضافة لغة.",
        ],
        pick: ["Kalima’s pick", "اختيار Kalima"],
        excellent: ["Excellent", "ممتاز"],
        veryGood: ["Very good", "جيد جداً"],
        good: ["Good", "جيد"],
        fair: ["Fair", "مقبول"],
        notTested: ["Not tested", "غير مُختبَر"],
        moreOptions: ["More options", "خيارات أكثر"],
        byLanguage: ["By language", "حسب اللغة"],
        detection: ["Language detection", "اكتشاف اللغة"],
        noModels: ["No models match.", "لا توجد نماذج مطابقة."],
        addLang: ["Add a language", "أضف لغة"],
        back: ["Back", "رجوع"],
        backToModel: ["Back to speech model", "رجوع إلى نموذج الكلام"],
        compare: ["Compare dictation", "قارن الإملاء"],
        langsAndModel: [
          "Dictation languages and speech model",
          "لغات الإملاء ونموذج الكلام",
        ],
        previewNotes: [
          "Dictation preview in Notes",
          "معاينة الإملاء في الملاحظات",
        ],
        matching: ["Matching languages", "لغات مطابقة"],
        download: ["Model download", "تنزيل النموذج"],
        permReqs: ["Permission requests", "طلبات الأذونات"],
        practiceLang: ["Practice language", "لغة التجربة"],
        progress: ["Setup progress", "تقدّم الإعداد"],
        models: ["Speech models", "نماذج الكلام"],
        appLanguage: ["Kalima’s language", "لغة Kalima"],
      }).map(([k, [en, a]]) => [k, L(en, a)]),
    );
    const missing = S.langs.filter(
      (code) => modelsByLanguage[code].e[code] == null,
    );

    return {
      theme,
      tabs: STEPS.map((name, i) => ({
        name,
        current: i === S.step ? "step" : "false",
        go: () => go(i),
        ink: i === S.step ? "var(--ink)" : "var(--ink2)",
        bg: i === S.step ? "var(--surface)" : "transparent",
      })),
      stepNumber: S.step + 1,
      progressLabel: L("Step {n} of {m}", "الخطوة {n} من {m}", {
        n: S.step + 1,
        m: STEPS.length,
      }),
      dashes: STEPS.map((_, i) => ({ o: i <= S.step ? 1 : 0.22 })),
      isWelcome: S.step === 0,
      isPerms: S.step === 1,
      isKeys: S.step === 2,
      isTry: S.step === 3 && modelReady,
      isDone: S.step === 4 && modelReady,
      direction: S.direction,
      bar,
      heroText,
      heroPhase,
      noteTransform,
      heroCaret: landing ? 1 : 0,
      heroDone: heroDone && !this.reduceMotion,
      heroApp: example.app,
      heroIcon: example.icon,
      mainLang: S.langs.length ? nameOf(S.langs[0]) : "",
      langChips,
      langPreview: langChips.slice(0, 4),
      langExtra:
        langChips.length > 4
          ? L("+{n} more", "+{n} أخرى", { n: langChips.length - 4 })
          : "",
      yourLangs,
      langResults,
      searching: !!q,
      browsing: !q,
      noLangs: !!q && !langResults.length,
      noneYet: !q && !S.langs.length,
      addFirst: (e) => {
        if (e.key === "Enter" && langResults[0]) langResults[0].add();
      },
      hasLanguages: !!S.langs.length,
      noSelection: !S.langs.length,
      openMore: () => this.setState({ moreOpen: !S.moreOpen }),
      moreLabel: S.moreOpen ? "Done editing" : "Edit languages",
      moreOpen: S.moreOpen,
      search: (e) => this.setState({ query: e.target.value }),
      query: S.query,
      routes,
      detectionOptions,
      detectionHint:
        S.detection === "auto"
          ? L(
              "Kalima hears which language you speak.",
              "يتعرّف Kalima على اللغة التي تتحدث بها.",
            )
          : L(
              "You pick the language before you talk.",
              "تختار اللغة قبل أن تتحدث.",
            ),
      choices,
      advOpen: !!S.advOpen,
      toggleAdv: () => this.setState({ advOpen: !S.advOpen }),
      inScope: !!scope,
      overview: !scope,
      scopeName: scope ? nameOf(scope) : "",
      backToModels: () => this.setState({ modelScope: "", mquery: "" }),
      scopedSearch: L("Search models", "ابحث في النماذج"),
      modelRows,
      noRows: !modelRows.length,
      modelsOpen: S.modelsOpen,
      fitsOnly: S.fits,
      modelLabel:
        chosenModel.id === rec.id
          ? "Recommended speech model"
          : "Selected speech model",
      planName,
      modelName: chosenModel.name,
      modelSize: size(chosenModel.mb),
      modelSpeed: SPEED[chosenModel.speed],
      modelToggleLabel: S.modelsOpen ? "Done" : "Change model",
      toggleModels: () =>
        this.setState({
          modelsOpen: !S.modelsOpen,
          modelScope: "",
          mquery: "",
        }),
      fitsLabel: S.fits
        ? L("Show untested models", "أظهر النماذج غير المُختبَرة")
        : L("Hide untested models", "أخفِ النماذج غير المُختبَرة"),
      toggleFits: () => this.setState({ fits: !S.fits }),
      partialCoverage: !!missing.length,
      missingLanguages: list(missing.map(nameOf)),
      searchModels: (e) => this.setState({ mquery: e.target.value }),
      mquery: S.mquery,
      perms,
      permissionPending: !!permissionPending,
      permissionHint: permissionPending?.waitLine,
      mics,
      micName,
      micsOpen: S.micsOpen,
      micAction: S.micsOpen
        ? L("Done", "تم")
        : L("Change mic", "تغيير الميكروفون"),
      openMics: () => this.setState({ micsOpen: !S.micsOpen }),
      micNo: () => this.setState({ micHelp: !S.micHelp }),
      micHelp: S.micHelp,
      micHint,
      next,
      menuBar: S.menuBar,
      launchPlace: S.menuBar ? "menu" : "dock",
      launchHint: S.menuBar
        ? L("Its icon sits in the menu bar.", "أيقونته في شريط القوائم.")
        : L("Its icon sits in the Dock.", "أيقونته في الـDock."),
      dock: !S.menuBar,
      openFromMenu: () => this.setState({ menuBar: true }),
      openFromDock: () => this.setState({ menuBar: false }),
      keyRows,
      keysHint,
      holdKeys,
      shortcutOptions,
      tryText,
      showPracticeKey: tryPhase === "rest",
      practicePrompt: "“" + sample[1] + "”",
      practiceEmpty: !tryDone,
      practiceOptions,
      manualPractice: S.detection === "manual" && sampleLanguages.length > 1,
      practiceResult: modelsByLanguage[practiceLanguage]
        ? nameOf(practiceLanguage) +
          " · " +
          modelsByLanguage[practiceLanguage].name
        : "",
      practiceDirection: practiceLanguage === "ar" ? "rtl" : "ltr",
      holdStart: (e) => {
        if (!e.isPrimary || e.button !== 0) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        this.holdStart();
      },
      holdEnd: (e) => {
        if (e.isPrimary) this.holdEnd();
      },
      holdCancel: () => this.cancelHold(),
      holdLabel:
        tryPhase === "talk"
          ? L("Release to insert", "اترك للإدراج")
          : tryDone
            ? L("Hold to try again", "اضغط مطولاً للمحاولة مجدداً")
            : L("Hold to talk", "اضغط مطولاً للتحدث"),
      tryDone,
      showClean: !S.showRaw,
      showRaw: S.showRaw,
      setClean: () => this.setState({ showRaw: false }),
      setRaw: () => this.setState({ showRaw: true }),
      tryHint,
      hasFooter:
        S.step === 0
          ? S.langs.length > 0
          : S.step !== 3 || (modelReady && tryDone),
      ctaDl: S.step === 0 && !hasDownload,
      ctaArrow: !(S.step === 0 && !hasDownload),
      welcomeDownloadStatus: hasDownload,
      welcomeStartsDownload: !hasDownload,
      canBack: S.step > 0,
      back: () => go(S.step - 1),
      modelReady,
      practiceWaiting: S.step === 3 && !modelReady,
      downloadStarted: !!D && hasDownload,
      needsModelChoice: !hasDownload,
      canManageDownload: !!D && !D.finished && !installing,
      installing,
      backToWelcome: () => go(0),
      dlVisible: !!D && !D.finished && (S.step === 1 || S.step === 2),
      dlBusy: !!D && !D.finished,
      downloadTitle: installing
        ? L("Installing your speech model", "جارٍ تثبيت نموذج الكلام")
        : D?.failed
          ? L("Download interrupted", "انقطع التنزيل")
          : D?.paused
            ? L("Download paused", "التنزيل متوقف مؤقتاً")
            : L("Getting dictation ready", "نجهّز الإملاء"),
      dlShort: D
        ? (() => {
            const t = dlLine
              .replace(D.name + " · ", "")
              .replace(D.name + " ", "");
            return t.charAt(0).toUpperCase() + t.slice(1);
          })()
        : "",
      dlIcon:
        {
          Pause: "M5.5 3.5v9M10.5 3.5v9",
          Resume: "M5 3.2v9.6L12.5 8z",
          Retry: "M3 8a5 5 0 1 0 1.6-3.7M3 2.8v2.6h2.6",
          Ready: "M3.5 8.5l3 3 6-7",
        }[dlKey] || "M5.5 3.5v9M10.5 3.5v9",
      dlPct,
      dlValue: D ? Math.floor(parseFloat(dlPct)) : 0,
      dlLine,
      dlButton,
      dlAction,
      dlLive: D?.failed || installing ? "polite" : "off",
      ctaLabel: CTA[0],
      ctaOff: !CTA[1],
      ctaO: CTA[1] ? 1 : 0.48,
      ctaCursor: CTA[1] ? "pointer" : "default",
      cta: () => {
        if (CTA[1]) CTA[2]();
      },
      keepBar: S.keepBar ? "true" : "false",
      keepBarBg: S.keepBar ? "var(--on)" : "var(--sunk)",
      keepBarX: S.keepBar ? "16px" : "0px",
      keepBarKnob: S.keepBar ? "var(--knob)" : "#FFFFFF",
      keepBarHint: S.keepBar
        ? L(
            "It stays as a small line you can click.",
            "يبقى خطاً صغيراً يمكنك النقر عليه.",
          )
        : L(
            "Off: it hides 2 s after you talk.",
            "عند الإيقاف: يختفي بعد ثانيتين من حديثك.",
          ),
      toggleKeepBar: () => this.setState({ keepBar: !S.keepBar }),
      why: WHY[S.step],
      dir: ar ? "rtl" : "ltr",
      uiLang,
      uiName: UI_NAMES[uiLang],
      uiMenu: !!S.uiMenu,
      toggleUiMenu: () => this.setState({ uiMenu: !S.uiMenu }),
      uiLangs: Object.entries(UI_NAMES).map(([code, name]) => ({
        code,
        name,
        on: uiLang === code,
        pick: () =>
          this.setState({
            uiMenu: false,
            langs: [code, ...S.langs.filter((c) => c !== code)],
            assignments: {},
            chosen: null,
          }),
      })),
      mainLine:
        L("Main: ", "الرئيسية: ") + (S.langs.length ? nameOf(S.langs[0]) : ""),
      missingLine: L(
        "No published test for {langs} with this model.",
        "لا يوجد اختبار منشور لـ{langs} مع هذا النموذج.",
        { langs: list(missing.map(nameOf)) },
      ),
      t: T,
    };
  }
}
