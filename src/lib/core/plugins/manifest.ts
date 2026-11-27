import { isTauri } from '@tauri-apps/api/core';
import { desktopDir } from '@tauri-apps/api/path';
import { readDir, readTextFile } from '@tauri-apps/plugin-fs';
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

export const LOCAL_PLUGINS_DEV_ENDPOINT = '/__taxorium/local-plugins';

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
	details?: Texto;
	detailsFile?: Texto;
	repository?: Texto;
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
	repository?: string;
	permisos: string[];
	vistas: ManifestVista[];
	comandos: ManifestComando[];
	schemaFile: string;
	detailsFile: string;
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
		repository: texto(raw.repository),
		permisos,
		vistas,
		comandos,
		schemaFile: texto(raw.schema, raw.schemaFile) ?? 'schema.sql',
		detailsFile: texto(raw.details, raw.detailsFile) ?? 'DETAILS.md',
		iconoNombre: texto(raw.icono, raw.icon) ?? vistas[0]?.iconoNombre
	};
}

/** Lee el manifest.json de una carpeta de extensión en el escritorio local. */
export async function leerManifestLocal(rutaLocal: string): Promise<ManifestLocal> {
	const base = rutaLocal.replace(/\\/g, '/').replace(/\/+$/, '');
	const filePath = `${base}/manifest.json`;

	if (isTauri()) {
		const contenido = await readTextFile(filePath);
		return parsearManifest(contenido, `${base}/`);
	}

	if (typeof fetch !== 'undefined' && import.meta.env?.DEV) {
		const fsUrl = filePath.startsWith('/') ? `/@fs${filePath}` : `/@fs/${filePath}`;
		const res = await fetch(fsUrl);
		if (!res.ok) {
			throw new Error(`No se encontró manifest local en ${filePath} (HTTP ${res.status})`);
		}
		const contenido = await res.text();
		return parsearManifest(contenido, `${base}/`);
	}

	throw new Error('La lectura de manifests locales solo está disponible en Tauri o DEV');
}

/**
 * Escanea exclusivamente el Escritorio del usuario (Windows, Linux o macOS)
 * buscando carpetas de desarrollo que contengan `manifest.json`.
 */
export async function descubrirManifestsLocales(): Promise<ManifestLocal[]> {
	if (isTauri()) {
		try {
			const escritorioRaw = await desktopDir();
			const escritorio = escritorioRaw.replace(/\\/g, '/').replace(/\/+$/, '');
			const entradas = await readDir(escritorio);
			const encontrados: ManifestLocal[] = [];

			for (const entrada of entradas) {
				if (!entrada.isDirectory || !entrada.name) continue;
				if (
					entrada.name.startsWith('.') ||
					entrada.name === 'node_modules' ||
					entrada.name === 'taxorium'
				) {
					continue;
				}

				const base = `${escritorio}/${entrada.name}`;
				try {
					const contenido = await readTextFile(`${base}/manifest.json`);
					encontrados.push(parsearManifest(contenido, `${base}/`));
				} catch {
					// Carpeta normal del escritorio sin manifest.json — ignorar
				}
			}

			return encontrados;
		} catch (error) {
			console.warn('[plugins] No se pudo escanear el Escritorio local:', error);
			return [];
		}
	}

	if (typeof fetch !== 'undefined' && import.meta.env?.DEV) {
		try {
			const res = await fetch(LOCAL_PLUGINS_DEV_ENDPOINT);
			if (!res.ok) return [];
			const data = (await res.json()) as {
				plugins?: Array<{ rutaLocal?: string; rawJson?: string }>;
			};
			if (!Array.isArray(data?.plugins)) return [];

			const encontrados: ManifestLocal[] = [];
			for (const item of data.plugins) {
				if (!item?.rutaLocal || !item?.rawJson) continue;
				try {
					encontrados.push(parsearManifest(item.rawJson, item.rutaLocal));
				} catch (error) {
					console.warn(`[plugins] Manifest local inválido en ${item.rutaLocal}:`, error);
				}
			}
			return encontrados;
		} catch {
			return [];
		}
	}

	return [];
}

/**
 * Lee el manifest.json desde una URL remota (GitHub raw).
 * La rutaLocal del manifest resultante será la URL base del repositorio remoto,
 * lo que permite a details.ts hacer fetch de DETAILS.md y schema.sql por HTTP.
 */
export async function leerManifestRemoto(rawUrl: string): Promise<ManifestLocal> {
	const res = await fetch(rawUrl);
	if (!res.ok) {
		throw new Error(`HTTP ${res.status} al obtener manifest remoto: ${rawUrl}`);
	}
	const contenido = await res.text();
	// La base remota es la URL sin el nombre del archivo (ej. manifest.json)
	const baseUrl = rawUrl.replace(/manifest\.json([?#].*)?$/, '');
	return parsearManifest(contenido, baseUrl);
}
