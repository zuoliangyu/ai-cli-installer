import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig(async ({ mode }) => {
  const pkg = await import("./package.json", { with: { type: "json" } });
  // 桌面前端必须显式用 `--mode tauri` 构建（`npm run build:tauri`）。
  // 只靠 TAURI_ENV_PLATFORM 不可靠：发布流程在 tauri-action 之外单独构建
  // 前端时没有这个变量，0.8.0 因此把 Web 版前端打进了桌面安装包。
  // TAURI_ENV_PLATFORM 仍保留为兜底，`tauri dev` 依赖它。
  const isTauri = mode === "tauri" || !!process.env.TAURI_ENV_PLATFORM;
  return {
    plugins: [tailwindcss(), svelte()],
    define: {
      // True for the desktop build (see above). False for the Web-mode build
      // that gets embedded into `installer-web` via rust-embed.
      __IS_TAURI__: JSON.stringify(isTauri),
      __APP_VERSION__: JSON.stringify(pkg.default.version),
    },
    // Tailwind v4 由 @tailwindcss/vite 处理，不再需要 PostCSS。显式给空配置，
    // 避免 Vite 向上级目录查找并误用其它项目的 postcss.config.js。
    css: { postcss: { plugins: [] } },
    clearScreen: false,
    server: {
      port: 1420,
      strictPort: true,
      host: host || false,
      hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
      watch: {
        ignored: ["**/src-tauri/**", "**/target/**"],
      },
    },
  };
});
