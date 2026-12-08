import { defineConfig } from "vitest/config";
export default defineConfig({ test: { name: "bridge", include: ["tests/**/*.test.ts"] } });
