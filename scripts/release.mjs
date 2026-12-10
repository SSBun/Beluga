import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const repository = 'SSBun/Beluga';
const architectures = ['aarch64', 'x86_64'];
const run = (command, args, capture = false) => execFileSync(command, args, { cwd: root, encoding: 'utf8', stdio: capture ? ['ignore', 'pipe', 'pipe'] : 'inherit' });
const json = (path) => JSON.parse(readFileSync(path, 'utf8'));
const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex');
const fail = (message) => { throw new Error(message); };
const stableVersion = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const distribution = { codeSigning: 'ad-hoc', notarized: false };
const distributionNotice = '分发限制：此版本使用 ad-hoc 签名，未经 Apple 公证。首次打开可能需要在系统设置的“隐私与安全”中手动允许；升级后辅助功能权限可能需要重新授权。Tauri 更新签名验证不等于 Apple 公证。';
function verifyDistribution(value) {
  if (value?.codeSigning !== 'ad-hoc' || value?.notarized !== false || Object.keys(value).length !== 2) fail('分发模式元数据必须明确为 ad-hoc／未公证。');
}

function info() {
  const config = json(join(root, 'src-tauri/tauri.conf.json'));
  const version = config.version;
  if (typeof version !== 'string' || !stableVersion.test(version)) fail('应用版本必须为稳定 SemVer。');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/\[workspace\.package\]([\s\S]*?)(?=\n\[|$)/)?.[1].match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  const lock = readFileSync(join(root, 'Cargo.lock'), 'utf8').match(/\[\[package\]\]\nname = "beluga"\nversion = "([^"]+)"/)?.[1];
  if (cargo !== version || json(join(root, 'package.json')).version !== version || lock !== version) fail('Cargo、Cargo.lock、package.json 与 Tauri 版本不一致。');
  const build = config.bundle.macOS.bundleVersion;
  if (typeof build !== 'string' || !/^[1-9]\d*$/.test(build)) fail('macOS 构建号必须为独立正整数。');
  const publicKey = readFileSync(join(root, 'src-tauri/updater.pub'), 'utf8').trim();
  const updater = config.plugins.updater;
  if (updater.pubkey !== publicKey || updater.requireSignedVersion !== true || JSON.stringify(updater.endpoints) !== JSON.stringify([`https://github.com/${repository}/releases/latest/download/latest.json`])) fail('客户端更新公钥、版本签名约束或 endpoint 不正确。');
  const changelog = readFileSync(join(root, 'CHANGELOG.md'), 'utf8');
  const section = changelog.split(new RegExp(`^## \\[${version.replaceAll('.', '\\.')}\\] - \\d{4}-\\d{2}-\\d{2}\\s*$`, 'm'));
  if (section.length !== 2) fail('CHANGELOG 缺少当前版本的唯一条目。');
  const changes = section[1].split(/^## \[/m)[0].trim().replace(/^###\s+/gm, '');
  if (!changes) fail('当前版本更新说明为空。');
  const notes = `${distributionNotice}\n\n${changes}`;
  const commit = run('git', ['rev-parse', 'HEAD'], true).trim();
  const tag = `v${version}`;
  if (process.env.RELEASE_TAG) {
    if (process.env.RELEASE_TAG !== tag) fail('标签与应用版本不一致。');
    if (run('git', ['rev-parse', `${tag}^{commit}`], true).trim() !== commit) fail('当前 checkout 不是标签指向的提交。');
    if (process.env.GITHUB_SHA && process.env.GITHUB_SHA !== commit) fail('工作流提交与源码提交不一致。');
  }
  return { version, build, commit, tag, notes, distribution, pub_date: run('git', ['show', '-s', '--format=%cI', 'HEAD'], true).trim() };
}

function check() {
  const value = info();
  mkdirSync(join(root, 'target'), { recursive: true });
  writeFileSync(join(root, 'target/release-info.json'), JSON.stringify(value, null, 2) + '\n');
  writeFileSync(join(root, 'target/release-notes.txt'), value.notes + '\n');
  console.log(`版本配置通过：${value.tag}，构建号 ${value.build}。`);
  return value;
}

function preflight() {
  const value = check();
  if (process.env.GITHUB_REPOSITORY !== repository) fail('发行仅允许在 SSBun/Beluga 运行。');
  if (!process.env.TAURI_SIGNING_PRIVATE_KEY?.trim()) fail('缺少 TAURI_SIGNING_PRIVATE_KEY，不会创建或公开 Release。');
  console.log(`${value.tag} 更新签名密钥已配置；发行模式为 ad-hoc／未公证，不需要 Apple 凭据。`);
}

function allFiles(directory) {
  return readdirSync(directory).flatMap((name) => {
    const path = join(directory, name);
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) fail('发行目录不允许符号链接。');
    return stat.isDirectory() ? allFiles(path) : [path];
  });
}

