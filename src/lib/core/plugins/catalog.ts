import { writable, get, derived } from 'svelte/store';
import type { ComponentType } from 'svelte';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { pluginRegistry } from './registry';
import {
	cargarInstalados,
	guardarInstalados,
	cargarFuentePlugins,
	guardarFuentePlugins
} from './persistence';
import { taxorNotify } from '$lib/core/notify';
import { configStore } from '$lib/integrations/tauri/nodeConfig';
import ExtensionHostView from '$lib/components/ui/features/plugins/ExtensionHostView.svelte';
import { localPluginViews } from 'virtual:taxorium-local-plugins';
import {
	descubrirManifestsLocales,
	leerManifestRemoto,
	resolverIcono,
	type ManifestLocal
} from './manifest';
import { descubrirPluginsGithub, type FuentePlugins } from './sources';
import { claveAccesoExtension } from './access';
import { extensionesClient, type ExtensionServidor } from './server';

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
	/** Nombre del icono tal como aparece en el manifest (para compartirlo con las cajas). */
	iconoNombre?: string;
	permisos: string[];
	vistas: Array<{
		id: string;
		nombre: string;
		ubicacion: string;
		icono?: ComponentType;
		iconoNombre?: string;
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
		iconoNombre: manifest.iconoNombre,
		permisos: manifest.permisos,
		vistas: manifest.vistas.map((vista) => ({
			id: vista.id,
			nombre: vista.nombre,
			ubicacion: vista.ubicacion,
			icono: resolverIcono(vista.iconoNombre ?? manifest.iconoNombre),
			iconoNombre: vista.iconoNombre ?? manifest.iconoNombre
		})),
		comandos: manifest.comandos,
		schemaFile: manifest.schemaFile,
		detailsFile: manifest.detailsFile,
		instalado
	};
}

function textoNoVacio(valor: unknown, fallback: string): string {
	return typeof valor === 'string' && valor.trim() ? valor.trim() : fallback;
}

/** Convierte los metadatos que envía el servidor en un plugin del catálogo local. */
function catalogPluginDesdeServidor(extension: ExtensionServidor): CatalogPlugin {
	const id = extension.id.trim();
	const iconoNombre =
		typeof extension.icono === 'string' && extension.icono.trim()
			? extension.icono.trim()
			: undefined;
	const categoria = textoNoVacio(extension.categoria ?? extension.category, 'Rubro');

	return {
		id,
		nombre: textoNoVacio(extension.nombre, id),
		rubro: textoNoVacio(extension.rubro, id),
		categoria,
		category: categoria,
		version: textoNoVacio(extension.version, '0.0.0'),
		descripcion: typeof extension.descripcion === 'string' ? extension.descripcion : '',
		autor: textoNoVacio(extension.autor, 'Desconocido'),
		rutaLocal: '',
		repository:
			typeof extension.repository === 'string' && extension.repository.trim()
				? extension.repository.trim()
				: undefined,
		icono: resolverIcono(iconoNombre),
		iconoNombre,
		permisos: Array.isArray(extension.permisos)
			? extension.permisos.filter((p): p is string => typeof p === 'string' && p.trim().length > 0)
			: [],
		vistas: Array.isArray(extension.vistas)
			? extension.vistas
					.filter((vista) => vista && typeof vista.id === 'string' && vista.id.trim().length > 0)
					.map((vista) => {
						const iconoVista =
							typeof vista.icono === 'string' && vista.icono.trim()
								? vista.icono.trim()
								: iconoNombre;
						return {
							id: vista.id,
							nombre: textoNoVacio(vista.nombre, vista.id),
							ubicacion: textoNoVacio(vista.ubicacion, 'sidebar:rubros'),
							icono: resolverIcono(iconoVista),
							iconoNombre: iconoVista
						};
					})
			: [],
		comandos: Array.isArray(extension.comandos)
			? extension.comandos
					.filter((comando) => comando && typeof comando.id === 'string' && comando.id.trim())
					.map((comando) => ({
						id: comando.id,
						titulo: textoNoVacio(comando.titulo, comando.id),
						categoria:
							typeof comando.categoria === 'string' && comando.categoria.trim()
								? comando.categoria.trim()
								: undefined
					}))
			: [],
		schemaFile: textoNoVacio(extension.schemaFile, 'schema.sql'),
		detailsFile: textoNoVacio(extension.detailsFile, 'DETAILS.md'),
		instalado: true
	};
}

