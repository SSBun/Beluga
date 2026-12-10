import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const run = (command: string, args: string[]) => execFileSync(command, args, { cwd: root, stdio: "inherit" });
function required(name: string) {
  const value = process.env[name]?.trim();
  if (!value) throw new Error(`缺少发行配置：${name}`);
  return value;
}
function https(value: string) {
  const url = new URL(value);
  if (url.protocol !== "https:" || url.username || url.password || url.search || url.hash) throw new Error("发行 URL 必须为不含凭据、查询参数或片段的 HTTPS 地址。");
  return url;
}
function digest(path: string) { return createHash("sha256").update(readFileSync(path)).digest("hex"); }
function plist(app: string, key: string) {
  return execFileSync("/usr/libexec/PlistBuddy", ["-c", `Print ${key}`, join(app, "Contents/Info.plist")], { encoding: "utf8" }).trim();
}
function verifyApp(app: string, version: string, build: string, arch: string, identity: string) {
  if (plist(app, "CFBundleShortVersionString") !== version || plist(app, "CFBundleVersion") !== build || plist(app, "CFBundleIdentifier") !== "com.ssbun.beluga") throw new Error("实际 App 的版本、构建号或标识与源码不一致。");
  for (const path of [app, join(app, "Contents/Resources/bin/beluga-term")]) {
    run("/usr/bin/codesign", ["--verify", "--strict", path]);
    const details = spawnSync("/usr/bin/codesign", ["--display", "--verbose=4", path], { encoding: "utf8" });
    if (details.status !== 0 || !details.stderr.includes(`Authority=${identity}`) || !/flags=.*\(runtime\)/.test(details.stderr) || !details.stderr.includes("Timestamp=")) throw new Error("实际签名身份、Hardened Runtime 或安全时间戳不正确。");
  }
  for (const path of [join(app, "Contents/MacOS/Beluga"), join(app, "Contents/Resources/bin/beluga-term")]) {
    const actual = execFileSync("/usr/bin/lipo", ["-archs", path], { encoding: "utf8" }).trim();
    if (actual !== (arch === "aarch64" ? "arm64" : "x86_64")) throw new Error("App 或终端组件 CPU 架构错误。");
  }
  run("/usr/bin/codesign", ["--verify", "--deep", "--strict", app]);
  run("/usr/bin/xcrun", ["stapler", "validate", app]);
  run("/usr/sbin/spctl", ["--assess", "--type", "execute", "--verbose=2", app]);
}

