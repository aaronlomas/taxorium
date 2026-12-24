import { spawn } from 'node:child_process';
import net from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * Envoltorio de la CLI de Tauri.
 *
 * Para `tauri dev`, busca un puerto libre para Vite (empezando por 1420 o por
 * `TAURI_DEV_PORT`/`--port`) y arranca Tauri con `devUrl` y `beforeDevCommand`
 * apuntando al mismo puerto. Así no falla cuando 1420 quedó ocupado por una
 * instancia anterior de Vite. El resto de subcomandos se reenvían tal cual.
 */
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const cliPath = path.join(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');

function ejecutar(args) {
	if (process.env.TAXORIUM_DRY_RUN === '1') {
		console.log(JSON.stringify([process.execPath, cliPath, ...args], null, 2));
		return;
	}

	const child = spawn(process.execPath, [cliPath, ...args], {
		cwd: root,
		stdio: 'inherit'
	});

	child.on('error', (error) => {
		console.error('[taxorium] No se pudo iniciar la CLI de Tauri:', error);
		process.exit(1);
	});
	child.on('exit', (code, signal) => {
		if (signal) {
			process.kill(process.pid, signal);
			return;
		}
		process.exit(code ?? 0);
	});
}

function puertoDisponible(puerto) {
	return new Promise((resolve) => {
		const server = net.createServer();
		server.once('error', () => resolve(false));
		server.once('listening', () => server.close(() => resolve(true)));
		server.listen(puerto, '127.0.0.1');
	});
}

async function buscarPuertoLibre(inicio) {
	for (let puerto = inicio; puerto < inicio + 50; puerto++) {
		if (await puertoDisponible(puerto)) return puerto;
	}
	throw new Error(`No se encontró un puerto libre desde el ${inicio}.`);
}

function normalizarArgsDev(args) {
	const limpios = [...args];
	let puertoSolicitado = Number(process.env.TAURI_DEV_PORT) || 1420;

	for (let i = 1; i < limpios.length; i++) {
		const arg = limpios[i];
		const coincidencia = /^--port=(\d+)$/.exec(arg);
		if (coincidencia) {
			puertoSolicitado = Number(coincidencia[1]);
			limpios.splice(i, 1);
			i--;
			continue;
		}
		if ((arg === '--port' || arg === '-p') && /^\d+$/.test(limpios[i + 1] ?? '')) {
			puertoSolicitado = Number(limpios[i + 1]);
			limpios.splice(i, 2);
			i--;
		}
	}

	// Si el comando venía con los separadores antiguos `dev -- -- --port ...`,
	// eliminamos los `--` sobrantes al final para no pasarlos a la app.
	while (limpios.length > 1 && limpios[limpios.length - 1] === '--') {
		limpios.pop();
	}

	return { limpios, puertoSolicitado };
}

const args = process.argv.slice(2);

if (args[0] !== 'dev') {
	ejecutar(args);
} else {
	const { limpios, puertoSolicitado } = normalizarArgsDev(args);
	const puerto = await buscarPuertoLibre(puertoSolicitado);
	const config = JSON.stringify({
		build: {
			devUrl: `http://localhost:${puerto}`,
			beforeDevCommand: `pnpm dev --port ${puerto}`
		}
	});

	console.log(`[taxorium] Usando el puerto ${puerto} para Vite y Tauri dev.`);
	ejecutar(['dev', '--config', config, ...limpios.slice(1)]);
}
