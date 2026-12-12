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

	const DIAGNOSTICO_CONFIG: Record<string, { label: string; clase: string }> = {
		critico: {
			label: 'Crítico (Stock Negativo)',
			clase: 'text-rose-400 bg-rose-500/10 border-rose-500/30'
		},
		agotado: {
			label: 'Agotado (0 unidades)',
			clase: 'text-amber-400 bg-amber-500/10 border-amber-500/30'
		},
		bajo: {
			label: 'Bajo Mínimo',
			clase: 'text-yellow-400 bg-yellow-500/10 border-yellow-500/30'
		},
		correcto: {
			label: 'Conforme',
			clase: 'text-emerald-400 bg-emerald-500/10 border-emerald-500/30'
		}
	};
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
			{#if columnas.find((c) => c.id === 'stock_minimo')?.checked}
				{#snippet hMin()}Stock Mínimo{/snippet}
				{@render headCell({ children: hMin })}
			{/if}
			{#if columnas.find((c) => c.id === 'cantidad_vendida')?.checked}
				{#snippet hVen()}Vendido (Período){/snippet}
				{@render headCell({ children: hVen })}
			{/if}
			{#if columnas.find((c) => c.id === 'estado_consistencia')?.checked}
				{#snippet hDia()}Diagnóstico de Auditoría{/snippet}
				{@render headCell({ children: hDia })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay productos registrados o que coincidan con el filtro.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as r (r.producto_id)}
				{@const diag = DIAGNOSTICO_CONFIG[r.estado_consistencia] ?? {
					label: r.estado_consistencia,
					clase: ''
				}}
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
								class="font-mono text-xs font-bold {r.stock_actual < 0
									? 'font-black text-rose-400'
									: r.stock_actual === 0
										? 'text-amber-400'
										: 'text-brand-text-primary'}"
							>
								{r.stock_actual}
							</span>
						{/snippet}
						{@render cell({ children: cStk })}
					{/if}
					{#if columnas.find((c) => c.id === 'stock_minimo')?.checked}
						{#snippet cMin()}
							<span class="font-mono text-xs text-brand-text-secondary">{r.stock_minimo}</span>
						{/snippet}
						{@render cell({ children: cMin })}
					{/if}
					{#if columnas.find((c) => c.id === 'cantidad_vendida')?.checked}
						{#snippet cVen()}
							<span class="font-mono text-xs font-semibold text-sky-400">{r.cantidad_vendida}</span>
						{/snippet}
						{@render cell({ children: cVen })}
					{/if}
					{#if columnas.find((c) => c.id === 'estado_consistencia')?.checked}
						{#snippet cDia()}
							<span
								class="inline-flex rounded-full border px-2.5 py-0.5 text-[11px] font-semibold {diag.clase}"
							>
								{diag.label}
							</span>
						{/snippet}
						{@render cell({ children: cDia })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
