import { defineConfig } from "vitest/config";
export default defineConfig({ test: { name: "controls-ui", environment: "jsdom", include: ["tests/**/*.ui.test.tsx"] } });
