<script lang="ts">
	import { onMount } from 'svelte';
	import {
		IconChefHat,
		IconRefresh,
		IconClock,
		IconAlertCircle,
		IconReceipt,
		IconPlus
	} from '@tabler/icons-svelte';

	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { productsStore } from '$lib/features/products';
	import type { Mesa } from '$lib/features/complements/restaurant/types';

	import MesaGrid from './MesaGrid.svelte';
	import ComandaPanel from './ComandaPanel.svelte';
	import CerrarMesaModal from './CerrarMesaModal.svelte';
	import GestionMesasModal from './GestionMesasModal.svelte';
	import { Button } from '$lib/components/core/primitives';

	let isModalCobroOpen = $state(false);
	let isModalGestionOpen = $state(false);

	const restaurant = $derived($restaurantStore);

	onMount(() => {
		restaurantStore.cargarAmbientes();
		productsStore.load();
	});

	function handleSelectMesa(mesa: Mesa) {
		restaurantStore.seleccionarMesa(mesa);
	}

	function handleDeselectMesa() {
		restaurantStore.seleccionarMesa(null);
	}

	function handleOpenCobro() {
		isModalCobroOpen = true;
	}

	function handleCobroExitoso() {
		isModalCobroOpen = false;
	}
</script>

<div class="flex h-full w-full flex-col bg-brand-bg-primary text-slate-100 overflow-hidden">
	<!-- Encabezado Principal del Módulo -->
	<header class="flex shrink-0 items-center justify-between border-b border-brand-border bg-brand-bg-secondary px-6 py-3.5">
		<div class="flex items-center gap-3">
			<div class="flex size-9 items-center justify-center rounded-lg bg-sky-950/60 text-sky-400 border border-sky-500/30">
				<IconChefHat class="size-5" />
			</div>
			<div>
				<h1 class="text-base font-bold text-white tracking-tight flex items-center gap-2">
					Módulo Pollería & Restaurante
					<span class="rounded-full bg-emerald-950/60 text-emerald-400 border border-emerald-500/30 text-[10px] px-2 py-0.5 font-medium">
						En Vivo
					</span>
				</h1>
				<p class="text-xs text-slate-400">
					Gestión de mesas, comandas asincrónicas y control de cocina con descuento atómico de inventario
				</p>
			</div>
		</div>

		<div class="flex items-center gap-2">
			<Button
				variant="outline"
				size="sm"
				class="gap-1.5 text-xs"
				onclick={() => (isModalGestionOpen = true)}
			>
				<IconPlus class="size-3.5" />
				<span>Gestionar Mesas</span>
			</Button>

			<Button
				variant="outline"
				size="sm"
				class="gap-1.5 text-xs"
				onclick={() => restaurantStore.cargarAmbientes()}
				disabled={restaurant.loading}
			>
				<IconRefresh class="size-3.5 {restaurant.loading ? 'animate-spin' : ''}" />
				<span>Actualizar</span>
			</Button>
		</div>
	</header>

	<!-- Notificación de error si existe -->
	{#if restaurant.error}
		<div class="flex items-center gap-2 bg-rose-950/70 border-b border-rose-500/40 px-6 py-2 text-xs text-rose-300">
			<IconAlertCircle class="size-4 shrink-0" />
			<span>{restaurant.error}</span>
		</div>
	{/if}

	<!-- Cuerpo: Mesas a la izquierda, Panel de Comanda a la derecha -->
	<div class="flex flex-1 min-h-0 overflow-hidden">
		<!-- Sección de Mesas -->
		<main class="flex-1 overflow-y-auto p-6 min-w-0">
			{#if restaurant.loading && restaurant.ambientes.length === 0}
				<div class="flex h-64 flex-col items-center justify-center text-slate-400 gap-2">
					<IconRefresh class="size-6 animate-spin text-sky-400" />
					<p class="text-sm">Cargando salones y mesas...</p>
				</div>
			{:else}
				<MesaGrid
					ambientes={restaurant.ambientes}
					mesaSeleccionada={restaurant.mesaSeleccionada}
					onselectmesa={handleSelectMesa}
				/>
			{/if}
		</main>

		<!-- Panel Lateral de Comanda (si hay mesa seleccionada) -->
		{#if restaurant.mesaSeleccionada}
			<ComandaPanel
				mesa={restaurant.mesaSeleccionada}
				comanda={restaurant.comandaActiva}
				loadingComanda={restaurant.loadingComanda}
				onclose={handleDeselectMesa}
				onopencobro={handleOpenCobro}
			/>
		{/if}
	</div>

	<!-- Modal de Cobro y Cierre de Mesa -->
	{#if restaurant.mesaSeleccionada}
		<CerrarMesaModal
			bind:isOpen={isModalCobroOpen}
			mesa={restaurant.mesaSeleccionada}
			comanda={restaurant.comandaActiva}
			onClose={() => (isModalCobroOpen = false)}
			onSuccess={handleCobroExitoso}
		/>
	{/if}

	<!-- Modal de Gestión y Creación de Mesas y Salones -->
	<GestionMesasModal
		bind:isOpen={isModalGestionOpen}
		ambientes={restaurant.ambientes}
		onClose={() => (isModalGestionOpen = false)}
	/>
</div>
