import { describe, expect, it } from 'vitest';
import {
	detectarCajaPorIp,
	filtrarVendedoresPorCaja,
	hostDe,
	normalizarDireccionServidor
} from './nodos';

describe('hostDe', () => {
	it('devuelve el host tal cual cuando no hay esquema ni puerto', () => {
		expect(hostDe('192.168.1.2')).toBe('192.168.1.2');
	});

	it('descarta el puerto', () => {
		expect(hostDe('192.168.1.2:3000')).toBe('192.168.1.2');
	});

	it('descarta el esquema y la ruta', () => {
		expect(hostDe('http://192.168.1.2')).toBe('192.168.1.2');
		expect(hostDe('http://192.168.1.2/api/sellers')).toBe('192.168.1.2');
	});

	it('normaliza a minúsculas y recorta espacios', () => {
		expect(hostDe('  CAJA-2.LOCAL ')).toBe('caja-2.local');
	});

	it('conserva el host de una IPv6 entre corchetes', () => {
		expect(hostDe('[::1]:3000')).toBe('::1');
	});

	it('devuelve cadena vacía para entradas vacías', () => {
		expect(hostDe('')).toBe('');
	});
});

describe('normalizarDireccionServidor', () => {
	it('agrega el puerto por defecto cuando falta', () => {
		expect(normalizarDireccionServidor('192.168.1.50')).toBe('192.168.1.50:3000');
	});

	it('conserva el puerto indicado', () => {
		expect(normalizarDireccionServidor('192.168.1.50:8080')).toBe('192.168.1.50:8080');
	});

	it('descarta el esquema y la ruta', () => {
		expect(normalizarDireccionServidor('http://192.168.1.50/api')).toBe('192.168.1.50:3000');
	});

	it('admite nombres de host', () => {
		expect(normalizarDireccionServidor('servidor.local')).toBe('servidor.local:3000');
	});

	it('devuelve cadena vacía cuando no hay dirección', () => {
		expect(normalizarDireccionServidor('   ')).toBe('');
	});
});

describe('detectarCajaPorIp', () => {
	const cajas = [
		{ nombre: 'Admin', ip: '192.168.1.10:3000' },
		{ nombre: 'CAJA-2', ip: '192.168.1.2' },
		{ nombre: 'CAJA-3', ip: null }
	];

	it('reconoce la caja cuya IP coincide con el equipo', () => {
		expect(detectarCajaPorIp(cajas, ['192.168.1.2'])?.nombre).toBe('CAJA-2');
	});

	it('compara solo el host, ignorando el puerto registrado', () => {
		expect(detectarCajaPorIp(cajas, ['192.168.1.2:3000'])?.nombre).toBe('CAJA-2');
	});

	it('reconoce la caja cuando el equipo tiene varias interfaces', () => {
		expect(detectarCajaPorIp(cajas, ['10.0.0.5', '192.168.1.2'])?.nombre).toBe('CAJA-2');
	});

	it('devuelve null si ninguna caja coincide', () => {
		expect(detectarCajaPorIp(cajas, ['192.168.1.99'])).toBeNull();
	});

	it('devuelve null si el equipo no reporta IPs', () => {
		expect(detectarCajaPorIp(cajas, [])).toBeNull();
	});

	it('ignora las cajas sin IP asignada', () => {
		expect(detectarCajaPorIp([{ nombre: 'CAJA-3', ip: null }], ['192.168.1.3'])).toBeNull();
	});
});

describe('filtrarVendedoresPorCaja', () => {
	const vendedores = [
		{ id: 1, dominio: 'CAJA-2' },
		{ id: 2, dominio: 'CAJA-3' },
		{ id: 3, dominio: null },
		{ id: 4, dominio: 'caja-2' }
	];

	it('devuelve todos cuando no se detectó caja', () => {
		expect(filtrarVendedoresPorCaja(vendedores, null)).toHaveLength(4);
	});

	it('conserva los vendedores de la caja y los sin caja asignada', () => {
		const resultado = filtrarVendedoresPorCaja(vendedores, 'CAJA-2');
		expect(resultado.map((v) => v.id)).toEqual([1, 3, 4]);
	});

	it('compara el nombre de la caja sin distinguir mayúsculas', () => {
		expect(filtrarVendedoresPorCaja(vendedores, 'caja-3').map((v) => v.id)).toEqual([2, 3]);
	});

	it('devuelve la lista completa si el filtro deja a todos fuera', () => {
		const soloOtrasCajas = [
			{ id: 1, dominio: 'CAJA-1' },
			{ id: 2, dominio: 'CAJA-3' }
		];
		expect(filtrarVendedoresPorCaja(soloOtrasCajas, 'CAJA-9')).toHaveLength(2);
	});

	it('no falla con una lista vacía', () => {
		expect(filtrarVendedoresPorCaja([], 'CAJA-2')).toEqual([]);
	});
});
