<script lang="ts">
	import type { TopProducto } from '$lib/features/reports/types';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/shadcn/card';
	import { Progress } from '$lib/components/shadcn/progress';

	interface Props {
		data: TopProducto[];
	}

	let { data }: Props = $props();

	const maxIngresos = $derived(
		data.length > 0 ? Math.max(...data.map((d) => d.ingresos_totales)) : 1
	);

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<Card class="border-brand-border bg-brand-bg-primary">
	<CardHeader class="pb-3">
		<CardTitle class="text-sm font-semibold text-brand-text-primary"
			>Top 5 Productos del Mes</CardTitle
		>
	</CardHeader>
	<CardContent class="pb-4">
		{#if data.length === 0}
			<div class="flex h-28 items-center justify-center">
				<p class="text-xs text-brand-text-secondary">Sin datos en el período</p>
			</div>
		{:else}
			<div class="space-y-3">
				{#each data.slice(0, 5) as producto, i (producto.producto_id)}
					{@const pct = maxIngresos > 0 ? (producto.ingresos_totales / maxIngresos) * 100 : 0}
					<div class="space-y-1">
						<div class="flex items-center justify-between">
							<div class="flex min-w-0 items-center gap-2">
								<span
									class="flex h-5 w-5 shrink-0 items-center justify-center rounded-full bg-sky-500/20 text-[10px] font-bold text-sky-400"
								>
									{i + 1}
								</span>
								<span class="truncate text-xs font-medium text-brand-text-primary"
									>{producto.nombre}</span
								>
							</div>
							<div class="ml-2 shrink-0 text-right">
								<span class="font-mono text-xs font-bold text-emerald-400"
									>{soles(producto.ingresos_totales)}</span
								>
							</div>
						</div>
						<Progress value={pct} class="h-1.5 bg-brand-bg-secondary [&>div]:bg-sky-500" />
						<p class="text-[10px] text-brand-text-secondary">
							{producto.cantidad_vendida.toLocaleString('es-PE')}
							{producto.codigo_unidad}
						</p>
					</div>
				{/each}
			</div>
		{/if}
	</CardContent>
</Card>
