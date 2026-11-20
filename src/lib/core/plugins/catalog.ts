import { writable, get, derived } from 'svelte/store';
import type { ComponentType } from 'svelte';
import { pluginRegistry } from './registry';
import { cargarInstalados, guardarInstalados } from './persistence';
import { taxorNotify } from '$lib/core/notify';
import ExtensionHostView from '$lib/components/ui/features/plugins/ExtensionHostView.svelte';
import RestaurantView from 'tx-pl-restaurant/components/RestaurantView.svelte';
import {
	RUTA_PLUGIN_RESTAURANT,
	leerManifestLocal,
	resolverIcono,
	type ManifestLocal
} from './manifest';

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
	instalado: boolean;
}

/** Plugins registrados con sus hooks de ciclo de vida */
interface PluginLifecycle {
	onInstall?: () => void | Promise<void>;
	onUninstall?: () => void | Promise<void>;
}

const lifecycleHooks = new Map<string, PluginLifecycle>();

/** Mapeo de ID de plugin → componente de vista real */
const PLUGIN_VIEW_MAP: Record<string, ComponentType> = {
	'tx-pl-restaurant': RestaurantView as unknown as ComponentType
};

/** Registra hooks de ciclo de vida para un plugin (llamado por el plugin al definirse) */
export function registrarHooksPlugin(id: string, hooks: PluginLifecycle): void {
	lifecycleHooks.set(id, hooks);
}

// Inicializamos el estado con los plugins persistidos en localStorage
const idsInstalados = cargarInstalados();

const PLUGINS_DISPONIBLES_INICIALES: CatalogPlugin[] = [
	{
		id: 'tx-pl-restaurant',
		nombre: 'Comensal',
		rubro: 'restaurante',
		categoria: 'Rubro',
		category: 'Rubro',
		version: '0.1.0',
		descripcion: 'Nativo para el rubro de restaurantes.',
		autor: 'Aaron lomas',
		rutaLocal: RUTA_PLUGIN_RESTAURANT,
		icono: resolverIcono('IconChefHat'),
		permisos: ['taxor:drafts', 'taxor:vouchers', 'taxor:products', 'taxor:cash'],
		vistas: [
			{
				id: 'restaurant-salon',
				nombre: 'Comensal',
				ubicacion: 'sidebar:rubros',
				icono: resolverIcono('IconChefHat')
			}
		],
		comandos: [
			{ id: 'restaurant.abrirMesa', titulo: 'Abrir Mesa', categoria: 'Restaurante' },
			{
				id: 'restaurant.gestionarMesas',
				titulo: 'Gestionar Salones y Mesas',
				categoria: 'Restaurante'
			}
		],
		schemaFile: 'schema.sql',
		// Restauramos el estado de instalacion desde localStorage
		instalado: idsInstalados.has('tx-pl-restaurant')
	}
];

/** Raices locales que se inspeccionan buscando manifest.json. */
const RUTAS_MANIFIESTOS_LOCALES = [RUTA_PLUGIN_RESTAURANT];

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
	const store = writable<CatalogPlugin[]>(PLUGINS_DISPONIBLES_INICIALES);

	// Si habia plugins instalados en localStorage, registrarlos al arrancar
	const instaladosIniciales = PLUGINS_DISPONIBLES_INICIALES.filter((p) => p.instalado);
	for (const plugin of instaladosIniciales) {
		registrarEnRegistry(plugin);
	}

	async function ejecutarSincronizacion() {
		const actuales = get(store);
		const instalados = new Set(actuales.filter((p) => p.instalado).map((p) => p.id));
		const fusionados = new Map(actuales.map((plugin) => [plugin.id, plugin]));

		for (const rutaLocal of RUTAS_MANIFIESTOS_LOCALES) {
			try {
				const manifest = await leerManifestLocal(rutaLocal);
				const plugin = catalogPluginDesdeManifest(manifest, instalados.has(manifest.id));
				fusionados.set(plugin.id, plugin);
			} catch (error) {
				console.warn(`[plugins] No se pudo sincronizar el manifest en ${rutaLocal}:`, error);
			}
		}

		const plugins = Array.from(fusionados.values());
		store.set(plugins);

		// Si el plugin ya estaba instalado, refrescamos el registry con los datos del manifest.
		for (const plugin of plugins.filter((p) => p.instalado)) {
			registrarEnRegistry(plugin);
		}
	}

	let sincronizando: Promise<void> | undefined;

	return {
		subscribe: store.subscribe,

		/**
		 * Relee los manifest.json locales y refleja sus cambios en el catalogo.
		 */
		sincronizarDesdeManifiestos(): Promise<void> {
			sincronizando ??= ejecutarSincronizacion().finally(() => {
				sincronizando = undefined;
			});
			return sincronizando;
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
