#!/usr/bin/env node
/**
 * `pnpm release [version]`
 *
 * Dispara el workflow "Build & Release" (.github/workflows/build.yml) en GitHub
 * Actions mediante la GitHub CLI (`gh`). El workflow se encarga de crear el tag
 * vX.Y.Z automáticamente, generar el changelog y compilar/adjuntar los binarios.
 *
 * - Sin argumento: usa la versión de `app/Cargo.toml` (fuente de verdad).
 * - Con argumento: `pnpm release 0.2.0` fuerza esa versión.
 *
 * Requisitos: GitHub CLI instalada y autenticada (`gh auth login`), y el repo
 * ya publicado en GitHub con el workflow en la rama por defecto.
 */
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const WORKFLOW = 'build.yml';
const BRANCH = 'main';

/** Lee la versión del paquete Rust desde app/Cargo.toml. */
function readCargoVersion() {
  const toml = readFileSync(join(ROOT, 'app', 'Cargo.toml'), 'utf8');
  const match = toml.match(/^\s*version\s*=\s*"([^"]+)"/m);
  if (!match) throw new Error('No se pudo leer la versión de app/Cargo.toml');
  return match[1];
}

function fail(message) {
  console.error(`✖ ${message}`);
  process.exit(1);
}

const rawArg = process.argv[2];
const version = (rawArg ? rawArg.replace(/^v/, '') : readCargoVersion()).trim();

if (!/^\d+\.\d+\.\d+([-+].+)?$/.test(version)) {
  fail(`Versión inválida: "${version}". Usa el formato x.y.z (ej. 0.2.0).`);
}

// Verifica que gh esté instalada y autenticada antes de intentar disparar nada.
try {
  execFileSync('gh', ['auth', 'status'], { stdio: 'ignore' });
} catch {
  fail(
    'GitHub CLI (gh) no está disponible o no has iniciado sesión.\n' +
      '  Instálala desde https://cli.github.com y corre:  gh auth login',
  );
}

console.log(`▶ Lanzando release de FrameHUD v${version}…`);

try {
  execFileSync(
    'gh',
    ['workflow', 'run', WORKFLOW, '--ref', BRANCH, '-f', `version=${version}`],
    { stdio: 'inherit', cwd: ROOT },
  );
} catch {
  fail(
    'No se pudo disparar el workflow. Verifica que el repo esté en GitHub y que\n' +
      `  el workflow "${WORKFLOW}" exista en la rama "${BRANCH}".`,
  );
}

console.log(
  `\n✔ Workflow disparado. En GitHub Actions se creará el tag v${version}, ` +
    'el changelog y los binarios (Windows .exe/.dmg).',
);
console.log('  Sigue el progreso con:  gh run watch   (o en la pestaña Actions del repo)');
