import { describe, expect, it } from "vitest";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, copyFileSync, chmodSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { signLocalApp } from "../scripts/sign-local-app";

describe("本地应用签名", () => {
  it("从 helper 向外签名，绑定 bundle 标识和资源，资源变化后必须重新签名", () => {
    const dir = mkdtempSync(join(tmpdir(), "fig-verge-sign-test-"));
    const app = join(dir, "Fixture.app");
    try {
      mkdirSync(join(app, "Contents/MacOS"), { recursive: true });
      mkdirSync(join(app, "Contents/Resources/bin"), { recursive: true });
      for (const relative of ["Contents/MacOS/fixture", "Contents/MacOS/fig-verge-term", "Contents/Resources/bin/fig-verge-term"]) {
        copyFileSync("/usr/bin/true", join(app, relative)); chmodSync(join(app, relative), 0o755);
      }
      writeFileSync(join(app, "Contents/Info.plist"), `<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>com.ssbun.fig-verge.fixture</string><key>CFBundleExecutable</key><string>fixture</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>`);
      const result = signLocalApp(app, "-");
      expect(result.mode).toBe("adhoc");
      expect(result.identifier).toBe("com.ssbun.fig-verge.fixture");
      const helperIdentity=spawnSync("/usr/bin/codesign",["-dv",join(app,"Contents/MacOS/fig-verge-term")],{encoding:"utf8"});
      expect(helperIdentity.stderr).toContain("Identifier=com.ssbun.fig-verge.fixture.term");
      execFileSync("/usr/bin/codesign", ["--verify", "--strict", app]);
      execFileSync("/usr/bin/codesign", ["--verify", "--strict", join(app, "Contents/Resources/bin/fig-verge-term")]);
      writeFileSync(join(app, "Contents/Resources/change.txt"), "changed");
      expect(() => execFileSync("/usr/bin/codesign", ["--verify", "--strict", app], { stdio: "pipe" })).toThrow();
      signLocalApp(app, "-");
      execFileSync("/usr/bin/codesign", ["--verify", "--strict", app]);
    } finally { rmSync(dir, { recursive: true, force: true }); }
  });
});
