// Load static names once, before editing. No command line or generator runs here.
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';
import { createHash } from 'node:crypto';

const read = name => readFileSync(new URL(`../../specs/${name}`, import.meta.url));
const index = JSON.parse(read('manifest.json'));
const archive = read('specs.bin');
for (const command of ['git', 'npm', 'pnpm', 'cargo']) {
  const [offset, size, length, digest] = index[`${command}.js`];
  const source = inflateSync(archive.subarray(offset, offset + size), { maxOutputLength: length });
  if (createHash('sha256').update(source).digest('hex') !== digest) throw Error(command);
  const { default: spec } = await import(`data:text/javascript;base64,${source.toString('base64')}`);
  const names = spec.subcommands.flatMap(item => item.name).filter(name => /^[a-z0-9][a-z0-9-]*$/.test(name));
  console.log(command, ...new Set(names));
}
