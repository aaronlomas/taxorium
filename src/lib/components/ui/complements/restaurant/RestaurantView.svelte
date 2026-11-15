<script lang="ts">
	import { onMount } from 'svelte';
	import { IconChefHat, IconRefresh, IconPlus } from '@tabler/icons-svelte';

	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { productsStore } from '$lib/features/products';
	import type { Mesa } from '$lib/features/complements/restaurant/types';

	import TableGrid from './TableGrid.svelte';
	import OrderPanel from './OrderPanel.svelte';
	import CloseTableModal from './CloseTableModal.svelte';
	import TableManagementModal from './TableManagementModal.svelte';
	import { Button } from '$lib/components/core/primitives';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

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

<div class="flex h-full w-full flex-col bg-brand-bg-secondary text-brand-text-secondary">
	<!-- Encabezado Principal del Módulo -->
	<header
		class="flex shrink-0 items-center justify-between border-b border-brand-border bg-brand-bg-primary p-2"
	>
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

	<!-- Cuerpo: Mesas a la izquierda, Panel de Comanda a la derecha -->
	<div class="flex min-h-0 flex-1">
		<Scroll orientation="vertical" class="flex min-h-0 flex-1">
			<!-- Sección de Mesas -->
			<main class="flex min-w-0 flex-1 flex-col bg-brand-bg-primary">
				{#if restaurant.loading && restaurant.ambientes.length === 0}
					<div class="flex h-64 flex-col items-center justify-center gap-2 text-slate-400">
						<IconRefresh class="size-6 animate-spin text-sky-400" />
						<p class="text-sm">Cargando salones y mesas...</p>
					</div>
				{:else}
					<TableGrid
						ambientes={restaurant.ambientes}
						mesaSeleccionada={restaurant.mesaSeleccionada}
						onselectmesa={handleSelectMesa}
					/>
				{/if}
			</main>
		</Scroll>
		<!-- Panel Lateral de Comanda (si hay mesa seleccionada) -->
		{#if restaurant.mesaSeleccionada}
			<OrderPanel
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
		<CloseTableModal
			bind:isOpen={isModalCobroOpen}
			mesa={restaurant.mesaSeleccionada}
			comanda={restaurant.comandaActiva}
			onClose={() => (isModalCobroOpen = false)}
			onSuccess={handleCobroExitoso}
		/>
	{/if}

	<!-- Modal de Gestión y Creación de Mesas y Salones -->
	<TableManagementModal
		bind:isOpen={isModalGestionOpen}
		ambientes={restaurant.ambientes}
		onClose={() => (isModalGestionOpen = false)}
	/>
</div>
