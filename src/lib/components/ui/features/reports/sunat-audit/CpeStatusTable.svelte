<script lang="ts">
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import Badge, { type BadgeVariant } from '$lib/components/core/primitives/feedback/Badge.svelte';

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

	const ESTADO_SUNAT_LABEL: Record<number, { label: string; variant: BadgeVariant }> = {
		0: { label: 'Pendiente', variant: 'warning' },
		1: { label: 'Enviado', variant: 'info' },
		2: { label: 'Aceptado', variant: 'success' },
		3: { label: 'Rechazado', variant: 'alert' },
		4: { label: 'Anulado', variant: 'basic' }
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
				<td
					colspan={columnasVisibles.length}
					class="py-8 text-center text-sm text-brand-text-secondary"
				>
					No se encontraron comprobantes con los filtros seleccionados.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as c (c.id)}
				{@const estadoInfo = ESTADO_SUNAT_LABEL[c.estado_sunat] ?? {
					label: 'Desconocido',
					variant: 'basic' as BadgeVariant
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
							<Badge
								variant={c.estado_validez === 'anulado' ? 'basic' : 'info'}
								textClass="capitalize"
							>
								{c.estado_validez}
							</Badge>
						{/snippet}
						{@render cell({ children: cDoc })}
					{/if}
					{#if columnas.find((col) => col.id === 'estado_sunat')?.checked}
						{#snippet cSun()}
							<Badge variant={estadoInfo.variant}>
								{estadoInfo.label}
							</Badge>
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
