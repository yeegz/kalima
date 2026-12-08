<div dir="rtl">

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/lockup-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/lockup-light.png">
    <img src="docs/assets/brand/lockup-light.png" alt="كلمة — Kalima" width="300">
  </picture>
</p>

<h3 align="center">كلمة — Kalima</h3>
<p align="center"><b>صوتك. كلماتك. قواعدك.</b><br>تطبيق إملاء صوتي ذكي، مجاني ومفتوح المصدر لنظامي macOS و Windows — يعمل محليًا بالكامل دون إنترنت ودون اشتراك شهري.</p>
<p align="center">
  <a href="https://github.com/yeegz/kalima/releases/latest">تحميل أحدث إصدار</a> ·
  <a href="docs/comparisons/COMPETITIVE-MATRIX.md">مقارنة مع البدائل</a> ·
  <a href="README.md">English</a>
</p>

## لماذا كلمة (Kalima)؟

تطبيق **كلمة** هو بديل مجاني ومفتوح المصدر (برخصة MIT) لتطبيقات مثل **Wispr Flow** و **Spokenly** و **Superwhisper** و **Handy**، صُمّم ليجمع بين الخصوصية الكاملة والذكاء السياقي والدعم الأصيل للغة العربية:

- **خصوصية من الأساس:** تحويل الصوت إلى نص يعمل محليًا 100% على جهازك باستخدام نماذج Whisper و NVIDIA Parakeet و Cohere و Moonshine، مع إعادة صياغة ذكية محلية عبر Apple Intelligence على أجهزة ماك أو Ollama/LM Studio على ماك وويندوز. لا توجد خوادم خاصة بنا ولا تتبّع.
- **عربي ومتعدد اللغات من اليوم الأول:** واجهة عربية كاملة من اليمين إلى اليسار (RTL) ضمن 29 لغة، ودعم طبيعي للخلط بين العربية والإنجليزية (Code-Switching)، وتوحيد تلقائي للهمزات والتاء المربوطة في القاموس الشخصي والاختصارات (`أ/إ/آ → ا`، `ة → ه`، `ى → ي`).
- **ذكاء سياقي حسب التطبيق:** 15 أسلوب كتابة مدمجًا (بريد إلكتروني، رسائل، ملاحظات، وأسلوب **AI Prompt** مخصص لـ Claude Code و Cursor)، مع قواعد تلقائية لكل تطبيق أو تبويب متصفح.
- **سريع وخفيف على الموارد:** يعمل محرك التفريغ في عملية منفصلة تُغلق تلقائيًا عند الخمول (استهلاك مُقاس `65–77 MB` من الذاكرة في وضع الخمول على Apple M1 Pro).
- **مبني للمطورين:** واجهة سطر أوامر JSON (`--status`، `--history`، `--dictionary`، `--transform-selection`)، خادم **MCP** محلي للتكامل مع Claude Code و Cursor، وإضافة **Raycast**.
- **مجاني ومفتوح المصدر بالكامل:** بدون حدود أسبوعية للكلمات وبدون اشتراكات إجبارية.

## التحميل والتثبيت

حمّل أحدث إصدار رسمي من [صفحة الإصدارات على GitHub](https://github.com/yeegz/kalima/releases/latest):

- **macOS (Apple Silicon و Intel):** ملف `.dmg` موقّع وموثّق رسميًا من Apple (Apple Developer ID & Notarized).
- **Windows (x64 و ARM64):** مثبّت `-setup.exe` (عادي أو محمول) أو `.msi` لنظامي Windows 10 و Windows 11.

## الشكر والترخيص

بدأ مشروع **كلمة** كنسخة مطوّرة من مشروع [Handy](https://github.com/cjpais/Handy) للمطور CJ Pais تحت رخصة **MIT**. جميع الحقوق محفوظة وفق رخصة [LICENSE](LICENSE).

</div>
