import tailwindcss from '@tailwindcss/vite';
import { defineConfig, type Plugin } from 'vitest/config';
import { sveltekit } from '@sveltejs/kit/vite';
import path from 'node:path';

const host = process.env.TAURI_DEV_HOST;

/**
 * Workaround dev: @sveltejs/vite-plugin-svelte + @tailwindcss/vite
 * https://github.com/sveltejs/vite-plugin-svelte/issues/1333
 *
 * Si el `load` del plugin de Svelte no encuentra el CSS compilado de un
 * componente (cache miss tras reiniciar / re-optimizar deps), Vite cae al
 * fallback de disco y sirve el `.svelte` completo como CSS, por lo que
 * Tailwind falla con "Invalid declaration". Devolvemos CSS vacío en ese caso
 * (el plugin de Svelte sigue sirviendo el CSS real cuando sí lo tiene).
 */
function svelteVirtualCssGuard(): Plugin {
	return {
		name: 'taxorium:svelte-virtual-css-guard',
		enforce: 'post',
		load(id) {
			if (id.includes('?svelte') && id.includes('type=style') && id.endsWith('&lang.css')) {
				return '';
			}
		}
	};
}

export default defineConfig({
	plugins: [tailwindcss(), sveltekit(), svelteVirtualCssGuard()],

	resolve: {
		alias: {
			'tx-pl-restaurant': path.resolve('/home/us-dala/Escritorio/tx-pl-restaurant/src')
		}
	},

	// Configuración para desarrollo con Tauri
	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
		host: host || false,
		fs: {
			allow: ['.', '/home/us-dala/Escritorio/tx-pl-restaurant']
		},
		hmr: host
			? {
					protocol: 'ws',
					host,
					port: 1421
				}
			: undefined,
		watch: {
			// Evita que Vite recargue al cambiar archivos Rust
			ignored: ['**/src-tauri/**', '**/target/**']
		}
	},
	test: {
		exclude: ['**/node_modules/**', '**/target/**', '**/src-tauri/**']
	}
});
