import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const run = (command, args) => execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
const temporary = process.env.RUNNER_TEMP;
const keychain = temporary && join(temporary, 'beluga-signing.keychain-db');
try {
  const command = process.argv[2];
  if (command === 'helper') {
    const config = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'), 'utf8'));
    const identity = process.env.APPLE_SIGNING_IDENTITY;
    if (!identity?.startsWith('Developer ID Application:')) throw new Error('missing identity');
    const helper = join(root, 'target/release/beluga-term');
    run('/usr/bin/codesign', ['--force', '--sign', identity, '--options', 'runtime', '--timestamp', '--identifier', `${config.identifier}.term`, helper]);
    run('/usr/bin/codesign', ['--verify', '--strict', helper]);
    console.log('最终 release 终端组件签名通过。');
  } else if (command === 'setup') {
    if (!temporary || !process.env.GITHUB_ENV || !process.env.APPLE_CERTIFICATE || !process.env.APPLE_CERTIFICATE_PASSWORD) throw new Error('missing CI signing configuration');
    if (existsSync(keychain)) throw new Error('keychain already exists');
    const certificate = join(temporary, 'beluga-signing.p12');
    const password = randomBytes(32).toString('hex');
    try {
      writeFileSync(certificate, Buffer.from(process.env.APPLE_CERTIFICATE, 'base64'), { mode: 0o600 });
      run('/usr/bin/security', ['create-keychain', '-p', password, keychain]);
      run('/usr/bin/security', ['set-keychain-settings', '-lut', '21600', keychain]);
      run('/usr/bin/security', ['unlock-keychain', '-p', password, keychain]);
      run('/usr/bin/security', ['import', certificate, '-k', keychain, '-P', process.env.APPLE_CERTIFICATE_PASSWORD, '-T', '/usr/bin/codesign']);
      run('/usr/bin/security', ['set-key-partition-list', '-S', 'apple-tool:,apple:,codesign:', '-s', '-k', password, keychain]);
      const previous = [...run('/usr/bin/security', ['list-keychains', '-d', 'user']).matchAll(/"([^"]+)"/g)].map((match) => match[1]);
      run('/usr/bin/security', ['list-keychains', '-d', 'user', '-s', ...previous, keychain]);
      const identities = run('/usr/bin/security', ['find-identity', '-v', '-p', 'codesigning', keychain]);
      if (!identities.includes(`"${process.env.APPLE_SIGNING_IDENTITY}"`)) throw new Error('identity mismatch');
      if (process.env.APPLE_API_KEY_CONTENT) {
        const path = join(temporary, 'beluga-notary-key.p8');
        writeFileSync(path, process.env.APPLE_API_KEY_CONTENT, { mode: 0o600 });
        writeFileSync(process.env.GITHUB_ENV, `APPLE_API_KEY_PATH=${path}\n`, { flag: 'a' });
      }
    } finally { rmSync(certificate, { force: true }); }
    console.log('已在本次 runner 的临时钥匙串导入发行身份；没有输出凭据。');
  } else if (command === 'cleanup') {
    if (!temporary) throw new Error('missing runner temporary directory');
    if (existsSync(keychain)) run('/usr/bin/security', ['delete-keychain', keychain]);
    rmSync(join(temporary, 'beluga-notary-key.p8'), { force: true });
    rmSync(join(temporary, 'beluga-signing.p12'), { force: true });
  } else throw new Error('unknown command');
} catch {
  // Subprocess errors can contain secret argv. Do not print the Error object.
  console.error('签名环境操作失败。请核对证书、密码与 Developer ID 身份；凭据未打印。');
  process.exitCode = 1;
}
