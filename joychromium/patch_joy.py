"""Adds Arabic to JoyChromium 0.1.6's extracted app (dist/), in place.

  python -I patch_joy.py <app_dir>

Reads ar.json (shared dictionary), ar-onboarding.json (welcome tour) and ar-literals.json
(texts the pages hard-code in Portuguese) next to this script.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
APP = sys.argv[1]


def load(name):
    with open(os.path.join(HERE, name), encoding='utf-8') as f:
        return json.load(f)


def path(rel):
    return os.path.join(APP, *rel.split('/'))


def edit(rel, pairs):
    p = path(rel)
    with open(p, encoding='utf-8', newline='') as f:
        s = f.read()
    crlf = '\r\n' in s
    for old, new, count in pairs:
        if crlf:
            old, new = old.replace('\n', '\r\n'), new.replace('\n', '\r\n')
        found = s.count(old)
        if found != count:
            raise SystemExit(f'{rel}: expected {count} of {old[:70]!r}, found {found}')
        s = s.replace(old, new)
    with open(p, 'w', encoding='utf-8', newline='') as f:
        f.write(s)


AR = load('ar.json')
ONBOARD = load('ar-onboarding.json')
LITERALS = load('ar-literals.json')
EN_EXTRA = {'input.arabic': 'Arabic'}
PT_EXTRA = {'input.arabic': 'Árabe'}


def js_object(d):
    return json.dumps(d, ensure_ascii=False, indent=2)


TABLE_OLD = 'var tables = { en, "pt-BR": ptBR };'
TABLE_NEW = ('Object.assign(en, ' + json.dumps(EN_EXTRA) + ');\n'
             'Object.assign(ptBR, ' + json.dumps(PT_EXTRA, ensure_ascii=False) + ');\n'
             'var ar = ' + js_object(AR) + ';\n'
             'var tables = { en, "pt-BR": ptBR, ar };')
PICK_OLD = 'tables[language === "en" ? "en" : "pt-BR"]'
PICK_NEW = 'tables[language === "en" || language === "ar" ? language : "pt-BR"]'

# ---------- main process ----------
edit('dist/main/main.js', [
    (TABLE_OLD, TABLE_NEW, 1),
    (PICK_OLD, PICK_NEW, 2),
    ('oneOf(["pt-BR", "en"], r.language, d.language)', 'oneOf(["pt-BR", "en", "ar"], r.language, d.language)', 1),
    ('(c.language === void 0 || c.language === "pt-BR" || c.language === "en")',
     '(c.language === void 0 || c.language === "pt-BR" || c.language === "en" || c.language === "ar")', 1),
    ('if (m.language === "pt-BR" || m.language === "en") patch.language = m.language;',
     'if (m.language === "pt-BR" || m.language === "en" || m.language === "ar") patch.language = m.language;', 1),
    # --lang=ar|en|pt-BR: Console Mode hands over its own language when it opens the browser
    ('    newTab: flags.includes("--new-tab")\n  };\n}',
     '    newTab: flags.includes("--new-tab"),\n'
     '    language: { "--lang=ar": "ar", "--lang=en": "en", "--lang=pt-br": "pt-BR" }[flags.find((arg) => arg.startsWith("--lang=")) ?? ""]\n'
     '  };\n}', 1),
    ('  const settings = store.load();\n  policy.loadCached();',
     '  let settings = store.load();\n'
     '  const launchLanguage = parseLaunchArgs(process.argv).language;\n'
     '  if (launchLanguage && launchLanguage !== settings.language) {\n'
     '    store.update((s) => ({ ...s, language: launchLanguage }));\n'
     '    settings = store.current;\n'
     '  }\n'
     '  policy.loadCached();', 1),
    ('    if (args.mode) this.applyWindowMode(args.mode, false);\n    if (args.url)',
     '    if (args.language && args.language !== this.deps.store.current.language) {\n'
     '      this.deps.store.update((s) => ({ ...s, language: args.language }));\n'
     '      this.broadcast();\n'
     '    }\n'
     '    if (args.mode) this.applyWindowMode(args.mode, false);\n    if (args.url)', 1),
    # with the start page as the main screen, Home goes back to it (homeUrl only takes web addresses)
    ('        h.navigate(h.store.current.homeUrl);\n',
     '        h.navigate(h.store.current.startup === "NewTab" ? newTabTarget(h.store.current) : h.store.current.homeUrl);\n', 1),
])

# ---------- shell (toolbar, menus, on-screen keyboard) ----------
# the standard Arabic keyboard (ض on the left, as on a PC or a phone); null: an empty cell
ARABIC_GRID = [
    list('ضصثقفغعهخحجد'),
    list('شسيبلاتنمكطذ'),
    ['SHIFT', 'ئ', 'ء', 'ؤ', 'ر', 'لا', 'ى', 'ة', 'و', 'ز', 'ظ', 'SUBMIT'],
    [None, 'أ', 'إ', 'آ', 'لأ', '،', '؟', '.', '-', ':', '!', None],
]
# Shift (LT) on the Arabic page, as on the PC keyboard
ARABIC_SHIFT = {'ا': 'أ', 'غ': 'إ', 'ى': 'آ', 'ل': 'لأ', 'ف': 'لإ', 'لا': 'لآ', 'ت': 'ـ'}
edit('dist/renderer/shell.js', [
    (TABLE_OLD, TABLE_NEW, 1),
    (PICK_OLD, PICK_NEW, 1),
    ('var NEXT_LAYER = { letters: "symbols", symbols: "accents", accents: "letters" };\n'
     'var LAYER_LABEL = { letters: "&123", symbols: "\\xE1\\xE7", accents: "abc" };\n'
     'var LAYER_NAME = { letters: "input.symbols", symbols: "input.accents", accents: "input.letters" };',
     'var NEXT_LAYER = { arabic: "letters", letters: "symbols", symbols: "accents", accents: "arabic" };\n'
     'var LAYER_LABEL = { arabic: "abc", letters: "&123", symbols: "\\xE1\\xE7", accents: "\\u0623\\u0628\\u062C" };\n'
     'var LAYER_NAME = { arabic: "input.letters", letters: "input.symbols", symbols: "input.accents", accents: "input.arabic" };', 1),
    ('var ROWS = {\n  letters:',
     'var ARABIC_GRID = ' + json.dumps(ARABIC_GRID, ensure_ascii=False) + ';\n'
     'var ARABIC_SHIFT = ' + json.dumps(ARABIC_SHIFT, ensure_ascii=False) + ';\n'
     'var ROWS = {\n  arabic: [],\n  letters:', 1),
    ('      ROWS[layer].map((keys, row) => /* @__PURE__ */ a3($, { children: [\n',
     '      layer === "arabic" ? ARABIC_GRID.map((cells) => /* @__PURE__ */ a3($, { children: cells.map((cell) => {\n'
     '        if (cell === null) return /* @__PURE__ */ a3("span", { class: "key-gap", "aria-hidden": "true" });\n'
     '        if (cell === "SHIFT") return /* @__PURE__ */ a3(Key, { col: 1, pad: "shift", glyph: glyphs.shift, label: tr("input.shift"), on: shift, onPress: () => setShift(!shift), children: "\\u21E7" });\n'
     '        if (cell === "SUBMIT") return /* @__PURE__ */ a3(Key, { pad: "submit", glyph: glyphs.menu, label: tr("input.ok"), primary: true, onPress: submit, children: "\\u2192" });\n'
     '        const shown = shift ? ARABIC_SHIFT[cell] ?? cell : cell;\n'
     '        return /* @__PURE__ */ a3(Key, { start: cell === "\\u0627", onPress: () => type(shown), children: shown });\n'
     '      }) })) : ROWS[layer].map((keys, row) => /* @__PURE__ */ a3($, { children: [\n', 1),
    ('var SIDES = { letters: ["/", ".com"],', 'var SIDES = { arabic: ["/", ".com"], letters: ["/", ".com"],', 1),
    # keyboards keep their own order whatever the page direction (ض on the left, like q)
    ('a3("div", { class: "keys", children: [', 'a3("div", { class: "keys", dir: "ltr", children: [', 1),
    # Arabic speakers start on the Arabic page
    ('    if (open && !wasOpen.current) {\n      setLayer("letters");',
     '    if (open && !wasOpen.current) {\n      setLayer(shownState.language === "ar" ? "arabic" : "letters");', 1),
    ('    document.documentElement.lang = state.language;\n',
     '    document.documentElement.lang = state.language;\n'
     '    document.documentElement.dir = state.language === "ar" ? "rtl" : "ltr";\n', 1),
    ('            id: "address",\n', '            id: "address",\n            dir: "auto",\n', 1),
    # PadSwitch, Steam Input and the like show one controller twice: the copy wakes a frame later and
    # used to become the active pad with its buttons counted as new presses (X, Y and the D-pad twice)
    ('  const lastTick = _2(0);\n',
     '  const lastTick = _2(0);\n  const lastPressAt = _2(0);\n  const heldDirection = _2(null);\n  const directionRepeating = _2(false);\n', 1),
    ('''      if (padIndex !== active2.current) {
        active2.current = padIndex;
        pressed.current.clear();
        lastDirection.current = 0;
      }''',
     '''      if (padIndex !== active2.current) {
        active2.current = padIndex;
        const echo = now - Math.max(lastPressAt.current, lastDirection.current) < 250;
        pressed.current.clear();
        if (echo && pad) pad.buttons.forEach((b, i3) => { if (b.pressed) pressed.current.add(i3); });
        else { lastDirection.current = 0; heldDirection.current = null; }
      }''', 1),
    ('''        if (is) pressed.current.add(i3);
        else pressed.current.delete(i3);
        return is && !was;''',
     '''        if (is) pressed.current.add(i3);
        else pressed.current.delete(i3);
        if (is && !was) lastPressAt.current = now;
        return is && !was;''', 1),
    # a tap is one step: holding repeats only after 0.42 s, then every 0.14 s
    ('''      const direction = directionOf(dpad, 0, 0);
      if (direction && now - lastDirection.current >= 180) {
        lastDirection.current = now;''',
     '''      const direction = directionOf(dpad, 0, 0);
      if (!direction) heldDirection.current = null;
      const freshDirection = direction && direction !== heldDirection.current && now - lastDirection.current >= 60;
      const repeatDirection = direction && direction === heldDirection.current && now - lastDirection.current >= (directionRepeating.current ? 140 : 420);
      if (freshDirection || repeatDirection) {
        directionRepeating.current = !freshDirection;
        heldDirection.current = direction;
        lastDirection.current = now;''', 1),
    # back and forward arrows point the other way in a right-to-left toolbar
    ('a3(BackIcon, {})', 'a3(BackIcon, { class: "flip-rtl" })', 1),
    ('a3(ForwardIcon, {})', 'a3(ForwardIcon, { class: "flip-rtl" })', 1),
])

with open(path('dist/renderer/shell.css'), 'a', encoding='utf-8', newline='') as f:
    f.write('\n/* Arabic: typed text in the address bar follows its own direction */\n'
            '#address { unicode-bidi: plaintext; }\n'
            '[dir="rtl"] svg.flip-rtl, .keys[dir="rtl"] [data-pad="submit"] .key-label { transform: scaleX(-1); }\n')

# ---------- internal pages ----------
I18N_OLD = '''    set(dict, lang) {
      table = dict || {};
      if (lang) document.documentElement.lang = lang;
      apply(document);
    },'''
I18N_NEW = '''    set(dict, lang) {
      table = dict || {};
      if (lang) {
        document.documentElement.lang = lang;
        document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
      }
      apply(document);
      if (lang === "ar") arabic.start();
    },'''
ARABIC_JS = '''
  // Texts the pages write in Portuguese whatever the language: shown in Arabic when Arabic is picked.
  const arabic = (() => {
    const L = %s;
    let observer;
    const fix = (s) => {
      if (typeof s !== "string") return s;
      const key = s.trim();
      if (L.exact[key] !== undefined) return s.replace(key, L.exact[key]);
      for (const [from, to] of L.prefix) if (s.startsWith(from)) return to + s.slice(from.length);
      let out = s;
      for (const [from, to] of L.replace) out = out.split(from).join(to);
      return out;
    };
    const walk = (node) => {
      if (node.nodeType === 3) {
        const next = fix(node.nodeValue);
        if (next !== node.nodeValue) node.nodeValue = next;
        return;
      }
      if (node.nodeType !== 1) return;
      for (const attr of ["placeholder", "title", "aria-label"]) {
        const v = node.getAttribute(attr);
        if (v) { const next = fix(v); if (next !== v) node.setAttribute(attr, next); }
      }
      for (const child of node.childNodes) walk(child);
    };
    return {
      start() {
        walk(document.documentElement);
        if (observer) return;
        observer = new MutationObserver((records) => {
          for (const r of records) {
            if (r.type === "characterData") walk(r.target);
            else if (r.type === "attributes") walk(r.target);
            else for (const n of r.addedNodes) walk(n);
          }
        });
        observer.observe(document.documentElement, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["placeholder", "title", "aria-label"] });
      },
    };
  })();
''' % json.dumps(LITERALS, ensure_ascii=False)
edit('dist/assets/i18n.js', [
    (I18N_OLD, I18N_NEW, 1),
    ('  window.i18n = {', ARABIC_JS + '  window.i18n = {', 1),
])

edit('dist/assets/settings.html', [
    ('<option value="en">English</option></select>',
     '<option value="en">English</option><option value="ar">العربية</option></select>', 1),
])

edit('dist/assets/onboarding.html', [
    ("    en: {\n      'welcome.title'", "    ar: " + js_object(ONBOARD).replace('\n', '\n    ') + ",\n    en: {\n      'welcome.title'", 1),
    ("COPY[language === 'en' ? 'en' : 'pt-BR']", "COPY[language === 'en' || language === 'ar' ? language : 'pt-BR']", 3),
    ("[['pt-BR', 'Português (Brasil)'], ['en', 'English']]", "[['pt-BR', 'Português (Brasil)'], ['en', 'English'], ['ar', 'العربية']]", 1),
])
print('patched')
