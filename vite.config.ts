/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Porta 1430 para não colidir com o `tauri dev` do J-DASH (1420).
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1430, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  test: { environment: "node", include: ["src/**/*.test.ts"] },
});
