import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, '..');
const tokens = JSON.parse(fs.readFileSync(path.join(root, 'tokens.json'), 'utf8'));

function toKebab(s) {
  return s.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
}

function hexToArgb(hex) {
  const h = hex.replace('#', '');
  const v = h.length === 6 ? `FF${h.toUpperCase()}` : h.toUpperCase();
  return `0x${v}`;
}

function isHex(v) {
  return typeof v === 'string' && /^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/.test(v);
}

const lines = [];
lines.push('/* adjnite design tokens — generated from packages/tokens/tokens.json. Do not edit by hand. */');
lines.push(':root {');
lines.push(`  --font-display: ${tokens.font.display};`);
lines.push(`  --font-body: ${tokens.font.body};`);
lines.push(`  --font-mono: ${tokens.font.mono};`);
for (const [k, v] of Object.entries(tokens.space)) lines.push(`  --space-${k}: ${v};`);
for (const [k, v] of Object.entries(tokens.radius)) lines.push(`  --radius-${toKebab(k)}: ${v};`);
for (const [k, v] of Object.entries(tokens.shadow)) lines.push(`  --shadow-${toKebab(k)}: ${v};`);
for (const [k, v] of Object.entries(tokens.motion)) lines.push(`  --motion-${toKebab(k)}: ${v};`);
for (const [k, v] of Object.entries(tokens.layout)) lines.push(`  --layout-${toKebab(k)}: ${v};`);
for (const [k, v] of Object.entries(tokens.typeScale)) {
  lines.push(`  --type-${toKebab(k)}-size: ${v.size};`);
  lines.push(`  --type-${toKebab(k)}-line: ${v.lineHeight};`);
  lines.push(`  --type-${toKebab(k)}-tracking: ${v.tracking};`);
  lines.push(`  --type-${toKebab(k)}-weight: ${v.weight};`);
}
lines.push('}');
lines.push('');

function emitTheme(selector, theme) {
  lines.push(`${selector} {`);
  lines.push('  color-scheme: ' + (selector === ':root' ? 'light' : 'dark') + ';');
  for (const [k, v] of Object.entries(theme)) lines.push(`  --color-${toKebab(k)}: ${v};`);
  lines.push('}');
  lines.push('');
}
emitTheme(':root', tokens.color.light);
emitTheme("[data-theme='dark']", tokens.color.dark);

// also support system preference when no explicit data-theme
lines.push('@media (prefers-color-scheme: dark) {');
lines.push("  :root:not([data-theme='light']) {");
for (const [k, v] of Object.entries(tokens.color.dark)) lines.push(`    --color-${toKebab(k)}: ${v};`);
lines.push('    color-scheme: dark;');
lines.push('  }');
lines.push('}');

fs.mkdirSync(__dirname, { recursive: true });
fs.writeFileSync(path.join(__dirname, 'tokens.css'), lines.join('\n') + '\n');

// Android Kotlin
const kt = [];
kt.push('// adjnite design tokens — generated from packages/tokens/tokens.json. Do not edit by hand.');
kt.push('package tech.adjnite.tokens');
kt.push('');
kt.push('object AdjniteTokens {');
kt.push('    object Font {');
kt.push(`        const val DISPLAY = ${JSON.stringify(tokens.font.display)};`);
kt.push(`        const val BODY = ${JSON.stringify(tokens.font.body)};`);
kt.push(`        const val MONO = ${JSON.stringify(tokens.font.mono)};`);
kt.push('    }');
kt.push('    object Space {');
for (const [k, v] of Object.entries(tokens.space)) kt.push(`        const val S${k} = ${JSON.stringify(v)};`);
kt.push('    }');
kt.push('    object Radius {');
for (const [k, v] of Object.entries(tokens.radius)) kt.push(`        const val ${k.toUpperCase()} = ${JSON.stringify(v)};`);
kt.push('    }');
kt.push('    object Motion {');
for (const [k, v] of Object.entries(tokens.motion)) kt.push(`        const val ${k.toUpperCase()} = ${JSON.stringify(v)};`);
kt.push('    }');
kt.push('    object Light {');
for (const [k, v] of Object.entries(tokens.color.light)) {
  const name = k.replace(/([a-z0-9])([A-Z])/g, '$1_$2').toUpperCase();
  if (isHex(v)) kt.push(`        const val ${name}: Long = ${hexToArgb(v)}L; // ${v}`);
  else kt.push(`        const val ${name} = ${JSON.stringify(v)};`);
}
kt.push('    }');
kt.push('    object Dark {');
for (const [k, v] of Object.entries(tokens.color.dark)) {
  const name = k.replace(/([a-z0-9])([A-Z])/g, '$1_$2').toUpperCase();
  if (isHex(v)) kt.push(`        const val ${name}: Long = ${hexToArgb(v)}L; // ${v}`);
  else kt.push(`        const val ${name} = ${JSON.stringify(v)};`);
}
kt.push('    }');
kt.push('}');

const androidDir = path.join(__dirname, 'android');
fs.mkdirSync(androidDir, { recursive: true });
fs.writeFileSync(path.join(androidDir, 'AdjniteTokens.kt'), kt.join('\n') + '\n');

console.log('generated tokens.css and android/AdjniteTokens.kt');
