import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
export default defineConfig({
  plugins: [react()],
  define: { "process.env": {}, __APP_VERSION__: JSON.stringify("0.1.0") },
  build: { target: "es2022", rollupOptions: { input: { main: "index.html", autocomplete: "autocomplete.html" }, external: ["?type=option", "?type=carrot", "?type=command", "?type=box"] } },
});
