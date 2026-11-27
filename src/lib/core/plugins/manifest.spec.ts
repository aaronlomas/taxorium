import { afterEach, describe, expect, it, vi } from 'vitest';
import {
	LOCAL_PLUGINS_DEV_ENDPOINT,
	descubrirManifestsLocales,
	parsearManifest,
	resolverIcono
} from './manifest';

const manifestEjemplo = JSON.stringify({
	id: 'tx-comensal',
	name: 'Comensal',
	version: '0.1.0',
	description: 'Extension nativa para Taxorium - rubro gastronomia.',
	author: '@aaronlomas',
	rubro: 'gastronomia',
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
		const manifest = parsearManifest(manifestEjemplo, '/tmp/tx-comensal/');

		expect(manifest.id).toBe('tx-comensal');
		expect(manifest.nombre).toBe('Comensal');
		expect(manifest.category).toBe('Rubro');
		expect(manifest.autor).toBe('@aaronlomas');
		expect(manifest.schemaFile).toBe('./schema.sql');
		expect(manifest.detailsFile).toBe('DETAILS.md');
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

describe('descubrirManifestsLocales (endpoint DEV)', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('carga manifests descubiertos en Escritorio tanto en Linux como en Windows', async () => {
		const fetchMock = vi.fn().mockResolvedValueOnce({
			ok: true,
			json: async () => ({
				desktopDir: 'C:\\Users\\Aaron\\Desktop',
				plugins: [
					{
						rutaLocal: 'C:/Users/Aaron/Desktop/tx-comensal/',
						rawJson: manifestEjemplo
					},
					{
						rutaLocal: 'C:/Users/Aaron/Desktop/carpeta-rota/',
						rawJson: '{invalido'
					}
				]
			})
		});
		vi.stubGlobal('fetch', fetchMock);

		const encontrados = await descubrirManifestsLocales();

		expect(fetchMock).toHaveBeenCalledWith(LOCAL_PLUGINS_DEV_ENDPOINT);
		expect(encontrados).toHaveLength(1);
		expect(encontrados[0].id).toBe('tx-comensal');
		expect(encontrados[0].rutaLocal).toBe('C:/Users/Aaron/Desktop/tx-comensal/');
	});
});
