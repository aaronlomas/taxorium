<script lang="ts">
	import {
		IconCash,
		IconCreditCard,
		IconDeviceMobile,
		IconBuildingBank
	} from '@tabler/icons-svelte';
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
		totalGeneral: number;
	}

	let { filasFiltradas, columnas, columnasVisibles, totalGeneral }: Props = $props();

	function getMetodoIcon(metodo: string) {
		const m = metodo.toLowerCase();
		if (m.includes('efectivo')) return IconCash;
		if (m.includes('tarjeta') || m.includes('visa') || m.includes('mastercard'))
			return IconCreditCard;
		if (m.includes('yape') || m.includes('plin')) return IconDeviceMobile;
		if (m.includes('transferencia') || m.includes('deposito')) return IconBuildingBank;
		return IconCash;
	}

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<Table>
	{#snippet head()}
		<tr>
			{#if columnas.find((c) => c.id === 'metodo')?.checked}
				{#snippet hMet()}Método de Pago{/snippet}
				{@render headCell({ children: hMet })}
			{/if}
			{#if columnas.find((c) => c.id === 'transacciones')?.checked}
				{#snippet hTr()}Transacciones{/snippet}
				{@render headCell({ children: hTr })}
			{/if}
			{#if columnas.find((c) => c.id === 'total')?.checked}
				{#snippet hTot()}Monto Cobrado{/snippet}
				{@render headCell({ children: hTot })}
			{/if}
			{#if columnas.find((c) => c.id === 'porcentaje')?.checked}
				{#snippet hPor()}% del Total{/snippet}
				{@render headCell({ children: hPor })}
			{/if}
		</tr>
	{/snippet}

	{#snippet body()}
		{#if filasFiltradas.length === 0}
			<tr>
				<td colspan={columnasVisibles.length} class="py-8 text-center text-sm text-neutral-500">
					No hay cobros registrados en el período seleccionado.
				</td>
			</tr>
		{:else}
			{#each filasFiltradas as r (r.metodo)}
				{@const Icono = getMetodoIcon(r.metodo)}
				{@const porcentaje = totalGeneral > 0 ? (r.total / totalGeneral) * 100 : 0}
				{#snippet rowData()}
					{#if columnas.find((c) => c.id === 'metodo')?.checked}
						{#snippet cMet()}
							<div class="flex items-center gap-2">
								<div
									class="flex h-7 w-7 items-center justify-center rounded-lg border border-brand-border bg-brand-bg-primary text-sky-400"
								>
									<Icono size={16} />
								</div>
								<span class="text-xs font-semibold text-brand-text-primary capitalize"
									>{r.metodo}</span
								>
							</div>
						{/snippet}
						{@render cell({ children: cMet })}
					{/if}
					{#if columnas.find((c) => c.id === 'transacciones')?.checked}
						{#snippet cTr()}
							<span class="text-xs text-brand-text-secondary">{r.transacciones} ops.</span>
						{/snippet}
						{@render cell({ children: cTr })}
					{/if}
					{#if columnas.find((c) => c.id === 'total')?.checked}
						{#snippet cTot()}
							<span class="font-mono text-xs font-bold text-emerald-400">{soles(r.total)}</span>
						{/snippet}
						{@render cell({ children: cTot })}
					{/if}
					{#if columnas.find((c) => c.id === 'porcentaje')?.checked}
						{#snippet cPor()}
							<div class="flex items-center gap-2">
								<div class="h-2 w-24 overflow-hidden rounded-full bg-brand-bg-primary">
									<div
										class="h-full rounded-full bg-sky-500"
										style="width: {porcentaje.toFixed(1)}%"
									></div>
								</div>
								<span class="font-mono text-xs text-brand-text-secondary"
									>{porcentaje.toFixed(1)}%</span
								>
							</div>
						{/snippet}
						{@render cell({ children: cPor })}
					{/if}
				{/snippet}
				{@render row({ children: rowData })}
			{/each}
		{/if}
	{/snippet}
</Table>
