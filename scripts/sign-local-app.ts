import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

/** 本地开发签名；不自动选择钥匙串中的证书，也不修改 macOS 授权记录。 */
export function signLocalApp(appPath: string, identity: string = "-") {
  const app = resolve(appPath);
  const plist = join(app, "Contents/Info.plist");
  const identifier = execFileSync("/usr/bin/plutil", ["-extract", "CFBundleIdentifier", "raw", "-o", "-", plist], { encoding: "utf8" }).trim();
  const helper = join(app, "Contents/Resources/bin/fig-verge-term");
  if (!app.endsWith(".app") || !identifier || !existsSync(helper)) throw new Error("应用包或终端组件不完整，无法签名。");
  const sign = (path: string, id: string) => execFileSync("/usr/bin/codesign", ["--force", "--sign", identity, "--identifier", id, "--timestamp=none", "--preserve-metadata=entitlements", path], { stdio: "pipe" });
  // 先签内层可执行文件，再签外层，以便把资源和 Info.plist 纳入封装。
  const helpers = [helper, join(app, "Contents/MacOS/fig-verge-term")].filter(existsSync);
  for (const nested of helpers) sign(nested, `${identifier}.term`);
  sign(app, identifier);
  for (const path of [...helpers, app]) execFileSync("/usr/bin/codesign", ["--verify", "--strict", path], { stdio: "pipe" });
  return { identifier, mode: identity === "-" ? "adhoc" : "certificate" } as const;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const app = process.argv[2] ?? "target/debug/bundle/macos/Fig-Verge.app";
  const result = signLocalApp(app, process.env.FIG_VERGE_SIGNING_IDENTITY ?? "-");
  console.log(`本地签名验证通过：${result.identifier}（${result.mode}）`);
  if (result.mode === "adhoc") console.log("当前为临时开发签名；重新构建后可能需要在 macOS 辅助功能设置中重新添加当前应用。跨版本保留身份需显式配置有效的个人开发签名证书。");
}
