import type { Component, ComponentType } from 'svelte';

/**
 * Representa una vista o pantalla aportada por un plugin de rubro
 */
export interface PluginView {
	id: string;
	nombre: string;
	icono?: ComponentType;
	vista: Component<any>;
	props?: Record<string, unknown>;
	accesoRequerido?: string;
}

/**
 * Manifiesto y definicion de un Plugin de Rubro (estilo VS Code extension)
 */
export interface TaxorPlugin {
	id: string;
	nombre: string;
	rubro: string;
	categoria?: string;
	category?: string;
	version: string;
	descripcion?: string;
	icono?: ComponentType;
	vistas: PluginView[];
	activo?: boolean;

	/**
	 * Se ejecuta una sola vez al registrar el plugin (onMount del sistema).
	 * Equivalente a `activate` en VS Code.
	 */
	onInit?: () => void | Promise<void>;

	/**
	 * Se ejecuta cuando el usuario instala el plugin desde el catalogo.
	 * Ideal para correr migraciones de base de datos, seeds, etc.
	 */
	onInstall?: () => void | Promise<void>;

	/**
	 * Se ejecuta cuando el usuario desinstala el plugin.
	 * Puede usarse para limpiar recursos, caches, etc.
	 */
	onUninstall?: () => void | Promise<void>;
}
