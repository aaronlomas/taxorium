<script lang="ts">
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';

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

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<Table>
	{#snippet head()}
		<tr>
			{#if columnas.find((c) => c.id === 'periodo')?.checked}
				{#snippet hPer()}Período{/snippet}
				{@render headCell({ children: hPer })}
			{/if}
			{#if columnas.find((c) => c.id === 'documentos')?.checked}
				{#snippet hDoc()}Documentos{/snippet}
				{@render headCell({ children: hDoc })}
			{/if}
			{#if columnas.find((c) => c.id === 'gravado')?.checked}
				{#snippet hGrav()}Base Imponible{/snippet}
				{@render headCell({ children: hGrav })}
			{/if}
			{#if columnas.find((c) => c.id === 'igv')?.checked}
				{#snippet hIgv()}IGV{/snippet}
				{@render headCell({ children: hIgv })}
			{/if}
			{#if columnas.find((c) => c.id === 'total')?.checked}
				{#snippet hTot()}Total{/snippet}
				{@render headCell({ children: hTot })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay ventas en el período seleccionado.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as r (r.periodo)}
				{#snippet rowData()}
					{#if columnas.find((c) => c.id === 'periodo')?.checked}
						{#snippet cPer()}
							<span class="font-mono text-xs font-semibold text-brand-text-primary"
								>{r.periodo}</span
							>
						{/snippet}
						{@render cell({ children: cPer })}
					{/if}
					{#if columnas.find((c) => c.id === 'documentos')?.checked}
						{#snippet cDoc()}
							<span class="text-xs text-brand-text-secondary">{r.documentos}</span>
						{/snippet}
						{@render cell({ children: cDoc })}
					{/if}
					{#if columnas.find((c) => c.id === 'gravado')?.checked}
						{#snippet cGrav()}
							<span class="font-mono text-xs text-sky-400">{soles(r.gravado)}</span>
						{/snippet}
						{@render cell({ children: cGrav })}
					{/if}
					{#if columnas.find((c) => c.id === 'igv')?.checked}
						{#snippet cIgv()}
							<span class="font-mono text-xs text-amber-400">{soles(r.igv)}</span>
						{/snippet}
						{@render cell({ children: cIgv })}
					{/if}
					{#if columnas.find((c) => c.id === 'total')?.checked}
						{#snippet cTot()}
							<span class="font-mono text-sm font-semibold text-emerald-400">{soles(r.total)}</span>
						{/snippet}
						{@render cell({ children: cTot })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
