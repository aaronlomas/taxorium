import type { Component } from 'svelte';

import SettingsView from '../features/settings/SettingsView.svelte';
import PreferencesView from '../features/settings/PreferencesView.svelte';
import ProfileView from '../features/account/ProfileView.svelte';
import SellerView from '../features/account/SellerView.svelte';
import SellerPosView from '../features/account/SellerPosView.svelte';

import {
	todasLasSecciones,
	type ElementoNavegacion,
	type SubItemNavegacion
} from './sidebar/navigation';

/** Vista resuelta para una pestaña: componente a renderizar y props con las que abrirlo. */
export interface VistaResuelta {
	componente: Component<any>;
	props: Record<string, unknown>;
}

/**
 * Rutas de opciones que se abren fuera del sidebar (menús de cuenta y configuración).
 * El resto de rutas se derivan de `navigation.ts`, que es la única fuente de verdad
 * de la jerarquía del menú.
 */
const rutasDeAplicacion: Record<string, VistaResuelta> = {
	Configuración: { componente: SettingsView, props: {} },
	Preferencias: { componente: PreferencesView, props: {} },
	'Mi Cuenta': { componente: ProfileView, props: {} },
	'Mis Puntos de Venta': { componente: SellerView, props: {} },
	'Mi Punto de Venta': { componente: SellerPosView, props: {} }
};

function vistaDeHoja(opcion: ElementoNavegacion | SubItemNavegacion): [string, VistaResuelta][] {
	if (!opcion.vista) return [];
	return [[opcion.nombre, { componente: opcion.vista, props: opcion.props ?? {} }]];
}

function rutasDeElemento(elemento: ElementoNavegacion): [string, VistaResuelta][] {
	const propias = vistaDeHoja(elemento);
	const deSubitems = (elemento.subitems ?? []).flatMap(vistaDeHoja);

	return [...propias, ...deSubitems];
}

/** Mapa `nombre visible → vista resuelta`, generado desde la configuración de navegación. */
export const viewRoutes: Record<string, VistaResuelta> = {
	...rutasDeAplicacion,
	...todasLasSecciones
		.flatMap((seccion) => seccion.elementos)
		.flatMap(rutasDeElemento)
		.reduce<Record<string, VistaResuelta>>((rutas, [nombre, vista]) => {
			rutas[nombre] = vista;
			return rutas;
		}, {})
};

import { get } from 'svelte/store';
import { pluginRegistry, pluginViews } from '$lib/core/plugins';
import { datosVistaPlugin, pluginIdDelDetalle } from '$lib/core/plugins/ids';
import { vistaUnicaPorNombre } from '$lib/core/plugins/seleccion';
import PluginDetailView from '../features/plugins/PluginDetailView.svelte';

export function resolveView(tabId: string): VistaResuelta | null {
	if (viewRoutes[tabId]) return viewRoutes[tabId];

	const detalle = pluginIdDelDetalle(tabId);
	if (detalle) {
		return {
			componente: PluginDetailView,
			props: { pluginId: detalle }
		};
	}

	const vista = datosVistaPlugin(tabId);
	if (vista) {
		const pv = get(pluginRegistry)
			.get(vista.pluginId)
			?.vistas.find((v) => v.id === vista.vistaId);
		if (pv) {
			return { componente: pv.vista, props: pv.props ?? {} };
		}
	}

	// Compatibilidad con navegaciones programáticas que solo indican el nombre
	// visible. Si dos plugins repiten ese nombre, no se adivina cuál abrir.
	const pv = vistaUnicaPorNombre(get(pluginViews), tabId);
	if (pv) {
		return {
			componente: pv.vista,
			props: pv.props ?? {}
		};
	}

	return null;
}
