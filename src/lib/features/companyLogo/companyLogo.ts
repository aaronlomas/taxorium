import { get, writable } from 'svelte/store';
import { open } from '@tauri-apps/plugin-dialog';
import { readFile } from '@tauri-apps/plugin-fs';
import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';

/** Lado estándar recomendado para logos cuadrados y alto máximo al normalizar. */
export const LOGO_STANDARD_SIZE = 256;

/** Ancho máximo al normalizar logos rectangulares o en formato banner. */
export const LOGO_BANNER_MAX_WIDTH = 640;

/**
 * Calcula las dimensiones finales conservando la proporción original sin recortar
 * ni distorsionar el logo (compatible tanto con modo estándar como modo banner).
 */
export function calculateNormalizedLogoDimensions(
	width: number,
	height: number,
	maxWidth = LOGO_BANNER_MAX_WIDTH,
	maxHeight = LOGO_STANDARD_SIZE
): { width: number; height: number } {
	if (width <= 0 || height <= 0) {
		return { width: LOGO_STANDARD_SIZE, height: LOGO_STANDARD_SIZE };
	}

	const scale = Math.min(maxWidth / width, maxHeight / height, 1);
	return {
		width: Math.max(1, Math.round(width * scale)),
		height: Math.max(1, Math.round(height * scale))
	};
}

const CACHE_KEY = 'taxorium_company_logo';
const CONFIG_KEY = 'company_logo';
const MAX_SOURCE_BYTES = 12 * 1024 * 1024;
const MIME_BY_EXTENSION: Record<string, string> = {
	png: 'image/png',
	jpg: 'image/jpeg',
	jpeg: 'image/jpeg',
	webp: 'image/webp'
};

type LogoValue = string | null;
type LogoSource = { bytes: Uint8Array; name: string };
type LoadedImage = HTMLImageElement | ImageBitmap;

function hasWindow(): boolean {
	return typeof window !== 'undefined';
}