function verify(directory) {
  const value = info();
  const files = allFiles(directory);
  const records = files.filter((path) => basename(path) === 'build-info.json');
  if (records.length !== architectures.length) fail('必须提供 Apple Silicon 和 Intel 两份构建元数据。');
  const platforms = {};
  const assets = [];
  for (const record of records) {
    const metadata = json(record);
    const { arch } = metadata;
    verifyDistribution(metadata.distribution);
    if (!architectures.includes(arch) || platforms[`darwin-${arch}`]) fail('架构缺失、重复或未知。');
    if (metadata.version !== value.version || metadata.build !== value.build || metadata.commit !== value.commit) fail('发行版本、构建号或源码提交不匹配。');
    const dir = dirname(record);
    const archive = `Beluga_${value.version}_${arch}.app.tar.gz`;
    const installer = `Beluga_${value.version}_${arch}.zip`;
    const expected = [archive, `${archive}.sig`, `${archive}.sha256`, installer, `${installer}.sha256`].sort();
    if (JSON.stringify(Object.keys(metadata.files ?? {}).sort()) !== JSON.stringify(expected)) fail('构建资产集合不完整。');
    for (const name of expected) {
      const path = join(dir, name);
      const entry = metadata.files[name];
      if (!existsSync(path) || lstatSync(path).size !== entry.size || sha256(path) !== entry.sha256) fail(`归档完整性检查失败：${name}`);
      assets.push(path);
    }
    for (const name of [archive, installer]) {
      if (readFileSync(join(dir, `${name}.sha256`), 'utf8').trim() !== `${sha256(join(dir, name))}  ${name}`) fail('校验文件与归档不匹配。');
    }
    const manifest = json(join(dir, 'latest.json'));
    verifyDistribution(manifest.distribution);
    if (manifest.version !== value.version || manifest.notes !== value.notes || manifest.pub_date !== value.pub_date || Object.keys(manifest.platforms).length !== 1) fail('架构清单的版本、说明或发布日期不一致。');
    const platform = manifest.platforms[`darwin-${arch}`];
    if (!platform || platform.url !== `https://github.com/${repository}/releases/download/${value.tag}/${archive}` || platform.signature !== readFileSync(join(dir, `${archive}.sig`), 'utf8').trim()) fail('更新下载地址或签名不正确。');
    run('cargo', ['run', '--release', '--locked', '-p', 'beluga-update-verifier', '--', 'src-tauri/updater.pub', join(dir, `${archive}.sig`), join(dir, archive), value.version]);
    platforms[`darwin-${arch}`] = platform;
  }
  const merged = join(root, 'target/publish/latest.json');
  mkdirSync(dirname(merged), { recursive: true });
  writeFileSync(merged, JSON.stringify({ version: value.version, notes: value.notes, pub_date: value.pub_date, distribution, platforms }, null, 2) + '\n');
  assets.push(merged);
  console.log('双架构产物、源码提交、摘要、更新签名和统一清单检查通过。');
  return { value, assets };
}

function releaseById(id) {
  if (!/^[1-9]\d*$/.test(String(id))) fail('远端 Release ID 无效。');
  return JSON.parse(run('gh', ['api', '--header', 'Cache-Control: no-cache', `repos/${repository}/releases/${id}`], true));
}

function releaseByTag(tag) {
  // Listing is only for resuming an existing release; newly created drafts use the POST response.
  const id = run('gh', ['api', '--paginate', `repos/${repository}/releases?per_page=100`, '--jq', `.[] | select(.tag_name == ${JSON.stringify(tag)}) | .id`], true).trim();
  if (!id) return null;
  if (!/^[1-9]\d*$/.test(id)) fail('同一标签存在多份 Release，拒绝自动选择或覆盖。');
  return releaseById(id);
}

function createDraft(value) {
  const ref = `refs/tags/${value.tag}`;
  const remote = run('git', ['ls-remote', '--exit-code', `https://github.com/${repository}.git`, ref, `${ref}^{}`], true);
  const refs = remote.trim().split('\n').map((line) => line.split(/\s+/));
  const peeled = refs.find(([, name]) => name === `${ref}^{}`);
  const commit = (peeled ?? refs.find(([, name]) => name === ref))?.[0];
  if (commit !== value.commit) fail('远端标签不存在或与构建源码提交不一致。');
  const payload = join(root, 'target/release-create.json');
  writeFileSync(payload, JSON.stringify({
    tag_name: value.tag,
    target_commitish: value.commit,
    name: `Beluga ${value.version} (ad-hoc, not notarized)`,
    body: value.notes,
    draft: true,
    prerelease: false,
    make_latest: 'false',
  }));
  return JSON.parse(run('gh', ['api', '--method', 'POST', `repos/${repository}/releases`, '--input', payload], true));
}

function compareVersions(left, right) {
  if (!stableVersion.test(right)) fail('远端 latest 版本格式无效，拒绝自动改变稳定更新源。');
  const a = left.split('.').map(BigInt), b = right.split('.').map(BigInt);
  for (let i = 0; i < 3; i++) { if (a[i] !== b[i]) return a[i] > b[i] ? 1 : -1; }
  return 0;
}

