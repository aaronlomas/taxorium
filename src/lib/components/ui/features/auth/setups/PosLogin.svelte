<script lang="ts">
	import { IconLock, IconArrowLeft, IconSettings } from '@tabler/icons-svelte';
	import { sellerClient, type Seller } from '$lib/features/sellers';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import {
		detectarCajaPorIp,
		filtrarVendedoresPorCaja,
		normalizarDireccionServidor,
		obtenerIpsLocales,
		probarServidor
	} from '$lib/core/red/nodos';
	import { cashClient } from '$lib/features/cash';

	let sellers = $state<Seller[]>([]);
	let loading = $state(true);
	let errorMsg = $state('');

	let selectedSeller = $state<Seller | null>(null);
	let password = $state('');
	let loggingIn = $state(false);
	let loginError = $state('');

	let configAbierta = $state(false);
	let serverIp = $state('');
	let serverToken = $state('');
	let guardando = $state(false);
	let errorConfig = $state('');

	// Caja que esta terminal reconoce por su propia IP dentro de la red.
	let cajaDetectada = $state<string | null>(null);
	// Permite ver a todos los vendedores aunque la terminal esté identificada.
	let mostrarTodos = $state(false);

	// Vendedores que corresponden a esta caja, con respaldo a la lista completa.
	const vendedoresVisibles = $derived(
		mostrarTodos ? sellers : filtrarVendedoresPorCaja(sellers, cajaDetectada)
	);

	// Solo se ofrece "ver todos" cuando el filtro realmente ocultó a alguien.
	const hayFiltroActivo = $derived(
		cajaDetectada !== null && !mostrarTodos && vendedoresVisibles.length < sellers.length
	);

	// Reactively wait until the node role is configured before loading sellers
	$effect(() => {
		if ($configStore.role) {
			loadSellers();
		}
	});

	async function loadSellers() {
		loading = true;
		errorMsg = '';
		try {
			const [lista, cajas, ips] = await Promise.all([
				sellerClient.getPublicSellers(),
				cashClient.getCajas().catch(() => []),
				obtenerIpsLocales()
			]);

			sellers = lista;
			cajaDetectada = detectarCajaPorIp(cajas, ips)?.nombre ?? null;
		} catch (e: any) {
			errorMsg =
				e?.message ||
				'No se pudieron cargar los vendedores. Revise la conexión con el servidor principal.';
		} finally {
			loading = false;
		}
	}

	function abrirConfig() {
		serverIp = $configStore.server_ip ?? '';
		serverToken = $configStore.api_token ?? '';
		errorConfig = '';
		configAbierta = true;
	}

	async function guardarServerIp() {
		const normalizada = normalizarDireccionServidor(serverIp);
		if (!normalizada) {
			errorConfig = 'Ingrese la dirección del servidor principal.';
			return;
		}
		if (!serverToken.trim()) {
			errorConfig = 'Ingrese el código de acceso que muestra el servidor principal.';
			return;
		}
		guardando = true;
		errorConfig = '';
		try {
			const resultado = await probarServidor(normalizada, serverToken);
			if (!resultado.ok) {
				errorConfig = resultado.mensaje;
				return;
			}
			await configStore.setConfig('client', normalizada, serverToken);
			configAbierta = false;
			await loadSellers();
		} catch {
			errorConfig = 'No se pudo guardar la dirección del servidor.';
		} finally {
			guardando = false;
		}
	}

	function selectSeller(seller: Seller) {
		selectedSeller = seller;
		password = '';
		loginError = '';
	}
	function cancelLogin() {
		selectedSeller = null;
		password = '';
		loginError = '';
	}

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		if (!selectedSeller || !password) return;

		loginError = '';
		loggingIn = true;

		try {
			await sellerAuth.login({
				usuario: selectedSeller.usuario,
				clave_plana: password
			});
			// Success! The activeSeller store will update, and layout will hide PosLogin
		} catch (e: any) {
			loginError = 'Contraseña incorrecta';
		} finally {
			loggingIn = false;
		}
	}

	function getInitials(seller: Seller) {
		if (seller.nombres && seller.apellidos) {
			return `${seller.nombres[0]}${seller.apellidos[0]}`.toUpperCase();
		}
		return seller.usuario[0].toUpperCase();
	}

	function getName(seller: Seller) {
		if (seller.nombres) {
			return `${seller.nombres} ${seller.apellidos || ''}`.trim();
		}
		return seller.usuario;
	}
</script>

<!--
	Login de caja: pantalla obligatoria para los nodos client sin vendedor autenticado.
	Usa el primitivo Modal para el backdrop y el arrastre con el mouse.
	closable={false} porque no se puede seguir operando la caja sin vendedor.
