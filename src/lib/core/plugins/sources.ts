/**
 * sources.ts
 * Gestión de las fuentes de descubrimiento de plugins: local (disco) y remota (GitHub).
 */

export type FuentePlugins = 'local' | 'remoto';

export const GITHUB_OWNER = 'aaronlomas';

/** URL del índice de plugins publicados por el autor. */
export const GITHUB_INDEX_URL = `https://raw.githubusercontent.com/${GITHUB_OWNER}/taxorium-plugins/main/index.json`;

/** Fallback: API pública de repositorios del autor para descubrir paquetes `tx-*`. */
export const GITHUB_REPOS_API_URL = `https://api.github.com/users/${GITHUB_OWNER}/repos?per_page=100`;

/** Una entrada del índice de plugins en GitHub. */
export interface GithubPluginEntry {
	id: string;
	name: string;
	/** URL raw del manifest.json en GitHub. */
	manifest: string;
	/** URL del repositorio (opcional, para el badge "Ver en GitHub"). */
	repository?: string;
	version: string;
	category: string;
}

export interface GithubPluginsIndex {
	author: string;
	plugins: GithubPluginEntry[];
}

export interface GithubDiscoveryResult {
	entries: GithubPluginEntry[];
	origen: 'index' | 'api' | 'error';
	error?: string;
}

interface GithubApiRepo {
	name?: string;
	html_url?: string;
	default_branch?: string;
	archived?: boolean;
}

/**
 * Descubre plugins remotos desde GitHub.
 * Primero consulta `taxorium-plugins/index.json`; si aún no existe (404),
 * inspecciona los repositorios públicos `tx-*` del autor.
 */
export async function descubrirPluginsGithub(): Promise<GithubDiscoveryResult> {
	try {
		const resIndex = await fetch(GITHUB_INDEX_URL);
		if (resIndex.ok) {
			const data = (await resIndex.json()) as GithubPluginsIndex;
			const entries = Array.isArray(data?.plugins) ? data.plugins : [];
			return { entries, origen: 'index' };
		}
	} catch {
		// Reintentamos vía API pública de repositorios antes de reportar error
	}

	try {
		const resRepos = await fetch(GITHUB_REPOS_API_URL, {
			headers: { Accept: 'application/vnd.github+json' }
		});
		if (!resRepos.ok) {
			return {
				entries: [],
				origen: 'error',
				error: `HTTP ${resRepos.status} al consultar GitHub`
			};
		}

		const repos = (await resRepos.json()) as GithubApiRepo[];
		if (!Array.isArray(repos)) {
			return { entries: [], origen: 'error', error: 'Respuesta inesperada de GitHub' };
		}

		const entries: GithubPluginEntry[] = repos
			.filter(
				(repo) =>
					typeof repo.name === 'string' && repo.name.startsWith('tx-') && !repo.archived
			)
			.map((repo) => {
				const name = repo.name as string;
				const branch = repo.default_branch?.trim() || 'main';
				return {
					id: name,
					name,
					repository: repo.html_url ?? `https://github.com/${GITHUB_OWNER}/${name}`,
					manifest: `https://raw.githubusercontent.com/${GITHUB_OWNER}/${name}/${branch}/manifest.json`,
					version: '0.0.0',
					category: 'Rubro'
				};
			});

		return { entries, origen: 'api' };
	} catch (err) {
		return {
			entries: [],
			origen: 'error',
			error: err instanceof Error ? err.message : 'Sin conexión con GitHub'
		};
	}
}

/**
 * Descarga el índice de plugins desde GitHub.
 * Retorna un arreglo vacío si la red no está disponible.
 */
export async function leerIndiceGithub(): Promise<GithubPluginEntry[]> {
	const resultado = await descubrirPluginsGithub();
	return resultado.entries;
}
