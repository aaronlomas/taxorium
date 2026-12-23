import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

/**
 * Descarga las extensiones `tx-*` del autor en `plugins/` para incluirlas en el
 * build sin copiarlas dentro del código de Taxorium. Cada extensión conserva su
 * propio repositorio y ciclo de vida.
 */
const OWNER = 'aaronlomas';
const DESTINO = path.resolve(process.cwd(), 'plugins');
const token = process.env.GITHUB_TOKEN?.trim() || '';

function cabeceras() {
	const headers = {
		Accept: 'application/vnd.github+json',
		'User-Agent': 'taxorium-build'
	};
	if (token) headers.Authorization = `Bearer ${token}`;
	return headers;
}

async function descubrirRepositorios() {
	const res = await fetch(`https://api.github.com/users/${OWNER}/repos?per_page=100`, {
		headers: cabeceras()
	});
	if (!res.ok) {
		throw new Error(`GitHub respondió HTTP ${res.status} al listar los plugins de ${OWNER}`);
	}
	const repos = await res.json();
	if (!Array.isArray(repos)) {
		throw new Error('Respuesta inesperada de GitHub al listar repositorios');
	}
	return repos.filter(
		(repo) => typeof repo.name === 'string' && repo.name.startsWith('tx-') && !repo.archived
	);
}

function clonarRepositorio(repo) {
	const dir = path.join(DESTINO, repo.name);
	if (fs.existsSync(dir)) {
		console.log(`[plugins] ${repo.name} ya existe en plugins/`);
		return;
	}

	const url = token
		? `https://x-access-token:${token}@github.com/${OWNER}/${repo.name}.git`
		: repo.clone_url;
	const branch = repo.default_branch || 'main';

	console.log(`[plugins] Clonando ${repo.name}...`);
	execFileSync('git', ['clone', '--depth', '1', '--branch', branch, url, dir], {
		stdio: 'inherit'
	});
}

async function main() {
	fs.mkdirSync(DESTINO, { recursive: true });
	const repos = await descubrirRepositorios();
	for (const repo of repos) {
		clonarRepositorio(repo);
	}
	console.log(`[plugins] ${repos.length} extensión(es) disponibles en ${DESTINO}`);
}

main().catch((error) => {
	console.error('[plugins] No se pudieron preparar las extensiones:', error);
	process.exit(1);
});
