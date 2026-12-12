import { invoke } from '@tauri-apps/api/core';
import sveltePackage from 'svelte/package.json';
import packageJson from '../../../../package.json';

/** Fuente de datos cuando la app corre fuera de Tauri (desarrollo web). */
function osDesdeNavegador(): string {
	if (typeof navigator === 'undefined') return 'Desconocido';

	const ua = navigator.userAgent;
	if (/Windows NT 10\.0/.test(ua)) return 'Windows 10/11';
	if (/Windows/.test(ua)) return 'Windows';
	if (/Android/.test(ua)) return 'Android';
	if (/iPhone|iPad|iPod/.test(ua)) return 'iOS';
	if (/Mac OS X|Macintosh/.test(ua)) return 'macOS';
	if (/Linux|X11/.test(ua)) return 'Linux';
	return 'Desconocido';
}

/**
 * Información general de Taxorium.
 *
 * Centraliza las versiones que se muestran en el diálogo "Acerca de" y el
 * estado de dicho diálogo. Los valores se resuelven en tiempo de ejecución
 * (Tauri / dependencias instaladas), no se escriben a mano.
 */
class Info {
	/** package.json es la fuente por defecto; en Tauri se usa la del binario. */
	version = $state<string>(packageJson.version);

	/** Versión del framework Tauri (lado Rust). */
	tauriVersion = $state<string>('—');

	/** Versión instalada de Svelte, tomada del package.json de la dependencia. */
	svelteVersion = $state<string>(sveltePackage.version);

	/** Sistema operativo real donde se ejecuta la app. */
	os = $state<string>('—');

	aboutOpen = $state(false);

	#iniciada = false;

	async init(): Promise<void> {
		if (this.#iniciada) return;
		this.#iniciada = true;

		try {
			const { getVersion, getTauriVersion } = await import('@tauri-apps/api/app');
			const [version, tauriVersion] = await Promise.all([getVersion(), getTauriVersion()]);

			if (version) this.version = version;
			if (tauriVersion) this.tauriVersion = tauriVersion;
		} catch {
			// Fuera de Tauri se conservan los valores declarados en package.json.
		}

		try {
			this.os = await invoke<string>('get_os_info');
		} catch {
			// Fuera de Tauri se detecta el SO desde el navegador/WebView.
			this.os = osDesdeNavegador();
		}
	}

	abrirAcercaDe(): void {
		this.aboutOpen = true;
	}

	cerrarAcercaDe(): void {
		this.aboutOpen = false;
	}
}

export const info = new Info();
