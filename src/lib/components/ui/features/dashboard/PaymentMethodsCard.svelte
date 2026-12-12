<script lang="ts">
	import type { VentasMetodoPago } from '$lib/features/reports/types';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/shadcn/card';
	import {
		IconCash,
		IconCreditCard,
		IconDeviceMobile,
		IconBuildingBank,
		IconReceipt
	} from '@tabler/icons-svelte';

	interface Props {
		data: VentasMetodoPago[];
	}

	let { data }: Props = $props();

	const totalGeneral = $derived(data.reduce((s, d) => s + d.total, 0));

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}

	function getMetodoIcon(metodo: string) {
		const m = metodo.toLowerCase();
		if (m.includes('efectivo')) return IconCash;
		if (m.includes('tarjeta') || m.includes('visa') || m.includes('mastercard'))
			return IconCreditCard;
		if (m.includes('yape') || m.includes('plin')) return IconDeviceMobile;
		if (m.includes('transferencia') || m.includes('deposito')) return IconBuildingBank;
		return IconReceipt;
	}

	function getMetodoColor(metodo: string) {
		const m = metodo.toLowerCase();
		if (m.includes('efectivo')) return 'text-emerald-400';
		if (m.includes('tarjeta') || m.includes('visa') || m.includes('mastercard'))
			return 'text-blue-400';
		if (m.includes('yape') || m.includes('plin')) return 'text-purple-400';
		if (m.includes('transferencia') || m.includes('deposito')) return 'text-amber-400';
		return 'text-sky-400';
	}

	// Colores para las barras del gráfico de donut simplificado
	const barColors = [
		'bg-sky-500',
		'bg-emerald-500',
		'bg-purple-500',
		'bg-amber-500',
		'bg-rose-500'
	];
</script>

<Card class="border-brand-border bg-brand-bg-primary">
	<CardHeader class="pb-3">
		<CardTitle class="text-sm font-semibold text-brand-text-primary"
			>Métodos de Pago (Mes)</CardTitle
		>
	</CardHeader>
	<CardContent class="pb-4">
		{#if data.length === 0}
			<div class="flex h-28 items-center justify-center">
				<p class="text-xs text-brand-text-secondary">Sin datos en el período</p>
			</div>
		{:else}
			<!-- Barra apilada horizontal -->
			<div class="mb-4 flex h-3 w-full overflow-hidden rounded-full">
				{#each data as d, i (d.metodo)}
					{@const pct = totalGeneral > 0 ? (d.total / totalGeneral) * 100 : 0}
					<div
						class="{barColors[i % barColors.length]} first:rounded-l-full last:rounded-r-full"
						style="width: {pct}%"
						title="{d.metodo}: {pct.toFixed(1)}%"
					></div>
				{/each}
			</div>

			<div class="space-y-2">
				{#each data as d, i (d.metodo)}
					{@const Icono = getMetodoIcon(d.metodo)}
					{@const pct = totalGeneral > 0 ? (d.total / totalGeneral) * 100 : 0}
					<div class="flex items-center gap-2">
						<div class="h-2.5 w-2.5 shrink-0 rounded-full {barColors[i % barColors.length]}"></div>
						<div
							class="flex h-6 w-6 shrink-0 items-center justify-center rounded-md border border-brand-border bg-brand-bg-secondary {getMetodoColor(
								d.metodo
							)}"
						>
							<Icono size={13} />
						</div>
						<span class="flex-1 truncate text-xs text-brand-text-primary capitalize"
							>{d.metodo}</span
						>
						<span class="font-mono text-[10px] text-brand-text-secondary">{pct.toFixed(1)}%</span>
						<span class="font-mono text-xs font-semibold text-emerald-400">{soles(d.total)}</span>
					</div>
				{/each}
			</div>

			<div class="mt-3 flex items-center justify-between border-t border-brand-border pt-2">
				<span class="text-xs text-brand-text-secondary">Total cobrado</span>
				<span class="font-mono text-sm font-bold text-brand-text-primary"
					>{soles(totalGeneral)}</span
				>
			</div>
		{/if}
	</CardContent>
</Card>
