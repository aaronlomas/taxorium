<script lang="ts">
	import {
		IconBuildingStore,
		IconTag,
		IconUserCircle,
		IconSettings,
		IconLogin,
		IconUserPlus,
		IconLogout,
		IconDeviceDesktopPin,
		IconAdjustments,
		IconPuzzle
	} from '@tabler/icons-svelte';
	import { isAuthenticated, isLoading, auth } from '$lib/features/auth';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { activePlugins } from '$lib/core/plugins';
	import { claveAccesoExtension } from '$lib/core/plugins/access';
	import { permiteAcceso } from '$lib/features/sellers';
	import { currentTenant, tenantLoading } from '$lib/features/tenant';
	import { licenseStore, licenseValid } from '$lib/features/license';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Dropdown from '$lib/components/core/primitives/navigation/dropdown/Dropdown.svelte';
	import DropdownItem from '$lib/components/core/primitives/navigation/dropdown/DropdownItem.svelte';
	import DropdownDivider from '$lib/components/core/primitives/navigation/dropdown/DropdownDivider.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import PanelLogin from '$lib/components/ui/features/auth/setups/PanelLogin.svelte';
	import type { ElementoNavegacion } from '../navigation';
	import { activeOption, showRubrosSection } from '$lib/features/navigation';
	import { barraLateralDerecha } from '$lib/features/settings';

	let {
		seccionActiva,
		onCambiarSeccion,
		onSeleccionarOpcion,
		class: className = ''
	}: {
		seccionActiva: 'registros' | 'rubros' | null;
		onCambiarSeccion?: (seccion: 'registros' | 'rubros') => void;
		onSeleccionarOpcion?: (opcion: ElementoNavegacion) => void;
		class?: string;
	} = $props();

	// Estado de configuración de la cuenta
	// En un nodo caja no se exige la cuenta del dueño ni la licencia: ambas son
	// responsabilidad del servidor y la terminal solo usa la sesión del vendedor.
	let esCaja = $derived($configStore.role === 'client');
	let authPendiente = $derived(!esCaja && !$isAuthenticated && !$isLoading);
	let tenantPendiente = $derived(!esCaja && $isAuthenticated && !$currentTenant && !$tenantLoading);
	let cuentaPendiente = $derived(authPendiente || tenantPendiente);
	let licenciaBloqueada = $derived(
		!esCaja && $isAuthenticated && (!$licenseStore.initialized || !$licenseValid)
	);
	let esVendedor = $derived(Boolean($sellerAuth));
	let extensionesVendedor = $derived.by(() => {
		if (!esVendedor) return [];
		const accesos = $sellerAuth?.accesos;
		return $activePlugins
			.map((plugin) => ({
				plugin,
				vistas: plugin.vistas.filter((vista) =>
					permiteAcceso(accesos, vista.accesoRequerido ?? claveAccesoExtension(plugin.id))
				)
			}))
			.filter((item) => item.vistas.length > 0);
	});
	let extensionVendedor = $derived(extensionesVendedor[0]?.plugin ?? null);
	let IconoExtension = $derived(
		extensionVendedor?.icono ?? extensionVendedor?.vistas[0]?.icono ?? IconPuzzle
	);

	// Modales
	let modalLoginOpen = $state(false);
	let modalRegisterOpen = $state(false);

	function cambiarSeccion(seccion: 'registros' | 'rubros') {
		onCambiarSeccion?.(seccion);
	}

	function abrirLogin() {
		modalLoginOpen = true;
	}

	function abrirRegistro() {
		modalRegisterOpen = true;
	}

	function abrirMiCuenta() {
		const opcion = { nombre: 'Mi Cuenta', icono: IconUserCircle };
		activeOption.set(opcion);
		onSeleccionarOpcion?.(opcion);
	}

	function abrirPuntosVenta() {
		const opcion = { nombre: 'Mis Puntos de Venta', icono: IconDeviceDesktopPin };
		activeOption.set(opcion);
		onSeleccionarOpcion?.(opcion);
	}

	function abrirMiPuntoVenta() {
		const opcion = { nombre: 'Mi Punto de Venta', icono: IconDeviceDesktopPin };
		activeOption.set(opcion);
		onSeleccionarOpcion?.(opcion);
	}

	async function cerrarSesion() {
		if ($sellerAuth) {
			sellerAuth.logout();
		} else {
			await auth.signOut();
		}
	}

	// Auto-apertura única al montar si falta autenticar.
	// La falta de tenant NO abre ninguna pestaña: se señala con el punto ámbar
	// del icono de usuario, y el usuario la completa desde Mi Cuenta → Editar Información.
	let hasAutoOpened = $state(false);
	$effect(() => {
		// Una caja nunca abre el login del dueño: solo se autentica el vendedor.
		if (esCaja) return;
		if ($isLoading || $tenantLoading) return;
		if (hasAutoOpened) return;

		if (authPendiente) {
			hasAutoOpened = true;
			modalLoginOpen = true;
		}
	});

	// Si el usuario ya inició sesión pero el dispositivo no tiene una licencia
	// activa, abrimos Mi Cuenta para que vea el panel de activación.
	let hasAutoOpenedActivation = $state(false);
	$effect(() => {
		if (!$isAuthenticated || $sellerAuth) return;
		if (!$licenseStore.initialized || $licenseStore.valid) {
			hasAutoOpenedActivation = false;
			return;
		}
		if (hasAutoOpenedActivation) return;

		hasAutoOpenedActivation = true;
		abrirMiCuenta();
	});

	$effect(() => {
		if (!$showRubrosSection && seccionActiva === 'rubros') {
			onCambiarSeccion?.('registros');
		}
	});
