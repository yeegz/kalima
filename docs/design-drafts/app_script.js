class Component extends DCLogic {
  constructor(p) {
    super(p);
    this.state = {
      theme: null,
      ui: "auto",
      section: "home",
      firstDay: false,
      firstDemo: "idle",
      firstSample: null,
      query: "",
      appFilter: "all",
      langFilter: "all",
      menu: null,
      open: null,
      rowDetails: null,
      tidy: true,
      cat: 0,
      styles: [1, 0, 0, 0],
      engine: "apple",
      dictTab: "words",
      fill: true,
      group: 0,
      sq: "",
      sw: {},
      seg: {},
      rec: null,
      keys: {},
      confirmDel: false,
      model: "cohere-transcribe-arabic-07-2026",
      mFilter: "all",
      compare: false,
      sortBy: "acc",
      grading: false,
      assign: {
        eng: "cohere-transcribe-arabic-07-2026",
        arb: "cohere-transcribe-arabic-07-2026",
      },
      dl: { "cohere-transcribe-2.0-nano": 46 },
      paused: { "cohere-transcribe-2.0-nano": true },
      ready: null,
      have: ["cohere-transcribe-arabic-07-2026", "parakeet-unified-en-0.6b"],
      picker: false,
      pq: "",
      langs: ["eng", "arb"],
      textSize: 0,
      weekFact: 0,
    };
    this.reduceMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches ?? false;
  }
  componentDidMount() {
    this.homeShortcut = (event) => {
      if (this.state.section !== "home" || !this.state.firstDay || event.repeat)
        return;
      if (
        this.isHoldDown(event) ||
        (event.key === " " && event.target?.closest?.(".first-try-button"))
      ) {
        event.preventDefault();
        this.beginHomePractice();
      }
    };
    this.homeRelease = (event) => {
      if (this.isHoldUp(event) || event.key === " ") this.releaseHomePractice();
    };
    this.homeCancel = () => {
      if (this.state.firstDemo === "listening")
        this.setState({ firstDemo: "idle" });
    };
    window.addEventListener("keydown", this.homeShortcut);
    window.addEventListener("keyup", this.homeRelease);
    window.addEventListener("blur", this.homeCancel);
    this.weekRound();
    // Downloads move on their own; a finished one lands on this Mac and everything that needs it updates.
    this.dlTimer = setInterval(() => {
      const S = this.state,
        live = Object.keys(S.dl).filter((id) => !S.paused[id]);
      if (!live.length) return;
      const dl = { ...S.dl };
      let have = S.have,
        done = null;
      live.forEach((id) => {
        const n = Math.min(100, dl[id] + 3);
        if (n >= 100) {
          delete dl[id];
          have = have.includes(id) ? have : [...have, id];
          done = id;
        } else dl[id] = n;
      });
      this.setState({ dl, have, ...(done ? { ready: done } : {}) });
      if (done) {
        // Finished: hold at 100% with a check, then fold away; the Home notice says it's ready, then folds too.
        [this.readyTimer, this.readyOut, this.doneOut, this.doneTimer].forEach(
          clearTimeout,
        );
        this.setState({ justDone: done, doneOut: false, readyOut: false });
        this.doneOut = setTimeout(() => this.setState({ doneOut: true }), 1400);
        this.doneTimer = setTimeout(
          () => this.setState({ justDone: null, doneOut: false }),
          1750,
        );
        this.readyOut = setTimeout(
          () => this.setState({ readyOut: true }),
          4700,
        );
        this.readyTimer = setTimeout(
          () => this.setState({ ready: null, readyOut: false }),
          5050,
        );
      }
    }, 160);
  }
  componentWillUnmount() {
    window.removeEventListener("keydown", this.homeShortcut);
    window.removeEventListener("keyup", this.homeRelease);
    window.removeEventListener("blur", this.homeCancel);
    clearTimeout(this.homeDemoTimer);
    clearTimeout(this.weekTimer);
    clearInterval(this.dlTimer);
    [this.readyTimer, this.readyOut, this.doneOut, this.doneTimer].forEach(
      clearTimeout,
    );
  }
  // The First day button listens for the Hold to talk shortcut from Settings › Shortcuts.
  holdKeys() {
    return this.state.keys.hold ?? ["fn"];
  }
  keyLabel(e) {
    if (e.key === "Fn") return "fn";
    const map = {
      Meta: "⌘",
      Control: "⌃",
      Alt: "⌥",
      Shift: "⇧",
      Escape: "esc",
      " ": "Space",
    };
    return (
      map[e.key] ||
      (e.code && e.code.startsWith("Key")
        ? e.code.slice(3)
        : String(e.key).toUpperCase())
    );
  }
  isHoldDown(e) {
    const keys = this.holdKeys(),
      main = keys[keys.length - 1];
    const mods = {
      "⌃": e.ctrlKey,
      "⌥": e.altKey,
      "⇧": e.shiftKey,
      "⌘": e.metaKey,
    };
    return this.keyLabel(e) === main && keys.slice(0, -1).every((k) => mods[k]);
  }
  isHoldUp(e) {
    return this.holdKeys().includes(this.keyLabel(e));
  }
  // The week line shows words, then time saved, then pace, once, and rests on words. Hover or focus holds it.
  weekRound() {
    clearTimeout(this.weekTimer);
    if (this.reduceMotion) return;
    const STEP = 3200,
      ORDER = [1, 2, 0];
    let k = 0;
    const next = () => {
      if (this.weekHeld || this.state.menu === "week") {
        this.weekTimer = setTimeout(next, 600);
        return;
      }
      this.setState({ weekPrev: this.state.weekFact, weekFact: ORDER[k] });
      k += 1;
      if (k < ORDER.length) this.weekTimer = setTimeout(next, STEP);
    };
    this.setState({ weekFact: 0, weekPrev: null });
    this.weekTimer = setTimeout(next, STEP + 600);
  }
  beginHomePractice() {
    if (
      !this.state.firstDay ||
      this.state.section !== "home" ||
      !["idle", "short"].includes(this.state.firstDemo)
    )
      return;
    this.homeStart = performance.now();
    this.setState({ firstDemo: "listening" });
  }
  releaseHomePractice() {
    if (this.state.firstDemo !== "listening") return;
    const elapsed = performance.now() - this.homeStart;
    if (elapsed < 300) {
      this.setState({ firstDemo: "short" });
      return;
    }
    this.finishHomePractice(elapsed);
  }
  finishHomePractice(elapsed) {
    this.setState({ firstDemo: "working" });
    this.homeDemoTimer = setTimeout(() => {
      const seconds = Math.max(1, Math.round(elapsed / 1000));
      this.setState({
        firstDemo: "inserted",
        firstSample: { at: Date.now(), seconds },
      });
    }, 460);
  }
  renderVals() {
    const S = this.state;
    const theme = S.theme ?? ((this.props.dark ?? false) ? "dark" : "light"),
      dark = theme === "dark";
    const uiCode =
      S.ui === "auto" ? (S.langs[0] === "arb" ? "ar" : "en") : S.ui;
    const isAr = uiCode === "ar",
      rtl = isAr,
      flip = rtl ? -1 : 1;
    const tr = (x) => (Array.isArray(x) ? x[isAr ? 1 : 0] : x);
    const T = {
      nav: ["Sections", "الأقسام"],
      brand: ["Kalima", "كلمة"],
      back: ["Kalima", "كلمة"],
      settings: ["Settings", "الإعدادات"],
      home: ["Home", "الرئيسية"],
      thisWeek: ["This week", "هذا الأسبوع"],
      words: ["words", "كلمة"],
      wpm: ["words a minute", "كلمة في الدقيقة"],
      saved: ["saved you", "وفّر عليك"],
      savedTime: ["1 h 52 min", "ساعة و52 دقيقة"],
      search: ["Search what you said", "ابحث فيما قلته"],
      transcribeFile: ["Transcribe a file", "حوّل ملفاً إلى نص"],
      copy: ["Copy", "انسخ"],
      retry: ["Try again", "أعد المحاولة"],
      otherModel: ["Try another model", "جرّب نموذجاً آخر"],
      youSaid: ["You said", "قلت"],
      kalimaWrote: ["Kalima wrote", "كتب Kalima"],
      pasteAgain: ["Paste again", "الصق مرة أخرى"],
      useMine: ["Use what I said", "استخدم ما قلته"],
      play: ["Play", "استمع"],
      delete: ["Delete", "احذف"],
      addWord: ["Fix a word", "صحّح كلمة"],
      leftMac: ["What left your Mac:", "ما غادر جهازك:"],
      noResults: [
        "Nothing matches. Try fewer words.",
        "لا نتائج. جرّب كلمات أقل.",
      ],
      firstTitle: ["Say your first words", "جرّب الإملاء لأول مرة"],
      firstLine: [
        "Dictate in any app. Your recent dictations appear here.",
        "أملِ في أي تطبيق. تظهر إملاءاتك الأخيرة هنا.",
      ],
      tryHere: ["Hold", "اضغط مطولاً على"],
      trySuffix: ["to try", "للتجربة"],
      styles: ["Styles", "الأساليب"],
      tidy: ["Tidy up my words", "رتّب كلماتي"],
      perApp: ["For each app", "لكل تطبيق"],
      addApp: ["Add an app", "أضف تطبيقاً"],
      engine: ["Who tidies it up", "من يرتّب النص"],
      provider: ["Provider", "المزوّد"],
      apiKey: ["Your key", "مفتاحك"],
      cloudNote: [
        "Your text (never the audio) is sent to this provider. Each item in Home shows when that happened.",
        "يُرسل نصك (وليس الصوت أبداً) إلى هذا المزوّد. يظهر ذلك عند كل عنصر في الرئيسية.",
      ],
      dictionary: ["Dictionary", "القاموس"],
      import: ["Import", "استيراد"],
      addW: ["Add word", "أضف كلمة"],
      addS: ["Add snippet", "أضف مقتطفاً"],
      words2: ["Words", "كلمات"],
      snippets: ["Snippets", "مقتطفات"],
      edit: ["Edit", "عدّل"],
      fillers: ["Remove filler words", "احذف كلمات الحشو"],
      fillersDetail: ["um, uh, er, يعني, اممم", "um، uh، er، يعني، اممم"],
      editList: ["Edit list", "عدّل القائمة"],
      emptyWords: ["No words yet", "لا كلمات بعد"],
      emptyWordsLine: [
        "Add names and words Kalima should always spell right.",
        "أضف أسماء وكلمات يجب أن يكتبها Kalima صحيحة دائماً.",
      ],
      emptySnips: ["No snippets yet", "لا مقتطفات بعد"],
      emptySnipsLine: [
        "Say a short phrase, get a longer text.",
        "قل عبارة قصيرة واحصل على نص أطول.",
      ],
      models: ["Models", "النماذج"],
      compare: ["Compare", "قارن"],
      list: ["List", "قائمة"],
      howGraded: ["How grades work", "كيف تُحسب الدرجات"],
      inUse: ["In use", "قيد الاستخدام"],
      change: ["Change", "غيّر"],
      download: ["Download", "نزّل"],
      pause: ["Pause", "إيقاف مؤقت"],
      use: ["Use for all my languages", "استخدمه لكل لغاتي"],
      remove: ["Remove", "احذف"],
      onMac: ["On this Mac", "على هذا الجهاز"],
      yourLangs: ["Your languages", "لغاتك"],
      useFor: ["Use it for", "استخدمه لـ"],
      speedL: ["Speed", "السرعة"],
      sizeL: ["Download", "التنزيل"],
      langsL: ["Languages", "اللغات"],
      licL: ["Licence", "الترخيص"],
      bestFor: ["Best for", "الأفضل لـ"],
      notMeasured: [
        "Not measured on this Mac yet",
        "لم يُقس على هذا الجهاز بعد",
      ],
      measured: [
        "Measured on this MacBook Pro (M1 Pro), median of 5 runs",
        "مقيس على MacBook Pro هذا (M1 Pro)، وسيط 5 تشغيلات",
      ],
      gradeNote: [
        "A: fewer than 5 wrong words in 100. B: under 10. C: under 20. D: under 30. F: 30 or more. Scored on Google's FLEURS test recordings.",
        "A: أقل من 5 كلمات خاطئة من 100. B: أقل من 10. C: أقل من 20. D: أقل من 30. F: ‏30 أو أكثر. على تسجيلات اختبار FLEURS من Google.",
      ],
      colModel: ["Model", "النموذج"],
      colSpeed: ["Speed", "السرعة"],
      colSize: ["Size", "الحجم"],
      langsTitle: ["Languages you speak", "اللغات التي تتحدثها"],
      pickerSearch: ["Search 7,038 languages", "ابحث في 7,038 لغة"],
      onKeyboards: ["On your keyboards", "على لوحات مفاتيحك"],
      allLangs: ["All languages", "كل اللغات"],
      done: ["Done", "تم"],
      chosen: ["chosen", "مختارة"],
      settingsSearch: ["Search settings", "ابحث في الإعدادات"],
      pressKeys: ["Press the new keys", "اضغط المفاتيح الجديدة"],
      cancel: ["Cancel", "إلغاء"],
      addShortcut: ["Add shortcut", "أضف اختصاراً"],
      confirmLine: [
        "Delete 1,284 dictations and their recordings? This cannot be undone.",
        "حذف 1,284 إملاءً مع تسجيلاتها؟ لا يمكن التراجع عن هذا.",
      ],
      confirmBtn: ["Delete everything", "احذف كل شيء"],
      menuLang: ["Kalima's menus in", "قوائم Kalima بـ"],
      show: ["Show", "اعرض"],
      history: ["A busy week", "أسبوع مزدحم"],
      firstDayL: ["First day", "اليوم الأول"],
      whyLabel: ["Why this screen:", "Why this screen:"],
      any: ["Any", "أي"],
    };
    const t = {};
    Object.keys(T).forEach((k) => {
      t[k] = tr(T[k]);
    });

    // ---------- icons: 16 px grid, 1.25 stroke. b = body (filled when selected), i = detail inside the body, o = detail outside ----------
    const I = {
      home: {
        b: "M2.5 7.2 L8 2.6 L13.5 7.2 V13.4 H2.5 Z",
        i: "M6.4 13.4 V9.9 H9.6 V13.4",
      },
      styles: {
        b: "M3 13 L3.6 10.2 L10.4 3.4 A1.5 1.5 0 0 1 12.6 5.6 L5.8 12.4 Z",
        i: "M9.3 4.5 L11.5 6.7",
      },
      dict: {
        b: "M3 3.7 A1.2 1.2 0 0 1 4.2 2.5 H13 V11.4 H4.2 A1.2 1.2 0 0 0 3 12.6 Z",
        i: "M6 5.4 H10",
        o: "M3 12.6 A1.1 1.1 0 0 0 4.2 13.5 H13",
      },
      models: {
        b: "M2.5 4.6 A2.1 2.1 0 0 1 4.6 2.5 H11.4 A2.1 2.1 0 0 1 13.5 4.6 V11.4 A2.1 2.1 0 0 1 11.4 13.5 H4.6 A2.1 2.1 0 0 1 2.5 11.4 Z",
        i: "M5.6 7 V9 M8 5.6 V10.4 M10.4 7 V9",
      },
      settings: {
        b: "M8 3 A5 5 0 1 1 7.99 3 Z",
        i: "M8 6.3 A1.7 1.7 0 1 0 8.01 6.3 Z",
        o: "M8 1 V2.6 M8 13.4 V15 M1 8 H2.6 M13.4 8 H15 M3.1 3.1 L4.2 4.2 M11.8 11.8 L12.9 12.9 M3.1 12.9 L4.2 11.8 M11.8 4.2 L12.9 3.1",
      },
      keys: {
        b: "M3.4 4.3 H12.6 A1.6 1.6 0 0 1 14.2 5.9 V10.1 A1.6 1.6 0 0 1 12.6 11.7 H3.4 A1.6 1.6 0 0 1 1.8 10.1 V5.9 A1.6 1.6 0 0 1 3.4 4.3 Z",
        i: "M4.6 6.8 H4.7 M7 6.8 H7.1 M9.4 6.8 H9.5 M11.6 6.8 H11.7 M5.2 9.2 H10.8",
      },
      globe: {
        b: "M8 2.2 A5.8 5.8 0 1 1 7.99 2.2 Z",
        i: "M2.4 8 H13.6 M8 2.3 C5.8 4.6 5.8 11.4 8 13.7 M8 2.3 C10.2 4.6 10.2 11.4 8 13.7",
      },
      mic: {
        b: "M6 4 A2 2 0 0 1 10 4 V7.6 A2 2 0 0 1 6 7.6 Z",
        o: "M3.8 7.4 A4.2 4.2 0 0 0 12.2 7.4 M8 11.6 V13.8 M6 13.8 H10",
      },
      bar: {
        b: "M4.5 5.4 H11.5 A2.6 2.6 0 0 1 11.5 10.6 H4.5 A2.6 2.6 0 0 1 4.5 5.4 Z",
        i: "M6.4 7.1 V8.9 M8 6.7 V9.3 M9.6 7.1 V8.9",
      },
      sound: {
        b: "M2.5 6 H5 L8.5 3 V13 L5 10 H2.5 Z",
        o: "M10.8 5.7 A3.3 3.3 0 0 1 10.8 10.3 M12.6 3.9 A6 6 0 0 1 12.6 12.1",
      },
      paste: {
        b: "M4.2 3.4 H11.8 A1 1 0 0 1 12.8 4.4 V13 A1 1 0 0 1 11.8 14 H4.2 A1 1 0 0 1 3.2 13 V4.4 A1 1 0 0 1 4.2 3.4 Z",
        i: "M5.8 8 H10.2 M5.8 10.6 H8.8",
        o: "M6.2 2 H9.8 V4.6 H6.2 Z",
      },
      lock: {
        b: "M4.4 7.2 H11.6 A1 1 0 0 1 12.6 8.2 V12.6 A1 1 0 0 1 11.6 13.6 H4.4 A1 1 0 0 1 3.4 12.6 V8.2 A1 1 0 0 1 4.4 7.2 Z",
        i: "M8 9.6 V11.2",
        o: "M5.6 7.2 V5.3 A2.4 2.4 0 0 1 10.4 5.3 V7.2",
      },
      app: {
        b: "M3.4 3 H12.6 A1.4 1.4 0 0 1 14 4.4 V11.6 A1.4 1.4 0 0 1 12.6 13 H3.4 A1.4 1.4 0 0 1 2 11.6 V4.4 A1.4 1.4 0 0 1 3.4 3 Z",
        i: "M2 6 H14 M4.2 4.5 H4.3 M5.8 4.5 H5.9",
      },
      sliders: {
        b: "M5.5 3.4 A1.6 1.6 0 1 1 5.49 3.4 Z M10.5 9.4 A1.6 1.6 0 1 1 10.49 9.4 Z",
        o: "M2.5 5 H3.9 M7.1 5 H13.5 M2.5 11 H8.9 M12.1 11 H13.5",
      },
      info: {
        b: "M8 2.2 A5.8 5.8 0 1 1 7.99 2.2 Z",
        i: "M8 7.4 V11 M8 5 V5.1",
      },
    };
    const A = {
      globe2:
        "M8 2.5 A5.5 5.5 0 1 1 7.99 2.5 Z M2.5 8 H13.5 M8 2.5 C5.8 4.6 5.8 11.4 8 13.5 M8 2.5 C10.2 4.6 10.2 11.4 8 13.5",
      trash:
        "M3 4.5 H13 M6.5 4.5 V3 H9.5 V4.5 M4.5 4.5 L5.2 13 H10.8 L11.5 4.5 M7 7 V10.8 M9 7 V10.8",
      info: "M8 2.5 A5.5 5.5 0 1 1 7.99 2.5 Z M8 7.3 V11 M8 5 V5.1",
      ext: "M9 3 H13 V7 M13 3 L7.5 8.5 M11 9.5 V12.5 A0.5 0.5 0 0 1 10.5 13 H3.5 A0.5 0.5 0 0 1 3 12.5 V5.5 A0.5 0.5 0 0 1 3.5 5 H6.5",
      folder:
        "M2.5 4.5 A1 1 0 0 1 3.5 3.5 H6.5 L8 5 H12.5 A1 1 0 0 1 13.5 6 V11.5 A1 1 0 0 1 12.5 12.5 H3.5 A1 1 0 0 1 2.5 11.5 Z",
      code: "M6 4.5 L2.5 8 L6 11.5 M10 4.5 L13.5 8 L10 11.5",
      flag: "M3.5 14 V2.5 M3.5 3 H12 L10.5 5.75 L12 8.5 H3.5",
      clock: "M8 2.5 A5.5 5.5 0 1 1 7.99 2.5 Z M8 5 V8 L10 9.4",
      lines: "M3 4 H13 M3 8 H13 M3 12 H9",
      bolt: "M9 1.8 L3.8 9 H8 L7 14.2 L12.2 7 H8 Z",
      keys: "M2.5 4.5 H13.5 V11.5 H2.5 Z M5 7 H5.1 M8 7 H8.1 M11 7 H11.1 M5.5 9.5 H10.5",

      copy: "M5.5 5.5 V3.6 A1.1 1.1 0 0 1 6.6 2.5 H12.4 A1.1 1.1 0 0 1 13.5 3.6 V9.4 A1.1 1.1 0 0 1 12.4 10.5 H10.5 M3.6 5.5 H9.4 A1.1 1.1 0 0 1 10.5 6.6 V12.4 A1.1 1.1 0 0 1 9.4 13.5 H3.6 A1.1 1.1 0 0 1 2.5 12.4 V6.6 A1.1 1.1 0 0 1 3.6 5.5 Z",
      paste:
        "M5.6 3.2 H4.3 A1.1 1.1 0 0 0 3.2 4.3 V12.9 A1.1 1.1 0 0 0 4.3 14 H11.7 A1.1 1.1 0 0 0 12.8 12.9 V4.3 A1.1 1.1 0 0 0 11.7 3.2 H10.4 M6.2 2 H9.8 V4.3 H6.2 Z M8 6.6 V11 M6.2 9.3 L8 11.1 L9.8 9.3",
      undo: "M5.6 3.8 L2.6 6.8 L5.6 9.8 M2.6 6.8 H9.8 A3.4 3.4 0 0 1 9.8 13.6 H7.4",
      play: "M5.2 3.4 L12.4 8 L5.2 12.6 Z",
      retry: "M13 8 A5 5 0 1 1 11.4 4.3 M11.8 1.9 V4.7 H9",
      plus: "M8 3.2 V12.8 M3.2 8 H12.8",
      download: "M8 2.5 V10 M4.9 7 L8 10.1 L11.1 7 M3 13.5 H13",
      upload: "M8 10.4 V2.8 M4.9 5.9 L8 2.8 L11.1 5.9 M3 13.5 H13",
      file: "M4.2 2.5 H9.4 L12.5 5.6 V13.5 H4.2 Z M9.4 2.5 V5.6 H12.5",
      search: "M7 2.8 A4.2 4.2 0 1 1 6.99 2.8 Z M10.1 10.1 L13.4 13.4",
      down: "M4.6 6.4 L8 9.8 L11.4 6.4",
      back: "M10 3.4 L5.4 8 L10 12.6",
      close: "M4.2 4.2 L11.8 11.8 M11.8 4.2 L4.2 11.8",
      check: "M3.4 8.4 L6.5 11.4 L12.6 4.8",
      table:
        "M3.4 3 H12.6 A1 1 0 0 1 13.6 4 V12 A1 1 0 0 1 12.6 13 H3.4 A1 1 0 0 1 2.4 12 V4 A1 1 0 0 1 3.4 3 Z M2.4 6.4 H13.6 M6.6 6.4 V13",
      listI: "M2.6 4.2 H13.4 M2.6 8 H13.4 M2.6 11.8 H13.4",
      edit: "M3 13 L3.6 10.2 L10.4 3.4 A1.5 1.5 0 0 1 12.6 5.6 L5.8 12.4 Z",
      book: "M3 3.7 A1.2 1.2 0 0 1 4.2 2.5 H13 V11.4 H4.2 A1.2 1.2 0 0 0 3 12.6 A1.1 1.1 0 0 0 4.2 13.5 H13 M8 5 V9 M6 7 H10",
      wave: "M2.5 8 H3.5 M5.5 5.2 V10.8 M8 2.8 V13.2 M10.5 5.2 V10.8 M12.5 8 H13.5",
      pause: "M5.6 3.6 V12.4 M10.4 3.6 V12.4",
    };
    const icon = (k, on, inner) => {
      const x = I[k];
      return {
        b: x.b,
        i: x.i || "",
        o: x.o || "",
        fill: on ? "currentColor" : "none",
        iInk: on ? inner : "currentColor",
      };
    };

    const swOn = dark ? "#F3F3F5" : "#141416",
      swOff = dark ? "#3A3B42" : "#D5D7DD",
      knobOn = dark ? "#141416" : "#FFFFFF";
    const sw = (on) => ({
      track: on ? swOn : swOff,
      knob: on ? knobOn : "#FFFFFF",
      x: on ? 16 * flip + "px" : "0px",
    });
    const pickRing = (on) =>
      on
        ? "0 0 0 1.5px var(--ink), var(--raised)"
        : "0 0 0 1px var(--line), var(--raised)";
    const chip = (on) => ({
      bg: on ? "var(--ink)" : "var(--surface)",
      ink: on ? "var(--ground)" : "var(--ink)",
      ring: on ? "none" : "0 0 0 1px var(--line), 0 1px 2px rgba(0,0,0,0.04)",
    });

    // ---------- sidebar ----------
    const inSettings = S.section === "settings";
    const NAV = [
      ["home", T.home, "home"],
      ["styles", T.styles, "styles"],
      ["dict", T.dictionary, "dict"],
      ["models", T.models, "models"],
    ];
    const navStyle = (on) => ({
      bg: on ? "var(--select)" : "transparent",
      ink: on ? "var(--ink)" : "var(--ink2)",
      weight: on ? 600 : 500,
    });
    const liveDl = Object.keys(S.dl).filter((k) => !S.paused[k]);
    const nav = NAV.map(([id, name, ic]) => {
      const on = S.section === id;
      const badge =
        id === "models" && liveDl.length
          ? Math.min(...liveDl.map((k) => S.dl[k])) + "%"
          : "";
      return {
        name: tr(name),
        badge,
        hasBadge: !!badge,
        ic: icon(ic, on, "var(--side)"),
        current: on ? "page" : "false",
        go: () => {
          this.setState({ section: id, menu: null });
          if (id === "home" && S.section !== "home") this.weekRound();
        },
        ...navStyle(on),
      };
    });
    const setIc = icon("settings", false, "var(--side)");

    // ---------- home ----------
    const ICO = {
      "com.apple.Notes":
        "data:image/png;base64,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",
      "com.apple.Safari":
        "data:image/png;base64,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",
      "com.openai.codex":
        "data:image/png;base64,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",
      "com.apple.mail":
        "data:image/png;base64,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",
      "com.microsoft.VSCode":
        "data:image/png;base64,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",
      "com.apple.MobileSMS":
        "data:image/png;base64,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",
      "notion.id":
        "data:image/png;base64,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",
    };
    const APPS = {
      Mail: "com.apple.mail",
      Messages: "com.apple.MobileSMS",
      Notes: "com.apple.Notes",
      Notion: "notion.id",
      Safari: "com.apple.Safari",
      "VS Code": "com.microsoft.VSCode",
    };
    const LOCAL = [
      "Nothing. Speech and tidy-up both ran on this Mac.",
      "لا شيء. الكلام والترتيب جريا على هذا الجهاز.",
    ];
    const HEARD = [
      "Heard by Cohere Transcribe Arabic · tidied by Apple Intelligence",
      "سمعه Cohere Transcribe Arabic · رتّبه Apple Intelligence",
    ];
    const HIST = [
      {
        g: 0,
        id: "h1",
        app: "Mail",
        lang: "en",
        time: "9:41",
        style: ["Email", "بريد"],
        dur: ["8 s", "8 ث"],
        raw: "um hi sara so i looked at the the draft and i think we should move the launch to thursday instead of uh tuesday",
        text: "Hi Sara,\n\nI looked at the draft, and I think we should move the launch to Thursday instead of Tuesday.",
        left: LOCAL,
        engine: HEARD,
      },
      {
        g: 0,
        id: "h2",
        app: "Messages",
        lang: "ar",
        time: "9:12",
        style: ["Casual", "ودّي"],
        dur: ["3 s", "3 ث"],
        raw: "بكرة الاجتماع الساعة عشرة صح",
        text: "بكرة الاجتماع الساعة عشرة، صح؟",
        left: LOCAL,
        engine: HEARD,
      },
      {
        g: 0,
        id: "h3",
        app: "Notes",
        lang: "en",
        time: "8:50",
        style: ["Clean", "مرتّب"],
        dur: ["42 s", "42 ث"],
        failed: true,
        fail: [
          "The model stopped before it finished: the Mac ran low on memory. Your recording is kept.",
          "توقف النموذج قبل أن ينتهي: نفدت ذاكرة الجهاز تقريباً. تسجيلك محفوظ.",
        ],
        raw: "",
        text: [
          "Not written yet · 42 s recording kept",
          "لم يُكتب بعد · التسجيل (42 ث) محفوظ",
        ],
        left: LOCAL,
        engine: [
          "Cohere Transcribe Arabic · long recording, 3 parts",
          "Cohere Transcribe Arabic · تسجيل طويل، 3 أجزاء",
        ],
      },
      {
        g: 1,
        id: "h4",
        app: "Notion",
        lang: "mix",
        time: "18:04",
        style: ["Just my words", "كلماتي فقط"],
        dur: ["4 s", "4 ث"],
        raw: "send me the PR link و بعدين نتكلم",
        text: "Send me the PR link، وبعدين نتكلم.",
        left: [
          "The text (not the audio) went to Groq for tidy-up.",
          "النص (وليس الصوت) أُرسل إلى Groq للترتيب.",
        ],
        engine: [
          "Heard by Cohere Transcribe Arabic, pinned to Arabic · tidied by Groq",
          "سمعه Cohere Transcribe Arabic مثبتاً على العربية · رتّبه Groq",
        ],
      },
      {
        g: 1,
        id: "h5",
        app: "Notes",
        lang: "en",
        time: "16:20",
        style: ["As a list", "كقائمة"],
        dur: ["6 s", "6 ث"],
        raw: "list for tomorrow call the bank book the flight to cairo and renew the domain",
        text: "For tomorrow:\n- Call the bank\n- Book the flight to Cairo\n- Renew the domain",
        left: LOCAL,
        engine: HEARD,
      },
      {
        g: 1,
        id: "h6",
        app: "Mail",
        lang: "en",
        time: "11:02",
        style: ["Email", "بريد"],
        dur: ["4 s", "4 ث"],
        raw: "thanks for the quick reply wednesday at three works for me",
        text: "Thanks for the quick reply. Wednesday at 3 works for me.",
        left: LOCAL,
        engine: HEARD,
      },
    ];
    const firstHistory = S.firstDay && S.firstSample;
    const history = firstHistory
      ? [
          {
            g: 0,
            id: "first-sample",
            app: "Notes",
            lang: isAr ? "ar" : "en",
            time: new Intl.DateTimeFormat(isAr ? "ar" : "en", {
              hour: "numeric",
              minute: "2-digit",
            }).format(firstHistory.at),
            style: ["Clean", "منسق"],
            dur: [firstHistory.seconds + " s", firstHistory.seconds + " ث"],
            raw: tr([
              "remind me to send the design notes before lunch",
              "ذكرني بإرسال ملاحظات التصميم قبل الغداء",
            ]),
            text: [
              "Remind me to send the design notes before lunch.",
              "ذكّرني بإرسال ملاحظات التصميم قبل الغداء.",
            ],
            left: ["Nothing.", "لا شيء."],
            engine: [
              "Sample from first-day practice.",
              "عينة من تدريب اليوم الأول.",
            ],
          },
        ]
      : HIST;
    const q = S.query.trim().toLowerCase();
    const match = (h) =>
      (S.appFilter === "all" || h.app === S.appFilter) &&
      (S.langFilter === "all" || h.lang === S.langFilter) &&
      (!q || (tr(h.text) + " " + h.raw).toLowerCase().includes(q));
    const GROUPS = [
      ["Today", "اليوم"],
      ["Yesterday", "أمس"],
    ];
    const ACT = (k) => A[k];
    const groups = GROUPS.map((name, gi) => {
      const list = history.filter((h) => h.g === gi && match(h));
      return {
        name: tr(name),
        items: list.map((h, i) => {
          const open = S.open === h.id,
            failed = !!h.failed;
          return {
            open,
            details: S.rowDetails === h.id,
            failed,
            ok: !failed,
            line:
              i === 0 || open || (list[i - 1] && S.open === list[i - 1].id)
                ? "transparent"
                : "var(--line)",
            icon: ICO[APPS[h.app]],
            appName: h.app,
            text: tr(h.text),
            raw: h.raw,
            ink: failed ? "var(--ink2)" : "var(--ink)",
            wrap: open ? "pre-line" : "nowrap",
            meta: [
              {
                glyph: A.clock,
                value: h.time,
                label: tr(["Recorded at", "وقت التسجيل"]),
              },
              {
                glyph: A.wave,
                value: tr(h.dur),
                label: tr(["Recording length", "مدة التسجيل"]),
              },
            ].map((item) => ({
              ...item,
              tooltip: item.label + ": " + item.value,
            })),
            hasProcessing: h.engine === HEARD,
            processing: tr(["0.5 s", "0.5 ث"]),
            more: tr([
              S.rowDetails === h.id ? "Less" : "More",
              S.rowDetails === h.id ? "أقل" : "المزيد",
            ]),
            toggleDetails: () =>
              this.setState({
                rowDetails: S.rowDetails === h.id ? null : h.id,
              }),
            processingLabel: tr(["Processing time", "وقت المعالجة"]),
            styleLabel: tr(["Style", "الأسلوب"]),
            styleValue: tr(h.style),
            failReason: failed ? tr(h.fail) : "",
            left: tr(h.left),
            engine: tr(h.engine),
            lift: open ? "var(--lift)" : "none",
            bgRow: open ? "var(--liftBg)" : "transparent",
            mx: open ? "6px" : "0px",
            radius: open ? "12px" : "0px",
            toggle: () =>
              this.setState({
                open: open ? null : h.id,
                menu: null,
                rowDetails: null,
              }),
          };
        }),
      };
    }).filter((g) => g.items.length);
    const APPF = [["all", T.any], "Mail", "Messages", "Notes", "Notion"];
    const LANGF = [
      ["all", T.any],
      ["en", ["English", "الإنجليزية"]],
      ["ar", ["Arabic", "العربية"]],
      ["mix", ["Both in one", "الاثنتان معاً"]],
    ];
    const menuItems = (list, cur, key) =>
      list.map((x) => {
        const [id, name] = Array.isArray(x) ? x : [x, x];
        return {
          name: tr(name),
          on: cur === id,
          op: cur === id ? 1 : 0,
          icon: id !== "all" && ICO[APPS[id]] ? ICO[APPS[id]] : "",
          hasIcon: !!(id !== "all" && ICO[APPS[id]]),
          pick: () => this.setState({ [key]: id, menu: null }),
        };
      });
    const appMenu = menuItems(APPF, S.appFilter, "appFilter"),
      langMenu = menuItems(LANGF, S.langFilter, "langFilter");
    const chipLabel = (list, cur, label) => {
      const f = list.find((x) => (Array.isArray(x) ? x[0] : x) === cur);
      return cur === "all" ? tr(label) : tr(Array.isArray(f) ? f[1] : f);
    };
    const appChip = {
      label: chipLabel(APPF, S.appFilter, ["App", "التطبيق"]),
      ...chip(S.appFilter !== "all"),
      toggle: () => this.setState({ menu: S.menu === "app" ? null : "app" }),
      open: S.menu === "app",
    };
    const langChip = {
      label: chipLabel(LANGF, S.langFilter, ["Language", "اللغة"]),
      ...chip(S.langFilter !== "all"),
      toggle: () => this.setState({ menu: S.menu === "lang" ? null : "lang" }),
      open: S.menu === "lang",
    };
    const firstApps = [
      "Mail",
      "Messages",
      "Notes",
      "Notion",
      "Safari",
      "VS Code",
    ].map((a, i) => ({ icon: ICO[APPS[a]], name: a, delay: i * 40 + "ms" }));

    // ---------- styles ----------
    const CATS = [
      [
        ["Personal messages", "الرسائل الشخصية"],
        [
          [
            ["Formal", "رسمي"],
            "Hey, are you free for lunch tomorrow? Let's do 12 if that works for you.",
          ],
          [
            ["Casual", "ودّي"],
            "Hey are you free for lunch tomorrow? Let's do 12 if that works for you",
          ],
          [
            ["Very casual", "عفوي جداً"],
            "hey are you free for lunch tomorrow? let's do 12 if that works for you",
          ],
        ],
      ],
      [
        ["Work messages", "رسائل العمل"],
        [
          [
            ["Formal", "رسمي"],
            "Hi team, the build is ready for review. Could you take a look before 3?",
          ],
          [
            ["Casual", "ودّي"],
            "Hey team, build is ready for review. Can you look before 3?",
          ],
          [
            ["Just my words", "كلماتي فقط"],
            "hey team the build is ready for review can you look before 3",
          ],
        ],
      ],
      [
        ["Email", "البريد"],
        [
          [
            ["Formal", "رسمي"],
            "Hi Sara,\n\nI looked at the draft. Could we move the launch to Thursday?\n\nThanks,\nYousof",
          ],
          [
            ["Friendly", "لطيف"],
            "Hi Sara!\n\nLooked at the draft. Can we move the launch to Thursday?\n\nYousof",
          ],
          [["Short", "مختصر"], "Sara, can we move the launch to Thursday? Y"],
        ],
      ],
      [
        ["Everything else", "كل شيء آخر"],
        [
          [
            ["Clean", "مرتّب"],
            "For tomorrow: call the bank, book the flight to Cairo, renew the domain.",
          ],
          [
            ["As a list", "كقائمة"],
            "For tomorrow:\n- Call the bank\n- Book the flight to Cairo\n- Renew the domain",
          ],
          [
            ["Just my words", "كلماتي فقط"],
            "for tomorrow call the bank book the flight to cairo renew the domain",
          ],
        ],
      ],
    ];
    const styleIcons = [
      "M3 3.5h10v7H7l-3 2v-2H3zM5.5 7h5",
      "M2.5 5h11v7.5h-11zM5.5 5V3h5v2m-8 3h11m-6.5 0v1.5h2V8",
      "M2.5 4.2h11v7.6h-11zM3 4.8l5 3.6 5-3.6",
      "M3 4.2h10M3 8h10m-10 3.8h7",
    ];
    const cats = CATS.map(([name], i) => ({
      name: tr(name),
      glyph: styleIcons[i],
      on: S.cat === i,
      pick: () => this.setState({ cat: i }),
      ...chip(S.cat === i),
    }));
    const styleCards = CATS[S.cat][1].map(([name, sample], i) => {
      const on = S.styles[S.cat] === i;
      return {
        name: tr(name),
        sample,
        on,
        ring: pickRing(on),
        checkO: on ? 1 : 0,
        pick: () => {
          const st = S.styles.slice();
          st[S.cat] = i;
          this.setState({ styles: st });
        },
      };
    });
    const appStyles = [
      ["Mail", ["Formal", "رسمي"]],
      ["Messages", ["Casual", "ودّي"]],
      ["Notion", ["Just my words", "كلماتي فقط"]],
      ["Notes", ["As a list", "كقائمة"]],
    ].map(([app, style], i) => ({
      name: app,
      style: tr(style),
      icon: ICO[APPS[app]],
      line: i === 0 ? "transparent" : "var(--line)",
    }));
    const ENGINES = [
      [
        "apple",
        ["Apple Intelligence", "Apple Intelligence"],
        [
          "On this Mac. Free, no key, nothing leaves.",
          "على هذا الجهاز. مجاني، بلا مفتاح، ولا شيء يغادر.",
        ],
      ],
      [
        "local",
        ["A model on this Mac", "نموذج على هذا الجهاز"],
        [
          "Through Ollama or LM Studio, at 127.0.0.1.",
          "عبر Ollama أو LM Studio على 127.0.0.1.",
        ],
      ],
      [
        "cloud",
        ["A cloud provider", "مزوّد سحابي"],
        [
          "Your own key. Fastest, but your text is sent.",
          "مفتاحك الخاص. الأسرع، لكن نصك يُرسل.",
        ],
      ],
    ];
    const engines = ENGINES.map(([id, name, detail]) => ({
      name: tr(name),
      detail: tr(detail),
      on: S.engine === id,
      ring:
        S.engine === id ? "0 0 0 1.5px var(--ink)" : "0 0 0 1px var(--line)",
      dot: S.engine === id ? 1 : 0,
      pick: () => this.setState({ engine: id }),
    }));
    const tidySw = sw(S.tidy);

    // ---------- dictionary ----------
    const WORDS = [
      ["cal eema", "Kalima"],
      ["yousef", "Yousof"],
      ["sunway", "Sunway University"],
      ["tory", "Tauri"],
      ["كلمه", "كلمة"],
    ];
    const SNIPS = [
      ["sign off", "Thanks,\nYousof"],
      ["standup", "Yesterday:\nToday:\nBlocked on:"],
      ["my address", "12 Example Street, Kuala Lumpur"],
      ["بسملة", "بسم الله الرحمن الرحيم"],
    ];
    const isWords = S.dictTab === "words";
    const dictRows = S.firstDay
      ? []
      : (isWords ? WORDS : SNIPS).map(([a, b], i) => ({
          a,
          b,
          line: i === 0 ? "transparent" : "var(--line)",
        }));
    const fillSw = sw(S.fill);

    // ---------- models (catalog grades; speed measured on this Mac, kalima-bench pass 1) ----------
    const MODELS = [
      {
        id: "cohere-transcribe-arabic-07-2026",
        n: "Cohere Transcribe Arabic",
        fam: "cohere_asr",
        mb: 2411,
        nl: 2,
        en: 4.88,
        ar: 11.06,
        lic: "Apache-2.0",
        mk: "Cohere",
        s: 0.48,
      },
      {
        id: "cohere-transcribe-2.0-nano",
        n: "Cohere Transcribe 2.0 Nano",
        fam: "cohere_asr",
        mb: 528,
        nl: 14,
        en: 4.05,
        ar: 10.42,
        lic: "Apache-2.0",
        mk: "Cohere",
        s: null,
      },
      {
        id: "cohere-transcribe-2.0",
        n: "Cohere Transcribe 2.0",
        fam: "cohere_asr",
        mb: 2352,
        nl: 14,
        en: 3.27,
        ar: 9.19,
        lic: "Apache-2.0",
        mk: "Cohere",
        s: null,
      },
      {
        id: "Qwen3-ASR-1.7B",
        n: "Qwen3-ASR 1.7B",
        fam: "qwen3_asr",
        mb: 2185,
        nl: 30,
        en: 3.23,
        ar: 14.91,
        lic: "Apache-2.0",
        mk: "Alibaba Qwen",
        s: 0.8,
      },
      {
        id: "Qwen3-ASR-0.6B",
        n: "Qwen3-ASR 0.6B",
        fam: "qwen3_asr",
        mb: 850,
        nl: 30,
        en: 4.23,
        ar: 24.51,
        lic: "Apache-2.0",
        mk: "Alibaba Qwen",
        s: 0.47,
      },
      {
        id: "parakeet-unified-en-0.6b",
        n: "Parakeet Unified English 0.6B",
        fam: "parakeet",
        mb: 731,
        nl: 1,
        en: 3.99,
        ar: null,
        lic: "CC-BY-4.0",
        mk: "NVIDIA",
        s: 0.15,
      },
      {
        id: "parakeet-ultra",
        n: "Parakeet Ultra",
        fam: "parakeet",
        mb: 740,
        nl: 25,
        en: 4.26,
        ar: null,
        lic: "CC-BY-4.0",
        mk: "NVIDIA",
        s: 0.24,
      },
      {
        id: "whisper-large-v3",
        n: "Whisper Large v3",
        fam: "whisper",
        mb: 1669,
        nl: 100,
        en: 4.03,
        ar: 14.92,
        lic: "MIT",
        mk: "OpenAI",
        s: 1.19,
      },
      {
        id: "whisper-large-v3-turbo",
        n: "Whisper Large v3 Turbo",
        fam: "whisper",
        mb: 886,
        nl: 100,
        en: 4.38,
        ar: 15.48,
        lic: "MIT",
        mk: "OpenAI",
        s: null,
      },
      {
        id: "nemotron-3.5-asr-streaming-0.6b",
        n: "Nemotron Streaming 3.5",
        fam: "parakeet",
        mb: 751,
        nl: 32,
        en: 7.9,
        ar: 15.93,
        lic: "CC-BY-4.0",
        mk: "NVIDIA",
        s: 0.45,
      },
      {
        id: "granite-speech-5.0-470m-turboctc",
        n: "Granite Speech 5.0 470M TurboCTC",
        fam: "granite5_ctc",
        mb: 506,
        nl: 1,
        en: 4.61,
        ar: null,
        lic: "Apache-2.0",
        mk: "IBM",
        s: 0.09,
      },
      {
        id: "Fun-ASR-MLT-Nano-2512",
        n: "Fun-ASR Nano Multilingual",
        fam: "funasr_nano",
        mb: 891,
        nl: 31,
        en: 4.9,
        ar: 25.79,
        lic: "Apache-2.0",
        mk: "Alibaba FunAudioLLM",
        s: 0.47,
      },
      {
        id: "canary-1b-v2",
        n: "Canary 1B v2",
        fam: "canary",
        mb: 1144,
        nl: 25,
        en: 4.47,
        ar: null,
        lic: "CC-BY-4.0",
        mk: "NVIDIA",
        s: 0.34,
      },
    ];
    const FIX = {
      "nemotron-3.5-asr-streaming-0.6b": { lic: "OpenMDW-1.1" },
      "Fun-ASR-MLT-Nano-2512": { lic: "Model licence" },
      "parakeet-unified-en-0.6b": { n: "Parakeet Unified EN" },
    };
    const BEST = {
      "cohere-transcribe-arabic-07-2026": [
        "English and Arabic, even in one sentence",
        "الإنجليزية والعربية، حتى في جملة واحدة",
      ],
      "cohere-transcribe-2.0-nano": [
        "A small download that is better at Arabic dialects",
        "تنزيل صغير وأفضل في اللهجات العربية",
      ],
      "cohere-transcribe-2.0": ["The most accurate Arabic", "أدق عربية"],
      "Qwen3-ASR-1.7B": [
        "The most accurate English, and 30 languages",
        "أدق إنجليزية، و30 لغة",
      ],
      "Qwen3-ASR-0.6B": [
        "Chinese and Cantonese on a small Mac",
        "الصينية والكانتونية على جهاز صغير",
      ],
      "parakeet-unified-en-0.6b": [
        "English only, very fast, words appear as you talk",
        "الإنجليزية فقط، سريع جداً، تظهر الكلمات أثناء حديثك",
      ],
      "parakeet-ultra": ["European languages, fast", "اللغات الأوروبية، بسرعة"],
      "whisper-large-v3": [
        "100 languages, when nothing else covers yours",
        "100 لغة، عندما لا يغطي غيره لغتك",
      ],
      "whisper-large-v3-turbo": [
        "100 languages, faster than Large v3",
        "100 لغة، أسرع من Large v3",
      ],
      "nemotron-3.5-asr-streaming-0.6b": [
        "Words appear as you talk, in 32 languages",
        "تظهر الكلمات أثناء حديثك، بـ32 لغة",
      ],
      "granite-speech-5.0-470m-turboctc": [
        "The fastest English",
        "أسرع إنجليزية",
      ],
      "Fun-ASR-MLT-Nano-2512": [
        "Japanese, Korean and Southeast Asian languages",
        "اليابانية والكورية ولغات جنوب شرق آسيا",
      ],
      "canary-1b-v2": [
        "Dutch and other European languages",
        "الهولندية ولغات أوروبية أخرى",
      ],
    };
    const RATE = {
      A: [["Excellent", "ممتاز"], 4, "ex"],
      B: [["Very good", "جيد جداً"], 3, "vg"],
      C: [["Good", "جيد"], 2, "gd"],
      D: [["Fair", "مقبول"], 1, "fr"],
      F: [["Poor", "ضعيف"], 1, "pr"],
    };
    const rateOf = (e) => {
      const g = gradeOf(e),
        r = g ? RATE[g[0]] : null;
      return r
        ? { word: tr(r[0]), lv: r[1], tone: r[2] }
        : { word: tr(["Not covered", "غير مدعومة"]), lv: 0, tone: "nt" };
    };
    const gradeOf = (e) => {
      if (e == null) return null;
      const B = [
        [5, "A"],
        [10, "B"],
        [20, "C"],
        [30, "D"],
      ].find(([u]) => e < u);
      if (!B) return "F";
      const [u, L] = B;
      return L + (e < u / Math.cbrt(4) ? "+" : e < u / Math.cbrt(2) ? "" : "−");
    };
    const gStyle = (g) =>
      !g
        ? { gbg: "transparent", gink: "var(--ink3)" }
        : g[0] === "A"
          ? { gbg: "var(--ink)", gink: "var(--ground)" }
          : g[0] === "B"
            ? { gbg: "var(--sunk)", gink: "var(--ink)" }
            : { gbg: "transparent", gink: "var(--ink2)" };
    const LN = {
      eng: ["English", "الإنجليزية", "en", "EN", "parakeet-unified-en-0.6b"],
      arb: [
        "Arabic",
        "العربية",
        "ar",
        "AR",
        "cohere-transcribe-arabic-07-2026",
      ],
      deu: ["German", "Deutsch", "de", "DE", "parakeet-ultra"],
      spa: ["Spanish", "español", "es", "ES", "parakeet-ultra"],
      fra: ["French", "français", "fr", "FR", "parakeet-ultra"],
      por: ["Portuguese", "português", "pt", "PT", "parakeet-ultra"],
      nld: ["Dutch", "Nederlands", "nl", "NL", "canary-1b-v2"],
      rus: ["Russian", "русский", "ru", "RU", "gigaam-v3-e2e-rnnt"],
      ita: ["Italian", "italiano", "it", "IT", "parakeet-ultra"],
      jpn: ["Japanese", "日本語", "ja", "JA", "Fun-ASR-MLT-Nano-2512"],
      cmn: ["Mandarin (Chinese)", "中文", "zh", "ZH", "Qwen3-ASR-0.6B"],
      pol: ["Polish", "polski", "pl", "PL", "parakeet-ultra"],
      ces: ["Czech", "čeština", "cs", "CS", "canary-1b-v2"],
      dan: ["Danish", "dansk", "da", "DA", "canary-1b-v2"],
      ell: ["Greek", "Ελληνικά", "el", "EL", "cohere-transcribe-03-2026"],
      fin: ["Finnish", "suomi", "fi", "FI", "canary-1b-v2"],
      hun: ["Hungarian", "magyar", "hu", "HU", "parakeet-ultra"],
      kor: ["Korean", "한국어", "ko", "KO", "Fun-ASR-MLT-Nano-2512"],
      ron: ["Romanian", "română", "ro", "RO", "canary-1b-v2"],
      swe: ["Swedish", "svenska", "sv", "SV", "canary-1b-v2"],
      ukr: ["Ukrainian", "українська", "uk", "UK", "parakeet-ultra"],
      bul: ["Bulgarian", "български", "bg", "BG", "canary-1b-v2"],
      ekk: ["Estonian", "eesti", "et", "ET", "canary-1b-v2"],
      hin: ["Hindi", "हिन्दी", "hi", "HI", "nemotron-3.5-asr-streaming-0.6b"],
      hrv: ["Croatian", "hrvatski", "hr", "HR", "canary-1b-v2"],
      slk: ["Slovak", "slovenčina", "sk", "SK", "canary-1b-v2"],
      vie: [
        "Vietnamese",
        "Tiếng Việt",
        "vi",
        "VI",
        "cohere-transcribe-03-2026",
      ],
      lit: ["Lithuanian", "lietuvių", "lt", "LT", "canary-1b-v2"],
      lvs: ["Latvian", "latviešu", "lv", "LV", "canary-1b-v2"],
      mlt: ["Maltese", "Malti", "mt", "MT", "parakeet-ultra"],
      slv: ["Slovenian", "slovenščina", "sl", "SL", "canary-1b-v2"],
      fil: ["Filipino", "Filipino", "fil", "FIL", "whisper-large-v3-turbo"],
      ind: ["Indonesian", "Indonesia", "id", "ID", "Fun-ASR-MLT-Nano-2512"],
      zsm: ["Malay", "Bahasa Melayu", "ms", "MS", "Fun-ASR-MLT-Nano-2512"],
      tha: ["Thai", "ไทย", "th", "TH", "Fun-ASR-MLT-Nano-2512"],
      tur: ["Turkish", "Türkçe", "tr", "TR", "whisper-large-v3-turbo"],
      pes: ["Persian", "فارسی", "fa", "FA", "Qwen3-ASR-1.7B"],
      mkd: ["Macedonian", "македонски", "mk", "MK", "whisper-large-v3-turbo"],
      nob: [
        "Norwegian Bokmål",
        "norsk bokmål",
        "nb",
        "NB",
        "whisper-large-v3-turbo",
      ],
      afr: ["Afrikaans", "Afrikaans", "af", "AF", "whisper-large-v3"],
      amh: ["Amharic", "አማርኛ", "am", "AM", "whisper-medium"],
      asm: ["Assamese", "অসমীয়া", "as", "AS", "whisper-large-v3-turbo"],
      azj: ["Azerbaijani", "azərbaycan", "az", "AZ", "whisper-large-v3"],
      bak: ["Bashkir", "башҡорт", "ba", "BA", "whisper-large-v3-turbo"],
      bel: ["Belarusian", "беларуская", "be", "BE", "whisper-large-v3"],
      ben: ["Bangla", "বাংলা", "bn", "BN", "whisper-large-v3"],
      bod: ["Tibetan", "བོད་སྐད་", "bo", "BO", "whisper-large-v3-turbo"],
      bre: ["Breton", "brezhoneg", "br", "BR", "whisper-large-v3-turbo"],
      bos: ["Bosnian", "bosanski", "bs", "BS", "whisper-large-v3-turbo"],
      cat: ["Catalan", "català", "ca", "CA", "whisper-large-v3-turbo"],
      cym: ["Welsh", "Cymraeg", "cy", "CY", "whisper-large-v3"],
      eus: ["Basque", "euskara", "eu", "EU", "whisper-large-v3-turbo"],
      fao: ["Faroese", "føroyskt", "fo", "FO", "whisper-large-v3-turbo"],
      glg: ["Galician", "galego", "gl", "GL", "whisper-large-v3-turbo"],
      guj: ["Gujarati", "ગુજરાતી", "gu", "GU", "whisper-large-v3"],
      hau: ["Hausa", "Hausa", "ha", "HA", "whisper-large-v3"],
      haw: [
        "Hawaiian",
        "ʻŌlelo Hawaiʻi",
        "haw",
        "HAW",
        "whisper-large-v3-turbo",
      ],
      heb: ["Hebrew", "עברית", "he", "HE", "whisper-large-v3"],
      hat: [
        "Haitian Creole",
        "Kreyòl Ayisyen",
        "ht",
        "HT",
        "whisper-large-v3-turbo",
      ],
      hye: ["Armenian", "հայերեն", "hy", "HY", "whisper-large-v3"],
      isl: ["Icelandic", "íslenska", "is", "IS", "whisper-large-v3-turbo"],
      jav: ["Javanese", "Jawa", "jv", "JV", "whisper-large-v3-turbo"],
      kat: ["Georgian", "ქართული", "ka", "KA", "whisper-large-v3"],
      kaz: ["Kazakh", "қазақ тілі", "kk", "KK", "whisper-large-v3-turbo"],
      khm: ["Khmer", "ខ្មែរ", "km", "KM", "whisper-large-v3-turbo"],
      kan: ["Kannada", "ಕನ್ನಡ", "kn", "KN", "whisper-large-v3"],
      lat: ["Latin", "Latin", "la", "LA", "whisper-large-v3-turbo"],
      ltz: ["Luxembourgish", "Lëtzebuergesch", "lb", "LB", "whisper-large-v3"],
      lin: ["Lingala", "lingála", "ln", "LN", "whisper-large-v3"],
      lao: ["Lao", "ລາວ", "lo", "LO", "whisper-large-v3"],
      plt: ["Malagasy", "Malagasy", "mg", "MG", "whisper-large-v3-turbo"],
      mri: ["Māori", "Māori", "mi", "MI", "whisper-large-v3"],
      mal: ["Malayalam", "മലയാളം", "ml", "ML", "whisper-large-v3-turbo"],
      khk: ["Mongolian", "монгол", "mn", "MN", "whisper-large-v3"],
      mar: ["Marathi", "मराठी", "mr", "MR", "whisper-large-v3"],
      mya: ["Burmese", "မြန်မာ", "my", "MY", "whisper-medium"],
      npi: ["Nepali", "नेपाली", "ne", "NE", "whisper-large-v3"],
      nno: [
        "Norwegian Nynorsk",
        "norsk nynorsk",
        "nn",
        "NN",
        "whisper-large-v3-turbo",
      ],
      oci: ["Occitan", "occitan", "oc", "OC", "whisper-large-v3"],
      pan: ["Punjabi", "ਪੰਜਾਬੀ", "pa", "PA", "whisper-large-v3"],
      pbt: ["Pashto", "پښتو", "ps", "PS", "whisper-large-v3"],
      san: ["Sanskrit", "संस्कृत भाषा", "sa", "SA", "whisper-large-v3-turbo"],
      snd: ["Sindhi", "سنڌي", "sd", "SD", "whisper-small"],
      sin: ["Sinhala", "සිංහල", "si", "SI", "whisper-large-v3-turbo"],
      sna: ["Shona", "chiShona", "sn", "SN", "whisper-large-v3-turbo"],
      som: ["Somali", "Soomaali", "so", "SO", "whisper-large-v3"],
      als: ["Albanian", "shqip", "sq", "SQ", "whisper-large-v3-turbo"],
      srp: ["Serbian", "српски", "sr", "SR", "whisper-large-v3"],
      sun: ["Sundanese", "Basa Sunda", "su", "SU", "whisper-large-v3-turbo"],
      swh: ["Swahili", "Kiswahili", "sw", "SW", "whisper-large-v3-turbo"],
      tam: ["Tamil", "தமிழ்", "ta", "TA", "whisper-large-v3"],
      tel: ["Telugu", "తెలుగు", "te", "TE", "whisper-large-v3-turbo"],
      tgk: ["Tajik", "тоҷикӣ", "tg", "TG", "whisper-medium"],
      tuk: ["Turkmen", "türkmen dili", "tk", "TK", "whisper-large-v3-turbo"],
      tat: ["Tatar", "татар", "tt", "TT", "whisper-large-v3-turbo"],
      urd: ["Urdu", "اردو", "ur", "UR", "whisper-large-v3"],
      uzn: ["Uzbek", "o‘zbek", "uz", "UZ", "whisper-large-v3"],
      ydd: ["Yiddish", "ייִדיש", "yi", "YI", "whisper-large-v3-turbo"],
      yor: ["Yoruba", "Èdè Yorùbá", "yo", "YO", "whisper-large-v3"],
      yue: ["Cantonese", "廣東話", "yue", "YUE", "Qwen3-ASR-0.6B"],
      gle: ["Irish", "Gaeilge", "ga", "GA", "Fun-ASR-MLT-Nano-2512"],
    };
    const PUBLISHED = {
      "Fun-ASR-MLT-Nano-2512": {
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
      "Qwen3-ASR-0.6B": {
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
      "Qwen3-ASR-1.7B": {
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
      SenseVoiceSmall: { en: 7.14, ja: 7.63, ko: 8.27, yue: 37.44, zh: 10.12 },
      "canary-1b-v2": {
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
      "cohere-transcribe-03-2026": {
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
      "cohere-transcribe-arabic-07-2026": { ar: 11.06, en: 4.88 },
      "gigaam-v3-e2e-rnnt": { ru: 5.35 },
      "granite-speech-5.0-470m-turboctc": { en: 4.61 },
      "nemotron-3.5-asr-streaming-0.6b": {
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
      "parakeet-ultra": {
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
      "parakeet-unified-en-0.6b": { en: 3.99 },
      "whisper-large-v3": {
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
      "whisper-large-v3-turbo": {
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
      "whisper-medium": {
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
      "whisper-small": {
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
    };
    const myLangs = S.langs.filter((code) => LN[code]);
    const assignments = Object.fromEntries(
      myLangs.map((code) => [code, S.assign[code] || LN[code][4]]),
    );
    const fmtSize = (mb) =>
      mb >= 1000 ? (mb / 1000).toFixed(1) + " GB" : mb + " MB";
    const fmtSpeed = (s) =>
      s == null
        ? tr(T.notMeasured)
        : tr([
            `${s.toFixed(2)} s for 10 s of speech`,
            `${s.toFixed(2)} ث لكل 10 ث من الكلام`,
          ]);
    const bars = (s) => {
      const n =
        s == null
          ? 0
          : s <= 0.2
            ? 5
            : s <= 0.35
              ? 4
              : s <= 0.6
                ? 3
                : s <= 1
                  ? 2
                  : 1;
      return [4, 6, 8, 10, 12].map((h, i) => ({
        h: h + "px",
        o: i < n ? 1 : 0.18,
      }));
    };
    const meanErr = (m) => {
      const v = myLangs.map((c) => m[LN[c][2]]);
      return v.some((x) => x == null)
        ? 999
        : v.reduce((a, b) => a + b, 0) / v.length;
    };
    const ALL = MODELS.map((m0) => {
      const m = { ...PUBLISHED[m0.id], ...m0, ...(FIX[m0.id] || {}) };
      const onMac = S.have.includes(m.id),
        pct = S.dl[m.id];
      const usedFor = onMac
        ? myLangs.filter((c) => assignments[c] === m.id)
        : [];
      const chosenFor = onMac
        ? []
        : myLangs.filter((c) => assignments[c] === m.id);
      const state =
        pct != null ? "dl" : onMac ? (usedFor.length ? "use" : "mac") : "none";
      return {
        ...m,
        usedFor,
        chosenFor,
        pct,
        paused: !!S.paused[m.id],
        state,
        mean: meanErr(m),
      };
    });
    const byId = Object.fromEntries(ALL.map((m) => [m.id, m]));
    const covers = (m) => myLangs.every((c) => m[LN[c][2]] != null);
    const bilingualId = "cohere-transcribe-arabic-07-2026";
    const recId =
      myLangs.length > 1 && myLangs.includes("eng") && myLangs.includes("arb")
        ? bilingualId
        : myLangs.map((code) => LN[code][4]).find((id) => byId[id]) ||
          bilingualId;
    const FILT = [
      ["all", ["All", "الكل"]],
      ["mac", ["On Mac", "على الجهاز"]],
      ["fast", ["Fastest", "الأسرع"]],
      ["acc", ["Most accurate", "الأدق"]],
    ];
    let shown = ALL.filter((m) => m.id !== recId);
    if (S.mFilter === "mac")
      shown = shown.filter((m) => m.state === "use" || m.state === "mac");
    if (S.mFilter === "fast")
      shown = shown
        .filter((m) => m.s != null && m.s <= 0.5)
        .sort((a, b) => a.s - b.s);
    if (S.mFilter === "acc")
      shown = shown.filter(covers).sort((a, b) => a.mean - b.mean);
    if (S.mFilter === "all")
      shown = shown
        .slice()
        .sort((a, b) => covers(b) - covers(a) || a.mean - b.mean);
    const gradesFor = (m) =>
      myLangs
        .slice(0, 2)
        .map((c) => ({ lang: LN[c][3], ...rateOf(m[LN[c][2]]) }));
    const stateText = (m) =>
      m.state === "use"
        ? tr(T.inUse)
        : m.state === "dl"
          ? m.paused
            ? tr([`Paused · ${m.pct}%`, `متوقف · ${m.pct}%`])
            : tr([`Downloading ${m.pct}%`, `يُنزّل ${m.pct}%`])
          : m.state === "mac"
            ? tr(T.onMac)
            : m.chosenFor.length
              ? tr(["Needs download · ", "يحتاج تنزيلاً · "]) + fmtSize(m.mb)
              : fmtSize(m.mb);
    const row = (m) => ({
      name: m.name || m.n,
      grades: gradesFor(m),
      sub: stateText(m),
      on: S.model === m.id,
      bg: S.model === m.id ? "var(--select)" : "transparent",
      pick: () => this.setState({ model: m.id, grading: false }),
    });
    ALL.forEach((m) => {
      m.name = m.n;
    });
    const pickRow = row(byId[recId]);
    const mList = shown.map(row);
    const filterIcons = {
      all: "M3 4h10M3 8h10m-10 4h10",
      mac: "M3 3.5h10v7H3zM2 12.5h12",
      fast: "M8.8 2.2 4.5 8.6h3.1l-.5 5.2 4.4-6.4H8.4z",
      acc: "M14 8a6 6 0 1 1-12 0 6 6 0 0 1 12 0zM5.3 8l1.8 1.8 3.2-3.4",
    };
    const mFilters = FILT.map(([id, name]) => ({
      name: tr(name),
      glyph: filterIcons[id],
      on: S.mFilter === id,
      ...chip(S.mFilter === id),
      pick: () => this.setState({ mFilter: id }),
    }));
    const sel = byId[S.model] || byId[recId];
    const langsWord =
      myLangs.length > 2
        ? tr(["your languages", "لغاتك"])
        : myLangs
            .map((code) => tr(LN[code].slice(0, 2)))
            .join(tr([" and ", " و"])) || tr(["your languages", "لغاتك"]);
    const downloadModel = (id) =>
      this.setState((state) => {
        const paused = { ...state.paused };
        delete paused[id];
        return { dl: { ...state.dl, [id]: state.dl[id] ?? 0 }, paused };
      });
    const togglePause = (id) =>
      this.setState((state) => ({
        paused: { ...state.paused, [id]: !state.paused[id] },
      }));
    const det = {
      id: sel.id,
      name: sel.n,
      maker: sel.mk + " · " + sel.lic,
      best: tr(BEST[sel.id] || ["", ""]),
      inUse: sel.state === "use",
      isDl: sel.state === "dl",
      canDl: sel.state === "none",
      canUse:
        sel.state === "mac" ||
        (sel.state === "use" && sel.usedFor.length < myLangs.length),
      canRemove: sel.state === "mac",
      isChosen: sel.chosenFor.length > 0 && sel.state !== "use",
      chosenLine:
        tr(["Chosen for ", "مختار لـ"]) +
        sel.chosenFor
          .map((c) => tr(LN[c].slice(0, 2)))
          .join(tr([" and ", " و"])) +
        (sel.state === "dl"
          ? tr([
              " · ready when the download finishes",
              " · جاهز عند انتهاء التنزيل",
            ])
          : tr([" · download it to start", " · نزّله للبدء"])),
      pauseLabel: sel.paused ? tr(["Resume", "استئناف"]) : tr(T.pause),
      pauseIc: sel.paused ? A.download : A.pause,
      remove: () =>
        this.setState((state) => ({
          have: state.have.filter((x) => x !== sel.id),
        })),
      useLine:
        tr(["In use for ", "قيد الاستخدام لـ"]) +
        sel.usedFor.map((c) => tr(LN[c].slice(0, 2))).join(tr([" and ", " و"])),
      pct: (sel.pct || 0) + "%",
      pctText: tr([
        `Downloading · ${sel.pct}% of ${fmtSize(sel.mb)}`,
        `يُنزّل · ${sel.pct}% من ${fmtSize(sel.mb)}`,
      ]),
      dlLabel: tr(T.download) + " · " + fmtSize(sel.mb),
      grades: myLangs.map((c) => {
        const e = sel[LN[c][2]];
        return {
          lang: tr(LN[c].slice(0, 2)),
          ...rateOf(e),
          line:
            e == null
              ? tr(["Does not know this language", "لا يعرف هذه اللغة"])
              : tr([
                  `${e.toFixed(1)} wrong words in 100`,
                  `${e.toFixed(1)} كلمة خاطئة من 100`,
                ]),
        };
      }),
      speed: fmtSpeed(sel.s),
      speedBars: bars(sel.s),
      speedNote: sel.s == null ? "" : tr(T.measured),
      hasSpeedNote: sel.s != null,
      size: fmtSize(sel.mb),
      langCount: tr([`${sel.nl} languages`, `${sel.nl} لغة`]),
      lic: sel.lic,
      useFor: myLangs.map((c) => {
        const on = assignments[c] === sel.id;
        const ok = sel[LN[c][2]] != null;
        return {
          name: tr(LN[c].slice(0, 2)),
          on,
          ok,
          op: ok ? 1 : 0.4,
          ...chip(on),
          pick: () =>
            ok && this.setState({ assign: { ...S.assign, [c]: sel.id } }),
        };
      }),
      useAll: () => {
        const a = { ...S.assign };
        myLangs.forEach((c) => {
          if (sel[LN[c][2]] != null) a[c] = sel.id;
        });
        this.setState({ assign: a });
      },
      download: () => downloadModel(sel.id),
      pause: () => togglePause(sel.id),
    };
    const SORTS = {
      acc: (a, b) => a.mean - b.mean,
      speed: (a, b) => (a.s ?? 99) - (b.s ?? 99),
      size: (a, b) => a.mb - b.mb,
    };
    const cmp = ALL.filter(covers)
      .slice()
      .sort(SORTS[S.sortBy])
      .map((m, i) => ({
        name: m.n,
        grades: gradesFor(m),
        speed:
          m.s == null
            ? "—"
            : tr([`${m.s.toFixed(2)} s`, `${m.s.toFixed(2)} ث`]),
        bars: bars(m.s),
        size: fmtSize(m.mb),
        canDownload: m.state === "none",
        showStatus: m.state !== "none",
        downloadLabel: tr(T.download) + " " + m.n,
        state: stateText(m),
        line: i === 0 ? "transparent" : "var(--line)",
        open: () => this.setState({ model: m.id, compare: false }),
        download: () => downloadModel(m.id),
      }));
    const sortHead = (id, label) => ({
      label: tr(label) + (S.sortBy === id ? " ↓" : ""),
      ink: S.sortBy === id ? "var(--ink)" : "var(--ink3)",
      pick: () => this.setState({ sortBy: id }),
    });
    const heads = {
      acc: sortHead("acc", ["Accuracy", "الدقة"]),
      speed: sortHead("speed", T.colSpeed),
      size: sortHead("size", T.colSize),
    };

    // ---------- language picker (a sample of the 7,038-entry registry) ----------
    const LANGS = [
      {
        c: "eng",
        en: "English",
        nat: "English",
        t: 1,
        g: "A-",
        e: 3.99,
        met: "wer",
        m: "Parakeet Unified EN",
        fb: null,
      },
      {
        c: "arb",
        en: "Arabic",
        nat: "العربية",
        t: 1,
        g: "C+",
        e: 11.06,
        met: "wer",
        m: "Cohere Transcribe Arabic",
        fb: null,
      },
      {
        c: "arz",
        en: "Egyptian Arabic",
        nat: "",
        t: 2,
        g: null,
        e: 9.9,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "apc",
        en: "Levantine Arabic",
        nat: "",
        t: 2,
        g: null,
        e: 11.5,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "ary",
        en: "Moroccan Arabic",
        nat: "",
        t: 2,
        g: null,
        e: 4.2,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "fra",
        en: "French",
        nat: "français",
        t: 1,
        g: "A-",
        e: 4.66,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "deu",
        en: "German",
        nat: "Deutsch",
        t: 1,
        g: "A-",
        e: 4.58,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "spa",
        en: "Spanish",
        nat: "español",
        t: 1,
        g: "A+",
        e: 3.06,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "ita",
        en: "Italian",
        nat: "italiano",
        t: 1,
        g: "A+",
        e: 2.34,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "por",
        en: "Portuguese",
        nat: "português",
        t: 1,
        g: "A-",
        e: 4.16,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "nld",
        en: "Dutch",
        nat: "Nederlands",
        t: 1,
        g: "B+",
        e: 6.28,
        met: "wer",
        m: "Canary 1B v2",
        fb: null,
      },
      {
        c: "pol",
        en: "Polish",
        nat: "polski",
        t: 1,
        g: "B+",
        e: 6.16,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "rus",
        en: "Russian",
        nat: "русский",
        t: 1,
        g: "B+",
        e: 5.35,
        met: "wer",
        m: "GigaAM v3",
        fb: null,
      },
      {
        c: "ukr",
        en: "Ukrainian",
        nat: "українська",
        t: 1,
        g: "B+",
        e: 5.71,
        met: "wer",
        m: "Parakeet Ultra",
        fb: null,
      },
      {
        c: "tur",
        en: "Turkish",
        nat: "Türkçe",
        t: 1,
        g: "B",
        e: 6.97,
        met: "wer",
        m: "Whisper Large v3 Turbo",
        fb: null,
      },
      {
        c: "ell",
        en: "Greek",
        nat: "Ελληνικά",
        t: 1,
        g: "B-",
        e: 8.96,
        met: "wer",
        m: "Cohere Transcribe",
        fb: null,
      },
      {
        c: "heb",
        en: "Hebrew",
        nat: "עברית",
        t: 1,
        g: "D",
        e: 26.73,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "urd",
        en: "Urdu",
        nat: "اردو",
        t: 1,
        g: "D",
        e: 21.75,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "hin",
        en: "Hindi",
        nat: "हिन्दी",
        t: 1,
        g: "B-",
        e: 8.61,
        met: "wer",
        m: "Nemotron Streaming",
        fb: null,
      },
      {
        c: "ben",
        en: "Bangla",
        nat: "বাংলা",
        t: 1,
        g: "F",
        e: 55.03,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "tam",
        en: "Tamil",
        nat: "தமிழ்",
        t: 1,
        g: "D",
        e: 20.04,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "tel",
        en: "Telugu",
        nat: "తెలుగు",
        t: 1,
        g: "F",
        e: 63.03,
        met: "wer",
        m: "Whisper Large v3 Turbo",
        fb: null,
      },
      {
        c: "cmn",
        en: "Chinese",
        nat: "中文",
        t: 1,
        g: "B",
        e: 7.57,
        met: "cer",
        m: "Qwen3-ASR 0.6B",
        fb: null,
      },
      {
        c: "yue",
        en: "Cantonese",
        nat: "廣東話",
        t: 1,
        g: "B",
        e: 7.91,
        met: "cer",
        m: "Qwen3-ASR 0.6B",
        fb: null,
      },
      {
        c: "jpn",
        en: "Japanese",
        nat: "日本語",
        t: 1,
        g: "A+",
        e: 2.32,
        met: "cer",
        m: "Fun-ASR Nano",
        fb: null,
      },
      {
        c: "kor",
        en: "Korean",
        nat: "한국어",
        t: 1,
        g: "B+",
        e: 5.2,
        met: "cer",
        m: "Fun-ASR Nano",
        fb: null,
      },
      {
        c: "vie",
        en: "Vietnamese",
        nat: "Tiếng Việt",
        t: 1,
        g: "B",
        e: 7.39,
        met: "wer",
        m: "Cohere Transcribe",
        fb: null,
      },
      {
        c: "tha",
        en: "Thai",
        nat: "ไทย",
        t: 1,
        g: "B-",
        e: 7.99,
        met: "cer",
        m: "Fun-ASR Nano",
        fb: null,
      },
      {
        c: "ind",
        en: "Indonesian",
        nat: "Indonesia",
        t: 1,
        g: "B",
        e: 7.52,
        met: "wer",
        m: "Fun-ASR Nano",
        fb: null,
      },
      {
        c: "zsm",
        en: "Malay",
        nat: "Bahasa Melayu",
        t: 1,
        g: "B-",
        e: 9.92,
        met: "wer",
        m: "Fun-ASR Nano",
        fb: null,
      },
      {
        c: "fil",
        en: "Tagalog",
        nat: "",
        t: 1,
        g: "C+",
        e: 12.08,
        met: "wer",
        m: "Whisper Large v3 Turbo",
        fb: null,
      },
      {
        c: "swh",
        en: "Swahili",
        nat: "Kiswahili",
        t: 1,
        g: "F",
        e: 33.96,
        met: "wer",
        m: "Whisper Large v3 Turbo",
        fb: null,
      },
      {
        c: "amh",
        en: "Amharic",
        nat: "አማርኛ",
        t: 1,
        g: "F",
        e: 116.27,
        met: "wer",
        m: "Whisper Medium",
        fb: null,
      },
      {
        c: "yor",
        en: "Yoruba",
        nat: "Èdè Yorùbá",
        t: 1,
        g: "F",
        e: 97.26,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "hau",
        en: "Hausa",
        nat: "Hausa",
        t: 1,
        g: "F",
        e: 85.65,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "zul",
        en: "Zulu",
        nat: "isiZulu",
        t: 2,
        g: null,
        e: 17.9,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "som",
        en: "Somali",
        nat: "Soomaali",
        t: 1,
        g: "F",
        e: 91.1,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "kab",
        en: "Kabyle",
        nat: "Taqbaylit",
        t: 2,
        g: null,
        e: 6.2,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "ckb",
        en: "Central Kurdish",
        nat: "کوردیی ناوەندی",
        t: 2,
        g: null,
        e: 6.0,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "quz",
        en: "Quechua",
        nat: "",
        t: 2,
        g: null,
        e: 0.2,
        met: "cer",
        m: "Omnilingual",
        fb: null,
      },
      {
        c: "cym",
        en: "Welsh",
        nat: "Cymraeg",
        t: 1,
        g: "F",
        e: 30.67,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "gle",
        en: "Irish",
        nat: "Gaeilge",
        t: 1,
        g: "F",
        e: 100.08,
        met: "wer",
        m: "Fun-ASR Nano",
        fb: null,
      },
      {
        c: "mri",
        en: "Māori",
        nat: "Māori",
        t: 1,
        g: "F",
        e: 38.78,
        met: "wer",
        m: "Whisper Large v3",
        fb: null,
      },
      {
        c: "nav",
        en: "Navajo",
        nat: "Diné Bizaad",
        t: 4,
        g: null,
        e: null,
        met: null,
        m: null,
        fb: "Dogrib",
      },
    ];
    const NATIVE = {
      arz: "مصري",
      apc: "شامي",
      ary: "الدارجة",
      quz: "Runa Simi",
      fil: "Filipino",
    };
    const pq = S.pq.trim().toLowerCase();
    const lrow = (L) => {
      const on = S.langs.includes(L.c);
      const nat = L.nat || NATIVE[L.c] || L.en;
      let status =
        L.t === 1 && L.g
          ? L.m
          : L.t === 2
            ? tr([
                "Omnilingual · not graded on Mac yet",
                "Omnilingual · لم يُقيّم على Mac بعد",
              ])
            : L.fb
              ? tr([
                  `No model yet · closest: ${L.fb}`,
                  `لا نموذج بعد · الأقرب: ${L.fb}`,
                ])
              : tr(["No model yet", "لا نموذج بعد"]);
      const am = on ? byId[assignments[L.c]] : null;
      const g = am ? gradeOf(am[LN[L.c][2]]) : L.t === 1 ? L.g || null : null;
      if (am)
        status = !S.have.includes(am.id)
          ? am.n +
            " · " +
            (S.dl[am.id] != null
              ? S.paused[am.id]
                ? tr([`paused ${S.dl[am.id]}%`, `متوقف ${S.dl[am.id]}%`])
                : tr([`downloading ${S.dl[am.id]}%`, `يُنزّل ${S.dl[am.id]}%`])
              : tr(["needs download", "يحتاج تنزيلاً"]))
          : am.n;
      const rt =
        g && RATE[g[0]]
          ? { word: tr(RATE[g[0]][0]), lv: RATE[g[0]][1], tone: RATE[g[0]][2] }
          : { word: "", lv: 0, tone: "nt" };
      return {
        c: L.c,
        nat,
        en: nat === L.en ? "" : L.en,
        hasEn: nat !== L.en,
        status,
        ...rt,
        hasGrade: !!g,
        on,
        box: on ? "var(--ink)" : "transparent",
        boxRing: on ? "none" : "inset 0 0 0 1.5px var(--ink3)",
        checkO: on ? 1 : 0,
        pick: () =>
          this.setState({
            langs: on ? S.langs.filter((x) => x !== L.c) : [...S.langs, L.c],
          }),
      };
    };
    const hit = (L) =>
      !pq ||
      [L.en, L.nat, NATIVE[L.c], L.c].some(
        (x) => x && x.toLowerCase().includes(pq),
      );
    const kb = LANGS.filter((L) => ["eng", "arb"].includes(L.c) && hit(L)).map(
      lrow,
    );
    const rest = LANGS.filter(
      (L) => !["eng", "arb"].includes(L.c) && hit(L),
    ).map(lrow);
    const chosenCount = S.langs.length;

    // ---------- settings ----------
    const languageNames = myLangs.map((code) => LN[code].slice(0, 2));
    const autoDetection = (S.seg.detection ?? 0) === 0;
    const G = [
      [
        "keys",
        ["Shortcuts", "الاختصارات"],
        [
          {
            k: "keys",
            id: "hold",
            keys: ["fn"],
            n: ["Hold to talk", "اضغط مطولاً للتحدث"],
            d: [
              "Talk while you hold it. Let go and the text is pasted.",
              "تحدّث وأنت تضغط. اترك المفتاح فيُلصق النص.",
            ],
          },
          {
            k: "keys",
            id: "free",
            keys: ["fn", "Space"],
            n: ["Hands-free", "بدون يدين"],
            d: [
              "Press once to start and again to stop.",
              "اضغط مرة للبدء ومرة للإيقاف.",
            ],
          },
          {
            k: "keys",
            id: "last",
            keys: ["⌃", "⌘", "V"],
            n: ["Paste the last dictation", "الصق آخر إملاء"],
            d: [
              "For when the text landed in the wrong place.",
              "عندما يذهب النص إلى المكان الخطأ.",
            ],
          },
          {
            k: "keys",
            id: "swap",
            keys: ["⌃", "⌥", "Z"],
            n: ["Swap to what I said", "بدّل إلى ما قلته"],
            d: [
              "Replaces the tidied text with your exact words.",
              "يستبدل النص المرتّب بكلماتك كما قلتها.",
            ],
          },
          {
            k: "keys",
            id: "lang",
            keys: ["⌃", "⌥", "L"],
            n: ["Switch language", "بدّل اللغة"],
            d: [
              "Cycle through your dictation languages.",
              "التنقّل بين لغات الإملاء.",
            ],
          },
          {
            k: "keys",
            id: "tr",
            keys: [],
            n: ["Translate to English", "ترجم إلى الإنجليزية"],
          },
          {
            k: "keys",
            id: "esc",
            keys: ["esc"],
            n: ["Cancel", "إلغاء"],
            d: [
              "Throws away the recording in progress.",
              "يتجاهل التسجيل الجاري.",
            ],
          },
          {
            k: "slider",
            pct: 40,
            v: ["250 ms", "250 م.ث"],
            n: ["Hold threshold", "مدة الضغط"],
            d: [
              "A tap shorter than this starts hands-free instead.",
              "النقرة الأقصر من هذا تبدأ وضع بدون يدين.",
            ],
          },
        ],
      ],
      [
        "globe",
        ["Languages", "اللغات"],
        [
          {
            k: "langs",
            n: ["Languages you speak", "اللغات التي تتحدثها"],
            d: [
              "Kalima picks a model for each one.",
              "يختار Kalima نموذجاً لكل لغة.",
            ],
          },
          // How you speak each language: dialect, accent and script, the same choice as onboarding.
          ...myLangs.map((c) => ({
            k: "sel",
            v: { arb: ["Egyptian · Egypt", "المصرية · مصر"] }[c] || [
              "Any accent",
              "أي لهجة",
            ],
            n: [`How you speak ${LN[c][0]}`, `طريقة كلامك بـ${LN[c][1]}`],
            d:
              c === "arb"
                ? [
                    "Dialect, accent and how it is written.",
                    "اللهجة والنبرة وطريقة الكتابة.",
                  ]
                : undefined,
          })),
          {
            k: "sw",
            id: "learnFix",
            on: true,
            n: ["Learn from my fixes", "تعلّم من تصحيحاتي"],
            d: [
              "Words you correct go to Dictionary and are heard right next time.",
              "الكلمات التي تصحّحها تُضاف إلى القاموس وتُسمع صحيحة في المرة التالية.",
            ],
          },
          {
            k: "seg",
            id: "detection",
            opts: [
              ["Automatic", "تلقائي"],
              ["Manual", "يدوي"],
            ],
            n: ["Language detection", "اكتشاف اللغة"],
            d: autoDetection
              ? [
                  "Detect one language per recording and use its assigned model.",
                  "اكتشف لغة واحدة لكل تسجيل واستخدم نموذجها.",
                ]
              : [
                  "Choose the language before recording.",
                  "اختر اللغة قبل التسجيل.",
                ],
          },
          ...(!autoDetection && languageNames.length
            ? [
                {
                  k: "seg",
                  id: "dictationLang",
                  opts: languageNames,
                  n: ["Dictation language", "لغة الإملاء"],
                },
              ]
            : []),
          {
            k: "sw",
            id: "translate",
            on: false,
            n: ["Translate to English", "ترجم إلى الإنجليزية"],
            d: [
              "Speak any language, get English text.",
              "تحدّث بأي لغة واحصل على نص إنجليزي.",
            ],
          },
        ],
      ],
      [
        "mic",
        ["Microphone", "الميكروفون"],
        [
          {
            k: "sel",
            v: ["MacBook Pro Microphone", "ميكروفون MacBook Pro"],
            n: ["Microphone", "الميكروفون"],
            d: [
              "Kalima comes back to this one when AirPods disconnect.",
              "يعود Kalima إليه عند فصل AirPods.",
            ],
          },
          {
            k: "sel",
            v: ["AirPods", "AirPods"],
            n: ["When the lid is closed", "عند إغلاق الغطاء"],
          },
          {
            k: "sw",
            id: "ready",
            on: false,
            n: ["Keep the microphone ready", "أبقِ الميكروفون جاهزاً"],
            d: [
              "Starts faster, but the orange mic light stays on.",
              "يبدأ أسرع، لكن ضوء الميكروفون البرتقالي يبقى مضاءً.",
            ],
          },
          {
            k: "sw",
            id: "airpods",
            on: true,
            n: ["AirPods mode", "وضع AirPods"],
            d: [
              "Avoids the low-quality call mode while you talk.",
              "يتجنب وضع المكالمات منخفض الجودة أثناء حديثك.",
            ],
          },
          {
            k: "sw",
            id: "mute",
            on: true,
            n: [
              "Pause other sound while I talk",
              "أوقف الأصوات الأخرى أثناء حديثي",
            ],
            d: [
              "Music and videos pause, then carry on.",
              "تتوقف الموسيقى والفيديو ثم تكمل.",
            ],
          },
          {
            k: "slider",
            pct: 20,
            v: ["0.2 s", "0.2 ث"],
            n: ["Keep a little more at the end", "احتفظ بالقليل في النهاية"],
            d: [
              "Stops your last word being cut off.",
              "يمنع قطع كلمتك الأخيرة.",
            ],
          },
        ],
      ],
      [
        "bar",
        ["Bar", "الشريط"],
        [
          {
            k: "sw",
            id: "bar",
            on: true,
            n: ["Show the bar", "أظهر الشريط"],
            d: ["The small pill that listens.", "الشريط الصغير الذي يستمع."],
          },
          {
            k: "pics",
            id: "pos",
            kind: "bar",
            opts: [
              ["Bottom", "أسفل"],
              ["Top", "أعلى"],
              ["Near the text", "قرب النص"],
            ],
            n: ["Where it sits", "مكانه"],
          },
          {
            k: "sw",
            id: "live",
            on: false,
            n: ["Show words as I talk", "أظهر الكلمات أثناء حديثي"],
            d: [
              "Only with models that can stream, like Parakeet Unified.",
              "فقط مع النماذج التي تبث مباشرة مثل Parakeet Unified.",
            ],
          },
          {
            k: "sw",
            id: "chips",
            on: true,
            n: ["Show the app and style", "أظهر التطبيق والأسلوب"],
            d: [
              "Two small chips beside the bar.",
              "شارتان صغيرتان بجانب الشريط.",
            ],
          },
          {
            k: "sw",
            id: "handle",
            on: false,
            n: ["Keep the bar on screen", "أبقِ الشريط على الشاشة"],
            d: [
              "Off: it hides 2 seconds after you finish talking.",
              "عند الإيقاف: يختفي بعد ثانيتين من انتهائك من الكلام.",
            ],
          },
        ],
      ],
      [
        "sound",
        ["Sound", "الصوت"],
        [
          {
            k: "sw",
            id: "sounds",
            on: true,
            n: ["Start and stop sounds", "أصوات البدء والإيقاف"],
            d: [
              "So you know it heard you without looking.",
              "لتعرف أنه سمعك دون أن تنظر.",
            ],
          },
          {
            k: "seg",
            id: "sound",
            opts: [
              ["Soft", "ناعم"],
              ["Click", "نقرة"],
              ["Pop", "فرقعة"],
            ],
            n: ["Sound", "الصوت"],
          },
          {
            k: "slider",
            pct: 60,
            v: ["60%", "60%"],
            n: ["Volume", "مستوى الصوت"],
          },
          {
            k: "sel",
            v: ["Same as the Mac", "مثل الجهاز"],
            n: ["Play through", "شغّل عبر"],
          },
        ],
      ],
      [
        "paste",
        ["Pasting", "اللصق"],
        [
          {
            k: "seg",
            id: "paste",
            opts: [
              ["Paste", "الصق"],
              ["Type it", "اكتبه"],
              ["Copy only", "انسخ فقط"],
            ],
            n: ["How the text goes in", "كيف يدخل النص"],
            d: [
              "Type it works in apps that block pasting.",
              '"اكتبه" يعمل في التطبيقات التي تمنع اللصق.',
            ],
          },
          {
            k: "sw",
            id: "restore",
            on: true,
            n: ["Put my clipboard back", "أعِد الحافظة كما كانت"],
            d: [
              "What you copied before stays copied.",
              "ما نسخته من قبل يبقى منسوخاً.",
            ],
          },
          {
            k: "sw",
            id: "enter",
            on: true,
            n: ["Press Return after pasting", "اضغط Return بعد اللصق"],
            d: [
              "Sends the message in chat apps.",
              "يرسل الرسالة في تطبيقات الدردشة.",
            ],
          },
          {
            k: "sw",
            id: "space",
            on: true,
            n: ["Add a space after", "أضف مسافة بعده"],
            d: [
              "So the next sentence does not stick to this one.",
              "حتى لا تلتصق الجملة التالية بهذه.",
            ],
          },
          {
            k: "sw",
            id: "wait",
            on: true,
            n: ["Paste where I started", "الصق حيث بدأت"],
            d: [
              "If you switch apps while Kalima works, the text still goes to the first one.",
              "إذا بدّلت التطبيق أثناء عمل Kalima، يذهب النص إلى التطبيق الأول.",
            ],
          },
        ],
      ],
      [
        "lock",
        ["Privacy", "الخصوصية"],
        [
          {
            k: "val",
            v: ["Nothing", "لا شيء"],
            n: ["What leaves this Mac", "ما يغادر هذا الجهاز"],
            d: [
              "Speech and tidy-up both run here. This changes only if you pick a cloud provider in Styles.",
              "الكلام والترتيب يعملان هنا. يتغير هذا فقط إذا اخترت مزوداً سحابياً في الأساليب.",
            ],
          },
          {
            k: "sel",
            v: ["Last 500", "آخر 500"],
            n: ["Keep history", "احتفظ بالسجل"],
          },
          {
            k: "sel",
            v: ["14 days", "14 يوماً"],
            n: ["Keep recordings", "احتفظ بالتسجيلات"],
            d: [
              "So a dictation that failed can be tried again.",
              "لتتمكن من إعادة محاولة إملاء فشل.",
            ],
          },
          {
            k: "sw",
            id: "stats",
            on: true,
            n: ["Count words for Home", "احسب الكلمات للرئيسية"],
            d: [
              "Only totals, kept on this Mac.",
              "المجاميع فقط، تبقى على هذا الجهاز.",
            ],
          },
          {
            k: "del",
            n: ["Delete everything", "احذف كل شيء"],
            v: ["Delete all history", "احذف كل السجل"],
            d: [
              "History, recordings and word counts.",
              "السجل والتسجيلات وعدد الكلمات.",
            ],
          },
        ],
      ],
      [
        "app",
        ["App", "التطبيق"],
        [
          {
            k: "seg",
            id: "uilang",
            opts: [
              ["Main language", "اللغة الرئيسية"],
              ["English", "English"],
              ["العربية", "العربية"],
            ],
            n: ["Kalima's language", "لغة Kalima"],
            d: [
              "Menus follow the first language you speak. Kalima is in English and Arabic for now; other languages show English.",
              "تتبع القوائم أول لغة تتحدثها. Kalima متاح بالإنجليزية والعربية حالياً؛ اللغات الأخرى تظهر بالإنجليزية.",
            ],
          },
          {
            k: "pics",
            id: "appearance",
            kind: "theme",
            opts: [
              ["System", "النظام"],
              ["Light", "فاتح"],
              ["Dark", "داكن"],
            ],
            n: ["Appearance", "المظهر"],
          },
          {
            k: "seg",
            id: "textsize",
            opts: [
              ["Default", "افتراضي"],
              ["Large", "كبير"],
              ["Larger", "أكبر"],
            ],
            n: ["Text size", "حجم النص"],
          },
          {
            k: "sw",
            id: "login",
            on: true,
            n: ["Start at login", "ابدأ عند تسجيل الدخول"],
          },
          {
            k: "sw",
            id: "window",
            on: false,
            n: ["Open this window at start", "افتح هذه النافذة عند البدء"],
          },
          {
            k: "sw",
            id: "menubar",
            on: true,
            n: ["Show in the menu bar", "أظهر في شريط القوائم"],
            d: [
              "When off, reopen Kalima from the Dock, Applications, or Spotlight.",
              "عند الإيقاف، افتح Kalima من Dock أو التطبيقات أو Spotlight.",
            ],
          },
          {
            k: "sw",
            id: "updates",
            on: true,
            n: ["Check for updates", "ابحث عن تحديثات"],
            d: [
              "Once a day. Asks before installing.",
              "مرة يومياً. يسأل قبل التثبيت.",
            ],
          },
        ],
      ],
      [
        "sliders",
        ["Advanced", "متقدم"],
        [
          {
            k: "sel",
            v: ["Automatic (Metal)", "تلقائي (Metal)"],
            n: ["Acceleration", "التسريع"],
          },
          {
            k: "sw",
            id: "vad",
            on: true,
            n: ["Skip silence", "تخطَّ الصمت"],
            d: [
              "Faster, and stops made-up words in pauses.",
              "أسرع، ويمنع الكلمات المختلقة في فترات الصمت.",
            ],
          },
          {
            k: "sw",
            id: "chunks",
            on: true,
            n: ["Long recordings in parts", "التسجيلات الطويلة على أجزاء"],
            d: [
              "Past 30 seconds, Kalima starts working while you talk.",
              "بعد 30 ثانية يبدأ Kalima العمل أثناء حديثك.",
            ],
          },
          {
            k: "sel",
            v: ["After 15 minutes", "بعد 15 دقيقة"],
            n: ["Free model memory", "حرّر ذاكرة النموذج"],
            d: [
              "Your Mac gets memory back; the next dictation takes a second longer.",
              "يستعيد جهازك الذاكرة؛ ويستغرق الإملاء التالي ثانية أطول.",
            ],
          },
          {
            k: "sw",
            id: "exp",
            on: false,
            n: ["Experimental features", "ميزات تجريبية"],
          },
          {
            k: "link",
            ic: "folder",
            v: ["Open", "افتح"],
            n: ["Data folder", "مجلد البيانات"],
            d: [
              "~/Library/Application Support/Kalima",
              "~/Library/Application Support/Kalima",
            ],
          },
          {
            k: "link",
            ic: "file",
            v: ["Open logs", "افتح السجلات"],
            n: ["Logs", "السجلات"],
            d: [
              "For bug reports. Nothing is sent.",
              "لتقارير الأخطاء. لا يُرسل شيء.",
            ],
          },
        ],
      ],
      [
        "info",
        ["About", "حول"],
        [
          {
            k: "val",
            v: ["Kalima 0.1.0", "Kalima 0.1.0"],
            n: ["Version", "الإصدار"],
          },
          {
            k: "btn",
            ic: "retry",
            v: ["Check now", "تحقّق الآن"],
            n: ["Updates", "التحديثات"],
            d: ["You have the latest version.", "لديك أحدث إصدار."],
          },
          {
            k: "val",
            v: ["MIT", "MIT"],
            n: ["Licence", "الترخيص"],
            d: ["Free and open source.", "مجاني ومفتوح المصدر."],
          },
          {
            k: "link",
            ic: "ext",
            v: ["Handy by CJ Pais", "Handy من CJ Pais"],
            n: ["Built on", "مبني على"],
            d: [
              "Kalima is a fork of Handy. It is not made or endorsed by the Handy project.",
              "Kalima نسخة مشتقة من Handy، ولا يصنعه مشروع Handy ولا يتبناه.",
            ],
          },
          {
            k: "link",
            ic: "code",
            v: ["View source", "اعرض الشيفرة"],
            n: ["Source code", "الشيفرة المصدرية"],
          },
          {
            k: "link",
            ic: "flag",
            v: ["Report a problem", "أبلغ عن مشكلة"],
            n: ["Help", "مساعدة"],
            d: [
              "Opens a form with your macOS and Kalima versions filled in.",
              "يفتح نموذجاً مع إصدار macOS وKalima معبّأين.",
            ],
          },
        ],
      ],
    ];
    const gi = Math.min(S.group, G.length - 1);
    const sq = S.sq.trim().toLowerCase();
    const groupsNav = G.map(([ic, name], i) => {
      const on = !sq && gi === i;
      return {
        name: tr(name),
        ic: icon(ic, on, "var(--side)"),
        current: on ? "page" : "false",
        go: () =>
          this.setState({ group: i, sq: "", rec: null, confirmDel: false }),
        ...navStyle(on),
      };
    });
    const segValue = (r) => {
      if (r.id === "dictationLang")
        return Math.max(0, myLangs.indexOf(S.seg.dictationLang));
      if (r.id === "uilang") return S.ui === "auto" ? 0 : S.ui === "ar" ? 2 : 1;
      if (r.id === "appearance")
        return S.theme == null ? 0 : S.theme === "light" ? 1 : 2;
      if (r.id === "textsize") return S.textSize;
      return S.seg[r.id] ?? 0;
    };
    const setSeg = (r, i) => () => {
      if (r.id === "dictationLang")
        return this.setState({ seg: { ...S.seg, dictationLang: myLangs[i] } });
      if (r.id === "uilang")
        return this.setState({ ui: ["auto", "en", "ar"][i] });
      if (r.id === "appearance")
        return this.setState({ theme: [null, "light", "dark"][i] });
      if (r.id === "textsize") return this.setState({ textSize: i });
      this.setState({ seg: { ...S.seg, [r.id]: i } });
    };
    const PIC = {
      theme: [
        {
          bg: "linear-gradient(90deg,#F5F6F8 50%,#0B0C10 50%)",
          side: "transparent",
          pill: false,
          py: "0px",
        },
        { bg: "#F5F6F8", side: "#E3E5EA", pill: false, py: "0px" },
        { bg: "#0B0C10", side: "#17181D", pill: false, py: "0px" },
      ],
      bar: [
        { bg: "var(--sunk)", side: "transparent", pill: true, py: "33px" },
        { bg: "var(--sunk)", side: "transparent", pill: true, py: "5px" },
        { bg: "var(--sunk)", side: "transparent", pill: true, py: "19px" },
      ],
    };
    const KEYMAP = {
      Meta: "⌘",
      Control: "⌃",
      Alt: "⌥",
      Shift: "⇧",
      Escape: "esc",
      " ": "Space",
    };
    const mkRow = (r, i) => {
      const on = r.k === "sw" ? (S.sw[r.id] ?? r.on) : false;
      const sv = r.k === "seg" || r.k === "pics" ? segValue(r) : 0;
      const keys = S.keys[r.id] ?? r.keys ?? [];
      const recording = r.k === "keys" && S.rec === r.id;
      return {
        name: tr(r.n),
        detail: r.d ? tr(r.d) : "",
        hasDetail: !!r.d,
        line: i === 0 ? "transparent" : "var(--line)",
        isSwitch: r.k === "sw",
        isSeg: r.k === "seg",
        isSelect: r.k === "sel",
        isKeys: r.k === "keys" && !recording && keys.length > 0,
        isNoKeys: r.k === "keys" && !recording && keys.length === 0,
        isRec: recording,
        icon: A[r.ic || "ext"],
        isSlider: r.k === "slider",
        isValue: r.k === "val",
        isLink: r.k === "link",
        isButton: r.k === "btn",
        isPics: r.k === "pics",
        isLangs: r.k === "langs",
        isDel: r.k === "del" && !S.confirmDel,
        isConfirm: r.k === "del" && S.confirmDel,
        on,
        ...sw(on),
        toggle: () => this.setState({ sw: { ...S.sw, [r.id]: !on } }),
        opts: (r.opts || []).map((o, j) => ({
          name: tr(o),
          on: sv === j,
          pick: setSeg(r, j),
          bg: sv === j ? "var(--surface)" : "transparent",
          ink: sv === j ? "var(--ink)" : "var(--ink2)",
          shadow:
            sv === j
              ? "0 1px 2px rgba(0,0,0,0.12), 0 0 0 0.5px var(--ring)"
              : "none",
          ring: sv === j ? "0 0 0 2px var(--ink)" : "0 0 0 1px var(--line)",
          ...(r.kind ? PIC[r.kind][j] : { side: "", pill: false, py: "0px" }),
          pbg: r.kind ? PIC[r.kind][j].bg : "",
        })),
        keys: keys.map((k, j) => ({ k, d: j * 50 + "ms" })),
        pct: (r.pct || 0) + "%",
        value: r.v ? tr(r.v) : "",
        langList: S.langs
          .map((c) => {
            const L = LANGS.find((x) => x.c === c);
            return L ? L.nat || NATIVE[c] || L.en : c;
          })
          .join(isAr ? "، " : ", "),
        openPicker: () => this.setState({ picker: true, pq: "" }),
        startRec: () => this.setState({ rec: r.id }),
        cancelRec: () => this.setState({ rec: null }),
        onKey: (e) => {
          if (!recording) return;
          e.preventDefault && e.preventDefault();
          if (e.key === "Escape" && !e.metaKey && !e.ctrlKey && !e.altKey)
            return this.setState({ rec: null });
          if (["Meta", "Control", "Alt", "Shift"].includes(e.key)) return;
          const out = [];
          if (e.ctrlKey) out.push("⌃");
          if (e.altKey) out.push("⌥");
          if (e.shiftKey) out.push("⇧");
          if (e.metaKey) out.push("⌘");
          out.push(
            KEYMAP[e.key] ||
              (e.code && e.code.startsWith("Key")
                ? e.code.slice(3)
                : String(e.key).toUpperCase()),
          );
          this.setState({ keys: { ...S.keys, [r.id]: out }, rec: null });
        },
        askDel: () => this.setState({ confirmDel: true }),
        cancelDel: () => this.setState({ confirmDel: false }),
      };
    };
    const rows = G[gi][2].map(mkRow);
    const results = !sq
      ? [{ name: tr(G[gi][1]), rows, big: true }]
      : G.map(([ic, name, list]) => ({
          name: tr(name),
          rows: list
            .filter((r) =>
              [tr(r.n), r.d ? tr(r.d) : ""]
                .join(" ")
                .toLowerCase()
                .includes(sq),
            )
            .map(mkRow),
          big: false,
        })).filter((g) => g.rows.length);
    const NOTES = [
      "",
      "",
      "",
      "",
      "",
      "",
      "",
      "",
      ["Debug tools: ⌘⇧D", "أدوات التصحيح: ⌘⇧D"],
      "",
    ];

    // ---------- why (sits outside the window) ----------
    const WHY = {
      home: 'Mobbin: Wispr Flow\'s Home (history grouped by day, Copy · Retry · Report on a row; real app icons on first run) and Perplexity\'s history (dense rows, filters as small pop-up chips). The week is one line beside the title: words and minutes of talking, with a quiet day-by-day strip (Brick, Fitbit and Strava on Mobbin). It rotates once through time saved and pace, then rests on words; hover holds it. Click for last week, talking time, pace and time saved. No streak, no tiles. A row opens in place and lifts one layer. Report became "Fix a word", which adds it to Dictionary. Every action carries an icon. "First day" at the top shows the empty Home.',
      styles:
        "Wispr Flow's Style screens: pick by example, every card shows the same sentence in that style, saved on click. Per-app choices use the real app icons. Apple Intelligence is the default tidy-up: on the Mac, free, no key.",
      dict: 'Wispr Flow\'s Dictionary: plain rows, "heard → written", one add button. The empty state follows incident.io and Heidi on Mobbin: a small icon tile, one bold line, one grey line, one button. Arrows flip in Arabic.',
      models: S.compare
        ? "Vercel's model table on Mobbin: sortable numbers side by side. It stays behind Compare; most people never need it."
        : "Relevance AI's model picker on Mobbin: list on the left, details on the right, and a pick at the top so most people never browse. Grades are the published FLEURS error rates; speed is measured on this Mac by kalima-bench (Metal, median of 5 runs on a 35 s clip). Memory is left out until it is measured properly: the models are memory-mapped, so the usual number reads too low.",
      settings:
        'Linear\'s settings on Mobbin: the sidebar becomes the settings list with "‹ Kalima" on top; Todoist adds a search field and an icon per group. Rows are a title, at most one grey line, and the control on the trailing edge. Shortcuts show one keycap per key (Replit); while you record, the keys appear large (Whereby). Appearance and bar position are pictures, not words. The language picker shows 44 of the 7,038 registry entries.',
    };

    return {
      theme,
      dir: rtl ? "rtl" : "ltr",
      uiLang: S.ui,
      flip,
      t,
      A,
      isEn: !isAr,
      isAr,
      uiX: isAr ? "-100%" : "0%",
      setEn: () => this.setState({ ui: "en" }),
      setAr: () => this.setState({ ui: "ar" }),
      isBusy: !S.firstDay,
      isFirst: S.firstDay,
      dayX: S.firstDay ? (rtl ? "-100%" : "100%") : "0%",
      setBusy: () => this.setState({ firstDay: false }),
      setFirst: () => {
        clearTimeout(this.homeDemoTimer);
        this.setState({
          firstDay: true,
          open: null,
          firstDemo: "idle",
          firstSample: null,
          query: "",
          appFilter: "all",
          langFilter: "all",
        });
      },
      zoom: [1, 1.08, 1.16][S.textSize],
      inSettings,
      notSettings: !inSettings,
      nav,
      setIc,
      goSettings: () => this.setState({ section: "settings", menu: null }),
      goHome: () => {
        const away = S.section !== "home";
        this.setState({
          section: "home",
          sq: "",
          rec: null,
          confirmDel: false,
        });
        if (away) this.weekRound();
      },
      isHome: S.section === "home",
      isStyles: S.section === "styles",
      isDict: S.section === "dict",
      isModels: S.section === "models",
      isSettings: inSettings,
      homeBusy: S.section === "home" && (!S.firstDay || !!firstHistory),
      homeFirst: S.section === "home" && S.firstDay && !firstHistory,
      firstApps,
      showStats: !S.firstDay,
      dlCard: (() => {
        // Every page: the sidebar shows what is downloading, with a bar, until it lands.
        const ids = Object.keys(S.dl);
        if (S.justDone && byId[S.justDone]) {
          const m = byId[S.justDone];
          return {
            show: true,
            cls: "done" + (S.doneOut ? " out" : ""),
            done: true,
            hasAct: false,
            name: m.n,
            pct: "100%",
            line: tr(["On your Mac", "على جهازك"]),
            aria: tr([`${m.n} is on your Mac`, `${m.n} على جهازك`]),
            act: () => {},
            actIc: "",
            actLabel: "",
            open: () =>
              this.setState({ section: "models", model: m.id, compare: false }),
          };
        }
        if (!ids.length)
          return {
            show: false,
            cls: "",
            done: false,
            hasAct: false,
            name: "",
            line: "",
            pct: "0%",
            aria: "",
            act: () => {},
            actIc: "",
            actLabel: "",
            open: () => {},
          };
        const id = ids.find((k) => !S.paused[k]) || ids[0],
          m = byId[id],
          pct = S.dl[id],
          paused = !!S.paused[id];
        const more = ids.length > 1 ? ` · +${ids.length - 1}` : "";
        return {
          show: true,
          cls: paused ? "paused" : "",
          done: false,
          hasAct: true,
          name: m ? m.n : id,
          pct: pct + "%",
          line:
            (paused
              ? tr([`Paused · ${pct}%`, `متوقف · ${pct}%`])
              : tr([`Downloading · ${pct}%`, `يُنزّل · ${pct}%`])) + more,
          aria: tr([
            `${m ? m.n : id}: ${paused ? "paused at" : "downloading,"} ${pct}%`,
            `${m ? m.n : id}: ${pct}%`,
          ]),
          act: () => togglePause(id),
          actIc: paused ? A.download : A.pause,
          actLabel: paused ? tr(["Resume", "استئناف"]) : tr(T.pause),
          open: () =>
            this.setState({ section: "models", model: id, compare: false }),
        };
      })(),
      modelNote: (() => {
        // Home tells you when one of your languages can't be dictated yet, follows the download, then says it's ready.
        const missing = myLangs.filter(
          (c) => byId[assignments[c]] && !S.have.includes(assignments[c]),
        );
        const langName = (c) => tr(LN[c].slice(0, 2));
        if (missing.length) {
          const m = byId[assignments[missing[0]]],
            pct = S.dl[m.id],
            going = pct != null,
            paused = !!S.paused[m.id];
          const names = missing
            .filter((c) => assignments[c] === m.id)
            .map(langName)
            .join(tr([" and ", " و"]));
          return {
            show: true,
            fold: "",
            ready: false,
            cls: S.dl[m.id] != null && S.paused[m.id] ? "paused" : "",
            ic: A.download,
            hasAction: true,
            going,
            notGoing: !going,
            pct: (pct || 0) + "%",
            title: going
              ? tr([`Getting ${names} ready`, `تجهيز ${names}`])
              : tr([
                  `${names} needs its speech model`,
                  `${names} تحتاج نموذجها الصوتي`,
                ]),
            sub: going
              ? m.n +
                " · " +
                (paused
                  ? tr([`paused at ${pct}%`, `متوقف عند ${pct}%`])
                  : `${pct}% · ${fmtSize(m.mb)}`)
              : m.n +
                " · " +
                fmtSize(m.mb) +
                tr([
                  " · Apple speech fills in where it can until then",
                  " · يسدّ إملاء Apple الفراغ حيث يستطيع حتى ذلك الحين",
                ]),
            action: going
              ? paused
                ? tr(["Resume", "استئناف"])
                : tr(T.pause)
              : tr(T.download),
            actIc: going && !paused ? A.pause : A.download,
            act: () => (going ? togglePause(m.id) : downloadModel(m.id)),
            open: () =>
              this.setState({ section: "models", model: m.id, compare: false }),
          };
        }
        if (S.ready && byId[S.ready]) {
          const m = byId[S.ready],
            langs = myLangs
              .filter((c) => assignments[c] === m.id)
              .map(langName)
              .join(tr([" and ", " و"]));
          return {
            show: true,
            fold: S.readyOut ? "out" : "",
            ready: true,
            cls: "ready",
            ic: A.check,
            hasAction: false,
            going: false,
            notGoing: false,
            pct: "100%",
            title: langs
              ? tr([`${langs} is ready`, `${langs} جاهزة`])
              : tr([`${m.n} is on your Mac`, `${m.n} على جهازك`]),
            sub: langs
              ? tr([`Dictating with ${m.n}`, `الإملاء باستخدام ${m.n}`])
              : tr([
                  "Pick it in Models to use it",
                  "اختره في النماذج لاستخدامه",
                ]),
            action: "",
            actIc: "",
            act: () => {},
            open: () =>
              this.setState({ section: "models", model: m.id, compare: false }),
          };
        }
        return {
          show: false,
          fold: "",
          ready: false,
          cls: "",
          ic: "",
          hasAction: false,
          going: false,
          notGoing: false,
          pct: "0%",
          title: "",
          sub: "",
          action: "",
          actIc: "",
          act: () => {},
          open: () => {},
        };
      })(),
      firstDemo: S.firstDemo,
      holdKeys: (S.keys.hold ?? ["fn"]).map((k) => ({
        label: k,
        isFn: k === "fn",
      })),
      homePress: (event) => {
        if (!event.isPrimary || event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        this.beginHomePractice();
      },
      homeReleasePointer: (event) => {
        if (event.isPrimary) this.releaseHomePractice();
      },
      homeCancelPointer: () => this.homeCancel?.(),
      homeClick: (event) => {
        if (event.detail === 0 && S.firstDemo !== "working")
          this.finishHomePractice(1000);
      },
      firstDemoStatus: tr(
        {
          idle: (S.keys.hold ?? ["fn"]).includes("Space")
            ? ["", ""]
            : [
                "You can also hold Space in this preview.",
                "يمكنك أيضاً الضغط مطولاً على المسافة في المعاينة.",
              ],
          short: [
            "Hold a little longer, then release.",
            "اضغط لمدة أطول ثم اترك المفتاح.",
          ],
          listening: [
            "Listening… release to insert.",
            "جارٍ الاستماع… اترك المفتاح للإدراج.",
          ],
          working: ["Writing your sample…", "جارٍ كتابة العينة…"],
        }[S.firstDemo] || ["", ""],
      ),
      firstDemoReady: S.firstDemo !== "idle",
      query: S.query,
      onSearch: (e) => this.setState({ query: e.target.value }),
      appChip,
      langChip,
      appMenu,
      langMenu,
      groups,
      noResults: groups.length === 0,
      tidyOn: S.tidy,
      tidySw,
      toggleTidy: () => this.setState({ tidy: !S.tidy }),
      styleDim: S.tidy ? 1 : 0.4,
      cats,
      styleCards,
      appStyles,
      engines,
      isCloud: S.engine === "cloud",
      isWords,
      isSnips: !isWords,
      dictX: isWords ? "0%" : rtl ? "-100%" : "100%",
      setWords: () => this.setState({ dictTab: "words" }),
      setSnips: () => this.setState({ dictTab: "snips" }),
      dictColA: tr(
        isWords
          ? ["Kalima hears", "يسمع Kalima"]
          : ["When I say", "عندما أقول"],
      ),
      dictColB: tr(["It writes", "يكتب"]),
      dictRows,
      dictEmpty: dictRows.length === 0,
      dictFull: dictRows.length > 0,
      emptyTitle: tr(isWords ? T.emptyWords : T.emptySnips),
      emptyLine: tr(isWords ? T.emptyWordsLine : T.emptySnipsLine),
      addLabel: tr(isWords ? T.addW : T.addS),
      fillOn: S.fill,
      fillSw,
      toggleFill: () => this.setState({ fill: !S.fill }),
      showFill: isWords && !S.firstDay,
      modelRoutes: myLangs.map((code) => ({
        language: tr(LN[code].slice(0, 2)),
        model:
          byId[assignments[code]]?.n || tr(["Choose a model", "اختر نموذجاً"]),
      })),
      hasModelRoutes: myLangs.length > 0,
      detectionName: autoDetection
        ? tr(["Automatic", "تلقائي"])
        : tr(["Manual", "يدوي"]),
      routeTitle: tr(["Assigned models", "النماذج المعيّنة"]),
      routeSettings: tr(["Language settings", "إعدادات اللغة"]),
      openLanguageSettings: () =>
        this.setState({ section: "settings", group: 1, sq: "", picker: false }),
      pickTitle: tr(["Kalima's pick for ", "اختيار Kalima لـ"]) + langsWord,
      pickRow,
      mList,
      mFilters,
      det,
      isList: !S.compare,
      isCompare: S.compare,
      toggleCompare: () => this.setState({ compare: !S.compare }),
      compareLabel: tr(S.compare ? T.list : T.compare),
      compareIcon: S.compare ? A.listI : A.table,
      week: (() => {
        // Last 7 days, ending today. 4,812 words in 34 minutes of talking; typing at 40 words a minute would take about 2 h.
        const counts = [610, 940, 520, 180, 0, 1190, 1372];
        const letters = isAr
          ? ["ر", "خ", "ج", "س", "ح", "ن", "ث"]
          : ["W", "T", "F", "S", "S", "M", "T"];
        const max = Math.max(...counts);
        const open = S.menu === "week";
        return {
          open,
          facts: [
            [
              ["4,812 words this week", "4,812 كلمة هذا الأسبوع"],
              ["in 34 minutes of talking", "في 34 دقيقة من الكلام"],
            ],
            [
              ["About 1 h 26 min saved", "وفّرت نحو ساعة و26 دقيقة"],
              ["compared with typing", "مقارنةً بالكتابة"],
            ],
            [
              ["142 words a minute", "142 كلمة في الدقيقة"],
              ["your pace this week", "سرعتك هذا الأسبوع"],
            ],
          ].map(([big, small], k) => ({
            big: tr(big),
            small: tr(small),
            cls: k === (S.weekFact ?? 0) ? "on" : k === S.weekPrev ? "out" : "",
          })),
          hold: () => {
            this.weekHeld = true;
          },
          release: () => {
            this.weekHeld = false;
          },
          aria: tr([
            "This week: 4,812 words in 34 minutes. Show more.",
            "هذا الأسبوع: 4,812 كلمة في 34 دقيقة. اعرض المزيد.",
          ]),
          days: counts.map((c, k) => ({
            letter: letters[k],
            h: c ? Math.max(3, Math.round((c / max) * 18)) : 2,
            cls: (k === 6 ? "today" : "") + (c ? "" : " none"),
          })),
          toggle: () => this.setState({ menu: open ? null : "week" }),
          howTitle: tr(["This week", "هذا الأسبوع"]),
          rows: [
            {
              ic: A.lines,
              name: tr(["Last week", "الأسبوع الماضي"]),
              value: tr(["4,172 words", "4,172 كلمة"]),
            },
            {
              ic: A.wave,
              name: tr(["Talking", "الكلام"]),
              value: tr(["34 min", "34 د"]),
            },
            {
              ic: A.bolt,
              name: tr(["Your pace", "سرعتك"]),
              value: tr(["142 words a minute", "142 كلمة في الدقيقة"]),
            },
            {
              ic: A.clock,
              name: tr(["Time saved", "الوقت الموفَّر"]),
              value: tr([
                "about 1 h 26 min vs typing",
                "نحو ساعة و26 دقيقة مقارنةً بالكتابة",
              ]),
            },
          ],
        };
      })(),
      cmp,
      heads,
      cmpLangs: myLangs.map((c) => LN[c][3]),
      grading: S.grading,
      toggleGrading: () => this.setState({ grading: !S.grading }),
      picker: S.picker,
      closePicker: () => this.setState({ picker: false }),
      pq: S.pq,
      onPq: (e) => this.setState({ pq: e.target.value }),
      kb,
      rest,
      hasKb: kb.length > 0,
      hasRest: rest.length > 0,
      chosenLine: tr([`${chosenCount} chosen`, `${chosenCount} مختارة`]),
      sq: S.sq,
      onSq: (e) => this.setState({ sq: e.target.value }),
      groupsNav,
      results: results.map((g) => ({
        ...g,
        size: g.big ? "20px" : "13px",
        weight: g.big ? 600 : 600,
        ink: g.big ? "var(--ink)" : "var(--ink2)",
        font: g.big ? "Alexandria, sans-serif" : "inherit",
      })),
      isSearch: !!sq,
      notSearch: !sq,
      noHits: !!sq && results.length === 0,
      groupNote: tr(NOTES[gi]) || "",
      hasNote: !!NOTES[gi] && !sq,
      noop: () => {},
      closeMenu: (e) =>
        S.menu &&
        !(
          e &&
          e.target &&
          e.target.closest &&
          e.target.closest("[aria-expanded], .menu, .pop")
        ) &&
        this.setState({ menu: null }),
      why: WHY[S.section],
    };
  }
}
