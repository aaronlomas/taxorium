<script lang="ts">
	import './layout.css';
	import { onMount, onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/stores';
	import { auth } from '$lib/features/auth';
	import { tenantStore, limpiarSecretosPendiente } from '$lib/features/tenant';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { chatStore } from '$lib/components/ui/features/chat';
	import { realtimeClient } from '$lib/features/realtime';
	import { cargarEmpresaRemota, sincronizarEmpresa } from '$lib/features/company';
	import { companyLogoActions } from '$lib/features/companyLogo';
	import { licenseStore } from '$lib/features/license';
	import { isMaximized, initWindowState, destroyWindowState } from '$lib/features/window';
	import { icbperStore } from '$lib/features/settings';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { taxoLog, initGlobalLogHandlers } from '$lib/features/taxoLog';
	import TitleBar from '$lib/components/ui/app-shell/TitleBar.svelte';
	import ResizeBorder from '$lib/components/ui/app-shell/ResizeBorder.svelte';
	import EventBar from '$lib/components/event-bar/EventBar.svelte';
	import { pluginCatalog } from '$lib/core/plugins';

	let { children } = $props();
	let themeMode = $state<'dark' | 'light'>('dark');
	let disposeLogHandlers: (() => void) | undefined;
	let disposePluginSync: (() => void) | undefined;

	// La ruta /print se abre en una WebviewWindow independiente de Tauri.
	// NO debe heredar el shell de la app (TitleBar, fondo oscuro, ResizeBorder)
	// porque todo eso aparecería en el PDF al imprimir.
	const isPrintRoute = $derived($page.url.pathname.startsWith('/print'));

	onMount(async () => {
		// Limpiar secretos heredados que versiones anteriores guardaban en el WebView.
		localStorage.removeItem('taxorium_cert_pwd');
		localStorage.removeItem('taxorium_cert_path');
		limpiarSecretosPendiente();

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

		// Errores no capturados del frontend → log central (capa svelte_ui)
		disposeLogHandlers = initGlobalLogHandlers();

		// La ventana de impresión es standalone — no inicializa nada del sistema.
		if (isPrintRoute) return;

		// Estado de la ventana principal (maximizado → esquinas rectas)
		await initWindowState();

		// Inicializar listener de logs del backend
		taxoLog.initListener();
		// Inicializar configuración del nodo (Servidor/Cliente)
		await configStore.init();

		// Sincronizar extensiones según el rol del nodo: el servidor lee sus
		// manifests locales y publica las instaladas; la caja las carga del servidor.
		// Se repite al enfocar para recoger cambios sin reiniciar la aplicación.
		const sincronizarPlugins = () => void pluginCatalog.sincronizarEntorno();
		await pluginCatalog.sincronizarEntorno();
		window.addEventListener('focus', sincronizarPlugins);
		disposePluginSync = () => window.removeEventListener('focus', sincronizarPlugins);
		// Tarifa ICBPER configurable (Ajustes), usada en el cálculo de ventas
		await icbperStore.load();
		// Copia local del logo para que las plantillas lo tengan incluso sin red
		await companyLogoActions.restore();

		let unsub = configStore.subscribe((config) => {
			if (config.role === null && $page.url.pathname !== '/setup-node') {
				goto(resolve('/setup-node'));
			}
		});

		// La cuenta del negocio y la licencia viven en el nodo servidor. Una caja
		// solo autentica al vendedor contra la API del servidor, así que aquí no
		// se consulta Supabase ni se valida licencia.
		if ($configStore.role === 'client') {
			auth.marcarSinSesion();
			// La caja no inicia sesión en Supabase: la identidad del emisor se
			// pide al servidor y se cachea para emitir aunque no haya internet.
			await cargarEmpresaRemota();
		} else {
			// Inicializar licencia (lee lease local y renueva silenciosamente si hay internet)
			await licenseStore.init();
			await auth.init();
			// Cargar datos del tenant si el usuario ya está autenticado
			if ($auth.user) {
				await tenantStore.load($auth.user.id);
			}
		}
	});

	// Mantiene la copia local del emisor al día. El servidor la escribe en su
	// `device_config.json` y las cajas la consumen por `/api/company`.
	$effect(() => {
		const tenant = $tenantStore.tenant;
		if (tenant) sincronizarEmpresa(tenant);
	});

	// En una caja, escucha los mensajes dirigidos al vendedor aunque el chat
	// esté cerrado; así llegan como notificaciones. El WebSocket es un servicio
	// global: chat solo se suscribe a sus topics.
	$effect(() => {
		const vendedor = $sellerAuth;
		const rol = $configStore.role;
		const token = $configStore.api_token;
		const servidor = $configStore.server_ip;

		if (rol === 'server' || (rol === 'client' && vendedor?.usuario && token && servidor)) {
			realtimeClient.configure(vendedor?.usuario ?? 'Administrador');
			realtimeClient.connect();
		} else {
			realtimeClient.disconnect();
		}

		if (vendedor?.usuario) {
			chatStore.iniciar(vendedor.usuario);
		} else {
			chatStore.detener();
		}
	});

	// En una caja, al iniciar sesión el vendedor debe ver las extensiones que el
	// servidor tiene instaladas (por ejemplo tx-comensal).
	$effect(() => {
		const vendedor = $sellerAuth;
		if ($configStore.role !== 'client' || !vendedor) return;
		void pluginCatalog.cargarExtensionesServidor();
	});

	$effect(() => {
		if (typeof document === 'undefined') return;

		document.documentElement.classList.toggle('window-transparent', true);
		document.documentElement.classList.toggle('dark', themeMode === 'dark');
		document.documentElement.classList.toggle('light', themeMode === 'light');
		localStorage.setItem('taxorium-theme', themeMode);
	});

	onDestroy(() => {
		disposeLogHandlers?.();
		disposePluginSync?.();
		realtimeClient.disconnect();
	});
	onDestroy(destroyWindowState);
</script>

<svelte:head><link rel="icon" href="/txr.png" /></svelte:head>

{#if isPrintRoute}
	<!-- Ventana de impresión standalone: sin shell, sin fondo oscuro, solo el comprobante -->
	{@render children()}
{:else}
	<div
		class="flex h-screen w-full flex-col overflow-hidden border border-brand-border bg-brand-bg-primary {$isMaximized
			? ''
			: 'rounded-md'}"
	>
		<ResizeBorder />
		<TitleBar />
		<div class="relative min-h-0 w-full flex-1 overflow-hidden">
			{@render children()}
		</div>
		<EventBar />
	</div>
{/if}
