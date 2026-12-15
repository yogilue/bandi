#!/usr/bin/env python3
"""Reference Simplified -> Traditional (Taiwan phrases) converter.

Re-implements the OpenCC `s2twp` pipeline (mmseg segmentation + conversion chain) directly on
the OpenCC text dictionaries, plus a small set of app-specific Taiwan wording overrides.

    from tw_convert import Converter
    conv = Converter("scripts/zh-tw/opencc-data")
    conv.convert("简体中文")
"""
import os


def load_dict(path):
    d = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line or line.startswith("#"):
                continue
            if "\t" not in line:
                continue
            key, vals = line.split("\t", 1)
            vals = vals.split(" ")
            if key and vals and vals[0]:
                d[key] = vals[0]
    return d


def max_key_len(d):
    return max((len(k) for k in d), default=0)


class PrefixDict:
    """Longest-prefix matcher over a plain dict."""

    def __init__(self, d):
        self.d = d
        self.maxlen = max_key_len(d)
        self.first = set(k[0] for k in d)

    def match(self, s, i):
        """Return (key, value) for the longest key that is a prefix of s[i:], else None."""
        if s[i] not in self.first:
            return None
        for L in range(min(self.maxlen, len(s) - i), 0, -1):
            k = s[i:i + L]
            v = self.d.get(k)
            if v is not None:
                return k, v
        return None


# App-specific wording: applied in the Taiwan-phrase stage (keys are OpenCC-standard Traditional).
CUSTOM_TW_PHRASES = {}
# Character-level overrides applied at the very end (after Taiwan variants).
CUSTOM_TW_CHARS = {}


class Converter:
    def __init__(self, dict_dir, custom_phrases=None, custom_chars=None, st_char_overrides=None):
        j = lambda n: os.path.join(dict_dir, n)
        self.st_phrases = load_dict(j("STPhrases.txt"))
        self.st_chars = load_dict(j("STCharacters.txt"))
        if st_char_overrides:
            self.st_chars.update(st_char_overrides)
        self.tw_phrases = load_dict(j("TWPhrases.txt"))
        self.tw_var_phrases = load_dict(j("TWVariantsPhrases.txt"))
        self.tw_vars = load_dict(j("TWVariants.txt"))
        self.ts_phrases = load_dict(j("TSPhrases.txt"))
        self.ts_chars = load_dict(j("TSCharacters.txt"))
        self.custom_phrases = dict(CUSTOM_TW_PHRASES)
        if custom_phrases:
            self.custom_phrases.update(custom_phrases)
        self.custom_chars = dict(CUSTOM_TW_CHARS)
        if custom_chars:
            self.custom_chars.update(custom_chars)

        # STPhrases_GeneratedFromRegionalPhrases: simplified projection (len >= 3) of regional keys
        self._ts_p = PrefixDict(self.ts_phrases)
        self.generated = {}
        for key in list(self.tw_phrases) + list(self.custom_phrases):
            simp = self.t2s(key)
            if len(simp) >= 3 and simp not in self.st_phrases:
                self.generated.setdefault(simp, key)

        seg = dict(self.generated)
        seg.update(self.st_phrases)  # STPhrases wins on identical keys
        self.stage1_phrases = seg
        self._p1 = PrefixDict(seg)
        # stage 2: short-circuit group [custom, TWPhrases, TWVariantsPhrases, TWVariants]
        tw = dict(self.tw_phrases)
        tw.update(self.custom_phrases)
        self.stage2_phrases = tw
        self._p2 = PrefixDict(tw)
        self._p2v = PrefixDict(self.tw_var_phrases)

    # --- helpers -------------------------------------------------------
    def t2s(self, s):
        out = []
        i = 0
        while i < len(s):
            m = self._ts_p.match(s, i)
            if m:
                out.append(m[1])
                i += len(m[0])
            else:
                out.append(self.ts_chars.get(s[i], s[i]))
                i += 1
        return "".join(out)

    def stage1_segments(self, s):
        """mmseg + ST conversion. Returns list of (source, converted, is_phrase)."""
        segs = []
        buf_src, buf_out = [], []

        def flush():
            if buf_src:
                segs.append(("".join(buf_src), "".join(buf_out), False))
                buf_src.clear()
                buf_out.clear()

        i = 0
        n = len(s)
        while i < n:
            m = self._p1.match(s, i)
            if m:
                flush()
                segs.append((m[0], m[1], True))
                i += len(m[0])
            else:
                ch = s[i]
                buf_src.append(ch)
                buf_out.append(self.st_chars.get(ch, ch))
                i += 1
        flush()
        return segs

    def stage2(self, seg):
        out = []
        i = 0
        n = len(seg)
        while i < n:
            m = self._p2.match(seg, i)
            if m:
                out.append(m[1])
                i += len(m[0])
                continue
            m = self._p2v.match(seg, i)
            if m:
                out.append(m[1])
                i += len(m[0])
                continue
            ch = seg[i]
            out.append(self.tw_vars.get(ch, ch))
            i += 1
        res = "".join(out)
        if self.custom_chars:
            res = "".join(self.custom_chars.get(c, c) for c in res)
        return res

    def convert(self, s):
        return "".join(self.stage2(conv) for _src, conv, _p in self.stage1_segments(s))
