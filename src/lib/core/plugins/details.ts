import { isTauri } from '@tauri-apps/api/core';
import { readFile, readTextFile } from '@tauri-apps/plugin-fs';
import { Marked } from 'marked';

export interface DetailsFrontmatter {
	accent?: string;
	bannerBg?: string;
	bannerText?: string;
	[key: string]: string | undefined;
}

export interface ParsedDetailsDocument {
	frontmatter: DetailsFrontmatter;
	markdown: string;
	html: string;
}

const markedInstance = new Marked({
	gfm: true,
	breaks: false
});

const MIME_BY_EXT: Record<string, string> = {
	'.png': 'image/png',
	'.jpg': 'image/jpeg',
	'.jpeg': 'image/jpeg',
	'.gif': 'image/gif',
	'.webp': 'image/webp',
	'.svg': 'image/svg+xml',
	'.ico': 'image/x-icon',
	'.avif': 'image/avif'
};

const BLOCKED_TAGS = new Set([
	'script',
	'style',
	'iframe',
	'object',
	'embed',
	'applet',
	'frame',
	'frameset',
	'form',
	'input',
	'textarea',
	'select',
	'button',
	'meta',
	'link',
	'base',
	'foreignobject'
]);

const ALLOWED_SVG_TAGS = new Set([
	'svg',
	'path',
	'circle',
	'rect',
	'line',
	'polyline',
	'polygon',
	'ellipse',
	'g',
	'defs',
	'lineargradient',
	'radialgradient',
	'stop',
	'text',
	'tspan'
]);

const SAFE_HREF_PROTOCOLS = ['https:', 'http:', 'mailto:'];

/** Normaliza la ruta base local de un plugin sin barra final. */
export function normalizarRutaPlugin(rutaLocal: string): string {
	return rutaLocal.replace(/[\\/]+$/, '');
}

/**
 * Resuelve una ruta relativa de recurso (ej. "./assets/banner.png") dentro de la
 * carpeta de la extensión. Bloquea intentos de salir del directorio con "..".
 */
