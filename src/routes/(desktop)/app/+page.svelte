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
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import { reportsClient } from '$lib/features/reports';
	import {
		obtenerAlertasLimiteEnvio,
		type AlertaLimiteEnvio
	} from '$lib/features/dashboard/cpeAlerts';
	import { taxorCommands } from '$lib/core/commands';
	import { pluginCatalog } from '$lib/core/plugins';
	import { pluginIdDelDetalle } from '$lib/core/plugins/ids';
	import { taxorStatusBar } from '$lib/core/statusbar';
	import { barraLateralDerecha, barraLateralVisible } from '$lib/features/settings';
	import { IconServer, IconDeviceDesktop } from '@tabler/icons-svelte';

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
		pluginCatalog.sincronizarEntorno().catch(console.warn);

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

		return () => {
			unregisterNode();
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
			/** Opcion original: permite restaurar la seleccion (y su pluginId) al volver a la pestaña. */
			opcion: ElementoNavegacion;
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
		const activa = pestanas.find((p) => p.id === id);
		// Restaurar la opcion completa evita perder el pluginId (y por tanto el verde).
		if (activa) activeOption.set(activa.opcion);
	}

	function cerrarPestana(id: string) {
		pestanas = pestanas.filter((p) => p.id !== id);
		if (pestanas.length > 0 && !pestanas.some((p) => p.activo)) {
			pestanas[pestanas.length - 1].activo = true;
		}

		const activa = pestanas.find((p) => p.activo);
		activeOption.set(activa?.opcion ?? null);
	}

	function tituloPestana(elemento: ElementoNavegacion): string {
		if (elemento.titulo) return elemento.titulo;

		const pluginId = pluginIdDelDetalle(elemento.nombre);
		if (pluginId) {
			const plugin = $pluginCatalog.find((p) => p.id === pluginId);
			return plugin ? `Extension: ${plugin.nombre}` : elemento.nombre;
		}

		return elemento.nombre;
	}

	function manejarSeleccionSidebar(elemento: ElementoNavegacion) {
		// Sin sesión (de dueño o de vendedor) no se abre ningún módulo.
		if (!$isAuthenticated && !$sellerAuth) return;

		activeOption.set(elemento);

		const titulo = tituloPestana(elemento);
		const existe = pestanas.some((p) => p.id === elemento.nombre);

		if (existe) {
			// Reabrir una pestaña actualiza su vista y conserva la opcion que identifica al plugin.
			pestanas = pestanas.map((p) =>
				p.id === elemento.nombre
					? {
							...p,
							titulo,
							icono: elemento.icono,
							vista: elemento.vista,
							props: elemento.props,
							opcion: elemento
						}
					: p
			);
			seleccionarPestana(elemento.nombre);
		} else {
			const nuevaPestana = {
				id: elemento.nombre,
				titulo,
				icono: elemento.icono,
				activo: true,
				vista: elemento.vista,
				props: elemento.props,
				opcion: elemento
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

	// Sin sesión la barra lateral siempre se muestra: contiene el acceso para iniciar sesión.
	let mostrarBarraLateral = $derived($barraLateralVisible || (!$isAuthenticated && !$sellerAuth));

	// Refresca los datos del vendedor al abrir la caja: si el administrador cambió
	// sus módulos o su punto de venta, se aplican sin exigir un nuevo inicio de sesión.
	let vendedorRefrescado = $state<number | null>(null);
	$effect(() => {
		const id = $sellerAuth?.id ?? null;
		if (id === null) {
			vendedorRefrescado = null;
			return;
		}
		if ($configStore.role !== 'client') return;
		if (vendedorRefrescado === id) return;
		vendedorRefrescado = id;
		void sellerAuth.refresh();
	});

	let alertasLimiteEnvio = $state<AlertaLimiteEnvio[]>([]);
	let alertaLimiteConsultada = false; // bandera no reactiva: evita repetir la consulta al re-renderizar

	async function cargarAlertasLimiteEnvio() {
		try {
			// Rango amplio para incluir pendientes antiguos que aún generan multa.
			const cpes = await reportsClient.getEstadoCpe('0001-01-01', '9999-12-31');
			alertasLimiteEnvio = obtenerAlertasLimiteEnvio(cpes);
		} catch (error) {
			console.warn('[multa-cpe] No se pudo verificar el estado de los comprobantes:', error);
		}
	}

	$effect(() => {
		if (alertaLimiteConsultada) return;
		if ($configStore.role !== 'server' || !$isAuthenticated) return;
		alertaLimiteConsultada = true;
		void cargarAlertasLimiteEnvio();
	});
</script>

{#if showPosLogin}
	<PosLogin />
{:else}
	<div
		class="grid h-full w-full {mostrarBarraLateral
			? $barraLateralDerecha
				? 'grid-cols-[1fr_auto]'
				: 'grid-cols-[auto_1fr]'
			: 'grid-cols-[1fr]'} bg-brand-bg-primary font-sans text-neutral-300"
	>
		{#if mostrarBarraLateral}
			<Sidebar onSeleccionarOpcion={manejarSeleccionSidebar} />
		{/if}

		<div class="flex h-full min-h-0 min-w-0 flex-col">
			<TabBar>
				{#each pestanas as pestana (pestana.id)}
					<Tab
						label={pestana.titulo}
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

<!-- Aviso de límite de envío por comprobantes pendientes -->
{#if alertasLimiteEnvio.length > 0}
	<Notifier
		isOpen={true}
		tone="danger"
		title={alertasLimiteEnvio[0].titulo}
		onClose={() => (alertasLimiteEnvio = [])}
	>
		<div class="space-y-1">
			{#each alertasLimiteEnvio as alerta (alerta.tipo)}
				<p>{alerta.descripcion}</p>
			{/each}
		</div>
	</Notifier>
{/if}

<!-- Bus global de notificaciones: visible en toda la app, fuera del grid -->
<GlobalToaster />
