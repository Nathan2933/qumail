import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  server: {
    host: '0.0.0.0', // Listen on all interfaces so other PCs can use http://<this-ip>:5173
    port: 5173,
    strictPort: true,
    // Vite 5+ may block unknown Host headers without this (LAN / classroom demos)
    allowedHosts: true,
    proxy: {
      '/api': {
        target: 'http://localhost:8081',
        changeOrigin: true,
      },
    },
  },
})

