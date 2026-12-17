import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

// O Tauri carrega este servidor (src-tauri/tauri.conf.json → devUrl): porta fixa.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // O núcleo Rust compila em src-tauri/target: fora do observador de arquivos.
  server: { host: '127.0.0.1', port: 1420, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
  build: { target: 'es2022', outDir: 'dist', emptyOutDir: true },
  test: { environment: 'node', include: ['src/**/*.test.ts'] },
});
