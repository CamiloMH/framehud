#!/usr/bin/env node
/**
 * Corta un release: crea un tag git ANOTADO cuyo mensaje es la sección de
 * CHANGELOG.md de esa versión, y lo empuja — lo que dispara el workflow
 * "Build & Release", que publica el GitHub Release con esas mismas notas y
 * compila los binarios. Así el tag y el release llevan el mismo changelog.
 *
 * Uso:
 *   pnpm release v0.2.0            crea y empuja el tag
 *   pnpm release v0.2.0 --force    sobrescribe un tag existente (re-cortar)
 *
 * Antes de correrlo: mueve los cambios de "Sin publicar" a una sección
 * `## [0.2.0] - YYYY-MM-DD` en CHANGELOG.md y sube la versión en app/Cargo.toml.
 */
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const force = args.includes('--force') || args.includes('-f');
const input = (args.find((arg) => /^v?\d+\.\d+\.\d+$/.test(arg)) ?? '').trim();

if (!input) {
  console.error('Uso: pnpm release <version> [--force]   ej. pnpm release v0.2.0');
  process.exit(1);
}
const version = input.replace(/^v/, '');
const tag = `v${version}`;

// Avisa (sin bloquear) si la versión del tag no coincide con app/Cargo.toml,
// para que el binario compilado y el tag no queden desincronizados.
try {
  const cargo = readFileSync(join(ROOT, 'app', 'Cargo.toml'), 'utf8');
  const cargoVersion = cargo.match(/^\s*version\s*=\s*"([^"]+)"/m)?.[1];
  if (cargoVersion && cargoVersion !== version) {
    console.warn(
      `⚠ La versión del tag (${version}) no coincide con app/Cargo.toml (${cargoVersion}).\n` +
        '  Actualiza la versión en Cargo.toml antes de publicar para que el binario coincida.',
    );
  }
} catch {
  // Cargo.toml ausente: ignora la verificación.
}

// ¿El tag ya existe localmente?
let exists = false;
try {
  execFileSync('git', ['rev-parse', '-q', '--verify', `refs/tags/${tag}`], { stdio: 'ignore' });
  exists = true;
} catch {
  exists = false;
}
if (exists && !force) {
  console.error(`El tag ${tag} ya existe. Re-córtalo con --force para sobrescribirlo:\n  pnpm release ${tag} --force`);
  process.exit(1);
}

// Extrae la sección de CHANGELOG.md para usarla como mensaje del tag anotado.
const extractScript = fileURLToPath(new URL('./changelog-section.mjs', import.meta.url));
const notes = execFileSync('node', [extractScript, tag], { encoding: 'utf8' });

const dir = mkdtempSync(join(tmpdir(), 'release-'));
const notesFile = join(dir, 'NOTES.md');
writeFileSync(notesFile, notes);

try {
  execFileSync('git', ['tag', ...(force ? ['-f'] : []), '-a', tag, '-F', notesFile], {
    stdio: 'inherit',
    cwd: ROOT,
  });
  execFileSync('git', ['push', ...(force ? ['--force'] : []), 'origin', tag], {
    stdio: 'inherit',
    cwd: ROOT,
  });
  console.log(
    `\n✔ Release ${tag}${force ? ' (forzado)' : ''} cortado. El workflow publicará el ` +
      'GitHub Release con el changelog y los binarios.',
  );
} finally {
  rmSync(dir, { recursive: true, force: true });
}
