import { isTauri } from '@tauri-apps/api/core';
import { readTextFile } from '@tauri-apps/plugin-fs';
import {
	IconBuildingStore,
	IconChefHat,
	IconLayoutDashboard,
	IconPill,
	IconPuzzle,
	IconSettings,
	IconShoppingCart,
	IconTools,
	IconToolsKitchen2
} from '@tabler/icons-svelte';
import type { ComponentType } from 'svelte';

/** Raíz del paquete de desarrollo del plugin de restaurante. */
export const RUTA_PLUGIN_RESTAURANT = '/home/us-dala/Escritorio/tx-pl-restaurant/';

const ICONOS_POR_NOMBRE: Record<string, ComponentType> = {
	IconBuildingStore,
	IconChefHat,
	IconLayoutDashboard,
	IconPill,
	IconPuzzle,
	IconSettings,
	IconShoppingCart,
	IconTools,
	IconToolsKitchen2
};

/** Resuelve un nombre de icono del manifest a un componente Tabler real. */
export function resolverIcono(nombre?: string): ComponentType {
	return (nombre && ICONOS_POR_NOMBRE[nombre]) || IconPuzzle;
}

type Texto = string | undefined | null;

interface ManifestVistaRaw {
	id?: Texto;
	nombre?: Texto;
	name?: Texto;
	icono?: Texto;
	icon?: Texto;
	ubicacion?: Texto;
	location?: Texto;
}

interface ManifestComandoRaw {
	id?: Texto;
	titulo?: Texto;
	title?: Texto;
	categoria?: Texto;
	category?: Texto;
}

interface ManifestRaw {
	id?: Texto;
	name?: Texto;
	nombre?: Texto;
	version?: Texto;
	description?: Texto;
	descripcion?: Texto;
	author?: Texto;
	autor?: Texto;
	rubro?: Texto;
	categoria?: Texto;
	category?: Texto;
	icono?: Texto;
	icon?: Texto;
	schema?: Texto;
	schemaFile?: Texto;
	permissions?: unknown;
	contributes?: {
		views?: unknown;
		commands?: unknown;
	};
}

export interface ManifestVista {
	id: string;
	nombre: string;
	ubicacion: string;
	iconoNombre?: string;
}

export interface ManifestComando {
	id: string;
	titulo: string;
	categoria?: string;
}

/** Representación normalizada del manifest de una extensión local. */
export interface ManifestLocal {
	id: string;
	nombre: string;
	rubro: string;
	categoria: string;
	category: string;
	version: string;
	descripcion: string;
	autor: string;
	rutaLocal: string;
	permisos: string[];
	vistas: ManifestVista[];
	comandos: ManifestComando[];
	schemaFile: string;
	iconoNombre?: string;
}

function texto(...valores: Texto[]): string | undefined {
	for (const valor of valores) {
		if (typeof valor === 'string' && valor.trim()) return valor.trim();
	}
	return undefined;
}

function comoArreglo(valor: unknown): Record<string, unknown>[] {
	if (!Array.isArray(valor)) return [];
	return valor.filter(
		(item): item is Record<string, unknown> => typeof item === 'object' && item !== null
	);
}

/**
 * Parsea y normaliza el contenido de un manifest.json.
 * Acepta las claves en español del plugin de restaurante y alias en inglés.
 */
export function parsearManifest(contenido: string, rutaLocal: string): ManifestLocal {
	let raw: ManifestRaw;
	try {
		raw = JSON.parse(contenido) as ManifestRaw;
	} catch {
		throw new Error('manifest.json no contiene JSON válido');
	}

	if (!raw || typeof raw !== 'object') {
		throw new Error('manifest.json debe contener un objeto');
	}

	const id = texto(raw.id);
	if (!id) {
		throw new Error('manifest.json requiere el campo "id"');
	}

	const vistas: ManifestVista[] = comoArreglo(raw.contributes?.views).map((vista, indice) => {
		const v = vista as ManifestVistaRaw;
		return {
			id: texto(v.id) ?? `vista-${indice + 1}`,
			nombre: texto(v.nombre, v.name, v.id) ?? `Vista ${indice + 1}`,
			ubicacion: texto(v.ubicacion, v.location) ?? 'sidebar:rubros',
			iconoNombre: texto(v.icono, v.icon)
		};
	});

	const comandos: ManifestComando[] = comoArreglo(raw.contributes?.commands).map((comando) => {
		const c = comando as ManifestComandoRaw;
		return {
			id: texto(c.id) ?? '',
			titulo: texto(c.titulo, c.title) ?? '',
			categoria: texto(c.categoria, c.category)
		};
	});

	const permisos = Array.isArray(raw.permissions)
		? raw.permissions.filter((p): p is string => typeof p === 'string' && p.trim().length > 0)
		: [];

	const categoria = texto(raw.category, raw.categoria) ?? 'Rubro';

	return {
		id,
		nombre: texto(raw.name, raw.nombre) ?? id,
		rubro: texto(raw.rubro) ?? id,
		categoria,
		category: categoria,
		version: texto(raw.version) ?? '0.0.0',
		descripcion: texto(raw.description, raw.descripcion) ?? '',
		autor: texto(raw.author, raw.autor) ?? 'Desconocido',
		rutaLocal,
		permisos,
		vistas,
		comandos,
		schemaFile: texto(raw.schema, raw.schemaFile) ?? 'schema.sql',
		iconoNombre: texto(raw.icono, raw.icon) ?? vistas[0]?.iconoNombre
	};
}

/** Lee el manifest.json de un paquete local instalado en el escritorio. */
export async function leerManifestLocal(rutaLocal: string): Promise<ManifestLocal> {
	if (!isTauri()) {
		throw new Error('La lectura de manifests locales solo está disponible en Tauri');
	}

	const base = rutaLocal.replace(/[\\/]+$/, '');
	const contenido = await readTextFile(`${base}/manifest.json`);
	return parsearManifest(contenido, `${base}/`);
}
