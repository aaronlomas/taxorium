import { invoke } from '@tauri-apps/api/core';

/**
 * Servidor de Taxorium detectado en la red local.
 */
export interface ServidorDescubierto {
	/** Identidad estable del servidor (sobrevive a cambios de IP por DHCP). */
	id: string;
	/** Dirección por la que el servidor responde. */
	ip: string;
	/** Puerto HTTP del API del servidor. */
	puerto: number;
	/** Versión de Taxorium que corre en ese servidor. */
	version: string;
}

/**
 * Resultado de intentar hablar con un servidor concreto.
 */
export interface ResultadoPrueba {
	/** `true` si el destino respondió como un servidor de Taxorium. */
	ok: boolean;
	/** Mensaje listo para mostrar al usuario. */
	mensaje: string;
	/** Datos del servidor cuando la prueba fue exitosa. */
	servidor: ServidorDescubierto | null;
}

/**
 * Busca servidores de Taxorium en la red local.
 *
 * Combina una consulta por difusión (UDP) con un barrido del segmento /24 del
 * equipo, de modo que el terminal encuentre al servidor aunque el firewall
 * bloquee la difusión.
 */
export async function descubrirServidores(): Promise<ServidorDescubierto[]> {
	try {
		return await invoke<ServidorDescubierto[]>('descubrir_servidores');
	} catch (e) {
		console.error('No se pudieron buscar servidores en la red local:', e);
		return [];
	}
}

/**
 * Comprueba si una dirección corresponde a un servidor de Taxorium alcanzable
 * y si el código de acceso de la red es válido.
 */
export async function probarServidor(
	ip: string,
	token: string,
	puerto?: number
): Promise<ResultadoPrueba> {
	try {
		return await invoke<ResultadoPrueba>('probar_servidor', {
			ip,
			puerto: puerto ?? null,
			token: token.trim() || null
		});
	} catch (e) {
		return {
			ok: false,
			mensaje: `No se pudo probar la dirección ${ip}: ${String(e)}`,
			servidor: null
		};
	}
}

/**
 * Direcciones IPv4 locales del equipo, sin puerto y sin loopback.
 */
export async function obtenerIpsLocales(): Promise<string[]> {
	try {
		return await invoke<string[]>('get_local_ips');
	} catch (e) {
		console.error('No se pudieron obtener las IPs locales:', e);
		return [];
	}
}

let ipsCache: Promise<string[]> | null = null;

/**
 * IPs locales del equipo,cacheadas para no consultarlas en cada petición.
 */
export function ipsLocalesCacheadas(): Promise<string[]> {
	ipsCache ??= obtenerIpsLocales();
	return ipsCache;
}

/**
 * Extrae el host de una dirección de red, descartando esquema, ruta y puerto.
 *
 * `192.168.1.2:3000`, `http://192.168.1.2` y `192.168.1.2` son el mismo host.
 */
export function hostDe(direccion: string): string {
	const limpio = direccion.trim().toLowerCase();
	if (!limpio) return '';

	const sinEsquema = limpio.replace(/^[a-z][a-z0-9+.-]*:\/\//, '');
	const sinRuta = sinEsquema.split('/')[0];

	// IPv6 entre corchetes: [::1]:3000
	if (sinRuta.startsWith('[')) {
		const fin = sinRuta.indexOf(']');
		return fin === -1 ? sinRuta : sinRuta.slice(1, fin);
	}

	const separador = sinRuta.lastIndexOf(':');
	if (separador === -1) return sinRuta;

	const host = sinRuta.slice(0, separador);
	const puerto = sinRuta.slice(separador + 1);
	// Solo se descarta el sufijo si realmente es un puerto.
	return /^\d+$/.test(puerto) ? host : sinRuta;
}

/**
 * Busca la caja cuya IP corresponde a alguna de las IPs del equipo.
 *
 * Es lo que permite que una terminal se identifique sola: el administrador
 * registra la IP de la caja en el servidor y la terminal la reconoce al
 * conectarse, sin escribir nada a mano.
 */
export function detectarCajaPorIp(
	cajas: Array<{ nombre: string; ip: string | null }>,
	ips: string[]
): { nombre: string } | null {
	if (ips.length === 0) return null;

	const hosts = new Set(ips.map((ip) => hostDe(ip)));
	for (const caja of cajas) {
		if (!caja.ip) continue;
		if (hosts.has(hostDe(caja.ip))) {
			return { nombre: caja.nombre };
		}
	}
	return null;
}

/**
 * Filtra los vendedores que corresponden a una caja.
 *
 * Se conservan los vendedores asignados a esa caja y los que no tienen caja
 * asignada, para que nadie quede bloqueado. Si el filtro no deja a nadie se
 * devuelve la lista completa: es preferible mostrar de más que dejar la
 * terminal inutilizable por una IP mal registrada.
 */
export function filtrarVendedoresPorCaja<T extends { dominio?: string | null }>(
	vendedores: T[],
	caja: string | null
): T[] {
	if (!caja) return vendedores;

	const objetivo = caja.trim().toLowerCase();
	const propios = vendedores.filter((v) => {
		const dominio = (v.dominio ?? '').trim().toLowerCase();
		return dominio === '' || dominio === objetivo;
	});

	return propios.length > 0 ? propios : vendedores;
}

/**
 * Normaliza la dirección de un servidor a la forma `host:puerto`.
 *
 * El puerto por defecto es el 3000, que es donde el servidor de Taxorium
 * atiende su API dentro de la red local.
 */
export function normalizarDireccionServidor(direccion: string, puertoPorDefecto = 3000): string {
	const limpio = direccion.trim().toLowerCase();
	if (!limpio) return '';

	// Quitar el esquema si viene incluido.
	const sinEsquema = limpio.replace(/^https?:\/\//, '');

	// Quitar la ruta si el usuario pegó una URL completa.
	const sinRuta = sinEsquema.split('/')[0];

	// Detectar el puerto en "host:puerto" (sin romper IPv6 entre corchetes).
	const entreCorchetes = sinRuta.match(/^\[([^\]]+)\](?::(\d+))?$/);
	if (entreCorchetes) {
		const [, host, puerto] = entreCorchetes;
		return puerto ? `${host}:${puerto}` : `${host}:${puertoPorDefecto}`;
	}

	const partes = sinRuta.split(':');
	if (partes.length === 2 && /^\d+$/.test(partes[1])) {
		return `${partes[0]}:${partes[1]}`;
	}
	if (partes.length > 2) {
		// IPv6 sin corchetes: se conserva tal cual y se usa el puerto por defecto.
		return `${sinRuta}:${puertoPorDefecto}`;
	}

	return `${sinRuta}:${puertoPorDefecto}`;
}