/** Metadatos que el servidor expone a las cajas (sin rutas ni código local). */
function serializarExtensionesServidor(plugins: readonly CatalogPlugin[]) {
	return plugins
		.filter((plugin) => plugin.instalado)
		.map((plugin) => ({
			id: plugin.id,
			nombre: plugin.nombre,
			rubro: plugin.rubro,
			categoria: plugin.categoria,
			category: plugin.category,
			version: plugin.version,
			descripcion: plugin.descripcion,
			autor: plugin.autor,
			repository: plugin.repository,
			icono: plugin.iconoNombre,
			permisos: plugin.permisos,
			vistas: plugin.vistas.map((vista) => ({
				id: vista.id,
				nombre: vista.nombre,
				ubicacion: vista.ubicacion,
				icono: vista.iconoNombre
			})),
			comandos: plugin.comandos,
			schemaFile: plugin.schemaFile,
			detailsFile: plugin.detailsFile
		}));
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
			accesoRequerido: claveAccesoExtension(plugin.id),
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
	/** IDs de extensiones que esta caja recibió del servidor. */
	let idsServidor = new Set<string>();

	/** Publica en el equipo servidor las extensiones instaladas para que las cajas las vean. */
	async function publicarExtensionesServidor() {
		if (!isTauri()) return;
		if (get(configStore).role !== 'server') return;

		const extensiones = serializarExtensionesServidor(get(store));
		try {
			await invoke('guardar_extensiones_locales', { extensiones });
		} catch (err) {
			console.warn('[plugins] No se pudieron publicar las extensiones del servidor:', err);
		}
	}

	/** Reemplaza las extensiones remotas por la lista actual del servidor. */
	function aplicarExtensionesServidor(extensiones: ExtensionServidor[]) {
		const validas = extensiones.filter(
			(extension) => extension && typeof extension.id === 'string' && extension.id.trim().length > 0
		);
		const nuevas = validas.map(catalogPluginDesdeServidor);
		const nuevosIds = new Set(nuevas.map((plugin) => plugin.id));
		const anteriores = idsServidor;

		for (const id of anteriores) {
			if (!nuevosIds.has(id)) pluginRegistry.unregister(id);
		}
		idsServidor = nuevosIds;

		store.update((actuales) => [
			...actuales.filter((plugin) => !anteriores.has(plugin.id) && !nuevosIds.has(plugin.id)),
			...nuevas
		]);

		for (const plugin of nuevas) {
			registrarEnRegistry(plugin);
		}
	}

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

			await publicarExtensionesServidor();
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
			// Una caja nunca descubre ni instala extensiones desde su propio disco.
			if (get(configStore).role === 'client') {
				return Promise.resolve();
			}
			if (forzar || !sincronizando) {
				sincronizando = ejecutarSincronizacion().finally(() => {
					sincronizando = undefined;
				});
			}
			return sincronizando;
		},

		/**
		 * Sincroniza según el rol del nodo: el servidor lee sus manifests locales
		 * y publica las instaladas; la caja carga las extensiones del servidor.
		 */
		sincronizarEntorno(forzar = false): Promise<void> {
			if (get(configStore).role === 'client') {
				return this.cargarExtensionesServidor();
			}
			return this.sincronizarDesdeManifiestos(forzar);
		},

		/**
		 * Obtiene del servidor las extensiones instaladas y las registra como
		 * vistas disponibles en esta caja. Solo aplica al rol cliente.
		 */
		async cargarExtensionesServidor(): Promise<void> {
			if (get(configStore).role !== 'client') return;
			try {
				const extensiones = await extensionesClient.getExtensionesServidor();
				aplicarExtensionesServidor(extensiones);
			} catch (err) {
				console.warn('[plugins] No se pudieron cargar las extensiones del servidor:', err);
			}
		},

		/**
		 * Alterna la busqueda de extensiones entre local (disco) y exterior (GitHub).
		 */
		cambiarFuente(nuevaFuente: FuentePlugins): Promise<void> {
			if (get(configStore).role === 'client') {
				return Promise.resolve();
			}
			fuentePlugins.set(nuevaFuente);
			guardarFuentePlugins(nuevaFuente);
			return this.sincronizarDesdeManifiestos(true);
		},

		/**
		 * Instala un plugin desde el catalogo hacia el registry activo.
		 * Ejecuta el hook onInstall si esta definido.
		 */
		async instalar(pluginId: string) {
			if (get(configStore).role === 'client') {
				taxorNotify.error('Solo el servidor puede administrar extensiones.');
				return;
			}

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

			await publicarExtensionesServidor();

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
			if (get(configStore).role === 'client') {
				taxorNotify.error('Solo el servidor puede administrar extensiones.');
				return;
			}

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

			await publicarExtensionesServidor();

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
