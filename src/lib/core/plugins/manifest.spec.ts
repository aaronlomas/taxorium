import { describe, expect, it } from 'vitest';
import { parsearManifest, resolverIcono } from './manifest';

const manifestEjemplo = JSON.stringify({
	id: 'tx-pl-restaurant',
	name: 'Restaurante y Comandas',
	version: '0.1.0',
	description: 'Extensión de rubro gastronómico',
	author: 'Aaron lomas',
	rubro: 'restaurante',
	schema: './schema.sql',
	contributes: {
		views: [
			{
				id: 'restaurant-salon',
				nombre: 'Salón principal',
				icono: 'IconChefHat',
				ubicacion: 'sidebar:rubros'
			},
			{
				id: 'restaurant-reportes',
				name: 'Reportes',
				icon: 'IconLayoutDashboard',
				location: 'editor:tab'
			}
		],
		commands: [{ id: 'restaurant.abrirMesa', titulo: 'Abrir Mesa', categoria: 'Restaurante' }]
	},
	permissions: ['taxor:drafts', '', 42]
});

describe('parsearManifest', () => {
	it('normaliza los datos declarados en el manifest', () => {
		const manifest = parsearManifest(manifestEjemplo, '/tmp/tx-pl-restaurant/');

		expect(manifest.id).toBe('tx-pl-restaurant');
		expect(manifest.nombre).toBe('Restaurante y Comandas');
		expect(manifest.category).toBe('Rubro');
		expect(manifest.autor).toBe('Aaron lomas');
		expect(manifest.schemaFile).toBe('./schema.sql');
		expect(manifest.permisos).toEqual(['taxor:drafts']);
		expect(manifest.vistas).toHaveLength(2);
		expect(manifest.vistas[0]).toMatchObject({
			nombre: 'Salón principal',
			ubicacion: 'sidebar:rubros',
			iconoNombre: 'IconChefHat'
		});
		expect(manifest.vistas[1].ubicacion).toBe('editor:tab');
		expect(manifest.comandos[0]).toMatchObject({
			titulo: 'Abrir Mesa',
			categoria: 'Restaurante'
		});
		expect(resolverIcono(manifest.iconoNombre)).toBeTruthy();
	});

	it('rechaza un manifest sin identificador', () => {
		expect(() => parsearManifest('{"name":"Sin id"}', '/tmp/')).toThrow(
			'manifest.json requiere el campo "id"'
		);
	});

	it('rechaza JSON inválido', () => {
		expect(() => parsearManifest('{', '/tmp/')).toThrow('manifest.json no contiene JSON válido');
	});
});
