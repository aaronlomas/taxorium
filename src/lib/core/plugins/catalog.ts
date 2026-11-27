import { writable, get, derived } from 'svelte/store';
import type { ComponentType } from 'svelte';
import { pluginRegistry } from './registry';
import {
	cargarInstalados,
	guardarInstalados,
	cargarFuentePlugins,
	guardarFuentePlugins
} from './persistence';
import { taxorNotify } from '$lib/core/notify';
import ExtensionHostView from '$lib/components/ui/features/plugins/ExtensionHostView.svelte';
import { localPluginViews } from 'virtual:taxorium-local-plugins';
import {
	descubrirManifestsLocales,
	leerManifestRemoto,
	resolverIcono,
	type ManifestLocal
} from './manifest';
import { descubrirPluginsGithub, type FuentePlugins } from './sources';

export interface CatalogPlugin {
	id: string;
	nombre: string;
	rubro: string;
	categoria: string;
	category: string;
	version: string;
	descripcion: string;
	autor: string;
	rutaLocal: string;
	/** URL del repositorio GitHub (si se conoce). Vacío en plugins 100% locales. */
	repository?: string;
	icono: ComponentType;
	permisos: string[];
	vistas: Array<{
		id: string;
		nombre: string;
		ubicacion: string;
		icono?: ComponentType;
	}>;
	comandos: Array<{ id: string; titulo: string; categoria?: string }>;
	schemaFile: string;
	detailsFile: string;
	instalado: boolean;
}

/** Plugins registrados con sus hooks de ciclo de vida */
interface PluginLifecycle {
	onInstall?: () => void | Promise<void>;
	onUninstall?: () => void | Promise<void>;
}

const lifecycleHooks = new Map<string, PluginLifecycle>();

/** Mapeo de ID de plugin → componente de vista real (opcional si está presente en local) */
const PLUGIN_VIEW_MAP: Record<string, ComponentType> = {
	...localPluginViews
};

/** Registra hooks de ciclo de vida para un plugin (llamado por el plugin al definirse) */
export function registrarHooksPlugin(id: string, hooks: PluginLifecycle): void {
	lifecycleHooks.set(id, hooks);
}

// Inicializamos la fuente persistida; los plugins se cargan dinamicamente
// desde el Escritorio (modo local) o desde GitHub (modo exterior).
const fuenteInicial = cargarFuentePlugins();

export const fuentePlugins = writable<FuentePlugins>(fuenteInicial);
export const sincronizandoCatalogo = writable<boolean>(false);
export const errorCatalogo = writable<string | null>(null);

function catalogPluginDesdeManifest(manifest: ManifestLocal, instalado: boolean): CatalogPlugin {
	return {
		id: manifest.id,
		nombre: manifest.nombre,
		rubro: manifest.rubro,
		categoria: manifest.categoria,
		category: manifest.category,
		version: manifest.version,
		descripcion: manifest.descripcion,
		autor: manifest.autor,
		rutaLocal: manifest.rutaLocal,
		repository: manifest.repository,
		icono: resolverIcono(manifest.iconoNombre),
		permisos: manifest.permisos,
		vistas: manifest.vistas.map((vista) => ({
			id: vista.id,
			nombre: vista.nombre,
			ubicacion: vista.ubicacion,
			icono: resolverIcono(vista.iconoNombre ?? manifest.iconoNombre)
		})),
		comandos: manifest.comandos,
		schemaFile: manifest.schemaFile,
		detailsFile: manifest.detailsFile,
		instalado
	};
}

function registrarEnRegistry(plugin: CatalogPlugin) {
	const vistasSidebar = plugin.vistas.filter((vista) => vista.ubicacion.startsWith('sidebar:'));

	if (vistasSidebar.length === 0) {
		pluginRegistry.unregister(plugin.id);
		return;
	}

	const ComponenteVista =
		(PLUGIN_VIEW_MAP[plugin.id] as unknown as import('svelte').Component<any>) ?? ExtensionHostView;

	pluginRegistry.register({
		id: plugin.id,
		nombre: plugin.nombre,
		rubro: plugin.rubro,
		categoria: plugin.categoria,
		category: plugin.category,
		version: plugin.version,
		descripcion: plugin.descripcion,
		icono: plugin.icono,
		activo: true,
		vistas: vistasSidebar.map((vista) => ({
			id: vista.id,
			nombre: vista.nombre,
			icono: vista.icono ?? plugin.icono,
			vista: ComponenteVista,
			props: {
				pluginId: plugin.id,
				pluginNombre: plugin.nombre,
				rutaLocal: plugin.rutaLocal
			}
		}))
	});
}

function persistirEstado(plugins: CatalogPlugin[]) {
	const instalados = plugins.filter((p) => p.instalado).map((p) => p.id);
	guardarInstalados(instalados);
}

