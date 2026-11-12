<script lang="ts">
	import { onMount } from 'svelte';
	import {
		IconArrowDownLeft,
		IconArrowUpRight,
		IconAdjustments,
		IconX
	} from '@tabler/icons-svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import KardexControls from './KardexControls.svelte';
	import { movementsStore, type InventoryMovement } from '$lib/features/inventory';
	import { getUnitDisplay } from '$lib/features/catalogos';
	import { exportData, type ExportFormat } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';

	interface Props {
		filtroProductoId?: number | null;
		filtroProductoNombre?: string | null;
		onClearProductFilter?: () => void;
	}

	let {
		filtroProductoId = null,
		filtroProductoNombre = null,
		onClearProductFilter
	}: Props = $props();

	let columnas = $state([
		{ id: 'fecha', key: 'fecha', label: 'Fecha', checked: true },
		{ id: 'producto_nombre', key: 'producto_nombre', label: 'Producto', checked: true },
		{ id: 'tipo', key: 'tipo', label: 'Tipo', checked: true },
		{ id: 'cantidad_base', key: 'cantidad_base', label: 'Cantidad', checked: true },
		{ id: 'costo_unitario_base', key: 'costo_unitario_base', label: 'Costo Unit.', checked: true },
		{ id: 'total_valorizado', key: 'total_valorizado', label: 'Total Valorizado', checked: true },
		{ id: 'referencia_tipo', key: 'referencia_tipo', label: 'Motivo / Referencia', checked: true },
		{ id: 'descripcion', key: 'descripcion', label: 'Descripción', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));

	let searchTerm = $state('');
	let filtroTipo = $state('');
	let order = $state<'asc' | 'desc'>('desc');

	onMount(() => {
		cargarDatos();
	});

	function cargarDatos() {
		movementsStore.load(filtroProductoId ?? undefined);
	}

	$effect(() => {
		// Si cambia el filtro de producto seleccionado, recargar
		movementsStore.load(filtroProductoId ?? undefined);
	});

	let movimientosFiltrados = $derived.by(() => {
		const filtrados = $movementsStore.filter((m) => {
			if (filtroTipo && m.tipo !== filtroTipo) return false;

			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			return (
				m.producto_nombre.toLowerCase().includes(term) ||
				(m.codigo_interno && m.codigo_interno.toLowerCase().includes(term)) ||
				(m.referencia_tipo && m.referencia_tipo.toLowerCase().includes(term)) ||
				(m.descripcion && m.descripcion.toLowerCase().includes(term))
			);
		});

		return [...filtrados].sort((a, b) => {
			const fechaA = new Date(a.fecha).getTime();
			const fechaB = new Date(b.fecha).getTime();
			return order === 'asc' ? fechaA - fechaB : fechaB - fechaA;
		});
	});

	function formatFecha(fechaStr: string) {
		if (!fechaStr) return '-';
		try {
			const d = new Date(fechaStr);
			if (isNaN(d.getTime())) return fechaStr;
			return d.toLocaleString('es-PE', {
				year: 'numeric',
				month: '2-digit',
				day: '2-digit',
				hour: '2-digit',
				minute: '2-digit'
			});
		} catch {
			return fechaStr;
		}
	}

	async function handleExport(format: ExportFormat) {
		const savedPath = await exportData(
			movimientosFiltrados,
			columnasVisibles,
			'kardex_inventario',
			format
		);
		if (savedPath) {
			taxoLog.info(`Kardex exportado en: ${savedPath}`, 'inventario');
		}
	}
</script>

<div class="flex flex-1 flex-col gap-2 p-2">
	<!-- Indicador de producto filtrado si aplica -->
	{#if filtroProductoId && filtroProductoNombre}
		<div
			class="flex items-center justify-between rounded-lg border border-sky-500/30 bg-sky-950/20 px-3 py-1.5 text-xs text-sky-300"
		>
			<div class="flex items-center gap-2">
				<span class="font-semibold tracking-wider uppercase">Filtrando Kardex por producto:</span>
				<span class="font-medium text-brand-text-primary">{filtroProductoNombre}</span>
			</div>
			<button
				type="button"
				onclick={onClearProductFilter}
				class="flex cursor-pointer items-center gap-1 rounded px-2 py-0.5 text-xs text-sky-400 hover:bg-sky-500/10"
			>
				<IconX size={14} />
				<span>Mostrar todos</span>
			</button>
		</div>
	{/if}

	<!-- Controles y filtros -->
	<KardexControls
		bind:columnas
		bind:searchTerm
		bind:filtroTipo
		bind:order
		onRefresh={cargarDatos}
		onExport={handleExport}
	/>

	<!-- Tabla de movimientos -->
	<Table>
		{#snippet head()}
			<tr>
				{#if columnas.find((c) => c.id === 'fecha')?.checked}
					{#snippet hFecha()}
						Fecha
					{/snippet}
					{@render headCell({ children: hFecha })}
				{/if}

				{#if columnas.find((c) => c.id === 'producto_nombre')?.checked}
					{#snippet hProd()}
						Producto
					{/snippet}
					{@render headCell({ children: hProd })}
				{/if}

				{#if columnas.find((c) => c.id === 'tipo')?.checked}
					{#snippet hTipo()}
						Tipo
					{/snippet}
					{@render headCell({ children: hTipo })}
				{/if}

				{#if columnas.find((c) => c.id === 'cantidad_base')?.checked}
					{#snippet hCant()}
						Cantidad
					{/snippet}
					{@render headCell({ children: hCant })}
				{/if}

				{#if columnas.find((c) => c.id === 'costo_unitario_base')?.checked}
					{#snippet hCosto()}
						Costo Unit.
					{/snippet}
					{@render headCell({ children: hCosto })}
				{/if}

				{#if columnas.find((c) => c.id === 'total_valorizado')?.checked}
					{#snippet hTotal()}
						Total Valorizado
					{/snippet}
					{@render headCell({ children: hTotal })}
				{/if}

				{#if columnas.find((c) => c.id === 'referencia_tipo')?.checked}
					{#snippet hRef()}
						Motivo / Referencia
					{/snippet}
					{@render headCell({ children: hRef })}
				{/if}

				{#if columnas.find((c) => c.id === 'descripcion')?.checked}
					{#snippet hDesc()}
						Descripción
					{/snippet}
					{@render headCell({ children: hDesc })}
				{/if}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if movimientosFiltrados.length === 0}
				<tr>
					<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
						No se encontraron movimientos registrados en el Kardex.
					</td>
				</tr>
			{:else}
				{#each movimientosFiltrados as m (m.id)}
					{#snippet rowData()}
						{#if columnas.find((c) => c.id === 'fecha')?.checked}
							{#snippet cFecha()}
								<span class="font-mono text-xs text-brand-text-secondary">
									{formatFecha(m.fecha)}
								</span>
							{/snippet}
							{@render cell({ children: cFecha })}
						{/if}

						{#if columnas.find((c) => c.id === 'producto_nombre')?.checked}
							{#snippet cProd()}
								<div class="text-left font-medium text-brand-text-primary">
									{m.producto_nombre}
									{#if m.codigo_interno}
										<span class="ml-1 text-xs text-neutral-500">({m.codigo_interno})</span>
									{/if}
								</div>
							{/snippet}
							{@render cell({ children: cProd })}
						{/if}

						{#if columnas.find((c) => c.id === 'tipo')?.checked}
							{#snippet cTipo()}
								<div class="flex items-center justify-center">
									{#if m.tipo === 'entrada'}
										<span
											class="flex items-center gap-1 rounded-md border border-emerald-500/20 bg-emerald-500/10 px-2 py-0.5 text-xs font-medium text-emerald-400"
										>
											<IconArrowDownLeft size={13} />
											<span>Entrada</span>
										</span>
									{:else if m.tipo === 'salida'}
										<span
											class="flex items-center gap-1 rounded-md border border-rose-500/20 bg-rose-500/10 px-2 py-0.5 text-xs font-medium text-rose-400"
										>
											<IconArrowUpRight size={13} />
											<span>Salida</span>
										</span>
									{:else}
										<span
											class="flex items-center gap-1 rounded-md border border-sky-500/20 bg-sky-500/10 px-2 py-0.5 text-xs font-medium text-sky-400"
										>
											<IconAdjustments size={13} />
											<span>Ajuste</span>
										</span>
									{/if}
								</div>
							{/snippet}
							{@render cell({ children: cTipo })}
						{/if}

						{#if columnas.find((c) => c.id === 'cantidad_base')?.checked}
							{#snippet cCant()}
								<span
									class="font-mono text-sm font-semibold {m.cantidad_base > 0
										? 'text-emerald-400'
										: m.cantidad_base < 0
											? 'text-rose-400'
											: 'text-neutral-400'}"
								>
									{m.cantidad_base > 0
										? `+${m.cantidad_base.toFixed(2)}`
										: m.cantidad_base.toFixed(2)}
									<span class="text-xs font-normal text-neutral-500"
										>{getUnitDisplay(m.codigo_unidad)}</span
									>
								</span>
							{/snippet}
							{@render cell({ children: cCant })}
						{/if}

						{#if columnas.find((c) => c.id === 'costo_unitario_base')?.checked}
							{#snippet cCosto()}
								<span class="text-xs text-brand-text-secondary">
									S/ {m.costo_unitario_base.toFixed(2)}
								</span>
							{/snippet}
							{@render cell({ children: cCosto })}
						{/if}

						{#if columnas.find((c) => c.id === 'total_valorizado')?.checked}
							{#snippet cTotal()}
								<span class="font-mono text-xs font-medium text-brand-text-primary">
									S/ {m.total_valorizado.toFixed(2)}
								</span>
							{/snippet}
							{@render cell({ children: cTotal })}
						{/if}

						{#if columnas.find((c) => c.id === 'referencia_tipo')?.checked}
							{#snippet cRef()}
								<span class="text-xs text-brand-text-secondary capitalize">
									{m.referencia_tipo ?? '-'}
								</span>
							{/snippet}
							{@render cell({ children: cRef })}
						{/if}

						{#if columnas.find((c) => c.id === 'descripcion')?.checked}
							{#snippet cDesc()}
								<span class="text-left text-xs text-brand-text-secondary">
									{m.descripcion ?? '-'}
								</span>
							{/snippet}
							{@render cell({ children: cDesc })}
						{/if}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>
