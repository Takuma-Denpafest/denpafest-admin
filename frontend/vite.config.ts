import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [tanstackRouter({ target: "react", autoCodeSplitting: true }), react(), tailwindcss()],
  resolve: { alias: { "@": new URL("./src", import.meta.url).pathname } },
  server: {
    host: "0.0.0.0",
    // 開発中もサーバーと同じURLで扱い、Cookieをそのまま使えるようにする。
    proxy: { "/api": "http://127.0.0.1:8080" },
  },
  test: { environment: "jsdom" },
});
