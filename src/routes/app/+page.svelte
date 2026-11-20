<script lang="ts">
	import Sidebar from '$lib/components/ui/navigation/sidebar/Sidebar.svelte';
	import type { ElementoNavegacion } from '$lib/components/ui/navigation/sidebar/navigation';
	import TabBar from '$lib/components/ui/navigation/tab-bar/TabBar.svelte';
	import Tab from '$lib/components/ui/navigation/tab-bar/tab/Tab.svelte';
	import { resolveView } from '$lib/components/ui/navigation/viewRoutes';
	import { auth, currentUser, isAuthenticated } from '$lib/features/auth';
	import { tenantStore, currentTenant } from '$lib/features/tenant';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import PosLogin from '$lib/components/ui/features/auth/setups/PosLogin.svelte';
	import { activeOption, solicitudNavegacion } from '$lib/features/navigation';
	import GlobalToaster from '$lib/components/ui/GlobalToaster.svelte';
	import { taxorCommands } from '$lib/core/commands';
	import { pluginCatalog, pluginsInstalados } from '$lib/core/plugins';
	import { taxorStatusBar } from '$lib/core/statusbar';
	import { IconServer, IconDeviceDesktop, IconPuzzle } from '@tabler/icons-svelte';
	import packageJson from '../../../package.json';

	// Versión real del app: se toma de Tauri y, fuera de él, de package.json.
	let appVersion = $state<string>(packageJson.version);

	$effect(() => {
		let cancelled = false;

		import('@tauri-apps/api/app')
			.then(({ getVersion }) => getVersion())
			.then((version) => {
				if (!cancelled && version) appVersion = version;
			})
			.catch(() => {
				// Fuera de Tauri se conserva la versión declarada en package.json.
			});

		return () => {
			cancelled = true;
		};
	});

	$effect(() => {
		if ($currentUser) {
			// Solo cargamos si no tenemos los datos en memoria para este usuario
			if (!$currentTenant || $currentTenant.user_id !== $currentUser.id) {
				tenantStore.load($currentUser.id);
			}
		} else {
			tenantStore.clear();
		}
	});

	// Registrar comandos del core disponibles para todos los plugins
	$effect(() => {
		const unregisterRubros = taxorCommands.register('core.openRubros', () => {
			manejarSeleccionSidebar({ nombre: 'Rubros', icono: undefined });
		});

		// Sincronizar manifiestos de plugins locales al arrancar
		pluginCatalog.sincronizarDesdeManifiestos().catch(console.warn);

		return () => {
			unregisterRubros();
		};
	});

	// Registrar indicadores reactivos de la barra de estado (Prioridad 4)
	$effect(() => {
		const isServer = $configStore.role === 'server';
		const nodeRole = isServer ? 'Servidor' : 'Caja';
		const nodeIcon = isServer ? IconServer : IconDeviceDesktop;

		const unregisterNode = taxorStatusBar.register({
			id: 'core.nodeRole',
			text: nodeRole,
			icon: nodeIcon,
			alignment: 'left',
			priority: 100,
			tooltip: `Nodo local: ${nodeRole}`
		});

		const pluginsCount = $pluginsInstalados.length;
		const unregisterPlugins = taxorStatusBar.register({
			id: 'core.plugins',
			text: `Plugins: ${pluginsCount}`,
			icon: IconPuzzle,
			alignment: 'right',
			priority: 90,
			command: 'core.openRubros',
			tooltip: 'Administrar extensiones y rubros (clic para abrir)'
		});

		const unregisterVersion = taxorStatusBar.register({
			id: 'core.version',
			text: `Taxorium v${appVersion}`,
			alignment: 'right',
			priority: 10,
			tooltip: 'Taxorium Core SDK'
		});

		return () => {
			unregisterNode();
			unregisterPlugins();
			unregisterVersion();
		};
	});

	// Sin pestañas iniciales: el usuario elige qué módulo abrir desde el sidebar.
	let pestanas = $state<
		{
			id: string;
			titulo: string;
			icono: any;
			activo: boolean;
			vista?: any;
			props?: Record<string, unknown>;
		}[]
	>([]);

	// Al cerrar sesión no deben quedar pestañas abiertas: de lo contrario el
	// contenido anterior (p. ej. Mis Puntos de Venta) seguiría visible y usable.
	$effect(() => {
		if ($isAuthenticated || $sellerAuth) return;
		if (pestanas.length === 0) return;

		pestanas = [];
		activeOption.set(null);
	});

	function seleccionarPestana(id: string) {
		pestanas = pestanas.map((p) => ({ ...p, activo: p.id === id }));
		const activa = pestanas.find((p) => p.id === id && p.activo);
		if (activa) {
			activeOption.set({ nombre: activa.titulo, icono: activa.icono });
		}
	}

	function cerrarPestana(id: string) {
		pestanas = pestanas.filter((p) => p.id !== id);
		if (pestanas.length > 0 && !pestanas.some((p) => p.activo)) {
			pestanas[pestanas.length - 1].activo = true;
			activeOption.set({
				nombre: pestanas[pestanas.length - 1].titulo,
				icono: pestanas[pestanas.length - 1].icono
			});
		} else if (pestanas.length === 0) {
			activeOption.set(null);
		} else {
			const activa = pestanas.find((p) => p.activo);
			if (activa) {
				activeOption.set({ nombre: activa.titulo, icono: activa.icono });
			}
		}
	}

	function manejarSeleccionSidebar(elemento: ElementoNavegacion) {
		// Sin sesión (de dueño o de vendedor) no se abre ningún módulo.
		if (!$isAuthenticated && !$sellerAuth) return;

		activeOption.set(elemento);

		const existe = pestanas.find((p) => p.id === elemento.nombre);

		if (existe) {
			seleccionarPestana(elemento.nombre);
		} else {
			const nuevaPestana = {
				id: elemento.nombre,
				titulo: elemento.nombre,
				icono: elemento.icono,
				activo: true,
				vista: elemento.vista,
				props: elemento.props
			};

			pestanas = [...pestanas.map((p) => ({ ...p, activo: false })), nuevaPestana];
		}
	}

	// Navegación programática solicitada por una vista (p. ej. "Ver Todo").
	$effect(() => {
		const solicitud = $solicitudNavegacion;
		if (!solicitud) return;
		solicitudNavegacion.set(null);
		manejarSeleccionSidebar(solicitud);
	});

	// Obtenemos la pestaña activa para renderizar el contenido correcto
	let pestanaActiva = $derived(pestanas.find((p) => p.activo));

	// El componente resuelto (y sus props) para la pestaña activa (null = no registrada)
	let vistaActiva = $derived(
		pestanaActiva
			? pestanaActiva.vista
				? { componente: pestanaActiva.vista, props: pestanaActiva.props ?? {} }
				: resolveView(pestanaActiva.id)
			: null
	);

	// Show PosLogin ONLY on client (caja) nodes when no seller is logged in.
	// Server nodes go directly to the full app (admin already authenticated via Supabase).
	let showPosLogin = $derived($configStore.role === 'client' && !$sellerAuth);
