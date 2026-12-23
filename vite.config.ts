import tailwindcss from '@tailwindcss/vite';
import { defineConfig, type Plugin } from 'vitest/config';
import { sveltekit } from '@sveltejs/kit/vite';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const host = process.env.TAURI_DEV_HOST;
const PROJECT_PLUGINS_DIR = path.resolve(fileURLToPath(new URL('./plugins', import.meta.url)));

interface DiscoveredPlugin {
	id: string;
	pluginDir: string;
	rutaLocal: string;
	rawJson: string;
	componentePath: string | null;
}

interface FuentesPlugins {
	plugins: DiscoveredPlugin[];
	raices: string[];
	directos: string[];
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

function esDirectorio(dir: string): boolean {
	try {
		return fs.existsSync(dir) && fs.statSync(dir).isDirectory();
	} catch {
		return false;
	}
}

/** Lee una carpeta de extensión externa sin copiarla al repo de Taxorium. */
function leerPluginDesdeCarpeta(pluginDir: string): DiscoveredPlugin | null {
	const manifestFile = path.join(pluginDir, 'manifest.json');
	if (!fs.existsSync(manifestFile)) return null;

	try {
		const rawJson = fs.readFileSync(manifestFile, 'utf-8');
		const parsed = JSON.parse(rawJson) as {
			id?: string;
			contributes?: { views?: Array<{ componente?: string; component?: string }> };
		};
		if (!parsed?.id || typeof parsed.id !== 'string') return null;

		const primeraVista = parsed.contributes?.views?.[0];
		const compRel = primeraVista?.componente || primeraVista?.component;
		const compAbs = compRel ? path.resolve(pluginDir, compRel) : null;
		const componentePath = compAbs && fs.existsSync(compAbs) ? compAbs : null;

		const rutaNormalizada = `${pluginDir.replace(/\\/g, '/').replace(/\/+$/, '')}/`;
		return {
			id: parsed.id.trim(),
			pluginDir,
			rutaLocal: rutaNormalizada,
			rawJson,
			componentePath
		};
	} catch {
		// ignorar carpetas con manifest.json invalido
		return null;
	}
}

/**
 * Carpetas de plugins que se incluyen en el build:
 * - `TAXORIUM_PLUGIN_DIRS` (lista separada por el delimitador del SO)
 * - carpeta `plugins/` del proyecto (clonada automáticamente en CI)
 * - Escritorio del usuario (desarrollo local)
 *
 * Las extensiones nunca se copian dentro de `src/`.
 */
function resolverFuentesPlugins(desktopDir: string | null): FuentesPlugins {
	const raices: string[] = [];
	const directos: string[] = [];

	const agregarDirecto = (dir: string) => {
		const abs = path.resolve(dir);
		if (!esDirectorio(abs) || directos.includes(abs)) return;
		if (fs.existsSync(path.join(abs, 'manifest.json'))) directos.push(abs);
	};

	const agregarRaiz = (dir: string | null) => {
		if (!dir) return;
		const abs = path.resolve(dir);
		if (!esDirectorio(abs) || raices.includes(abs)) return;
		raices.push(abs);
	};

	for (const entrada of (process.env.TAXORIUM_PLUGIN_DIRS ?? '').split(path.delimiter)) {
		const limpio = entrada.trim();
		if (!limpio) continue;
		const abs = path.resolve(limpio);
		if (fs.existsSync(path.join(abs, 'manifest.json'))) agregarDirecto(abs);
		else agregarRaiz(abs);
	}

	agregarRaiz(PROJECT_PLUGINS_DIR);
	agregarRaiz(desktopDir);

	const plugins: DiscoveredPlugin[] = [];
	const vistos = new Set<string>();
	const registrar = (plugin: DiscoveredPlugin | null) => {
		if (!plugin || vistos.has(plugin.id)) return;
		vistos.add(plugin.id);
		plugins.push(plugin);
	};

	for (const dir of directos) registrar(leerPluginDesdeCarpeta(dir));

	for (const raiz of raices) {
		let entradas: fs.Dirent[];
		try {
			entradas = fs.readdirSync(raiz, { withFileTypes: true });
		} catch {
			continue;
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
			registrar(leerPluginDesdeCarpeta(path.join(raiz, entrada.name)));
		}
	}

	return { plugins, raices, directos };
}

function descubrirPluginsExternos(desktopDir: string | null): FuentesPlugins {
	return resolverFuentesPlugins(desktopDir);
}

/**
 * Expone los componentes Svelte de extensiones externas desde su propio
 * paquete y sirve un endpoint dev para listar sus `manifest.json`.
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
			const plugins = descubrirPluginsExternos(resolverEscritorioLocal()).plugins.filter(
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
				const plugins = descubrirPluginsExternos(desktopDir).plugins.map((p) => ({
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
 * Inyecta en el CSS de Tailwind las rutas `@source` de las extensiones
 * descubiertas, estén en el Escritorio, en `plugins/` o en
 * `TAXORIUM_PLUGIN_DIRS`. Así sus utilidades se generan sin copiar código.
 */
function taxoriumPluginSources(): Plugin {
	return {
		name: 'taxorium:plugin-sources',
		enforce: 'pre',
		transform(code, id) {
			if (!id.replace(/\\/g, '/').endsWith('/src/routes/layout.css')) return;
			if (!code.includes('/*__TAXORIUM_PLUGIN_SOURCES__*/')) return;

			const dirs = Array.from(
				new Set(
					descubrirPluginsExternos(resolverEscritorioLocal()).plugins.map((plugin) => {
						const srcDir = path.join(plugin.pluginDir, 'src');
						return esDirectorio(srcDir) ? srcDir : plugin.pluginDir;
					})
				)
			);

			const reglas = dirs
				.map((dir) => `@source ${JSON.stringify(dir.replace(/\\/g, '/'))};`)
				.join('\n');
			return code.replace('/*__TAXORIUM_PLUGIN_SOURCES__*/', reglas);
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
const fuentesPlugins = descubrirPluginsExternos(desktopDir);
const dynamicAliases: Record<string, string> = {};
for (const plugin of fuentesPlugins.plugins) {
	const srcDir = path.join(plugin.pluginDir, 'src');
	if (fs.existsSync(srcDir)) {
		dynamicAliases[plugin.id] = srcDir;
	}
}

const fsAllow = Array.from(
	new Set([
		'.',
		...(desktopDir ? [desktopDir] : []),
		...fuentesPlugins.raices,
		...fuentesPlugins.directos,
		...fuentesPlugins.plugins.map((plugin) => plugin.pluginDir)
	])
);

export default defineConfig({
	plugins: [
		taxoriumPluginSources(),
		tailwindcss(),
		sveltekit(),
		taxoriumLocalPlugins(),
		svelteVirtualCssGuard()
	],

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
			allow: fsAllow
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
