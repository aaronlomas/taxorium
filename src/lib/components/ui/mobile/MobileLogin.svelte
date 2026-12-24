<script lang="ts">
	import { onMount } from 'svelte';
	import {
		IconArrowLeft,
		IconDeviceMobile,
		IconLock,
		IconRefresh,
		IconSettings
	} from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import { sellerClient, type Seller } from '$lib/features/sellers';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import MobileConnect from './MobileConnect.svelte';

	let sellers = $state<Seller[]>([]);
	let loading = $state(true);
	let errorMsg = $state('');
	let selectedSeller = $state<Seller | null>(null);
	let password = $state('');
	let loggingIn = $state(false);
	let loginError = $state('');
	let configAbierta = $state(false);

	onMount(() => {
		void loadSellers();
	});

	async function loadSellers() {
		loading = true;
		errorMsg = '';
		try {
			sellers = await sellerClient.getPublicSellers();
		} catch (e) {
			const mensaje = e instanceof Error ? e.message : String(e);
			errorMsg =
				mensaje ||
				'No se pudieron cargar los vendedores. Revise la conexión con el servidor principal.';
		} finally {
			loading = false;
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
		} catch (e) {
			console.error(e);
			loginError = 'Contraseña incorrecta';
		} finally {
			loggingIn = false;
		}
	}

	function getInitials(seller: Seller) {
		if (seller.nombres && seller.apellidos) {
			return `${seller.nombres[0]}${seller.apellidos[0]}`.toUpperCase();
		}
		return (seller.nombres?.[0] || seller.usuario[0]).toUpperCase();
	}

	function getName(seller: Seller) {
		if (seller.nombres) {
			return `${seller.nombres} ${seller.apellidos || ''}`.trim();
		}
		return seller.usuario;
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	{#if configAbierta}
		<MobileConnect
			titulo="Cambiar servidor"
			descripcion="Actualiza la dirección o el código del Servidor Principal."
			onConnected={() => {
				configAbierta = false;
				void loadSellers();
			}}
		/>
	{:else}
		<Scroll orientation="vertical" class="h-full min-h-0 flex-1">
			<div class="flex min-h-full flex-col gap-4 p-4">
				<header class="flex items-start gap-3 pt-2">
					<div
						class="flex size-12 shrink-0 items-center justify-center rounded-full bg-blue-500/10 text-blue-400"
					>
						<IconDeviceMobile size={26} />
					</div>
					<div class="min-w-0 flex-1">
						<h1 class="text-lg font-bold text-brand-text-primary">Taxorium Caja</h1>
						<p class="text-sm text-brand-text-secondary">
							Selecciona tu usuario para iniciar turno
						</p>
						{#if $configStore.server_ip}
							<p class="mt-1 truncate text-xs text-brand-text-secondary">
								Servidor: {$configStore.server_ip}
							</p>
						{/if}
					</div>
					<Button type="button" variant="outline" size="sm" onclick={() => (configAbierta = true)}>
						<IconSettings size={14} />
						Cambiar servidor
					</Button>
				</header>

				{#if loading}
					<div class="flex flex-1 items-center justify-center py-10 text-brand-text-secondary">
						Cargando vendedores...
					</div>
				{:else if errorMsg}
					<div
						class="rounded-lg border border-red-500/20 bg-red-500/10 p-4 text-center text-red-400"
						role="alert"
					>
						<p>{errorMsg}</p>
						<div class="mt-3 flex flex-col gap-2">
							<Button type="button" variant="outline" class="w-full" onclick={loadSellers}>
								<IconRefresh size={16} />
								Reintentar
							</Button>
							<Button
								type="button"
								variant="outline"
								class="w-full"
								onclick={() => (configAbierta = true)}
							>
								<IconSettings size={16} />
								Cambiar servidor
							</Button>
						</div>
					</div>
				{:else if !selectedSeller}
					{#if sellers.length === 0}
						<div
							class="rounded-lg border border-amber-500/20 bg-amber-500/10 p-4 text-center text-sm text-amber-400"
							role="status"
						>
							<p class="mb-1 font-medium">No hay vendedores registrados.</p>
							<p>
								Pide al administrador que cree un vendedor en Configuración → Administrar Cuentas
								antes de usar la caja.
							</p>
						</div>
					{:else}
						<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
							{#each sellers as seller (seller.id)}
								<button
									type="button"
									onclick={() => selectSeller(seller)}
									class="flex w-full items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-4 text-left transition-colors active:bg-brand-bg-hover"
								>
									<div
										class="flex size-11 shrink-0 items-center justify-center rounded-full bg-blue-500/10 text-base font-bold text-blue-400"
									>
										{getInitials(seller)}
									</div>
									<div class="min-w-0 flex-1">
										<p class="truncate font-medium text-brand-text-primary">
											{getName(seller)}
										</p>
										<p class="truncate text-xs text-brand-text-secondary">
											{seller.dominio || 'Sin caja asignada'}
										</p>
									</div>
								</button>
							{/each}
						</div>
					{/if}
				{:else}
					<button
						type="button"
						onclick={cancelLogin}
						class="flex w-fit items-center gap-2 text-sm text-brand-text-secondary transition-colors active:text-brand-text-primary"
					>
						<IconArrowLeft size={16} />
						Volver a la lista
					</button>

					<div class="flex flex-col gap-4">
						<div
							class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-4"
						>
							<div
								class="flex size-12 shrink-0 items-center justify-center rounded-full bg-blue-500/10 text-lg font-bold text-blue-400"
							>
								{getInitials(selectedSeller)}
							</div>
							<div class="min-w-0 flex-1">
								<p class="truncate text-lg font-bold text-brand-text-primary">
									{getName(selectedSeller)}
								</p>
								<p class="truncate text-sm text-brand-text-secondary">
									{selectedSeller.usuario}
								</p>
							</div>
						</div>

						<form onsubmit={handleLogin} class="flex flex-col gap-3">
							<Input
								id="mobile-login-password"
								variant="triple"
								label="Contraseña"
								type="password"
								bind:value={password}
								placeholder="••••••••"
								autocomplete="current-password"
								required
							>
								{#snippet icon()}<IconLock size={16} />{/snippet}
							</Input>

							{#if loginError}
								<p class="text-sm text-red-400" role="alert">{loginError}</p>
							{/if}

							<Button
								type="submit"
								variant="primary"
								class="w-full"
								disabled={loggingIn || !password}
							>
								{loggingIn ? 'Entrando...' : 'Entrar a Caja'}
							</Button>
						</form>
					</div>
				{/if}
			</div>
		</Scroll>
	{/if}
</div>