</script>

{#if showPosLogin}
	<PosLogin />
{:else}
	<div
		class="grid h-full w-full grid-cols-[auto_1fr] bg-brand-bg-primary font-sans text-neutral-300"
	>
		<Sidebar onSeleccionarOpcion={manejarSeleccionSidebar} />

		<div class="flex h-full min-h-0 min-w-0 flex-col">
			<TabBar>
				{#each pestanas as pestana (pestana.id)}
					<Tab
						title={pestana.titulo}
						icon={pestana.icono}
						active={pestana.activo}
						onClick={() => seleccionarPestana(pestana.id)}
						onClose={() => cerrarPestana(pestana.id)}
					/>
				{/each}
			</TabBar>

			<!-- El área de contenido renderiza dinámicamente según el registro de vistas -->
			<div class="h-full min-h-0 flex-1 overflow-hidden bg-brand-bg-secondary px-1">
				{#if pestanas.length === 0}
					<div class="flex h-full items-center justify-center text-sm text-brand-text-secondary">
						{#if !$isAuthenticated && !$sellerAuth}
							Inicia sesión o crea una cuenta para comenzar.
						{:else}
							Selecciona una opción para comenzar
						{/if}
					</div>
				{:else if vistaActiva}
					{@const Vista = vistaActiva.componente}
					<!-- `key` aísla el estado de cada pestaña (mismo componente en varias pestañas). -->
					{#key pestanaActiva?.id}
						<Vista {...vistaActiva.props} />
					{/key}
				{:else}
					{@const Icon = pestanaActiva?.icono}
					<div
						class="flex h-full flex-col items-center justify-center gap-3 text-brand-text-secondary"
					>
						{#if Icon}
							<Icon size={48} stroke={1.5} class="text-brand-text-secondary" />
						{/if}
						<p class="text-sm">
							El módulo <span class="font-medium text-brand-text-secondary"
								>{pestanaActiva?.titulo}</span
							> está en desarrollo.
						</p>
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}

<!-- Bus global de notificaciones: visible en toda la app, fuera del grid -->
<GlobalToaster />
