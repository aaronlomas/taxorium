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

	const ESTADO_SUNAT_LABEL: Record<number, { label: string; clase: string }> = {
		0: { label: 'Pendiente', clase: 'text-amber-400 border-amber-500/20 bg-amber-500/10' },
		1: { label: 'Enviado', clase: 'text-sky-400 border-sky-500/20 bg-sky-500/10' },
		2: { label: 'Aceptado', clase: 'text-emerald-400 border-emerald-500/20 bg-emerald-500/10' },
		3: { label: 'Rechazado', clase: 'text-rose-400 border-rose-500/20 bg-rose-500/10' },
		4: { label: 'Anulado', clase: 'text-neutral-400 border-neutral-500/20 bg-neutral-500/10' }
	};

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
				{#snippet hCli()}Cliente{/snippet}
				{@render headCell({ children: hCli })}
			{/if}
			{#if columnas.find((c) => c.id === 'total')?.checked}
				{#snippet hTot()}Total{/snippet}
				{@render headCell({ children: hTot })}
			{/if}
			{#if columnas.find((c) => c.id === 'estado_validez')?.checked}
				{#snippet hDoc()}Estado Doc.{/snippet}
				{@render headCell({ children: hDoc })}
			{/if}
			{#if columnas.find((c) => c.id === 'estado_sunat')?.checked}
				{#snippet hSun()}Estado SUNAT{/snippet}
				{@render headCell({ children: hSun })}
			{/if}
			{#if columnas.find((c) => c.id === 'codigo_cdr')?.checked}
				{#snippet hCdr()}Cód. CDR{/snippet}
				{@render headCell({ children: hCdr })}
			{/if}
			{#if columnas.find((c) => c.id === 'descripcion_cdr')?.checked}
				{#snippet hDes()}Descripción / Observación CDR{/snippet}
				{@render headCell({ children: hDes })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No se encontraron comprobantes con los filtros seleccionados.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as c (c.id)}
				{@const estadoInfo = ESTADO_SUNAT_LABEL[c.estado_sunat] ?? {
					label: 'Desconocido',
					clase: 'text-neutral-400 border-neutral-500/20 bg-neutral-500/10'
				}}
				{#snippet rowData()}
					{#if columnas.find((col) => col.id === 'fecha_de_emision')?.checked}
						{#snippet cFec()}
							<span class="font-mono text-xs text-brand-text-secondary"
								>{c.fecha_de_emision.slice(0, 10)}</span
							>
						{/snippet}
						{@render cell({ children: cFec })}
					{/if}
					{#if columnas.find((col) => col.id === 'numero_comprobante')?.checked}
						{#snippet cNum()}
							<span class="font-mono text-xs font-semibold text-brand-text-primary"
								>{c.numero_comprobante}</span
							>
						{/snippet}
						{@render cell({ children: cNum })}
					{/if}
					{#if columnas.find((col) => col.id === 'cliente')?.checked}
						{#snippet cCli()}
							<span class="text-xs text-brand-text-primary">{c.cliente}</span>
						{/snippet}
						{@render cell({ children: cCli })}
					{/if}
					{#if columnas.find((col) => col.id === 'total')?.checked}
						{#snippet cTot()}
							<span class="font-mono text-xs font-semibold text-emerald-400">{soles(c.total)}</span>
						{/snippet}
						{@render cell({ children: cTot })}
					{/if}
					{#if columnas.find((col) => col.id === 'estado_validez')?.checked}
						{#snippet cDoc()}
							<span
								class="inline-flex rounded-full border px-2 py-0.5 text-[11px] capitalize {c.estado_validez ===
								'anulado'
									? 'border-neutral-500/20 bg-neutral-500/10 text-neutral-400'
									: 'border-sky-500/20 bg-sky-500/10 text-sky-400'}"
							>
								{c.estado_validez}
							</span>
						{/snippet}
						{@render cell({ children: cDoc })}
					{/if}
					{#if columnas.find((col) => col.id === 'estado_sunat')?.checked}
						{#snippet cSun()}
							<span
								class="inline-flex rounded-full border px-2 py-0.5 text-[11px] font-medium {estadoInfo.clase}"
							>
								{estadoInfo.label}
							</span>
						{/snippet}
						{@render cell({ children: cSun })}
					{/if}
					{#if columnas.find((col) => col.id === 'codigo_cdr')?.checked}
						{#snippet cCdr()}
							<span class="font-mono text-xs text-brand-text-secondary">{c.codigo_cdr ?? '—'}</span>
						{/snippet}
						{@render cell({ children: cCdr })}
					{/if}
					{#if columnas.find((col) => col.id === 'descripcion_cdr')?.checked}
						{#snippet cDes()}
							<span class="text-xs text-brand-text-secondary">{c.descripcion_cdr ?? '—'}</span>
						{/snippet}
						{@render cell({ children: cDes })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