function isTauri(): boolean {
	return (
		hasWindow() &&
		Boolean(
			(window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ ||
			(window as unknown as { __TAURI__?: unknown }).__TAURI__
		)
	);
}

function isValidLogoUrl(value: unknown): value is string {
	return (
		typeof value === 'string' && (value.startsWith('data:image/') || /^https?:\/\//i.test(value))
	);
}

function readCache(): LogoValue {
	if (!hasWindow()) return null;

	try {
		const value = window.localStorage.getItem(CACHE_KEY);
		return isValidLogoUrl(value) ? value : null;
	} catch {
		return null;
	}
}

function writeCache(value: LogoValue): void {
	if (!hasWindow()) return;

	try {
		if (value) window.localStorage.setItem(CACHE_KEY, value);
		else window.localStorage.removeItem(CACHE_KEY);
	} catch {
		// Sin almacenamiento local el logo sigue disponible en la sesión.
	}
}

const store = writable<LogoValue>(readCache());

function apply(value: LogoValue): LogoValue {
	const normalized = isValidLogoUrl(value) ? value : null;
	store.set(normalized);
	writeCache(normalized);
	return normalized;
}

async function persist(value: LogoValue): Promise<LogoValue> {
	const normalized = apply(value);

	if (isTauri()) {
		try {
			await configLocalClient.set(CONFIG_KEY, normalized ?? '');
		} catch {
			// La caché local ya quedó actualizada; el guardado remoto se reintenta
			// al restaurar la configuración del dispositivo.
		}
	}

	return normalized;
}

async function pickTauriSource(): Promise<LogoSource | null> {
	const selected = await open({
		multiple: false,
		filters: [{ name: 'Imágenes', extensions: ['png', 'jpg', 'jpeg', 'webp'] }]
	});

	if (typeof selected !== 'string') return null;

	const bytes = await readFile(selected);
	return { bytes, name: selected };
}

function pickBrowserSource(): Promise<LogoSource | null> {
	return new Promise((resolve, reject) => {
		const input = document.createElement('input');
		input.type = 'file';
		input.accept = 'image/png,image/jpeg,image/webp';

		input.onchange = async () => {
			const file = input.files?.[0];
			if (!file) {
				resolve(null);
				return;
			}

			if (file.size > MAX_SOURCE_BYTES) {
				reject(new Error('La imagen es demasiado grande. El límite es 12 MB.'));
				return;
			}

			try {
				resolve({ bytes: new Uint8Array(await file.arrayBuffer()), name: file.name });
			} catch (error) {
				reject(error);
			}
		};

		input.click();
	});
}

async function loadImage(blob: Blob): Promise<LoadedImage> {
	if (typeof createImageBitmap === 'function') return createImageBitmap(blob);

	return new Promise((resolve, reject) => {
		const url = URL.createObjectURL(blob);
		const image = new Image();
		image.onload = () => {
			URL.revokeObjectURL(url);
			resolve(image);
		};
		image.onerror = () => {
			URL.revokeObjectURL(url);
			reject(new Error('No se pudo leer la imagen seleccionada.'));
		};
		image.src = url;
	});
}

function imageDimensions(image: LoadedImage): { width: number; height: number } {
	if (typeof HTMLImageElement !== 'undefined' && image instanceof HTMLImageElement) {
		return { width: image.naturalWidth, height: image.naturalHeight };
	}

	return { width: image.width, height: image.height };
}

/** Escala y centra la imagen completa en un PNG con fondo blanco sin recortar sus bordes. */
async function normalizeLogo(source: LogoSource): Promise<string> {
	if (source.bytes.byteLength > MAX_SOURCE_BYTES) {
		throw new Error('La imagen es demasiado grande. El límite es 12 MB.');
	}

	const extension = source.name.split('.').pop()?.toLowerCase() ?? 'png';
	const mime = MIME_BY_EXTENSION[extension] ?? 'image/png';
	const buffer = source.bytes.buffer.slice(
		source.bytes.byteOffset,
		source.bytes.byteOffset + source.bytes.byteLength
	) as ArrayBuffer;

	const image = await loadImage(new Blob([buffer], { type: mime }));
	const { width, height } = imageDimensions(image);
	if (width <= 0 || height <= 0) {
		throw new Error('La imagen seleccionada no es válida.');
	}

	const target = calculateNormalizedLogoDimensions(width, height);
	const canvas = document.createElement('canvas');
	canvas.width = target.width;
	canvas.height = target.height;

	const context = canvas.getContext('2d');
	if (!context) {
		throw new Error('No se pudo procesar la imagen en este dispositivo.');
	}

	// Fondo blanco para que el logo se imprima igual en papel normal y térmico.
	context.fillStyle = '#ffffff';
	context.fillRect(0, 0, target.width, target.height);

	context.drawImage(image, 0, 0, width, height, 0, 0, target.width, target.height);

	if ('close' in image && typeof image.close === 'function') image.close();

	return canvas.toDataURL('image/png');
}

export const companyLogo = {
	subscribe: store.subscribe
};

export const companyLogoActions = {
	/** Recupera la copia local al iniciar la aplicación. */
	async restore(): Promise<void> {
		if (!hasWindow()) return;

		if (!isTauri()) return;

		try {
			const config = await configLocalClient.getAll();
			const stored = config[CONFIG_KEY];
			if (isValidLogoUrl(stored)) {
				apply(stored);
				return;
			}

			const cached = get(store);
			if (cached) await configLocalClient.set(CONFIG_KEY, cached);
		} catch {
			// La caché local sigue siendo válida aunque IPC no esté disponible.
		}
	},

	/** Sincroniza la imagen guardada en la empresa con la caché de impresión. */
	hydrateFromTenant(logoUrl?: string | null): void {
		if (isValidLogoUrl(logoUrl)) apply(logoUrl);
	},

	/** Abre el selector, normaliza la imagen y la deja lista para guardar. */
	async select(): Promise<string | null> {
		const source = isTauri() ? await pickTauriSource() : await pickBrowserSource();
		if (!source) return null;

		const dataUrl = await normalizeLogo(source);
		return persist(dataUrl);
	},

	async clear(): Promise<void> {
		await persist(null);
	}
};

/** Logo a usar al construir un comprobante: el de la empresa manda, luego la caché. */
export function resolveCompanyLogoUrl(tenant?: { logo_url?: string | null }): string | undefined {
	if (isValidLogoUrl(tenant?.logo_url)) return tenant?.logo_url ?? undefined;
	return get(store) ?? undefined;
}
