<script lang="ts">
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';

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
			{#if columnas.find((c) => c.id === 'fecha_de_emision')?.checked}
				{#snippet hFec()}Fecha Emisión{/snippet}
				{@render headCell({ children: hFec })}
			{/if}
			{#if columnas.find((c) => c.id === 'numero_comprobante')?.checked}
				{#snippet hNum()}N° Comprobante{/snippet}
				{@render headCell({ children: hNum })}
			{/if}
			{#if columnas.find((c) => c.id === 'cliente')?.checked}
				{#snippet hCli()}Cliente / Razón Social{/snippet}
				{@render headCell({ children: hCli })}
			{/if}
			{#if columnas.find((c) => c.id === 'moneda')?.checked}
				{#snippet hMon()}Moneda{/snippet}
				{@render headCell({ children: hMon })}
			{/if}
			{#if columnas.find((c) => c.id === 'gravado')?.checked}
				{#snippet hGra()}Base Imponible{/snippet}
				{@render headCell({ children: hGra })}
			{/if}
			{#if columnas.find((c) => c.id === 'igv')?.checked}
				{#snippet hIgv()}IGV{/snippet}
				{@render headCell({ children: hIgv })}
			{/if}
			{#if columnas.find((c) => c.id === 'total')?.checked}
				{#snippet hTot()}Total{/snippet}
				{@render headCell({ children: hTot })}
			{/if}
			{#if columnas.find((c) => c.id === 'estado_validez')?.checked}
				{#snippet hVal()}Estado{/snippet}
				{@render headCell({ children: hVal })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay comprobantes para el Registro de Ventas en el período seleccionado.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as r (r.numero_comprobante)}
				{#snippet rowData()}
					{#if columnas.find((c) => c.id === 'fecha_de_emision')?.checked}
						{#snippet cFec()}
							<span class="font-mono text-xs text-brand-text-secondary"
								>{r.fecha_de_emision.slice(0, 10)}</span
							>
						{/snippet}
						{@render cell({ children: cFec })}
					{/if}
					{#if columnas.find((c) => c.id === 'numero_comprobante')?.checked}
						{#snippet cNum()}
							<span class="font-mono text-xs font-semibold text-brand-text-primary"
								>{r.numero_comprobante}</span
							>
						{/snippet}
						{@render cell({ children: cNum })}
					{/if}
					{#if columnas.find((c) => c.id === 'cliente')?.checked}
						{#snippet cCli()}
							<span class="text-xs text-brand-text-primary">{r.cliente}</span>
						{/snippet}
						{@render cell({ children: cCli })}
					{/if}
					{#if columnas.find((c) => c.id === 'moneda')?.checked}
						{#snippet cMon()}
							<span class="font-mono text-xs text-brand-text-secondary">{r.moneda}</span>
						{/snippet}
						{@render cell({ children: cMon })}
					{/if}
					{#if columnas.find((c) => c.id === 'gravado')?.checked}
						{#snippet cGra()}
							<span class="font-mono text-xs text-sky-400">{soles(r.gravado)}</span>
						{/snippet}
						{@render cell({ children: cGra })}
					{/if}
					{#if columnas.find((c) => c.id === 'igv')?.checked}
						{#snippet cIgv()}
							<span class="font-mono text-xs text-amber-400">{soles(r.igv)}</span>
						{/snippet}
						{@render cell({ children: cIgv })}
					{/if}
					{#if columnas.find((c) => c.id === 'total')?.checked}
						{#snippet cTot()}
							<span class="font-mono text-xs font-bold text-emerald-400">{soles(r.total)}</span>
						{/snippet}
						{@render cell({ children: cTot })}
					{/if}
					{#if columnas.find((c) => c.id === 'estado_validez')?.checked}
						{#snippet cVal()}
							<Badge
								variant={r.estado_validez === 'anulado' ? 'basic' : 'info'}
								textClass="capitalize"
							>
								{r.estado_validez}
							</Badge>
						{/snippet}
						{@render cell({ children: cVal })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