</script>

<div
	class="row-span-3 flex flex-col justify-between border-brand-border {className} {seccionActiva
		? $barraLateralDerecha
			? 'border-l'
			: 'border-r'
		: ''}"
>
	<!-- TRABAJO -->
	<div class="grid justify-center">
		<!-- SECCIÓN DE REGISTROS GENERALES -->
		<Hint text="Tienda" side="right">
			<button
				type="button"
				disabled={cuentaPendiente || licenciaBloqueada}
				class="flex justify-center p-2 text-brand-text-secondary transition-colors {cuentaPendiente ||
				licenciaBloqueada
					? 'cursor-not-allowed opacity-30'
					: 'cursor-pointer hover:text-brand-text-hover'} {seccionActiva === 'registros'
					? $barraLateralDerecha
						? 'border-r-2 border-r-blue-500'
						: 'border-l-2 border-l-blue-500'
					: ''}"
				aria-label="Toggle Panel Registros"
				onclick={() => {
					if (!cuentaPendiente && !licenciaBloqueada) cambiarSeccion('registros');
				}}
			>
				<IconBuildingStore
					size={24}
					class="pointer-events-none {seccionActiva === 'registros'
						? 'text-brand-text-primary'
						: ''}"
				/>
			</button>
		</Hint>
		<!-- SECCIÓN DE categorías -->
		{#if esVendedor}
			{#if $showRubrosSection && extensionVendedor}
				<Hint text={extensionVendedor.nombre} side="right">
					<button
						type="button"
						disabled={cuentaPendiente || licenciaBloqueada}
						class="flex justify-center p-2 text-brand-text-secondary transition-colors {cuentaPendiente ||
						licenciaBloqueada
							? 'cursor-not-allowed opacity-30'
							: 'cursor-pointer hover:text-brand-text-hover'} {seccionActiva === 'rubros'
							? $barraLateralDerecha
								? 'border-r-2 border-r-blue-500'
								: 'border-l-2 border-l-blue-500'
							: ''}"
						aria-label={`Abrir ${extensionVendedor.nombre}`}
						onclick={() => {
							if (!cuentaPendiente && !licenciaBloqueada) cambiarSeccion('rubros');
						}}
					>
						<IconoExtension
							size={24}
							class="pointer-events-none {seccionActiva === 'rubros'
								? 'text-brand-text-primary'
								: ''}"
						/>
					</button>
				</Hint>
			{/if}
		{:else}
			<Hint text="Extensiones / Categorías" side="right">
				{#if $showRubrosSection}
					<button
						type="button"
						disabled={cuentaPendiente || licenciaBloqueada}
						class="flex justify-center p-2 text-brand-text-secondary transition-colors {cuentaPendiente ||
						licenciaBloqueada
							? 'cursor-not-allowed opacity-30'
							: 'cursor-pointer hover:text-brand-text-hover'} {seccionActiva === 'rubros'
							? $barraLateralDerecha
								? 'border-r-2 border-r-blue-500'
								: 'border-l-2 border-l-blue-500'
							: ''}"
						aria-label="Toggle Panel Rubros"
						onclick={() => {
							if (!cuentaPendiente && !licenciaBloqueada) cambiarSeccion('rubros');
						}}
					>
						<IconTag
							size={24}
							class="pointer-events-none {seccionActiva === 'rubros'
								? 'text-brand-text-primary'
								: ''}"
						/>
					</button>
				{/if}
			</Hint>
		{/if}
	</div>

	<!-- ACCESO Y CONFIGURACIONES -->
	<div class="relative grid justify-center">
		<!-- CUENTA DE USUARIO con dropdown -->
		<Dropdown
			id="mc-btn-cuenta"
			side={$barraLateralDerecha ? 'left' : 'right'}
			align="end"
			aria-label="Panel de cuenta"
			class="group flex w-full cursor-pointer items-center justify-center p-2 text-sm text-brand-text-secondary hover:text-brand-text-primary"
		>
			{#snippet trigger()}
				<IconUserCircle
					size={24}
					class="pointer-events-none text-brand-text-secondary transition-colors group-hover:text-brand-text-primary {$activeOption?.nombre ===
						'Mi Cuenta' ||
					$activeOption?.nombre === 'Mis Puntos de Venta' ||
					$activeOption?.nombre === 'Mi Punto de Venta'
						? 'text-brand-text-primary'
						: ''}"
				/>
				<!-- Indicador de pendiente -->
				{#if cuentaPendiente}
					<span
						class="pointer-events-none absolute top-1.5 right-1.5 size-1.75 animate-pulse rounded-full bg-amber-500 shadow-[0_0_6px_#f59e0b]"
						aria-hidden="true"
					></span>
				{/if}
			{/snippet}

			{#snippet menu()}
				{#if $isAuthenticated || $sellerAuth}
					<!-- Usuario autenticado: cuenta y cerrar sesión -->
					{#if !$sellerAuth}
						<DropdownItem onclick={abrirMiCuenta}>
							<IconUserCircle size={15} stroke={1.5} />
							Mi Cuenta
						</DropdownItem>
						{#if $currentTenant}
							<DropdownItem onclick={abrirPuntosVenta}>
								<IconDeviceDesktopPin size={15} stroke={1.5} />
								Mis Puntos de Venta
							</DropdownItem>
						{/if}
					{:else}
						<DropdownItem onclick={abrirMiPuntoVenta}>
							<IconDeviceDesktopPin size={15} stroke={1.5} />
							Mi Punto de Venta
						</DropdownItem>
					{/if}
					<DropdownItem variant="danger" onclick={cerrarSesion}>
						<IconLogout size={15} stroke={1.5} />
						Cerrar Sesión
					</DropdownItem>
				{:else}
					<!-- No autenticado: solo iniciar sesión o crear cuenta -->
					<DropdownItem onclick={abrirLogin}>
						<IconLogin size={15} stroke={1.5} />
						Iniciar Sesión
					</DropdownItem>
					<DropdownDivider />
					<DropdownItem onclick={abrirRegistro}>
						<IconUserPlus size={15} stroke={1.5} />
						Crear Cuenta
					</DropdownItem>
				{/if}
			{/snippet}
		</Dropdown>

		{#if $isAuthenticated && !$sellerAuth && $currentTenant && $licenseValid}
			<Dropdown
				side={$barraLateralDerecha ? 'left' : 'right'}
				align="end"
				class="group flex w-full cursor-pointer items-center justify-center p-2 text-sm text-brand-text-secondary hover:text-brand-text-primary"
			>
				{#snippet trigger()}
					<IconSettings
						size={24}
						class="text-brand-text-secondary transition-colors group-hover:text-brand-text-primary {$activeOption?.nombre ===
							'Configuración' || $activeOption?.nombre === 'Preferencias'
							? 'text-brand-text-primary'
							: ''}"
					/>
				{/snippet}

				{#snippet menu()}
					<DropdownItem
						onclick={() => {
							const opcion = { nombre: 'Configuración', icono: IconSettings };
							activeOption.set(opcion);
							onSeleccionarOpcion?.(opcion);
						}}
					>
						<IconSettings size={15} stroke={1.5} />
						Configuración
					</DropdownItem>
					<DropdownItem
						onclick={() => {
							const opcion = { nombre: 'Preferencias', icono: IconAdjustments };
							activeOption.set(opcion);
							onSeleccionarOpcion?.(opcion);
						}}
					>
						<IconAdjustments size={15} stroke={1.5} />
						Preferencias
					</DropdownItem>
				{/snippet}
			</Dropdown>
		{/if}
	</div>
</div>

<!-- Modal: Iniciar Sesión -->
<Modal bind:isOpen={modalLoginOpen} onClose={() => (modalLoginOpen = false)} title="Autenticación">
	<div class="modal-form-wrap">
		<PanelLogin initialMode="login" onSuccess={() => (modalLoginOpen = false)} />
	</div>
</Modal>

<!-- Modal: Crear Cuenta -->
<Modal
	bind:isOpen={modalRegisterOpen}
	onClose={() => (modalRegisterOpen = false)}
	title="Crear Cuenta"
>
	<div class="modal-form-wrap">
		<PanelLogin initialMode="register" onSuccess={() => (modalRegisterOpen = false)} />
	</div>
</Modal>
