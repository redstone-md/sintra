import path from 'node:path'
import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: { '@': path.resolve(__dirname, './src') },
  },
  server: {
    // During development the API comes from `sintra serve` on its default address.
    proxy: { '/api': 'http://127.0.0.1:7400', '/healthz': 'http://127.0.0.1:7400' },
  },
})
