import { describe, expect, it } from "vitest";
import { convertSubcommand, initializeDefault } from "@fig/autocomplete-shared";
import { getStaticSuggestions } from "../index";

const spec = convertSubcommand({ name: "example", options: [
  { name: "--json", exclusiveOn: ["--text"] },
  { name: "--text" },
  { name: "--push", dependsOn: ["--remote"] },
  { name: "--remote", args: { name: "name" } },
  { name: "-v", isRepeatable: true },
  { name: "--output", requiresEquals: true, args: { name: "file" } },
] }, initializeDefault);

describe("条件候选的行为保持", () => {
  it("排除互斥选项及已使用的非重复选项", () => {
    const result = getStaticSuggestions(spec, [spec.options["--json"]]);
    expect(result.options.flatMap((option) => option.name)).not.toContain("--text");
    expect(result.options.flatMap((option) => option.name)).not.toContain("--json");
  });
  it("提高尚未满足依赖的候选优先级", () => {
    const result = getStaticSuggestions(spec, [spec.options["--push"]]);
    expect(result.options.find((option) => option.name?.includes("--remote"))?.priority).toBe(75);
  });
  it("保留可重复选项，并为必填参数保留等号插入语义", () => {
    const result = getStaticSuggestions(spec, [spec.options["-v"]]);
    expect(result.options.flatMap((option) => option.name)).toContain("-v");
    expect(result.options.find((option) => option.name?.includes("--output"))?.separatorToAdd).toBe("=");
  });
});
