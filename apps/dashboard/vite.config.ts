import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
    },
  },
  build: {
    rollupOptions: {
      output: {
        manualChunks: {
          'vendor-react':   ['react', 'react-dom'],
          'vendor-antd':    ['antd', '@ant-design/icons'],
          'vendor-router':  ['react-router-dom'],
          'vendor-query':   ['@tanstack/react-query'],
          'vendor-recharts':['recharts'],
          'vendor-dayjs':   ['dayjs'],
          'vendor-axios':   ['axios'],
        },
      },
    },
    chunkSizeWarningLimit: 1200, // antd alone is ~1MB; gzipped it's ~330KB — acceptable
  },
});