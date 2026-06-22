// Imprime la sección de CHANGELOG.md para una versión dada. La usan tanto el
// helper de release (mensaje del tag anotado) como el job de release en CI
// (cuerpo del GitHub Release), de modo que el tag y el release llevan las mismas
// notas.
//
// Uso: node scripts/changelog-section.mjs v0.2.0
import { readFileSync } from 'node:fs';

const raw = (process.argv[2] ?? '').trim();
const version = raw.replace(/^v/, '');

const changelog = readFileSync(new URL('../CHANGELOG.md', import.meta.url), 'utf8');
const lines = changelog.split(/\r?\n/);

const isHeading = (line) => /^##\s+\[/.test(line);

/** Devuelve las líneas del cuerpo de la primera sección cuyo heading cumple `predicate`. */
function section(predicate) {
  const start = lines.findIndex((line) => isHeading(line) && predicate(line));
  if (start === -1) {
    return null;
  }
  let end = lines.length;
  for (let i = start + 1; i < lines.length; i += 1) {
    if (isHeading(lines[i])) {
      end = i;
      break;
    }
  }
  return lines.slice(start + 1, end);
}

const body =
  section((heading) => heading.includes(`[${version}]`)) ??
  section((heading) => /\[(sin publicar|unreleased)\]/i.test(heading));

const text = (body ?? [])
  // Quita las definiciones de enlaces de referencia tipo `[0.2.0]: https://…/compare/…`.
  .filter((line) => !/^\[[^\]]+\]:\s*https?:/i.test(line))
  .join('\n')
  .trim();

process.stdout.write(text.length > 0 ? `${text}\n` : `Release ${raw || version}\n`);
