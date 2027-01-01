# ConsoleMode-Arabic

**ثلاثة في واحد:** واجهة Console Mode للعب على التلفاز بيد التحكم، ومتصفح JoyChromium، وPadSwitch لتحويل أيادي التحكم. الثلاثة بالعربية وتعمل معا.

[English below](#english)

## المميزات

### Console Mode بالعربية
- تعريب كامل للقوائم، مع اتجاه من اليمين إلى اليسار في كل الشاشات.
- كيبورد على الشاشة بترتيب الكيبورد العربي (ض ص ث ق…)، والتبديل بين العربي وABC بزر Y.
- **قسم PadSwitch** في النظام ← التحكم، والتحكم من الكنب بدون فتح PadSwitch:
  - البروفايل: الكل أصلي، الكل Xbox، الكل PS4، Brawlhalla (حتى 8 لاعبين)، وبروفايلاتك.
  - إخفاء الأيدي الأصلية عن الألعاب.
  - تشغيل PadSwitch مع ويندوز.
  - قسم لكل يد متصلة: تحويلها إلى الأصلية أو Xbox أو PS4، الاهتزاز، الإضاءة، والبطارية.
- **زر الرئيسية:** اضغط زر Xbox / PS مطولا ثانية واحدة، فيظهر Console Mode. أثناء الجلسة، ينهيها ويرجعك إلى الرئيسية.
- الرجوع إلى الرئيسية بعد نحو 3 ثوان من إغلاق التطبيق بدل 10.
- كل ضغطة زر تُحسب مرة واحدة حتى لو ظهرت اليد مرتين (PadSwitch أو Steam أو DS4Windows).
- JoyChromium يفتح بلغة Console Mode.
- **يفتح على ملء الشاشة** مباشرة.
- **قائمة PadSwitch في قائمة الجلسة** (اضغط ستارت مطولا): البروفايل، الإخفاء، **ترتيب اللاعبين** (كل لاعب يضغط A بالدور)، ونوع كل يد واهتزازها وإضاءتها، وزر لفتح المعايرة والأزرار.
- **القائمة لا تحرّك ما خلفها:** وهي مفتوحة فوق Steam أو لعبة أو المتصفح تبقى اليد الافتراضية ساكنة، فلا تتحرك اللعبة مع القائمة.
- **إغلاق لعبة عالقة:** في «النوافذ» اضغط X للإغلاق، وX مرة ثانية لإنهائها بالقوة.
- **ملء الشاشة لأي تطبيق:** اضغط الأنالوجين معا (L3 + R3) خمس ثوان، فتصير النافذة الأمامية ملء الشاشة، وكرّرها للرجوع.

### JoyChromium بالعربية
- واجهة وإعدادات وجولة ترحيب بالعربية، من اليمين إلى اليسار.
- كيبورد عربي بالترتيب القياسي، وShift يعطي أ إ آ لأ.
- يفتح على صفحة البداية: بحث Google ومواقعك المفضلة.
- زر الرئيسية يرجع إلى صفحة البداية.
- ضغطة واحدة لكل زر، وخطوة واحدة لكل ضغطة على الأسهم.

### PadSwitch
- يتلقى الأوامر من Console Mode: `--profile` و`--hide` و`--startup` و`--mode` و`--rumble` و`--light` و`--show`.
- يكتب حالته وأياديه المتصلة في `%LOCALAPPDATA%\PadSwitch\status.txt`.
- يحفظ الأوامر المتتالية في طابور، فلا يضيع أي أمر.
- ترتيب اللاعبين من Console Mode (`--order`)، ويسمح لـ Console Mode بقراءة الأيادي الحقيقية وهي مخفية عن الألعاب (`--companion`)، ويُسكّن الأيادي الافتراضية خلف القائمة (`mute.txt`).

## التثبيت

1. حمّل `ConsoleMode-Arabic-1.1.0.zip` من [الإصدارات](../../releases/latest) وفك الضغط.
2. شغّل `install.cmd`.

المثبّت يتولى الباقي:
- إذا لم يكن Console Mode 2.0 Beta 4 أو JoyChromium 0.1.6 مثبتا، يحمّل المثبّت الرسمي من GitHub ويتحقق من سلامته قبل تشغيله.
- يستبدل الملفات المعدّلة فقط، ويحتفظ بالأصلية بامتداد `.before-arabic`.
- يضع إعدادات جاهزة بدون أي بيانات شخصية: العربية، صفحة البداية، زر الرئيسية، وPadSwitch بالعربي مع بروفايل الكل PS4. أي إعدادات أخرى لديك تبقى كما هي.
- لتثبيت البرامج بدون تغيير إعداداتك: `install.ps1 -NoSettings`

**للرجوع إلى النسخ الأصلية:** شغّل `uninstall.cmd`.

**مطلوب لـ PadSwitch:** تعريف [ViGEmBus](https://github.com/nefarius/ViGEmBus). لإخفاء الأيدي الأصلية تحتاج أيضا [HidHide](https://github.com/nefarius/HidHide).

## البناء من الكود

| المجلد | المحتوى | البناء |
|---|---|---|
| `consolemode/` | كود Console Mode 2.0 Beta 4 مع التعديلات | `build-consolemode.ps1` (يحتاج Rust وVisual Studio Build Tools وCMake) |
| `zed-patches/` | تعديلان على GPUI لعرض العربية من اليمين إلى اليسار | يطبقهما `build-consolemode.ps1` |
| `joychromium/` | التعريب والكيبورد العربي لـ JoyChromium 0.1.6 | `build-joychromium.ps1` (يحتاج Python 3) |
| `padswitch/` | كود PadSwitch | `padswitch\build.cmd` (.NET Framework 4) |
| `patches/` | كل تعديل على حدة، للمراجعة | |

## شكر وتقدير

شكرا لمن صنعوا البرامج والمكتبات التي بُني عليها هذا المشروع:

- **[Console Mode](https://github.com/lippdev/consolemode)** من تطوير **lippdev**. الرخصة AGPL-3.0.
- **[JoyChromium](https://github.com/lippdev/joychromium)** من تطوير **lippdev**. الرخصة MIT.
- **[GPUI / Zed](https://github.com/zed-industries/zed)** من **Zed Industries**، وهي واجهة Console Mode. الرخصة Apache-2.0.
- **[Electron](https://www.electronjs.org/)** و**Chromium**، ويعمل عليهما JoyChromium.
- **[SDL](https://github.com/libsdl-org/SDL)** من **Sam Lantinga** والمساهمين. الرخصة zlib.
- **[ViGEmBus](https://github.com/nefarius/ViGEmBus)** و**[HidHide](https://github.com/nefarius/HidHide)** من **Nefarius Software Solutions**.

**PadSwitch** من تطويري ([github.com/blbl25522-design/PadSwitch](https://github.com/blbl25522-design/PadSwitch)).

هذا مشروع مستقل، وليس إصدارا رسميا من lippdev.

---

## English

**Three in one:** Console Mode (a controller-first TV interface for Windows), the JoyChromium browser and PadSwitch (controller conversion), fully in Arabic and working together.

- **Console Mode:**
  - Full Arabic translation with right-to-left layout.
  - Arabic on-screen keyboard in the standard PC layout.
  - A PadSwitch section under System → Controllers: profiles, hiding original pads, start with Windows, and per-controller type, rumble and light.
  - Holding the Xbox/PS button returns to the Home, also from inside a session.
  - Back on the Home about 3 s after an app closes, instead of about 10 s.
  - One press per button, even when a controller shows up twice.
  - Opens full screen.
  - A PadSwitch panel in the session menu (hold Start): profile, hiding, player order (each player presses A in turn), each controller's type, rumble and light.
  - The session menu no longer moves the game, Steam or browser behind it: PadSwitch keeps its virtual pads at rest while the menu is open.
  - Windows list: X closes a window, X again force-closes a program that hangs.
  - Hold L3 + R3 for 5 seconds to make the window in front full screen (again to undo).
- **JoyChromium:**
  - Arabic interface with right-to-left layout.
  - Standard Arabic keyboard.
  - Opens on the start page with Google search and your favourites.
  - One press per button and one step per D-pad press.
- **PadSwitch:** remote commands for Console Mode (profiles, hiding, player order, per-controller settings), a `status.txt` listing its state and connected controllers, and letting Console Mode read the real controllers while the virtual ones stay at rest behind its menu.

**Install:**
1. Download `ConsoleMode-Arabic-1.1.0.zip` from Releases.
2. Run `install.cmd`.

It installs the official Console Mode 2.0 Beta 4 and JoyChromium 0.1.6 if they are missing, and verifies their checksums first. Then it replaces only the changed files and keeps the originals as `.before-arabic`. `uninstall.cmd` puts the originals back.

**Credits:**
- Console Mode and JoyChromium by **lippdev**.
- GPUI by **Zed Industries**.
- SDL by **Sam Lantinga** and contributors.
- ViGEmBus and HidHide by **Nefarius**.

PadSwitch is by the owner of this repository. This is an independent project, not an official lippdev release.

See [LICENSE.md](LICENSE.md).
