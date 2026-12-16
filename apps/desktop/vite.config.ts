/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],

  // Vite options tailored for Tauri development:
  // 1. do not obscure Rust errors
  clearScreen: false,
  // 2. Tauri expects a fixed port
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    // 3. do not watch the Rust side
    watch: { ignored: ["**/src-tauri/**"] },
  },

  build: {
    // The bundle is loaded from local disk by the desktop shell, not over a
    // network, so the default 500 kB web-performance advisory does not apply.
    chunkSizeWarningLimit: 1000,
  },

  test: {
    environment: "jsdom",
    setupFiles: ["./src/test-setup.ts"],
  },
}));
