import { expect, it, vi } from "vitest";
import { run } from "./process.js";
import { sendRunProcessRequest } from "./requests.js";
vi.mock("./requests.js", () => ({ sendRunProcessRequest: vi.fn().mockResolvedValue({ stdout: "", stderr: "", exitCode: 0 }) }));
it("毫秒超时按秒和纳秒编码，保留终端会话", async () => {
  await run({ executable: "git", args: ["status"], timeout: 2500, terminalSessionId: "one" });
  expect(sendRunProcessRequest).toHaveBeenCalledWith(expect.objectContaining({ terminalSessionId: "one", timeout: expect.objectContaining({ secs: 2n, nanos: 500_000_000 }) }));
});
