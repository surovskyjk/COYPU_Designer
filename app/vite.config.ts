import { defineConfig } from 'vite';

// Tauri opens this address in development and serves the built files itself in a release.
export default defineConfig({
  clearScreen: false,
  server: { port: 1421, strictPort: true, host: '127.0.0.1' },
  build: {
    target: 'es2022',
    sourcemap: false,
    // The content security policy allows no data: addresses.
    assetsInlineLimit: 0,
  },
  // Without "css" the tests would read every style as empty.
  test: { environment: 'node', include: ['tests/*.test.ts'], css: true },
});
