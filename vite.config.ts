import tailwindcss from '@tailwindcss/vite';
import { defineConfig, type Plugin } from 'vitest/config';
import { sveltekit } from '@sveltejs/kit/vite';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const host = process.env.TAURI_DEV_HOST;

interface DiscoveredDesktopPlugin {
	id: string;
	pluginDir: string;
	rutaLocal: string;
	rawJson: string;
	componentePath: string | null;
}

/**
 * Resuelve la carpeta del Escritorio del usuario de forma multiplataforma
 * (Windows, Linux XDG/Escritorio/Desktop, macOS) para desarrollo local de plugins.
 */
function resolverEscritorioLocal(): string | null {
	const home = os.homedir();
	const candidatos: string[] = [];

	if (process.env.XDG_DESKTOP_DIR) {
		candidatos.push(process.env.XDG_DESKTOP_DIR);
	}

	if (process.platform === 'linux') {
		const configHome = process.env.XDG_CONFIG_HOME || path.join(home, '.config');
		const userDirsFile = path.join(configHome, 'user-dirs.dirs');
		if (fs.existsSync(userDirsFile)) {
			try {
				const raw = fs.readFileSync(userDirsFile, 'utf-8');
				const match = raw.match(/^\s*XDG_DESKTOP_DIR\s*=\s*"?([^"\r\n]+)"?/m);
				if (match?.[1]) {
					candidatos.push(match[1].replace(/\$HOME/g, home));
				}
			} catch {
				// ignorar si user-dirs.dirs no es legible
			}
		}
	}

	if (process.platform === 'win32') {
		if (process.env.USERPROFILE) {
			candidatos.push(path.join(process.env.USERPROFILE, 'Desktop'));
		}
		if (process.env.OneDrive) {
			candidatos.push(path.join(process.env.OneDrive, 'Desktop'));
		}
	}

	candidatos.push(path.join(home, 'Desktop'), path.join(home, 'Escritorio'));

	for (const dir of candidatos) {
		try {
			if (fs.existsSync(dir) && fs.statSync(dir).isDirectory()) {
				return dir;
			}
		} catch {
			// continuar con el siguiente candidato
		}
	}

	return null;
}

/**
 * Escanea las subcarpetas directas del Escritorio buscando paquetes con `manifest.json`.
 */
function escanearPluginsEscritorio(desktopDir: string | null): DiscoveredDesktopPlugin[] {
	if (!desktopDir) return [];

	const encontrados: DiscoveredDesktopPlugin[] = [];
	let entradas: fs.Dirent[];
	try {
		entradas = fs.readdirSync(desktopDir, { withFileTypes: true });
	} catch {
		return [];
	}

	for (const entrada of entradas) {
		if (!entrada.isDirectory()) continue;
		if (
			entrada.name.startsWith('.') ||
			entrada.name === 'node_modules' ||
			entrada.name === 'taxorium'
		) {
			continue;
		}

		const pluginDir = path.join(desktopDir, entrada.name);
		const manifestFile = path.join(pluginDir, 'manifest.json');
		if (!fs.existsSync(manifestFile)) continue;

		try {
			const rawJson = fs.readFileSync(manifestFile, 'utf-8');
			const parsed = JSON.parse(rawJson) as {
				id?: string;
				contributes?: { views?: Array<{ componente?: string; component?: string }> };
			};
			if (!parsed?.id || typeof parsed.id !== 'string') continue;

			const primeraVista = parsed.contributes?.views?.[0];
			const compRel = primeraVista?.componente || primeraVista?.component;
			const compAbs = compRel ? path.resolve(pluginDir, compRel) : null;
			const componentePath = compAbs && fs.existsSync(compAbs) ? compAbs : null;

			const rutaNormalizada = `${pluginDir.replace(/\\/g, '/').replace(/\/+$/, '')}/`;
			encontrados.push({
				id: parsed.id.trim(),
				pluginDir,
				rutaLocal: rutaNormalizada,
				rawJson,
				componentePath
			});
		} catch {
			// ignorar carpetas con manifest.json invalido
		}
	}

	return encontrados;
}

/**
 * Expone de forma opcional los componentes Svelte de plugins en el Escritorio local
 * y sirve un endpoint dev para listar los `manifest.json` encontrados tanto en Windows como en Linux.
 */
function taxoriumLocalPlugins(): Plugin {
	const virtualId = 'virtual:taxorium-local-plugins';
	const resolvedVirtualId = `\0${virtualId}`;

	return {
		name: 'taxorium:local-plugins',
		resolveId(id) {
			if (id === virtualId) return resolvedVirtualId;
		},
		load(id) {
			if (id !== resolvedVirtualId) return;
			const plugins = escanearPluginsEscritorio(resolverEscritorioLocal()).filter(
				(p) => p.componentePath !== null
			);
			if (plugins.length === 0) {
				return 'export const localPluginViews = {};';
			}

			const imports = plugins
				.map(
					(p, idx) =>
						`import PluginView${idx} from ${JSON.stringify(p.componentePath!.replace(/\\/g, '/'))};`
				)
				.join('\n');
			const entries = plugins
				.map((p, idx) => `  ${JSON.stringify(p.id)}: PluginView${idx}`)
				.join(',\n');

			return `${imports}\nexport const localPluginViews = {\n${entries}\n};`;
		},
		configureServer(server) {
			server.middlewares.use('/__taxorium/local-plugins', (_req, res) => {
				const desktopDir = resolverEscritorioLocal();
				const plugins = escanearPluginsEscritorio(desktopDir).map((p) => ({
					rutaLocal: p.rutaLocal,
					rawJson: p.rawJson
				}));
				res.setHeader('Content-Type', 'application/json; charset=utf-8');
				res.end(JSON.stringify({ desktopDir, plugins }));
			});
		}
	};
}

/**
 * Workaround dev: @sveltejs/vite-plugin-svelte + @tailwindcss/vite
 * https://github.com/sveltejs/vite-plugin-svelte/issues/1333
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

const desktopDir = resolverEscritorioLocal();
const desktopPlugins = escanearPluginsEscritorio(desktopDir);
const dynamicAliases: Record<string, string> = {};
for (const plugin of desktopPlugins) {
	const srcDir = path.join(plugin.pluginDir, 'src');
	if (fs.existsSync(srcDir)) {
		dynamicAliases[plugin.id] = srcDir;
	}
}

export default defineConfig({
	plugins: [tailwindcss(), sveltekit(), taxoriumLocalPlugins(), svelteVirtualCssGuard()],

	resolve: {
		alias: dynamicAliases
	},

	// Configuración para desarrollo con Tauri
	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
		host: host || false,
		fs: {
			allow: desktopDir ? ['.', desktopDir] : ['.']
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
