import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
try {
  if (process.argv[2] !== 'helper') throw new Error('用法：node scripts/prepare-signing.mjs helper');
  const config = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'), 'utf8'));
  const helper = join(root, 'target/release/beluga-term');
  execFileSync('/usr/bin/codesign', ['--force', '--sign', '-', '--options', 'runtime', '--timestamp=none', '--identifier', `${config.identifier}.term`, helper], { stdio: 'inherit' });
  execFileSync('/usr/bin/codesign', ['--verify', '--strict', helper], { stdio: 'inherit' });
  console.log('最终 release 终端组件 ad-hoc 签名通过；未使用 Apple 证书或公证。');
} catch (error) {
  console.error(`终端组件签名失败：${error.message}`);
  process.exitCode = 1;
}
