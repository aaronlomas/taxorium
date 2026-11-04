<script lang="ts">
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { getUnitDisplay } from '$lib/features/catalogos';

	interface ColumnConfig {
		id: string;
		key: string;
		label: string;
		checked: boolean;
	}

	interface Props {
		filasFiltradas: Array<Record<string, any>>;
		columnas: ColumnConfig[];
		columnasVisibles: ColumnConfig[];
		maxIngresos: number;
	}

	let { filasFiltradas, columnas, columnasVisibles, maxIngresos }: Props = $props();

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<Table>
	{#snippet head()}
		<tr>
			{#if columnas.find((c) => c.id === 'pos')?.checked}
				{#snippet hPos()}#{/snippet}
				{@render headCell({ children: hPos })}
			{/if}
			{#if columnas.find((c) => c.id === 'nombre')?.checked}
				{#snippet hNom()}Producto{/snippet}
				{@render headCell({ children: hNom })}
			{/if}
			{#if columnas.find((c) => c.id === 'codigo_interno')?.checked}
				{#snippet hCod()}Cód. Interno{/snippet}
				{@render headCell({ children: hCod })}
			{/if}
			{#if columnas.find((c) => c.id === 'codigo_unidad')?.checked}
				{#snippet hUni()}Unidad{/snippet}
				{@render headCell({ children: hUni })}
			{/if}
			{#if columnas.find((c) => c.id === 'cantidad_vendida')?.checked}
				{#snippet hCant()}Cant. Vendida{/snippet}
				{@render headCell({ children: hCant })}
			{/if}
			{#if columnas.find((c) => c.id === 'ingresos_totales')?.checked}
				{#snippet hIng()}Ingresos Totales{/snippet}
				{@render headCell({ children: hIng })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay datos de productos vendidos en el período.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as p, idx (p.producto_id)}
				{#snippet rowData()}
					{#if columnas.find((c) => c.id === 'pos')?.checked}
						{#snippet cPos()}
							<span
								class="font-mono text-xs font-semibold {idx < 3
									? 'text-amber-400'
									: 'text-brand-text-secondary'}"
							>
								#{idx + 1}
							</span>
						{/snippet}
						{@render cell({ children: cPos })}
					{/if}
					{#if columnas.find((c) => c.id === 'nombre')?.checked}
						{#snippet cNom()}
							<div class="flex flex-col gap-1 py-1">
								<span class="text-xs font-medium text-brand-text-primary">{p.nombre}</span>
								<div class="h-1.5 w-48 overflow-hidden rounded-full bg-brand-bg-primary">
									<div
										class="h-full rounded-full bg-sky-500"
										style="width: {(p.ingresos_totales / maxIngresos) * 100}%"
									></div>
								</div>
							</div>
						{/snippet}
						{@render cell({ children: cNom })}
					{/if}
					{#if columnas.find((c) => c.id === 'codigo_interno')?.checked}
						{#snippet cCod()}
							<span class="font-mono text-xs text-brand-text-secondary"
								>{p.codigo_interno ?? '—'}</span
							>
						{/snippet}
						{@render cell({ children: cCod })}
					{/if}
					{#if columnas.find((c) => c.id === 'codigo_unidad')?.checked}
						{#snippet cUni()}
							<span class="text-xs text-brand-text-secondary"
								>{getUnitDisplay(p.codigo_unidad)}</span
							>
						{/snippet}
						{@render cell({ children: cUni })}
					{/if}
					{#if columnas.find((c) => c.id === 'cantidad_vendida')?.checked}
						{#snippet cCant()}
							<span class="font-mono text-xs font-semibold text-brand-text-primary"
								>{p.cantidad_vendida}</span
							>
						{/snippet}
						{@render cell({ children: cCant })}
					{/if}
					{#if columnas.find((c) => c.id === 'ingresos_totales')?.checked}
						{#snippet cIng()}
							<span class="font-mono text-xs font-bold text-emerald-400"
								>{soles(p.ingresos_totales)}</span
							>
						{/snippet}
						{@render cell({ children: cIng })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
