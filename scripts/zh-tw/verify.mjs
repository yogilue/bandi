// Checks the generated run-time converter (src/locales/zh-TW.ts) against the reference
// conversion of every known string. Called by build.py; can also be run by hand:
//   node scripts/zh-tw/verify.mjs <cases.json>      (cases = [[source, expected], ...])
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import ts from "typescript";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..", "..");
const casesPath = process.argv[2];
if (!casesPath) {
  console.error("usage: node scripts/zh-tw/verify.mjs <cases.json>");
  process.exit(2);
}

const source = fs.readFileSync(path.join(root, "src", "locales", "zh-TW.ts"), "utf8");
const compiled = ts.transpileModule(source, {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2020 },
}).outputText;
const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "zh-tw-verify-"));
const tmpFile = path.join(tmpDir, "zh-TW.mjs");
fs.writeFileSync(tmpFile, compiled);

let failures = 0;
try {
  const { toTraditional, hasSimplifiedOnly } = await import(pathToFileURL(tmpFile).href);
  const cases = JSON.parse(fs.readFileSync(casesPath, "utf8"));
  for (const [input, expected] of cases) {
    const got = toTraditional(input);
    if (got !== expected) {
      if (failures < 10) {
        console.error("MISMATCH", JSON.stringify(input.slice(0, 60)));
        console.error("   got     ", JSON.stringify(got.slice(0, 60)));
        console.error("   expected", JSON.stringify(expected.slice(0, 60)));
      }
      failures += 1;
    }
  }
  const expectEqual = (actual, wanted, label) => {
    if (actual !== wanted) {
      console.error("FAIL", label, JSON.stringify(actual), "!=", JSON.stringify(wanted));
      failures += 1;
    }
  };
  expectEqual(toTraditional("界面语言"), "介面語言", "basic conversion");
  expectEqual(toTraditional("已从云端拉取并合并"), "已從雲端拉取並合併", "segmentation override");
  expectEqual(toTraditional("二维码已过期"), "QR碼已過期", "wording override");
  expectEqual(toTraditional("Hello 123"), "Hello 123", "non-Chinese text is untouched");
  expectEqual(toTraditional(""), "", "empty string");
  expectEqual(hasSimplifiedOnly("额度已用尽"), true, "Simplified text is detected");
  expectEqual(hasSimplifiedOnly("每週上限會於 12月21日 重設"), false, "Traditional text is not");
  expectEqual(hasSimplifiedOnly("干擾後台里的表面"), false, "characters shared by both scripts do not count");
  expectEqual(hasSimplifiedOnly("plain ASCII"), false, "ASCII text is not");
  console.log(`zh-TW run-time check: ${cases.length} strings, ${failures} problems`);
} finally {
  fs.rmSync(tmpDir, { recursive: true, force: true });
}
process.exit(failures ? 1 : 0);