function createPluginCatalogStore() {
	const store = writable<CatalogPlugin[]>([]);

	let syncVersion = 0;

	async function ejecutarSincronizacion() {
		const miVersion = ++syncVersion;
		const fuente = get(fuentePlugins);
		sincronizandoCatalogo.set(true);
		errorCatalogo.set(null);

		try {
			const actuales = get(store);
			const instalados = new Set([
				...cargarInstalados(),
				...actuales.filter((p) => p.instalado).map((p) => p.id)
			]);

			const fusionados = new Map<string, CatalogPlugin>();

			// Conservamos únicamente los plugins ya instalados como respaldo mientras se consulta la fuente.
			for (const p of actuales) {
				if (p.instalado) {
					fusionados.set(p.id, p);
				}
			}

			if (fuente === 'local') {
				const manifestsLocales = await descubrirManifestsLocales();
				for (const manifest of manifestsLocales) {
					const plugin = catalogPluginDesdeManifest(manifest, instalados.has(manifest.id));
					fusionados.set(plugin.id, plugin);
				}
			} else {
				const descubrimiento = await descubrirPluginsGithub();
				if (descubrimiento.origen === 'error') {
					errorCatalogo.set(descubrimiento.error ?? 'No se pudo consultar GitHub');
				}

				for (const entrada of descubrimiento.entries) {
					try {
						const manifest = await leerManifestRemoto(entrada.manifest);
						if (!manifest.repository && entrada.repository) {
							manifest.repository = entrada.repository;
						}
						const plugin = catalogPluginDesdeManifest(manifest, instalados.has(manifest.id));
						fusionados.set(plugin.id, plugin);
					} catch (err) {
						console.warn(`[plugins] No se pudo leer manifest remoto "${entrada.id}":`, err);
					}
				}
			}

			if (miVersion !== syncVersion) return;

			const plugins = Array.from(fusionados.values());
			store.set(plugins);

			// Si el plugin ya estaba instalado, refrescamos el registry con los datos del manifest.
			for (const plugin of plugins.filter((p) => p.instalado)) {
				registrarEnRegistry(plugin);
			}
		} finally {
			if (miVersion === syncVersion) {
				sincronizandoCatalogo.set(false);
			}
		}
	}

	let sincronizando: Promise<void> | undefined;

	return {
		subscribe: store.subscribe,

		/**
		 * Relee los manifests segun la fuente activa (local o exterior) y actualiza el catalogo.
		 */
		sincronizarDesdeManifiestos(forzar = false): Promise<void> {
			if (forzar || !sincronizando) {
				sincronizando = ejecutarSincronizacion().finally(() => {
					sincronizando = undefined;
				});
			}
			return sincronizando;
		},

		/**
		 * Alterna la busqueda de extensiones entre local (disco) y exterior (GitHub).
		 */
		cambiarFuente(nuevaFuente: FuentePlugins): Promise<void> {
			fuentePlugins.set(nuevaFuente);
			guardarFuentePlugins(nuevaFuente);
			return this.sincronizarDesdeManifiestos(true);
		},

		/**
		 * Instala un plugin desde el catalogo hacia el registry activo.
		 * Ejecuta el hook onInstall si esta definido.
		 */
		async instalar(pluginId: string) {
			const plugin = get(store).find((p) => p.id === pluginId);
			if (!plugin) return;

			registrarEnRegistry(plugin);
			store.update((plugins) => {
				const actualizados = plugins.map((p) =>
					p.id === pluginId ? { ...p, instalado: true } : p
				);
				persistirEstado(actualizados);
				return actualizados;
			});

			// Ejecutar hook de instalacion
			const hooks = lifecycleHooks.get(pluginId);
			if (hooks?.onInstall) {
				try {
					await hooks.onInstall();
				} catch (err) {
					console.error(`[plugins] Error en onInstall de "${pluginId}":`, err);
				}
			}

			taxorNotify.success(`${plugin.nombre} instalado`, 'El plugin esta listo para usar.');
		},

		/**
		 * Desinstala un plugin y lo retira del registry.
		 * Ejecuta el hook onUninstall si esta definido.
		 */
		async desinstalar(pluginId: string) {
			const plugin = get(store).find((p) => p.id === pluginId);

			// Ejecutar hook de desinstalacion antes de retirar
			const hooks = lifecycleHooks.get(pluginId);
			if (hooks?.onUninstall) {
				try {
					await hooks.onUninstall();
				} catch (err) {
					console.error(`[plugins] Error en onUninstall de "${pluginId}":`, err);
				}
			}

			pluginRegistry.unregister(pluginId);
			store.update((plugins) => {
				const actualizados = plugins.map((p) =>
					p.id === pluginId ? { ...p, instalado: false } : p
				);
				persistirEstado(actualizados);
				return actualizados;
			});

			taxorNotify.info(`${plugin?.nombre ?? pluginId} desinstalado`);
		},

		/** Obtiene un plugin por ID. */
		getById(pluginId: string): CatalogPlugin | undefined {
			return get(store).find((p) => p.id === pluginId);
		}
	};
}

export const pluginCatalog = createPluginCatalogStore();

export const pluginsInstalados = derived(pluginCatalog, ($plugins) =>
	$plugins.filter((p) => p.instalado)
);
