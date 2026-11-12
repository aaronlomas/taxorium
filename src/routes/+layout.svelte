<script lang="ts">
	import './layout.css';
	import { onMount, onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import { auth } from '$lib/features/auth';
	import { tenantStore } from '$lib/features/tenant';
	import { licenseStore } from '$lib/features/license';
	import { isMaximized, initWindowState, destroyWindowState } from '$lib/features/window';
	import { icbperStore } from '$lib/features/settings';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { taxoLog } from '$lib/features/taxoLog';
	import TitleBar from '$lib/components/ui/app-shell/TitleBar.svelte';
	import ResizeBorder from '$lib/components/ui/app-shell/ResizeBorder.svelte';
	import Log from '$lib/components/log/TaxoLog.svelte';

	let { children } = $props();
	let themeMode = $state<'dark' | 'light'>('dark');

	// La ruta /print se abre en una WebviewWindow independiente de Tauri.
	// NO debe heredar el shell de la app (TitleBar, fondo oscuro, ResizeBorder)
	// porque todo eso aparecería en el PDF al imprimir.
	const isPrintRoute = $derived($page.url.pathname.startsWith('/print'));

	onMount(async () => {
		const savedTheme = localStorage.getItem('taxorium-theme');
		themeMode =
			savedTheme === 'light' || savedTheme === 'dark'
				? savedTheme
				: window.matchMedia('(prefers-color-scheme: dark)').matches
					? 'dark'
					: 'light';

		const handleThemeChange = (event: Event) => {
			const customEvent = event as CustomEvent<{ mode: 'dark' | 'light' }>;
			themeMode = customEvent.detail.mode;
		};

		window.addEventListener('taxorium-theme-change', handleThemeChange);

		// La ventana de impresión es standalone — no inicializa nada del sistema.
		if (isPrintRoute) return;

		// Estado de la ventana principal (maximizado → esquinas rectas)
		await initWindowState();

		// Inicializar listener de logs del backend
		taxoLog.initListener();
		// Inicializar configuración del nodo (Servidor/Cliente)
		await configStore.init();
		// Tarifa ICBPER configurable (Ajustes), usada en el cálculo de ventas
		await icbperStore.load();

		let unsub = configStore.subscribe((config) => {
			if (config.role === null && $page.url.pathname !== '/setup-node') {
				goto('/setup-node');
			}
		});

		// Inicializar licencia (lee lease local y renueva silenciosamente si hay internet)
		licenseStore.init();
		await auth.init();
		// Cargar datos del tenant si el usuario ya está autenticado
		if ($auth.user) {
			await tenantStore.load($auth.user.id);
		}
	});

	$effect(() => {
		if (typeof document === 'undefined') return;

		// El shell de la app vive en una ventana transparente para poder
		// redondear las esquinas; la ventana de impresión debe seguir opaca.
		document.documentElement.classList.toggle('window-transparent', !isPrintRoute);

		if (isPrintRoute) {
			document.documentElement.classList.remove('dark');
			document.documentElement.classList.remove('light');
			return;
		}

		document.documentElement.classList.toggle('dark', themeMode === 'dark');
		document.documentElement.classList.toggle('light', themeMode === 'light');
		localStorage.setItem('taxorium-theme', themeMode);
	});

	onDestroy(destroyWindowState);
</script>

<svelte:head><link rel="icon" href="/taxorium.png" /></svelte:head>

{#if isPrintRoute}
	<!-- Ventana de impresión standalone: sin shell, sin fondo oscuro, solo el comprobante -->
	{@render children()}
{:else}
	<div
		class="flex h-screen w-full flex-col overflow-hidden bg-brand-bg-primary {$isMaximized
			? ''
			: 'rounded-md'}"
	>
		<ResizeBorder />
		<TitleBar />
		<div class="relative min-h-0 w-full flex-1 overflow-hidden">
			{@render children()}
		</div>
		<Log />
	</div>
{/if}
