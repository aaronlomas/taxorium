<script lang="ts">
	import { onMount } from 'svelte';
	import { IconPackage, IconAlertTriangle, IconCoin, IconHistory } from '@tabler/icons-svelte';
	import StockStatusTable from './stock-status/StockStatusTable.svelte';
	import KardexTable from './kardex/KardexTable.svelte';
	import InboundModal from './inbound/InboundModal.svelte';
	import OutboundModal from './outbound/OutboundModal.svelte';
	import AdjustmentModal from './adjustments/AdjustmentModal.svelte';
	import {
		stockStore,
		movementsStore,
		type StockStatus
	} from '$lib/features/inventory';

	// Pestaña activa dentro del módulo de inventario
	let tabActiva = $state<'stock' | 'kardex'>('stock');

	// Modales de operaciones
	let inboundOpen = $state(false);
	let outboundOpen = $state(false);
	let adjustmentOpen = $state(false);
	let productoParaAjuste = $state<StockStatus | null>(null);

	// Filtro contextual de Kardex para un producto específico
	let kardexProductoId = $state<number | null>(null);
	let kardexProductoNombre = $state<string | null>(null);

	onMount(() => {
		stockStore.load();
		movementsStore.load();
	});

	// Métricas resumen del inventario
	let totalProductos = $derived($stockStore.length);
	let totalAlertas = $derived($stockStore.filter((s) => s.alerta_stock).length);
	let valorTotalAlmacen = $derived(
		$stockStore.reduce((acc, curr) => acc + (curr.valorizado || 0), 0)
	);
	let totalMovimientos = $derived($movementsStore.length);

	function abrirAjuste(item?: StockStatus) {
		productoParaAjuste = item ?? null;
		adjustmentOpen = true;
	}

	function verKardexProducto(item: StockStatus) {
		kardexProductoId = item.producto_id;
		kardexProductoNombre = item.nombre;
		tabActiva = 'kardex';
	}

	function limpiarFiltroKardex() {
		kardexProductoId = null;
		kardexProductoNombre = null;
	}
</script>

<div class="flex h-full flex-col bg-brand-bg-primary text-brand-text-primary">
	<!-- Encabezado con métricas clave -->
	<header class="border-b border-brand-border bg-brand-bg-primary p-3">
		<div class="grid grid-cols-2 gap-3 md:grid-cols-4">
			<!-- Total Productos -->
			<div class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
				<div class="rounded-lg bg-sky-500/10 p-2 text-sky-400">
					<IconPackage size={22} />
				</div>
				<div>
					<p class="text-xs text-brand-text-secondary whitespace-nowrap">Productos en Catálogo</p>
					<p class="font-mono text-lg font-bold text-brand-text-primary">{totalProductos}</p>
				</div>
			</div>

			<!-- Alertas de Stock Bajo -->
			<div class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
				<div class="rounded-lg bg-amber-500/10 p-2 text-amber-400">
					<IconAlertTriangle size={22} />
				</div>
				<div>
					<p class="text-xs text-brand-text-secondary whitespace-nowrap">Stock Bajo / Alerta</p>
					<p class="font-mono text-lg font-bold {totalAlertas > 0 ? 'text-amber-400' : 'text-brand-text-primary'}">
						{totalAlertas}
					</p>
				</div>
			</div>

			<!-- Valor Total Valorizado -->
			<div class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
				<div class="rounded-lg bg-emerald-500/10 p-2 text-emerald-400">
					<IconCoin size={22} />
				</div>
				<div>
					<p class="text-xs text-brand-text-secondary whitespace-nowrap">Valorizado Total</p>
					<p class="font-mono text-lg font-bold text-emerald-400">
						S/ {valorTotalAlmacen.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}
					</p>
				</div>
			</div>

			<!-- Total Movimientos -->
			<div class="flex items-center gap-3 rounded-xl border border-brand-border bg-brand-bg-secondary p-3">
				<div class="rounded-lg bg-indigo-500/10 p-2 text-indigo-400">
					<IconHistory size={22} />
				</div>
				<div>
					<p class="text-xs text-brand-text-secondary whitespace-nowrap">Movimientos en Kardex</p>
					<p class="font-mono text-lg font-bold text-brand-text-primary">{totalMovimientos}</p>
				</div>
			</div>
		</div>

		<!-- Selector de subpestañas -->
		<div class="mt-3 flex rounded-lg border border-brand-border bg-brand-bg-primary p-1 text-xs w-fit">
			<button
				type="button"
				onclick={() => (tabActiva = 'stock')}
				class="flex cursor-pointer items-center gap-2 rounded-md px-4 py-1.5 font-medium transition-colors {tabActiva === 'stock'
					? 'bg-brand-bg-secondary text-brand-text-sky shadow-sm'
					: 'text-brand-text-secondary hover:text-brand-text-hover'}"
			>
				<IconPackage size={16} />
				<span>Estado de Stock</span>
			</button>
			<button
				type="button"
				onclick={() => (tabActiva = 'kardex')}
				class="flex cursor-pointer items-center gap-2 rounded-md px-4 py-1.5 font-medium transition-colors {tabActiva === 'kardex'
					? 'bg-brand-bg-secondary text-brand-text-sky shadow-sm'
					: 'text-brand-text-secondary hover:text-brand-text-hover'}"
			>
				<IconHistory size={16} />
				<span>Kardex de Movimientos</span>
			</button>
		</div>
	</header>

	<!-- Contenido dinámico según la subpestaña -->
	<main class="flex min-h-0 flex-1 flex-col overflow-y-auto">
		{#if tabActiva === 'stock'}
			<StockStatusTable
				onOpenInbound={() => (inboundOpen = true)}
				onOpenOutbound={() => (outboundOpen = true)}
				onOpenAdjustment={abrirAjuste}
				onViewKardex={verKardexProducto}
			/>
		{:else}
			<KardexTable
				filtroProductoId={kardexProductoId}
				filtroProductoNombre={kardexProductoNombre}
				onClearProductFilter={limpiarFiltroKardex}
			/>
		{/if}
	</main>
</div>

<!-- Modales de operaciones -->
<InboundModal bind:isOpen={inboundOpen} onClose={() => (inboundOpen = false)} />

<OutboundModal bind:isOpen={outboundOpen} onClose={() => (outboundOpen = false)} />

<AdjustmentModal
	bind:isOpen={adjustmentOpen}
	onClose={() => {
		adjustmentOpen = false;
		productoParaAjuste = null;
	}}
	productoInicial={productoParaAjuste}
/>
