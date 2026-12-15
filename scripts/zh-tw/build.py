#!/usr/bin/env python3
"""Generate src/locales/zh-TW.ts (Simplified -> Traditional Chinese, Taiwan wording).

Run from the repository root after UI strings change:

    npm run gen:zh-tw          (= python3 scripts/zh-tw/build.py; needs Python 3 and the repo's node_modules)

How it works
- The app's source language is Simplified Chinese. `t()` / `tHtml()` / `tBackend()` convert at run
  time when the interface language is zh-TW, using the small tables generated here.
- Reference conversion = OpenCC `s2twp` pipeline (dictionaries vendored in ./opencc-data) plus the
  wording overrides in tw_config.py.
- The shipped tables are reduced to what the app's own strings need (all single characters are
  kept, so unseen runtime text still converts character by character), and this script proves the
  reduced tables reproduce the reference conversion for every known string before writing; it then
  runs verify.mjs, which repeats that check against the generated TypeScript.

Options:  --review out.tsv   also write an "origin <TAB> source <TAB> converted" table (interface
                             and backend strings) for proofreading.
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
from tw_config import EXTRA_CORPUS, make_converter  # noqa: E402
from tw_convert import PrefixDict  # noqa: E402

DICT_DIR = os.path.join(HERE, "opencc-data")
OUT_TS = os.path.join(ROOT, "src", "locales", "zh-TW.ts")
CJK = re.compile(r"[\u3400-\u9fff]")


def ts_strings():
    out = os.path.join(HERE, ".strings.json")
    subprocess.run(["node", os.path.join(HERE, "extract-strings.mjs"), os.path.join(ROOT, "src"), out], check=True)
    data = json.load(open(out, encoding="utf-8"))
    os.remove(out)
    return data


def rust_strings():
    found = []
    seen = set()
    pat = re.compile(r'"((?:[^"\\]|\\.)*)"', re.S)
    for base in ("src-tauri/src", "sync-server/src"):
        top = os.path.join(ROOT, base)
        for dp, _dn, fn in os.walk(top):
            for f in sorted(fn):
                if not f.endswith(".rs"):
                    continue
                txt = open(os.path.join(dp, f), encoding="utf-8", errors="replace").read()
                txt = re.sub(r"(?m)^\s*//.*$", "", txt)
                for m in pat.finditer(txt):
                    s = m.group(1)
                    if CJK.search(s) and len(s) < 2000:
                        s = s.replace("\\n", "\n").replace('\\"', '"').replace("\\\\", "\\")
                        if s not in seen:
                            seen.add(s)
                            found.append(s)
    return found


def is_big5(c):
    try:
        c.encode("big5")
        return True
    except UnicodeEncodeError:
        return False


def main():
    review_path = None
    if "--review" in sys.argv:
        review_path = sys.argv[sys.argv.index("--review") + 1]
    conv = make_converter(DICT_DIR)
    ui = ts_strings()
    texts = []
    seen = set()
    for s in ui + rust_strings() + EXTRA_CORPUS.split():
        if s not in seen:
            seen.add(s)
            texts.append(s)
    print("corpus strings: %d (UI %d)" % (len(texts), len(ui)))

    # final-stage character map: Taiwan variants, then custom characters
    final_chars = {}
    for k, v in conv.tw_vars.items():
        v2 = "".join(conv.custom_chars.get(c, c) for c in v)
        if v2 != k:
            final_chars[k] = v2
    for k, v in conv.custom_chars.items():
        if k not in final_chars and v != k:
            final_chars[k] = v
    assert all(len(k) == 1 and len(v) == 1 for k, v in final_chars.items())

    def custom(s):
        return "".join(conv.custom_chars.get(c, c) for c in s)

    used_p1, used_p2, ref, uses = {}, {}, {}, {}
    for s in texts:
        out, ks = [], set()
        for src, mid, is_phrase in conv.stage1_segments(s):
            if is_phrase:
                used_p1[src] = mid
                ks.add(src)
            i, seg = 0, []
            while i < len(mid):
                m = conv._p2.match(mid, i) or conv._p2v.match(mid, i)
                if m:
                    used_p2[m[0]] = custom(m[1])
                    seg.append(m[1])
                    i += len(m[0])
                else:
                    seg.append(conv.tw_vars.get(mid[i], mid[i]))
                    i += 1
            out.append(custom("".join(seg)))
        ref[s] = "".join(out)
        assert ref[s] == conv.convert(s)
        uses[s] = ks

    # every single-character rule is shipped (BMP only)
    cmap = {}
    for c, v in conv.st_chars.items():
        if v != c and len(c) == 1 and len(v) == 1 and ord(c) < 0x10000 and ord(v) < 0x10000:
            cmap[c] = v
    s_only = sorted(c for c in cmap if not is_big5(c))
    ambiguous = sorted(c for c in cmap if is_big5(c))

    def make_runtime(p1, p2):
        P1 = PrefixDict({k: v for k, v in p1.items() if len(k) > 1})
        P2 = PrefixDict({k: v for k, v in p2.items() if len(k) > 1})

        def two(g):
            o, i = [], 0
            while i < len(g):
                m = P2.match(g, i) if P2.d else None
                if m:
                    o.append(m[1])
                    i += len(m[0])
                else:
                    o.append(final_chars.get(g[i], g[i]))
                    i += 1
            return "".join(o)

        def run(s):
            o, r, i = [], [], 0
            while i < len(s):
                m = P1.match(s, i) if P1.d else None
                if m:
                    if r:
                        o.append(two("".join(r)))
                        r = []
                    o.append(two(m[1]))
                    i += len(m[0])
                else:
                    r.append(cmap.get(s[i], s[i]))
                    i += 1
            if r:
                o.append(two("".join(r)))
            return "".join(o)

        return run

    def charwise(k):
        return "".join(conv.st_chars.get(c, c) for c in k)

    p2 = {k: v for k, v in used_p2.items() if k != v}
    p2_identity = {k: v for k, v in used_p2.items() if k == v}
    p1 = {k: v for k, v in used_p1.items() if charwise(k) != v}
    redundant = {k: v for k, v in used_p1.items() if charwise(k) == v}
    for _ in range(40):
        run = make_runtime(p1, p2)
        bad = [s for s in texts if run(s) != ref[s]]
        if not bad:
            break
        added = 0
        for s in bad:
            for k in uses[s]:
                if k in redundant and k not in p1:
                    p1[k] = redundant[k]
                    added += 1
        if not added:
            for k, v in p2_identity.items():
                if k not in p2:
                    p2[k] = v
                    added += 1
        if not added:
            for s in bad[:10]:
                print("UNRESOLVED:", repr(s[:60]), "->", repr(run(s)[:60]), "!=", repr(ref[s][:60]))
            raise SystemExit("reduced tables cannot reproduce the reference conversion")
    run = make_runtime(p1, p2)
    assert all(run(s) == ref[s] for s in texts)
    print("tables: chars %d (simplified-only %d), stage-1 phrases %d, stage-2 phrases %d, variants %d" % (
        len(cmap), len(s_only), len(p1), len(p2), len(final_chars)))

    def enc(d):
        parts = []
        for k in sorted(d, key=lambda x: (-len(x), x)):
            v = d[k]
            for ch in '|="\\\n':
                assert ch not in k and ch not in v, (k, v)
            parts.append(k if k == v else k + "=" + v)
        return "|".join(parts)

    S = "".join(s_only) + "".join(ambiguous)
    T = "".join(cmap[c] for c in s_only) + "".join(cmap[c] for c in ambiguous)
    A = "".join(final_chars.keys())
    B = "".join(final_chars.values())
    assert len(S) == len(T) and len(A) == len(B)
    for blob in (S, T, A, B):
        assert '"' not in blob and "\\" not in blob

    ts = TEMPLATE
    for key, val in (("@@S@@", S), ("@@T@@", T), ("@@A@@", A), ("@@B@@", B),
                     ("@@N@@", str(len(s_only))), ("@@P1@@", enc(p1)), ("@@P2@@", enc(p2))):
        assert key in ts
        ts = ts.replace(key, val)
    with open(OUT_TS, "w", encoding="utf-8", newline="\n") as f:
        f.write(ts)
    print("wrote %s (%d bytes)" % (os.path.relpath(OUT_TS, ROOT), len(ts.encode("utf-8"))))

    # cross-check the generated TypeScript itself (not just the Python model of it)
    cases_path = os.path.join(HERE, ".verify-cases.json")
    with open(cases_path, "w", encoding="utf-8", newline="\n") as f:
        json.dump([[s, ref[s]] for s in texts], f, ensure_ascii=False)
    try:
        subprocess.run(["node", os.path.join(HERE, "verify.mjs"), cases_path], check=True)
    finally:
        os.remove(cases_path)
    if review_path:
        ui_set = set(ui)

        def flat(text):
            return text.replace("\n", "\\n").replace("\t", " ")

        with open(review_path, "w", encoding="utf-8", newline="\n") as f:
            for s in texts:
                f.write("%s\t%s\t%s\n" % ("ui" if s in ui_set else "backend", flat(s), flat(ref[s])))
        print("review table:", review_path)


TEMPLATE = '''// GENERATED by scripts/zh-tw/build.py — do not edit by hand.
// Simplified Chinese -> Traditional Chinese (Taiwan wording) at run time.
// Conversion data derives from OpenCC (Apache-2.0) plus the overrides in scripts/zh-tw/tw_config.py.

const SIMPLIFIED = "@@S@@";
const TRADITIONAL = "@@T@@";
// The first SIMPLIFIED_ONLY characters of SIMPLIFIED never occur in Traditional text.
const SIMPLIFIED_ONLY = @@N@@;
const VARIANT_FROM = "@@A@@";
const VARIANT_TO = "@@B@@";
// "key=value" pairs joined by "|"; a bare key maps to itself.
const PHRASES_ST = "@@P1@@";
const PHRASES_TW = "@@P2@@";

const charMap = new Map<string, string>();
const simplifiedOnly = new Set<string>();
const variantMap = new Map<string, string>();
const phrasesSt = new Map<string, string>();
const phrasesTw = new Map<string, string>();
const cache = new Map<string, string>();

function loadPhrases(target: Map<string, string>, data: string): number {
  let longest = 1;
  if (!data) return longest;
  for (const entry of data.split("|")) {
    const eq = entry.indexOf("=");
    const key = eq < 0 ? entry : entry.slice(0, eq);
    target.set(key, eq < 0 ? entry : entry.slice(eq + 1));
    if (key.length > longest) longest = key.length;
  }
  return longest;
}

for (let i = 0; i < SIMPLIFIED.length; i++) {
  charMap.set(SIMPLIFIED[i], TRADITIONAL[i]);
  if (i < SIMPLIFIED_ONLY) simplifiedOnly.add(SIMPLIFIED[i]);
}
for (let i = 0; i < VARIANT_FROM.length; i++) variantMap.set(VARIANT_FROM[i], VARIANT_TO[i]);
const maxSt = loadPhrases(phrasesSt, PHRASES_ST);
const maxTw = loadPhrases(phrasesTw, PHRASES_TW);

// Taiwan wording + variant characters, applied to one already-Traditional segment.
function localize(segment: string): string {
  let out = "";
  let i = 0;
  const n = segment.length;
  while (i < n) {
    let len = Math.min(maxTw, n - i);
    let hit: string | undefined;
    for (; len > 1; len--) {
      hit = phrasesTw.get(segment.slice(i, i + len));
      if (hit !== undefined) break;
    }
    if (hit !== undefined && len > 1) {
      out += hit;
      i += len;
    } else {
      const ch = segment[i++];
      out += variantMap.get(ch) ?? ch;
    }
  }
  return out;
}

// Forward maximum matching, the same segmentation OpenCC uses.
function convert(source: string): string {
  let out = "";
  let run = "";
  let i = 0;
  const n = source.length;
  while (i < n) {
    let len = Math.min(maxSt, n - i);
    let hit: string | undefined;
    for (; len > 1; len--) {
      hit = phrasesSt.get(source.slice(i, i + len));
      if (hit !== undefined) break;
    }
    if (hit !== undefined && len > 1) {
      if (run) {
        out += localize(run);
        run = "";
      }
      out += localize(hit);
      i += len;
    } else {
      const ch = source[i++];
      run += charMap.get(ch) ?? ch;
    }
  }
  if (run) out += localize(run);
  return out;
}

const CJK_RE = /[\\u3400-\\u9fff]/;

/** Convert app-authored Simplified Chinese text to Traditional Chinese (Taiwan). */
export function toTraditional(source: string): string {
  if (typeof source !== "string" || !CJK_RE.test(source)) return source;
  let result = cache.get(source);
  if (result === undefined) {
    if (cache.size > 5000) cache.clear();
    result = convert(source);
    cache.set(source, result);
  }
  return result;
}

/** True when the text contains at least one character that only exists in Simplified Chinese. */
export function hasSimplifiedOnly(text: string): boolean {
  for (let i = 0; i < text.length; i++) {
    if (simplifiedOnly.has(text[i])) return true;
  }
  return false;
}
'''

if __name__ == "__main__":
    main()
