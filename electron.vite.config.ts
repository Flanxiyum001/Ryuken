import { defineConfig } from 'electron-vite'
import react from '@vitejs/plugin-react'
import { resolve } from 'node:path'

const page = (n: string) => resolve(__dirname, `src/windows/${n}.html`)

export default defineConfig({
  main: { build: { rollupOptions: { input: 'src/main/index.ts', external: ['koffi'] } } },
  preload: { build: { rollupOptions: { input: 'src/preload/index.ts', output: { format: 'cjs', entryFileNames: 'index.cjs' } } } },
  renderer: {
    root: 'src/windows',
    plugins: [react()],
    build: { rollupOptions: { input: { hub: page('hub'), wallpaper: page('wallpaper'), overlay: page('overlay') } } },
  },
})
