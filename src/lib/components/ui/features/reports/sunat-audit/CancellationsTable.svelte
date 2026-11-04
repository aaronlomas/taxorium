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
			{#if columnas.find((c) => c.id === 'fecha_anulacion')?.checked}
				{#snippet hFec()}Fecha Anulación{/snippet}
				{@render headCell({ children: hFec })}
			{/if}
			{#if columnas.find((c) => c.id === 'numero_comprobante')?.checked}
				{#snippet hNum()}Comprobante{/snippet}
				{@render headCell({ children: hNum })}
			{/if}
			{#if columnas.find((c) => c.id === 'cliente')?.checked}
				{#snippet hCli()}Cliente{/snippet}
				{@render headCell({ children: hCli })}
			{/if}
			{#if columnas.find((c) => c.id === 'total')?.checked}
				{#snippet hTot()}Monto Anulado{/snippet}
				{@render headCell({ children: hTot })}
			{/if}
			{#if columnas.find((c) => c.id === 'tipo')?.checked}
				{#snippet hTip()}Mecanismo{/snippet}
				{@render headCell({ children: hTip })}
			{/if}
			{#if columnas.find((c) => c.id === 'motivo')?.checked}
				{#snippet hMot()}Motivo / Sustento Legal{/snippet}
				{@render headCell({ children: hMot })}
			{/if}
			{#if columnas.find((c) => c.id === 'ticket')?.checked}
				{#snippet hTic()}Ticket / Operación{/snippet}
				{@render headCell({ children: hTic })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay comprobantes anulados en el período seleccionado.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as r (r.id)}
				{#snippet rowData()}
					{#if columnas.find((c) => c.id === 'fecha_anulacion')?.checked}
						{#snippet cFec()}
							<span class="font-mono text-xs text-brand-text-secondary"
								>{r.fecha_anulacion.slice(0, 10)}</span
							>
						{/snippet}
						{@render cell({ children: cFec })}
					{/if}
					{#if columnas.find((c) => c.id === 'numero_comprobante')?.checked}
						{#snippet cNum()}
							<span class="font-mono text-xs font-semibold text-rose-400"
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
					{#if columnas.find((c) => c.id === 'total')?.checked}
						{#snippet cTot()}
							<span class="font-mono text-xs font-semibold text-rose-400">{soles(r.total)}</span>
						{/snippet}
						{@render cell({ children: cTot })}
					{/if}
					{#if columnas.find((c) => c.id === 'tipo')?.checked}
						{#snippet cTip()}
							<span
								class="inline-flex rounded-full border border-neutral-500/20 bg-neutral-500/10 px-2 py-0.5 text-[11px] font-medium text-neutral-300 uppercase"
							>
								{r.tipo}
							</span>
						{/snippet}
						{@render cell({ children: cTip })}
					{/if}
					{#if columnas.find((c) => c.id === 'motivo')?.checked}
						{#snippet cMot()}
							<span class="text-xs text-brand-text-secondary">{r.motivo}</span>
						{/snippet}
						{@render cell({ children: cMot })}
					{/if}
					{#if columnas.find((c) => c.id === 'ticket')?.checked}
						{#snippet cTic()}
							<span class="font-mono text-xs text-brand-text-secondary">{r.ticket ?? '—'}</span>
						{/snippet}
						{@render cell({ children: cTic })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
