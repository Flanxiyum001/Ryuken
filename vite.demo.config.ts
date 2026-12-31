import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { viteSingleFile } from 'vite-plugin-singlefile'

/** The browser demo: the same hub, scenes and widgets on a pretend desktop, in one HTML file. */
export default defineConfig({
  root: 'src/demo',
  plugins: [react(), viteSingleFile()],
  build: { outDir: '../../dist-demo', emptyOutDir: true, assetsInlineLimit: 1e8 },
})
