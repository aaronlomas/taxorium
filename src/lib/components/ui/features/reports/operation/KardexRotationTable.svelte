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
	}

	let { filasFiltradas, columnas, columnasVisibles }: Props = $props();

	function calcularRotacion(salidas: number, stock: number): { nivel: string; clase: string } {
		if (stock <= 0 && salidas > 0)
			return {
				nivel: 'Muy Alta (Sin Stock)',
				clase: 'text-amber-400 bg-amber-500/10 border-amber-500/20'
			};
		if (salidas === 0)
			return {
				nivel: 'Sin Rotación',
				clase: 'text-neutral-400 bg-neutral-500/10 border-neutral-500/20'
			};
		const ratio = salidas / (stock + salidas);
		if (ratio > 0.5)
			return { nivel: 'Alta', clase: 'text-emerald-400 bg-emerald-500/10 border-emerald-500/20' };
		if (ratio > 0.2)
			return { nivel: 'Media', clase: 'text-sky-400 bg-sky-500/10 border-sky-500/20' };
		return { nivel: 'Baja', clase: 'text-rose-400 bg-rose-500/10 border-rose-500/20' };
	}
</script>

<Table>
	{#snippet head()}
		<tr>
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
			{#if columnas.find((c) => c.id === 'stock_actual')?.checked}
				{#snippet hStk()}Stock Actual{/snippet}
				{@render headCell({ children: hStk })}
			{/if}
			{#if columnas.find((c) => c.id === 'total_entradas')?.checked}
				{#snippet hEnt()}Entradas{/snippet}
				{@render headCell({ children: hEnt })}
			{/if}
			{#if columnas.find((c) => c.id === 'total_salidas')?.checked}
				{#snippet hSal()}Salidas (Ventas){/snippet}
				{@render headCell({ children: hSal })}
			{/if}
			{#if columnas.find((c) => c.id === 'rotacion')?.checked}
				{#snippet hRot()}Rotación{/snippet}
				{@render headCell({ children: hRot })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay movimientos de inventario en el período seleccionado.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as r (r.producto_id)}
				{@const rotacionInfo = calcularRotacion(r.total_salidas, r.stock_actual)}
				{#snippet rowData()}
					{#if columnas.find((c) => c.id === 'nombre')?.checked}
						{#snippet cNom()}
							<span class="text-xs font-semibold text-brand-text-primary">{r.nombre}</span>
						{/snippet}
						{@render cell({ children: cNom })}
					{/if}
					{#if columnas.find((c) => c.id === 'codigo_interno')?.checked}
						{#snippet cCod()}
							<span class="font-mono text-xs text-brand-text-secondary"
								>{r.codigo_interno ?? '—'}</span
							>
						{/snippet}
						{@render cell({ children: cCod })}
					{/if}
					{#if columnas.find((c) => c.id === 'codigo_unidad')?.checked}
						{#snippet cUni()}
							<span class="text-xs text-brand-text-secondary"
								>{getUnitDisplay(r.codigo_unidad)}</span
							>
						{/snippet}
						{@render cell({ children: cUni })}
					{/if}
					{#if columnas.find((c) => c.id === 'stock_actual')?.checked}
						{#snippet cStk()}
							<span
								class="font-mono text-xs font-semibold {r.stock_actual <= 0
									? 'text-rose-400'
									: 'text-brand-text-primary'}"
							>
								{r.stock_actual}
							</span>
						{/snippet}
						{@render cell({ children: cStk })}
					{/if}
					{#if columnas.find((c) => c.id === 'total_entradas')?.checked}
						{#snippet cEnt()}
							<span class="font-mono text-xs text-sky-400">+{r.total_entradas}</span>
						{/snippet}
						{@render cell({ children: cEnt })}
					{/if}
					{#if columnas.find((c) => c.id === 'total_salidas')?.checked}
						{#snippet cSal()}
							<span class="font-mono text-xs text-emerald-400">-{r.total_salidas}</span>
						{/snippet}
						{@render cell({ children: cSal })}
					{/if}
					{#if columnas.find((c) => c.id === 'rotacion')?.checked}
						{#snippet cRot()}
							<span
								class="inline-flex rounded-full border px-2 py-0.5 text-[11px] font-medium {rotacionInfo.clase}"
							>
								{rotacionInfo.nivel}
							</span>
						{/snippet}
						{@render cell({ children: cRot })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
