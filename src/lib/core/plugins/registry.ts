import { writable, derived, get } from 'svelte/store';
import type { TaxorPlugin, PluginView } from './types';

function createPluginRegistry() {
	const pluginsStore = writable<Map<string, TaxorPlugin>>(new Map());

	return {
		subscribe: pluginsStore.subscribe,

		/**
		 * Registra un plugin en el sistema Taxor
		 */
		register(plugin: TaxorPlugin) {
			pluginsStore.update((map) => {
				const nuevoMapa = new Map(map);
				nuevoMapa.set(plugin.id, {
					...plugin,
					activo: plugin.activo ?? true
				});
				return nuevoMapa;
			});

			if (plugin.onInit) {
				try {
					const res = plugin.onInit();
					if (res instanceof Promise) {
						res.catch((err) => console.error(`Error inicializando plugin ${plugin.id}:`, err));
					}
				} catch (err) {
					console.error(`Error síncrono inicializando plugin ${plugin.id}:`, err);
				}
			}
		},

		/**
		 * Desregistra un plugin
		 */
		unregister(pluginId: string) {
			pluginsStore.update((map) => {
				const nuevoMapa = new Map(map);
				nuevoMapa.delete(pluginId);
				return nuevoMapa;
			});
		},

		/**
		 * Habilita o deshabilita un plugin
		 */
		setActivo(pluginId: string, activo: boolean) {
			pluginsStore.update((map) => {
				const nuevoMapa = new Map(map);
				const plug = nuevoMapa.get(pluginId);
				if (plug) {
					nuevoMapa.set(pluginId, { ...plug, activo });
				}
				return nuevoMapa;
			});
		},

		/**
		 * Obtiene la lista actual de plugins
		 */
		getAll(): TaxorPlugin[] {
			return Array.from(get(pluginsStore).values());
		},

		/**
		 * Obtiene un plugin por ID
		 */
		getPlugin(pluginId: string): TaxorPlugin | undefined {
			return get(pluginsStore).get(pluginId);
		}
	};
}

export const pluginRegistry = createPluginRegistry();

/**
 * Plugins activos en el sistema
 */
export const activePlugins = derived(pluginRegistry, ($plugins) =>
	Array.from($plugins.values()).filter((p) => p.activo)
);

/**
 * Vistas de plugins activas para el menú de navegación
 */
export const pluginViews = derived(activePlugins, ($active) => {
	const vistas: PluginView[] = [];
	for (const p of $active) {
		vistas.push(...p.vistas);
	}
	return vistas;
});