async function publicDownload(url, path) {
  for (let attempt = 0; attempt < 5; attempt++) {
    const response = await fetch(url, { signal: AbortSignal.timeout(120000), headers: { 'Cache-Control': 'no-cache' } });
    if (response.ok) { writeFileSync(path, Buffer.from(await response.arrayBuffer())); return; }
    if (response.status !== 404 || attempt === 4) fail(`公开下载失败：HTTP ${response.status}，${url}`);
    await new Promise((resolve) => setTimeout(resolve, 3000));
  }
}

async function publish(directory) {
  if (!process.env.RELEASE_TAG || process.env.GITHUB_REPOSITORY !== repository) fail('发布需要正确的版本标签与仓库环境。');
  const { value, assets } = verify(directory);
  const existing = releaseByTag(value.tag);
  if (existing && !existing.draft) fail('该版本已公开；不会覆盖归档、重签或移动 tag，请发布新的修复版本。');
  let latest;
  try { latest = JSON.parse(run('gh', ['api', `repos/${repository}/releases/latest`], true)); }
  catch (error) { if (!String(error.stderr).includes('HTTP 404')) throw error; }
  if (latest && compareVersions(value.version, latest.tag_name.replace(/^v/, '')) <= 0) fail('新版本必须高于当前稳定 Release，防止 latest 回退。');
  const draft = existing ?? createDraft(value);
  if (!draft?.draft || draft.prerelease || draft.tag_name !== value.tag) fail('远端 draft Release 状态不正确。');
  const expectedNames = assets.map((path) => basename(path));
  if (draft.assets.some((asset) => !expectedNames.includes(asset.name))) fail('Draft 包含未知资产，拒绝覆盖。');
  const temporary = mkdtempSync(join(tmpdir(), 'beluga-release-'));
  try {
    for (const path of assets) {
      const name = basename(path);
      const remote = draft.assets.find((asset) => asset.name === name);
      if (remote) {
        const saved = join(temporary, name);
        run('gh', ['release', 'download', value.tag, '--repo', repository, '--pattern', name, '--dir', temporary]);
        if (remote.size !== lstatSync(path).size || sha256(saved) !== sha256(path)) fail(`Draft 资产与当前构建不同：${name}。请使用新修复版本或处理旧 draft，不会 clobber。`);
      } else run('gh', ['release', 'upload', value.tag, path, '--repo', repository]);
    }
    const verified = releaseById(draft.id);
    if (verified.assets.length !== assets.length) fail('远端资产数量不一致。');
    const remoteDir = join(temporary, 'downloaded');
    mkdirSync(remoteDir);
    run('gh', ['release', 'download', value.tag, '--repo', repository, '--dir', remoteDir]);
    for (const path of assets) {
      const remote = join(remoteDir, basename(path));
      if (!existsSync(remote) || lstatSync(remote).size !== lstatSync(path).size || sha256(remote) !== sha256(path)) fail('远端资产独立下载校验失败，不公开更新。');
    }
    for (const arch of architectures) {
      const archive = join(remoteDir, `Beluga_${value.version}_${arch}.app.tar.gz`);
      run('cargo', ['run', '--release', '--locked', '-p', 'beluga-update-verifier', '--', 'src-tauri/updater.pub', `${archive}.sig`, archive, value.version]);
    }
    run('gh', ['release', 'edit', value.tag, '--repo', repository, '--draft=false', '--latest']);
    const published = releaseById(draft.id);
    if (!published || published.draft || published.prerelease) fail('Release 未成功公开。');
    const publicDir = join(temporary, 'public');
    mkdirSync(publicDir);
    for (const path of assets) {
      await publicDownload(`https://github.com/${repository}/releases/download/${value.tag}/${basename(path)}`, join(publicDir, basename(path)));
      if (sha256(join(publicDir, basename(path))) !== sha256(path)) fail('公开下载字节与已核对产物不同。');
    }
    const endpoint = join(temporary, 'latest.json');
    await publicDownload(`https://github.com/${repository}/releases/latest/download/latest.json`, endpoint);
    if (sha256(endpoint) !== sha256(join(root, 'target/publish/latest.json'))) fail('客户端固定 endpoint 未指向本次清单。');
    if (process.env.GITHUB_STEP_SUMMARY) writeFileSync(process.env.GITHUB_STEP_SUMMARY, `## Beluga ${value.version}\n\n发布与公开下载检查通过：https://github.com/${repository}/releases/tag/${value.tag}\n\n两个 CPU 架构的归档、完整 Tauri 更新签名、摘要和固定更新清单均已核对。App 为 ad-hoc 签名，未经 Apple 公证；首次打开和辅助功能权限可能需要手动处理。真实客户端 A → B 升级仍需单独验收。\n`, { flag: 'a' });
  } finally { rmSync(temporary, { recursive: true, force: true }); }
}

try {
  const [command, directory = 'artifacts'] = process.argv.slice(2);
  if (command === 'check') check();
  else if (command === 'preflight') preflight();
  else if (command === 'verify') verify(resolve(root, directory));
  else if (command === 'publish') await publish(resolve(root, directory));
  else fail('用法：node scripts/release.mjs check|preflight|verify|publish [产物目录]');
} catch (error) {
  console.error(`发行检查失败：${error.message}`);
  process.exitCode = 1;
}
