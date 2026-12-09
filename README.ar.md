<div dir="rtl">

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/yeegz/kalima/main/docs/assets/brand/lockup-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/yeegz/kalima/main/docs/assets/brand/lockup-light.png">
    <img src="https://raw.githubusercontent.com/yeegz/kalima/main/docs/assets/brand/lockup-universal.png" alt="كلمة — Kalima" width="320">
  </picture>
</p>

<h3 align="center">كلمة — Kalima</h3>
<p align="center"><b>صوتك. كلماتك. قواعدك.</b><br>تطبيق إملاء صوتي ذكي، مجاني ومفتوح المصدر لأنظمة macOS و Windows و Linux — يعمل محليًا بالكامل دون إنترنت ودون اشتراك شهري.</p>
<p align="center">
  <a href="https://github.com/yeegz/kalima/releases/latest">تحميل أحدث إصدار</a> ·
  <a href="docs/comparisons/COMPETITIVE-MATRIX.md">مقارنة مع البدائل</a> ·
  <a href="docs/RELEASE-READINESS-MATRIX.md">مصفوفة المنصات</a> ·
  <a href="README.md">English</a>
</p>

## لماذا كلمة (Kalima)؟

تطبيق **كلمة** هو بديل مجاني ومفتوح المصدر (برخصة MIT) لتطبيقات مثل **Wispr Flow** و **Spokenly** و **Superwhisper** و **Aqua Voice** و **Handy**، صُمّم ليجمع بين الخصوصية الكاملة والذكاء السياقي والدعم الأصيل للغة العربية:

- **خصوصية من الأساس:** تحويل الصوت إلى نص يعمل محليًا 100% على جهازك باستخدام نماذج Whisper و NVIDIA Parakeet و Cohere و Moonshine، مع إعادة صياغة ذكية محلية عبر Apple Intelligence على أجهزة ماك أو Ollama و LM Studio و llama.cpp على macOS و Windows و Linux. لا توجد خوادم خاصة بنا ولا تتبّع.
- **عربي ومتعدد اللغات من اليوم الأول:** واجهة عربية كاملة من اليمين إلى اليسار (RTL) ضمن **29 لغة مترجمة بالكامل**، ودعم طبيعي للخلط بين العربية والإنجليزية (Code-Switching)، وتوحيد تلقائي للهمزات والتاء المربوطة في القاموس الشخصي والاختصارات (`أ/إ/آ → ا`، `ة → ه`، `ى → ي`).
- **ذكاء سياقي وتعديل صوتي وشفافية فورية:** 15 أسلوب كتابة مدمجًا (بريد إلكتروني، رسائل، ملاحظات، وأسلوب **Clear prompt** لـ Claude Code و Cursor و ChatGPT)، اختصار مخصص للتعديل الصوتي للنص المحدد (`⌃⌥E` / `Ctrl+Alt+E`) مع تراجع فوري، ومؤشر ذكي على الشريط العائم والسجل يوضح فورًا ما إذا تم تحسين النص أو الإبقاء على الأصل.
- **خفيف ومقاس بشفافية:** محرك التفريغ يعمل في عملية منفصلة تُغلق تلقائيًا عند الخمول (`47 MB` للعملية الرئيسية / نحو `203 MB` لكامل شجرة واجهة WebKit في وضع الخمول عند `0.0%` CPU على Apple M1 Pro).
- **مبني للمطورين بأمان:** واجهة سطر أوامر JSON آمنة (`--transform-stdin` و `--discover-local-llm` و `--status`)، خادم **MCP** محلي بصلاحيات اختيارية مغلقة افتراضيًا للسجل والقاموس والميكروفون، وإضافة **Raycast**.
- **مجاني ومفتوح المصدر بالكامل:** بدون حدود أسبوعية للكلمات وبدون اشتراكات إجبارية لأنظمة macOS و Windows و Linux.

## التحميل والتثبيت

حمّل أحدث إصدار رسمي من [صفحة الإصدارات على GitHub](https://github.com/yeegz/kalima/releases/latest):

- **macOS (Apple Silicon و Intel):** ملف `.dmg` موقّع وموثّق رسميًا من Apple (Developer ID & Notarized).
- **Windows (x64 و ARM64):** مثبّت `-setup.exe` (عادي أو محمول) أو `.msi` لنظامي Windows 10 و Windows 11.
- **Linux (x86_64 و ARM64 — بدءًا من v0.1.7):** حزم `.AppImage` و `.deb` و `.rpm` و Nix Flake مع دعم X11 و Wayland.

## الشكر والترخيص

بدأ مشروع **كلمة** كنسخة مطوّرة من مشروع [Handy](https://github.com/cjpais/Handy) للمطور CJ Pais تحت رخصة **MIT**. جميع الحقوق محفوظة وفق رخصة [LICENSE](LICENSE).

</div>
