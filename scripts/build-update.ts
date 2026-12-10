import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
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
  if (url.protocol !== "https:" || url.username || url.password) throw new Error("发行 URL 必须使用 HTTPS，且不能包含凭据。");
  return url;
}

if (process.argv.includes("--help")) {
  console.log("构建当前 Mac 架构的正式更新包及 latest.json。\n需要 BELUGA_UPDATE_ENDPOINT、BELUGA_UPDATE_PUBLIC_KEY、BELUGA_RELEASE_BASE_URL、TAURI_SIGNING_PRIVATE_KEY、APPLE_SIGNING_IDENTITY 及 Apple 公证凭据。\n必须显式传入 --notarize；该操作会向 Apple 上传构建产物，但不发布 GitHub Release 或更新清单。\n详见 docs/自动更新.md。");
} else {
  if (process.platform !== "darwin") throw new Error("当前发行入口仅支持 macOS。");
  const endpoint = https(required("BELUGA_UPDATE_ENDPOINT"));
  const publicKey = required("BELUGA_UPDATE_PUBLIC_KEY");
  const releaseBase = https(required("BELUGA_RELEASE_BASE_URL"));
  if (releaseBase.search || releaseBase.hash) throw new Error("发行资产目录不能包含查询参数或片段。");
  required("TAURI_SIGNING_PRIVATE_KEY");
  const identity = required("APPLE_SIGNING_IDENTITY");
  if (!identity.startsWith("Developer ID Application:")) throw new Error("正式更新包需要 Developer ID Application 签名。");
  const account = ["APPLE_ID", "APPLE_PASSWORD", "APPLE_TEAM_ID"].every((key) => Boolean(process.env[key]));
  const api = ["APPLE_API_KEY", "APPLE_API_ISSUER", "APPLE_API_KEY_PATH"].every((key) => Boolean(process.env[key]));
  if (!account && !api) throw new Error("缺少完整 Apple 公证凭据；不会生成可发布更新清单。");
  if (!process.argv.includes("--notarize")) throw new Error("公证会上传产物至 Apple；确认本次构建后显式传入 --notarize。");
  if (process.env.CARGO_TARGET_DIR || process.env.CARGO_BUILD_TARGET) throw new Error("此入口使用默认 target/release 路径，请先取消自定义 Cargo target 配置。");
  const arch = process.arch === "arm64" ? "aarch64" : process.arch === "x64" ? "x86_64" : undefined;
  if (!arch) throw new Error("当前 CPU 架构不受支持。");
  const config = JSON.parse(readFileSync(join(root, "src-tauri/tauri.conf.json"), "utf8"));
  const version: string = config.version;
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+(?:-[\w.-]+)?$/.test(version)) throw new Error("应用版本必须为 SemVer。");
  const publicText = Buffer.from(publicKey, "base64").toString("utf8");
  const keyBytes = Buffer.from(publicText.trim().split(/\r?\n/)[1] ?? "", "base64");
  if (!publicText.startsWith("untrusted comment:") || keyBytes.length !== 42) throw new Error("BELUGA_UPDATE_PUBLIC_KEY 必须为 Tauri signer 生成的公钥文件内容。");
  const assetName = `Beluga_${version}_${arch}.app.tar.gz`;
  const downloadUrl = new URL(`${releaseBase.href.replace(/\/$/, "")}/${assetName}`);
  const output = join(root, "target/release/bundle/updater");
  const manifestPath = join(output, "latest.json");
  // Remove a previous manifest first so a failed rebuild cannot leave a stale publish target.
  rmSync(manifestPath, { force: true });
  console.log("构建正式更新包：签名并上传至 Apple 公证；不会发布远端 Release 或更新清单。");
  run("cargo", ["build", "--release", "--locked", "-p", "beluga", "--bin", "beluga-term"]);
  const helper = join(root, "target/release/beluga-term");
  run("/usr/bin/codesign", ["--force", "--sign", identity, "--options", "runtime", "--timestamp", "--identifier", `${config.identifier}.term`, helper]);
  const overlay = {
    bundle: {
      createUpdaterArtifacts: true,
      resources: { "../target/release/beluga-term": "bin/beluga-term" },
      macOS: { signingIdentity: identity, hardenedRuntime: true },
    },
    plugins: { updater: { pubkey: publicKey, endpoints: [endpoint.href] } },
  };
  run("pnpm", ["exec", "tauri", "build", "--ci", "--bundles", "app", "--config", JSON.stringify(overlay)]);
  const app = join(root, "target/release/bundle/macos/Beluga.app");
  run("/usr/bin/codesign", ["--verify", "--strict", join(app, "Contents/Resources/bin/beluga-term")]);
  run("/usr/bin/codesign", ["--verify", "--deep", "--strict", app]);
  run("/usr/bin/xcrun", ["stapler", "validate", app]);
  run("/usr/sbin/spctl", ["--assess", "--type", "execute", "--verbose=2", app]);
  const source = join(root, "target/release/bundle/macos/Beluga.app.tar.gz");
  const signature = readFileSync(`${source}.sig`, "utf8").trim();
  const signedLines = Buffer.from(signature, "base64").toString("utf8").trim().split(/\r?\n/);
  const signatureBytes = Buffer.from(signedLines[1] ?? "", "base64");
  if (signatureBytes.length !== 74 || !signatureBytes.subarray(2, 10).equals(keyBytes.subarray(2, 10))) {
    throw new Error("更新包签名与配置的公钥 ID 不匹配；未生成更新清单。");
  }
  mkdirSync(output, { recursive: true });
  copyFileSync(source, join(output, assetName));
  copyFileSync(`${source}.sig`, join(output, `${assetName}.sig`));
  const digest = createHash("sha256").update(readFileSync(source)).digest("hex");
  writeFileSync(join(output, `${assetName}.sha256`), `${digest}  ${assetName}\n`);
  const notesFile = process.env.BELUGA_UPDATE_NOTES_FILE;
  const notes = notesFile ? readFileSync(resolve(root, notesFile), "utf8") : "";
  writeFileSync(manifestPath, JSON.stringify({ version, notes, pub_date: new Date().toISOString(), platforms: { [`darwin-${arch}`]: { signature, url: downloadUrl.href } } }, null, 2) + "\n");
  console.log(`已生成 ${basename(manifestPath)} 和当前架构 ${arch} 的更新包：${output}`);
  console.log("尚未发布。上传并重新下载核对归档后，最后发布 latest.json；多架构发行须先合并 platforms。");
}
