<script lang="ts">
	import type { EstadoCpe } from '$lib/features/reports/types';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/shadcn/card';
	import {
		IconShieldCheck,
		IconShieldX,
		IconClock,
		IconCircleCheck
	} from '@tabler/icons-svelte';

	interface Props {
		data: EstadoCpe[];
	}

	let { data }: Props = $props();

	const resumen = $derived({
		aceptado: data.filter((c) => c.estado_sunat === 2).length,
		pendiente: data.filter((c) => c.estado_sunat === 0 || c.estado_sunat === 1).length,
		rechazado: data.filter((c) => c.estado_sunat === 3).length,
		anulado: data.filter((c) => c.estado_sunat === 4).length
	});

	function getEstadoLabel(estado: number): string {
		switch (estado) {
			case 0: return 'Pendiente';
			case 1: return 'Enviado';
			case 2: return 'Aceptado';
			case 3: return 'Rechazado';
			case 4: return 'Anulado';
			default: return 'Desconocido';
		}
	}

	function getEstadoClass(estado: number): string {
		switch (estado) {
			case 2: return 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400';
			case 3: return 'border-red-500/30 bg-red-500/10 text-red-400';
			case 4: return 'border-neutral-500/30 bg-neutral-500/10 text-neutral-400';
			default: return 'border-amber-500/30 bg-amber-500/10 text-amber-400';
		}
	}

	function formatFecha(f: string) {
		return f.split('T')[0];
	}

	function soles(val: number, moneda: string) {
		return `${moneda === 'USD' ? '$' : 'S/'} ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<Card class="border-brand-border bg-brand-bg-primary">
	<CardHeader class="pb-3">
		<CardTitle class="text-brand-text-primary text-sm font-semibold">Estado CPE SUNAT (Mes)</CardTitle>
	</CardHeader>
	<CardContent class="pb-4">
		<!-- Resumen en chips -->
		<div class="mb-3 grid grid-cols-4 gap-2">
			<div class="flex flex-col items-center rounded-lg border border-emerald-500/20 bg-emerald-500/10 p-2">
				<IconCircleCheck size={16} class="text-emerald-400 mb-1" />
				<span class="font-mono text-lg font-bold text-emerald-400">{resumen.aceptado}</span>
				<span class="text-[9px] text-emerald-400/70">Aceptados</span>
			</div>
			<div class="flex flex-col items-center rounded-lg border border-amber-500/20 bg-amber-500/10 p-2">
				<IconClock size={16} class="text-amber-400 mb-1" />
				<span class="font-mono text-lg font-bold text-amber-400">{resumen.pendiente}</span>
				<span class="text-[9px] text-amber-400/70">Pendientes</span>
			</div>
			<div class="flex flex-col items-center rounded-lg border border-red-500/20 bg-red-500/10 p-2">
				<IconShieldX size={16} class="text-red-400 mb-1" />
				<span class="font-mono text-lg font-bold text-red-400">{resumen.rechazado}</span>
				<span class="text-[9px] text-red-400/70">Rechazados</span>
			</div>
			<div class="flex flex-col items-center rounded-lg border border-brand-border bg-brand-bg-secondary p-2">
				<IconShieldCheck size={16} class="text-brand-text-secondary mb-1" />
				<span class="font-mono text-lg font-bold text-brand-text-secondary">{resumen.anulado}</span>
				<span class="text-[9px] text-brand-text-secondary/70">Anulados</span>
			</div>
		</div>

		<!-- Últimos comprobantes -->
		{#if data.length === 0}
			<div class="flex h-20 items-center justify-center">
				<p class="text-brand-text-secondary text-xs">Sin comprobantes en el período</p>
			</div>
		{:else}
			<div class="space-y-1.5 max-h-44 overflow-y-auto pr-1">
				{#each data as cpe (cpe.id)}
					<div
						class="flex items-center gap-2 rounded-md border border-brand-border bg-brand-bg-secondary px-2.5 py-1.5"
					>
						<div class="min-w-0 flex-1">
							<p class="text-brand-text-primary truncate text-xs font-medium">{cpe.numero_comprobante}</p>
							<p class="text-brand-text-secondary truncate text-[10px]">{cpe.cliente}</p>
						</div>
						<div class="shrink-0 text-right">
							<p class="font-mono text-[10px] font-semibold text-brand-text-primary">
								{soles(cpe.total, cpe.moneda)}
							</p>
						</div>
						<span class={`shrink-0 rounded-full border px-1.5 py-0.5 text-[9px] font-semibold ${getEstadoClass(cpe.estado_sunat)}`}>
							{getEstadoLabel(cpe.estado_sunat)}
						</span>
					</div>
				{/each}
			</div>
		{/if}
	</CardContent>
</Card>