-->
<Modal isOpen variant="fullscreen" title="Taxorium POS" closable={false} onClose={() => {}}>
	<div class="p-8">
		<div class="mb-8 text-center">
			<p class="text-brand-text-secondary">Selecciona tu usuario para iniciar turno</p>
			{#if cajaDetectada}
				<p class="mt-1 text-sm font-medium text-emerald-400">
					Terminal identificada como {cajaDetectada}
				</p>
			{/if}
		</div>

		{#if loading}
			<div class="flex h-48 items-center justify-center text-brand-text-secondary">
				Cargando vendedores...
			</div>
		{:else if errorMsg}
			<div class="rounded-lg border border-red-500/20 bg-red-500/10 p-4 text-center text-red-400">
				<p>{errorMsg}</p>
				<div class="mt-3 flex items-center justify-center gap-2">
					<Button type="button" variant="outline" size="sm" onclick={loadSellers}>
						Reintentar
					</Button>
					<Button type="button" variant="outline" size="sm" onclick={abrirConfig}>
						<IconSettings size={14} />
						Cambiar servidor
					</Button>
				</div>
			</div>
		{:else if !selectedSeller}
			{#if vendedoresVisibles.length === 0}
				<div
					class="rounded-lg border border-amber-500/20 bg-amber-500/10 p-6 text-center text-amber-400"
				>
					<p class="mb-2 font-medium">No hay vendedores registrados.</p>
					<p class="text-sm">
						El Administrador debe crear un vendedor en "Configuración > Administrar Cuentas" antes
						de poder usar la caja.
					</p>
				</div>
			{:else}
				{#if hayFiltroActivo}
					<div class="mb-4 flex items-center justify-center gap-2 text-xs">
						<span class="text-brand-text-secondary">
							Mostrando solo vendedores de {cajaDetectada}
						</span>
						<button
							type="button"
							class="cursor-pointer text-sky-400 hover:underline"
							onclick={() => (mostrarTodos = true)}
						>
							Ver todos
						</button>
					</div>
				{/if}
				<div class="grid grid-cols-2 gap-4 sm:grid-cols-3">
					{#each vendedoresVisibles as seller (seller.id)}
						<button
							onclick={() => selectSeller(seller)}
							class="group flex flex-col items-center justify-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-6 transition-all hover:border-blue-500 hover:bg-brand-bg-hover focus:ring-2 focus:ring-blue-500 focus:outline-none"
						>
							<div
								class="flex h-16 w-16 items-center justify-center rounded-full bg-blue-500/10 text-xl font-bold text-blue-400 transition-transform group-hover:scale-110"
							>
								{getInitials(seller)}
							</div>
							<div class="text-center">
								<p class="font-medium text-brand-text-primary">{getName(seller)}</p>
								<p class="text-xs text-brand-text-secondary">
									{seller.dominio || 'Sin caja asignada'}
								</p>
							</div>
						</button>
					{/each}
				</div>
			{/if}
		{:else}
			<div class="mx-auto w-full max-w-sm">
				<button
					onclick={cancelLogin}
					class="mb-6 flex items-center gap-2 text-sm text-brand-text-secondary transition-colors hover:text-brand-text-primary"
				>
					<IconArrowLeft size={16} />
					Volver a la lista
				</button>

				<div class="mb-6 flex items-center gap-4">
					<div
						class="flex h-14 w-14 items-center justify-center rounded-full bg-blue-500/10 text-lg font-bold text-blue-400"
					>
						{getInitials(selectedSeller)}
					</div>
					<div>
						<h2 class="text-xl font-bold text-brand-text-primary">{getName(selectedSeller)}</h2>
						<p class="text-sm text-brand-text-secondary">{selectedSeller.usuario}</p>
					</div>
				</div>

				<form onsubmit={handleLogin} class="flex flex-col gap-4">
					<Input
						label="Contraseña"
						type="password"
						bind:value={password}
						placeholder="••••••••"
						autocomplete="current-password"
						required
						autofocus
					>
						{#snippet icon()}<IconLock size={18} />{/snippet}
					</Input>

					{#if loginError}
						<p class="text-sm text-red-400">{loginError}</p>
					{/if}

					<Button type="submit" disabled={loggingIn || !password} class="w-full">
						{loggingIn ? 'Ingresando...' : 'Entrar a Caja'}
					</Button>
				</form>
			</div>
		{/if}
	</div>
</Modal>

<!--
	Editor de la dirección del servidor. Permite corregir una IP mal ingresada
	desde la propia pantalla de acceso, sin editar archivos a mano.
-->
<Modal
	bind:isOpen={configAbierta}
	onClose={() => (configAbierta = false)}
	title="Servidor Principal"
>
	<div class="grid w-100 gap-3 p-3">
		<Input
			id="serverIp"
			label="Dirección del Servidor Principal"
			bind:value={serverIp}
			placeholder="192.168.1.100:3000"
		/>
		<span class="text-xs text-brand-text-secondary">
			Es la dirección del equipo donde están los datos, no la de esta caja. El puerto 3000 se agrega
			automáticamente.
		</span>

		<Input
			id="serverToken"
			label="Código de acceso del servidor"
			bind:value={serverToken}
			placeholder="XXXX-XXXX-XXXX-XXXX"
			autocomplete="off"
		/>
		<span class="text-xs text-brand-text-secondary">
			Está en el servidor principal: Configuración → Red y Puntos de Venta. Sin él la caja no puede
			leer los datos.
		</span>

		{#if errorConfig}
			<p class="text-xs text-red-400">{errorConfig}</p>
		{/if}
	</div>

	<div class="flex items-center justify-end gap-3 p-3">
		<Button type="button" variant="outline" onclick={() => (configAbierta = false)}>Cancelar</Button
		>
		<Button type="button" variant="primary" onclick={guardarServerIp} disabled={guardando}>
			{guardando ? 'Guardando...' : 'Guardar y conectar'}
		</Button>
	</div>
</Modal>
