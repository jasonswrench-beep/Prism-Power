import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// `npm run dev` sends /api to the development server (`cargo run --example serve`), so the screens run in a browser
// against the real core. The app ignores the proxy and calls the core directly.
export default defineConfig({
  base: './',
  plugins: [react()],
  build: { outDir: 'dist', sourcemap: false },
  server: { port: 5318, strictPort: true, proxy: { '/api': 'http://127.0.0.1:4318' } },
});
