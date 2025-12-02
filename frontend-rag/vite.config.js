import { defineConfig } from "vite";
import wasm from "vite-plugin-wasm";
import topLevelAwait from "vite-plugin-top-level-await";

export default defineConfig({
  plugins: [
    wasm(),
    topLevelAwait()
  ],
  optimizeDeps: {
    exclude: ["wasm-vector-db"]
  },
  server: {
    proxy: {
      // PHP proxy endpoints - adjust port to match your PHP server
      "/api/chat": {
        target: "http://localhost:8080",
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/api\/chat/, "/proxy.php")
      },
      "/api/load_db": {
        target: "http://localhost:8080",
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/api\/load_db/, "/load_db.php")
      },
      // Legacy endpoint
      "/load_db": {
        target: "http://localhost:8080",
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/load_db/, "/load_db.php")
      }
    }
  },
  build: {
    target: "esnext"
  }
});
