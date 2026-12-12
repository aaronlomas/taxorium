<script lang="ts">
	import type { VentasPeriodo } from '$lib/features/reports/types';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/shadcn/card';

	interface Props {
		data: VentasPeriodo[];
	}

	let { data }: Props = $props();

	const maxTotal = $derived(data.length > 0 ? Math.max(...data.map((d) => d.total)) : 1);

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 0, maximumFractionDigits: 0 })}`;
	}

	// Formato de etiqueta de fecha para el eje X (últimos 7 días)
	function formatLabel(periodo: string) {
		// periodo es YYYY-MM-DD cuando agrupacion=dia
		const parts = periodo.split('-');
		if (parts.length === 3) {
			return `${parts[2]}/${parts[1]}`;
		}
		return periodo;
	}
</script>

<Card class="border-brand-border bg-brand-bg-primary">
	<CardHeader class="pb-3">
		<CardTitle class="text-sm font-semibold text-brand-text-primary"
			>Ventas últimos 7 días</CardTitle
		>
	</CardHeader>
	<CardContent class="pb-4">
		{#if data.length === 0}
			<div class="flex h-32 items-center justify-center">
				<p class="text-xs text-brand-text-secondary">Sin datos en el período</p>
			</div>
		{:else}
			<!-- Bar chart simple usando divs -->
			<div class="flex h-32 items-end gap-1.5">
				{#each data as d (d.periodo)}
					{@const height = maxTotal > 0 ? (d.total / maxTotal) * 100 : 0}
					<div class="flex flex-1 flex-col items-center gap-1">
						<div
							class="relative flex w-full flex-col items-center justify-end"
							style="height: 112px"
						>
							<div
								class="w-full rounded-t-sm bg-sky-500/80 transition-all duration-500"
								style="height: {height}%"
								title="{formatLabel(d.periodo)}: {soles(d.total)}"
							></div>
						</div>
						<span class="truncate text-[9px] text-brand-text-secondary"
							>{formatLabel(d.periodo)}</span
						>
					</div>
				{/each}
			</div>
			<!-- Totales -->
			<div class="mt-3 flex items-center justify-between border-t border-brand-border pt-2">
				<span class="text-xs text-brand-text-secondary">Total período</span>
				<span class="font-mono text-sm font-bold text-emerald-400">
					{soles(data.reduce((s, d) => s + d.total, 0))}
				</span>
			</div>
		{/if}
	</CardContent>
</Card>
