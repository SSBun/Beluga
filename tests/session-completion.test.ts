import { describe, expect, it } from "vitest";
import { classifyBufferChange } from "../packages/autocomplete/src/beluga/buffer-change";

describe("terminal buffer changes", () => {
  it("restores different and identical prompts on focus changes", () => {
    expect(classifyBufferChange("ls -a", "cd ", true)).toBe("restored");
    expect(classifyBufferChange("cd ", "cd ", true, "large")).toBe("restored");
  });

  it("keeps pasted input hidden until a new edit", () => {
    expect(classifyBufferChange("", "git che", false)).toBe("large");
    expect(classifyBufferChange("git che", "git che", false, "large")).toBe("large");
    expect(classifyBufferChange("git che", "git chec", false, "large")).toBe("typed");
  });

  it("does not exempt the next paste after switching sessions", () => {
    expect(classifyBufferChange("cd ", "cd src/", false, "restored")).toBe("large");
    expect(classifyBufferChange("cd ", "cd", false, "restored")).toBe("typed");
  });
});