export function resolverRutaAssetLocal(rutaLocal: string, recurso: string): string | null {
	const limpio = recurso.trim();
	if (!limpio) return null;

	// URLs externas, blob o data URIs no son rutas locales
	if (/^(https?:|data:|blob:|mailto:|#|\/@fs\/)/i.test(limpio)) {
		return null;
	}

	const sinPrefijo = limpio.replace(/^\.\//, '').replace(/^\/+/, '');
	const segmentos = sinPrefijo.split(/[\\/]+/).filter(Boolean);
	if (segmentos.length === 0) return null;
	if (segmentos.some((s) => s === '..' || s === '.')) return null;

	const base = normalizarRutaPlugin(rutaLocal);
	return `${base}/${segmentos.join('/')}`;
}

function obtenerMimePorRuta(ruta: string): string {
	const idx = ruta.lastIndexOf('.');
	if (idx === -1) return 'application/octet-stream';
	const ext = ruta.slice(idx).toLowerCase();
	return MIME_BY_EXT[ext] ?? 'application/octet-stream';
}

/**
 * Extrae frontmatter YAML simple (`--- ... ---`) al inicio de DETAILS.md.
 */
export function parsearFrontmatterDetails(raw: string): {
	frontmatter: DetailsFrontmatter;
	markdown: string;
} {
	const match = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/);
	if (!match) {
		return { frontmatter: {}, markdown: raw };
	}

	const [, bloqueMeta, resto] = match;
	const frontmatter: DetailsFrontmatter = {};

	for (const linea of bloqueMeta.split(/\r?\n/)) {
		const trimmed = linea.trim();
		if (!trimmed || trimmed.startsWith('#')) continue;
		const sep = trimmed.indexOf(':');
		if (sep === -1) continue;
		const clave = trimmed.slice(0, sep).trim();
		let valor = trimmed.slice(sep + 1).trim();
		if (
			(valor.startsWith('"') && valor.endsWith('"')) ||
			(valor.startsWith("'") && valor.endsWith("'"))
		) {
			valor = valor.slice(1, -1);
		}
		if (clave && valor) {
			frontmatter[clave] = valor;
		}
	}

	return { frontmatter, markdown: resto };
}

function sanitizarEstiloInline(styleValue: string): string {
	const sinComentarios = styleValue.replace(/\/\*[\s\S]*?\*\//g, '');
	if (
		/expression\s*\(|javascript:|vbscript:|-moz-binding|behavior\s*:|@import/i.test(sinComentarios)
	) {
		return '';
	}
	return sinComentarios;
}

function esHrefSeguro(url: string): boolean {
	const trimmed = url.trim();
	if (!trimmed) return false;
	if (trimmed.startsWith('#')) return true;
	try {
		const parsed = new URL(trimmed, 'https://taxorium.local');
		// Si no tenía esquema, URL resolvió contra taxorium.local; solo permitimos si es relativo explícito o ancla
		if (!/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(trimmed)) {
			return !trimmed.startsWith('//');
		}
		return SAFE_HREF_PROTOCOLS.includes(parsed.protocol.toLowerCase());
	} catch {
		return false;
	}
}

function esSrcSeguro(url: string): boolean {
	const trimmed = url.trim();
	if (!trimmed) return false;
	if (/^(https?:|blob:|\/@fs\/)/i.test(trimmed)) return true;
	if (/^data:image\/(png|jpeg|jpg|gif|webp|avif|svg\+xml|x-icon);/i.test(trimmed)) {
		return true;
	}
	// Ruta relativa a un asset local (se resolverá luego a blob: o /@fs/)
	return !/^[a-zA-Z][a-zA-Z0-9+.-]*:/i.test(trimmed) && !trimmed.startsWith('//');
}

function sanitizarHtmlConDom(html: string): string {
	const parser = new DOMParser();
	const doc = parser.parseFromString(html, 'text/html');

	const recorrer = (nodo: Element) => {
		const hijos = Array.from(nodo.children);
		for (const hijo of hijos) {
			const tag = hijo.tagName.toLowerCase();

			if (BLOCKED_TAGS.has(tag)) {
				hijo.remove();
				continue;
			}

			// Validar etiquetas dentro de <svg>
			if (hijo.namespaceURI === 'http://www.w3.org/2000/svg' && !ALLOWED_SVG_TAGS.has(tag)) {
				hijo.remove();
				continue;
			}

			for (const attr of Array.from(hijo.attributes)) {
				const nombre = attr.name.toLowerCase();
				const valor = attr.value;

				if (nombre.startsWith('on') || nombre === 'srcdoc' || nombre === 'formaction') {
					hijo.removeAttribute(attr.name);
					continue;
				}

				if (nombre === 'style') {
					const limpio = sanitizarEstiloInline(valor);
					if (limpio) {
						hijo.setAttribute('style', limpio);
					} else {
						hijo.removeAttribute('style');
					}
					continue;
				}

				if (nombre === 'href' || nombre === 'xlink:href') {
					if (!esHrefSeguro(valor)) {
						hijo.removeAttribute(attr.name);
					} else if (tag === 'a' && /^https?:/i.test(valor.trim())) {
						hijo.setAttribute('target', '_blank');
						hijo.setAttribute('rel', 'noopener noreferrer');
					}
					continue;
				}

				if (nombre === 'src') {
					if (!esSrcSeguro(valor)) {
						hijo.removeAttribute(attr.name);
					}
				}
			}

			recorrer(hijo);
		}
	};

	recorrer(doc.body);
	return doc.body.innerHTML;
}

function sanitizarHtmlFallback(html: string): string {
	let limpio = html;
	for (const tag of BLOCKED_TAGS) {
		const regex = new RegExp(`<${tag}\\b[^>]*>[\\s\\S]*?<\\/${tag}>|<${tag}\\b[^>]*\\/?>`, 'gi');
		limpio = limpio.replace(regex, '');
	}
	limpio = limpio.replace(/\s+on[a-z]+\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/gi, '');
	limpio = limpio.replace(
		/(href|src)\s*=\s*(["'])\s*(javascript:|vbscript:)[\s\S]*?\2/gi,
		'$1="#"'
	);
	return limpio;
}

/**
 * Sanitiza HTML generado desde DETAILS.md manteniendo estilos inline, colores,
 * imágenes, badges y stickers SVG mientras bloquea scripts y handlers peligrosos.
 */
export function sanitizarHtmlDetails(html: string): string {
	if (typeof DOMParser !== 'undefined') {
		return sanitizarHtmlConDom(html);
	}
	return sanitizarHtmlFallback(html);
}

/**
 * Convierte el contenido crudo de DETAILS.md a frontmatter + HTML sanitizado.
 */
export function renderizarDetailsMarkdown(raw: string): ParsedDetailsDocument {
	const { frontmatter, markdown } = parsearFrontmatterDetails(raw);
	const htmlCrudo = markedInstance.parse(markdown, { async: false }) as string;
	const html = sanitizarHtmlDetails(htmlCrudo);

	return { frontmatter, markdown, html };
}

/**
 * Lee un archivo de texto dentro de la carpeta del plugin (DETAILS.md, schema.sql, etc.).
 * Soporta tanto rutas locales (Tauri FS / /@fs/ dev) como URLs remotas (https://raw.githubusercontent.com/...).
 * Retorna `null` si no existe o si no puede leerse en el entorno actual.
 */
export async function leerArchivoPluginTexto(
	rutaLocal: string,
	archivoRelativo: string
): Promise<string | null> {
	// Fuente remota: rutaLocal es una URL base (ej. https://raw.githubusercontent.com/...)
	if (/^https?:\/\//i.test(rutaLocal)) {
		const limpio = archivoRelativo.replace(/^\.\//, '').replace(/^\/+/, '');
		const url = `${rutaLocal.replace(/\/+$/, '')}/${limpio}`;
		try {
			const res = await fetch(url);
			if (!res.ok) return null;
			return await res.text();
		} catch {
			return null;
		}
	}

	const absPath = resolverRutaAssetLocal(rutaLocal, archivoRelativo);
	if (!absPath) return null;

	if (isTauri()) {
		try {
			return await readTextFile(absPath);
		} catch {
			return null;
		}
	}

	if (typeof fetch !== 'undefined' && import.meta.env?.DEV) {
		try {
			const fsUrl = absPath.startsWith('/') ? `/@fs${absPath}` : `/@fs/${absPath}`;
			const res = await fetch(fsUrl);
			if (!res.ok) return null;
			return await res.text();
		} catch {
			return null;
		}
	}

	return null;
}

/**
 * Carga un asset de imagen/sticker del plugin y devuelve una URL usable.
 * Para plugins remotos, los assets HTTPS se devuelven directamente como URL.
 * Para plugins locales usa blob: (Tauri) o /@fs/ (dev web).
 */
export async function cargarAssetLocalUrl(
	rutaLocal: string,
	srcRelativo: string
): Promise<{ url: string; revocable: boolean } | null> {
	// Fuente remota: construir URL absoluta directa
	if (/^https?:\/\//i.test(rutaLocal)) {
		const limpio = srcRelativo.replace(/^\.\//, '').replace(/^\/+/, '');
		const url = `${rutaLocal.replace(/\/+$/, '')}/${limpio}`;
		return { url, revocable: false };
	}

	const absPath = resolverRutaAssetLocal(rutaLocal, srcRelativo);
	if (!absPath) return null;

	if (isTauri()) {
		try {
			const bytes = await readFile(absPath);
			const blob = new Blob([bytes], { type: obtenerMimePorRuta(absPath) });
			return { url: URL.createObjectURL(blob), revocable: true };
		} catch {
			return null;
		}
	}

	if (import.meta.env?.DEV) {
		const fsUrl = absPath.startsWith('/') ? `/@fs${absPath}` : `/@fs/${absPath}`;
		return { url: fsUrl, revocable: false };
	}

	return null;
}

/**
 * Extrae los nombres de tablas declaradas con CREATE TABLE en el schema.sql del plugin.
 */
export function extraerTablasSchemaSql(sql: string): string[] {
	const tablas: string[] = [];
	const regex = /CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?[`"[]?([a-zA-Z0-9_]+)[`"\]]?/gi;
	let match: RegExpExecArray | null;
	while ((match = regex.exec(sql)) !== null) {
		if (match[1] && !tablas.includes(match[1])) {
			tablas.push(match[1]);
		}
	}
	return tablas;
}
