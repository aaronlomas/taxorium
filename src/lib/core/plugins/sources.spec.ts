import { describe, expect, it, vi, afterEach } from 'vitest';
import {
	GITHUB_INDEX_URL,
	GITHUB_REPOS_API_URL,
	descubrirPluginsGithub,
	leerIndiceGithub
} from './sources';

describe('sources.ts', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('usa el indice central taxorium-plugins/index.json cuando esta disponible', async () => {
		const fetchMock = vi.fn().mockResolvedValueOnce({
			ok: true,
			json: async () => ({
				author: '@aaronlomas',
				plugins: [
					{
						id: 'tx-comensal',
						name: 'Comensal',
						repository: 'https://github.com/aaronlomas/tx-comensal',
						manifest:
							'https://raw.githubusercontent.com/aaronlomas/tx-comensal/main/manifest.json',
						version: '0.1.0',
						category: 'Rubro'
					}
				]
			})
		});
		vi.stubGlobal('fetch', fetchMock);

		const res = await descubrirPluginsGithub();

		expect(fetchMock).toHaveBeenCalledTimes(1);
		expect(fetchMock).toHaveBeenCalledWith(GITHUB_INDEX_URL);
		expect(res.origen).toBe('index');
		expect(res.entries).toHaveLength(1);
		expect(res.entries[0].id).toBe('tx-comensal');
	});

	it('hace fallback a repositorios publicos tx-* cuando index.json responde 404', async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce({ ok: false, status: 404 })
			.mockResolvedValueOnce({
				ok: true,
				json: async () => [
					{
						name: 'taxorium',
						html_url: 'https://github.com/aaronlomas/taxorium',
						default_branch: 'main'
					},
					{
						name: 'tx-comensal',
						html_url: 'https://github.com/aaronlomas/tx-comensal',
						default_branch: 'main'
					},
					{
						name: 'tx-archivado',
						html_url: 'https://github.com/aaronlomas/tx-archivado',
						default_branch: 'main',
						archived: true
					}
				]
			});
		vi.stubGlobal('fetch', fetchMock);

		const entries = await leerIndiceGithub();

		expect(fetchMock).toHaveBeenNthCalledWith(1, GITHUB_INDEX_URL);
		expect(fetchMock).toHaveBeenNthCalledWith(2, GITHUB_REPOS_API_URL, {
			headers: { Accept: 'application/vnd.github+json' }
		});
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			id: 'tx-comensal',
			repository: 'https://github.com/aaronlomas/tx-comensal',
			manifest: 'https://raw.githubusercontent.com/aaronlomas/tx-comensal/main/manifest.json'
		});
	});

	it('reporta error de red sin lanzar excepcion cuando GitHub no responde', async () => {
		const fetchMock = vi.fn().mockRejectedValue(new Error('Network down'));
		vi.stubGlobal('fetch', fetchMock);

		const res = await descubrirPluginsGithub();

		expect(res.origen).toBe('error');
		expect(res.entries).toEqual([]);
		expect(res.error).toBe('Network down');
	});
});