if (process.argv.includes("--help")) {
  console.log("构建当前 Mac 架构的正式安装 ZIP、Tauri 更新包及清单。\n使用项目已提交公钥与更新 endpoint；需要 TAURI_SIGNING_PRIVATE_KEY、APPLE_SIGNING_IDENTITY 和 Apple 公证凭据。\n必须显式传入 --notarize；会上传至 Apple，但不会自行发布 GitHub Release。详见 docs/自动更新.md。");
} else {
  if (process.platform !== "darwin") throw new Error("当前发行入口仅支持 macOS。");
  if (process.env.CARGO_TARGET_DIR || process.env.CARGO_BUILD_TARGET) throw new Error("此入口使用默认 target/release 路径，请取消自定义 Cargo target 配置。");
  run("node", ["scripts/release.mjs", "check"]);
  const info = JSON.parse(readFileSync(join(root, "target/release-info.json"), "utf8"));
  const { version, build, commit, pub_date } = info;
  const config = JSON.parse(readFileSync(join(root, "src-tauri/tauri.conf.json"), "utf8"));
  const publicKey = readFileSync(join(root, "src-tauri/updater.pub"), "utf8").trim();
  if (config.plugins.updater.pubkey !== publicKey) throw new Error("客户端公钥不一致。");
  const endpoint = https(config.plugins.updater.endpoints[0]);
  const releaseBase = https(process.env.BELUGA_RELEASE_BASE_URL ?? `https://github.com/SSBun/Beluga/releases/download/v${version}`);
  required("TAURI_SIGNING_PRIVATE_KEY");
  const identity = required("APPLE_SIGNING_IDENTITY");
  if (!identity.startsWith("Developer ID Application:")) throw new Error("正式更新包需要 Developer ID Application 签名。");
  const account = ["APPLE_ID", "APPLE_PASSWORD", "APPLE_TEAM_ID"].every((key) => Boolean(process.env[key]));
  const api = ["APPLE_API_KEY", "APPLE_API_ISSUER", "APPLE_API_KEY_PATH"].every((key) => Boolean(process.env[key]));
  if (!account && !api) throw new Error("缺少完整 Apple 公证凭据；不会生成可发布清单。");
  if (!process.argv.includes("--notarize")) throw new Error("公证会上传至 Apple；请显式传入 --notarize。");
  const arch = process.arch === "arm64" ? "aarch64" : process.arch === "x64" ? "x86_64" : undefined;
  if (!arch) throw new Error("当前 CPU 架构不受支持。");
  const output = join(root, "target/release/bundle/updater");
  rmSync(output, { recursive: true, force: true });
  run("cargo", ["build", "--release", "--locked", "-p", "beluga", "--bin", "beluga-term"]);
  const overlay = {
    build: { beforeBundleCommand: { script: "node scripts/prepare-signing.mjs helper", cwd: root } },
    bundle: {
      createUpdaterArtifacts: true,
      resources: { "../target/release/beluga-term": "bin/beluga-term" },
      macOS: { signingIdentity: identity, hardenedRuntime: true },
    },
    plugins: { updater: { pubkey: publicKey, endpoints: [endpoint.href], requireSignedVersion: true } },
  };
  run("pnpm", ["exec", "tauri", "build", "--ci", "--bundles", "app", "--config", JSON.stringify(overlay)]);
  const app = join(root, "target/release/bundle/macos/Beluga.app");
  verifyApp(app, version, build, arch, identity);
  const source = join(root, "target/release/bundle/macos/Beluga.app.tar.gz");
  const archiveName = `Beluga_${version}_${arch}.app.tar.gz`;
  const installerName = `Beluga_${version}_${arch}.zip`;
  const signature = readFileSync(`${source}.sig`, "utf8").trim();
  run("cargo", ["run", "--release", "--locked", "-p", "beluga-update-verifier", "--", "src-tauri/updater.pub", `${source}.sig`, source, version]);
  const temporary = mkdtempSync(join(tmpdir(), "beluga-archive-check-"));
  try {
    run("/usr/bin/tar", ["-xzf", source, "-C", temporary]);
    const unpacked = readdirSync(temporary).filter((name) => name.endsWith(".app"));
    if (unpacked.length !== 1) throw new Error("更新归档必须仅含一个 App。");
    verifyApp(join(temporary, unpacked[0]), version, build, arch, identity);
    mkdirSync(output, { recursive: true });
    copyFileSync(source, join(output, archiveName));
    copyFileSync(`${source}.sig`, join(output, `${archiveName}.sig`));
    run("/usr/bin/ditto", ["-c", "-k", "--sequesterRsrc", "--keepParent", app, join(output, installerName)]);
    const zipDir = join(temporary, "zip");
    mkdirSync(zipDir);
    run("/usr/bin/ditto", ["-x", "-k", join(output, installerName), zipDir]);
    verifyApp(join(zipDir, "Beluga.app"), version, build, arch, identity);
    for (const name of [archiveName, installerName]) writeFileSync(join(output, `${name}.sha256`), `${digest(join(output, name))}  ${name}\n`);
    const names = [archiveName, `${archiveName}.sig`, `${archiveName}.sha256`, installerName, `${installerName}.sha256`];
    const files = Object.fromEntries(names.map((name) => [name, { sha256: digest(join(output, name)), size: statSync(join(output, name)).size }]));
    const notes = process.env.BELUGA_UPDATE_NOTES_FILE ? readFileSync(resolve(root, process.env.BELUGA_UPDATE_NOTES_FILE), "utf8").trim() : info.notes;
    writeFileSync(join(output, "latest.json"), JSON.stringify({ version, notes, pub_date, platforms: { [`darwin-${arch}`]: { signature, url: `${releaseBase.href.replace(/\/$/, "")}/${archiveName}` } } }, null, 2) + "\n");
    writeFileSync(join(output, "build-info.json"), JSON.stringify({ version, build, commit, arch, files }, null, 2) + "\n");
    console.log(`已核对当前架构 ${arch} 的安装包、签名更新包和清单：${output}`);
  } finally { rmSync(temporary, { recursive: true, force: true }); }
}
