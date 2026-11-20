import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	preprocess: vitePreprocess(),

	kit: {
		// adapter-static genera archivos estáticos que Tauri puede servir directamente
		adapter: adapter({
			pages: 'build',
			assets: 'build',
			fallback: 'index.html',
			precompress: false,
			strict: false
		}),
		alias: {
			'tx-pl-restaurant': '/home/us-dala/Escritorio/tx-pl-restaurant/src',
			'tx-pl-restaurant/*': '/home/us-dala/Escritorio/tx-pl-restaurant/src/*'
		}
	}
};

export default config;
