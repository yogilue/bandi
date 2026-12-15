// Collect every string / template chunk / identifier containing CJK from the TypeScript sources.
// usage: node scripts/zh-tw/extract-strings.mjs <srcDir> <out.json>
import fs from "node:fs";
import path from "node:path";
import ts from "typescript";

const [, , srcDirArg = "src", outPath = "zh-tw-strings.json"] = process.argv;
const srcDir = path.resolve(srcDirArg);
const CJK = /[㐀-鿿]/;
const found = new Set();

function scan(file) {
  const sf = ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const visit = (node) => {
    if (
      ts.isStringLiteralLike(node) ||
      ts.isTemplateHead(node) ||
      ts.isTemplateMiddle(node) ||
      ts.isTemplateTail(node)
    ) {
      if (CJK.test(node.text)) found.add(node.text);
    } else if (ts.isIdentifier(node) && CJK.test(node.text)) {
      found.add(node.text);
    }
    ts.forEachChild(node, visit);
  };
  visit(sf);
}

function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(p);
    else if (/\.tsx?$/.test(entry.name) && entry.name !== "zh-TW.ts") scan(p);
  }
}

walk(srcDir);
fs.writeFileSync(outPath, JSON.stringify([...found]));
console.log(`extracted ${found.size} CJK strings from ${srcDir}`);
