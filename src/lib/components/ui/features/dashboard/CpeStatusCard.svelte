<script lang="ts">
	import type { EstadoCpe } from '$lib/features/reports/types';
	import { Scroll } from '$lib/components/core/primitives';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/shadcn/card';
	import { IconShieldCheck, IconShieldX, IconClock, IconCircleCheck } from '@tabler/icons-svelte';

	interface Props {
		data: EstadoCpe[];
	}

	let { data }: Props = $props();

	/**
	 * Un comprobante está anulado si su validez lo dice o si SUNAT lo marca con
	 * 4. La validez manda: las anulaciones antiguas por Nota de Crédito podían
	 * quedar con `estado_sunat = 2` y no deben contarse como aceptadas.
	 */
	function esAnulado(cpe: EstadoCpe): boolean {
		return cpe.estado_validez === 'anulado' || cpe.estado_sunat === 4;
	}

	/** Estado efectivo para pintar la etiqueta de un comprobante. */
	function estadoVisual(cpe: EstadoCpe): number {
		return esAnulado(cpe) ? 4 : cpe.estado_sunat;
	}

	const resumen = $derived({
		aceptado: data.filter((c) => !esAnulado(c) && c.estado_sunat === 2).length,
		pendiente: data.filter((c) => !esAnulado(c) && (c.estado_sunat === 0 || c.estado_sunat === 1))
			.length,
		rechazado: data.filter((c) => !esAnulado(c) && c.estado_sunat === 3).length,
		anulado: data.filter((c) => esAnulado(c)).length
	});

	function getEstadoLabel(estado: number): string {
		switch (estado) {
			case 0:
				return 'Pendiente';
			case 1:
				return 'Enviado';
			case 2:
				return 'Aceptado';
			case 3:
				return 'Rechazado';
			case 4:
				return 'Anulado';
			default:
				return 'Desconocido';
		}
	}

	function getEstadoClass(estado: number): string {
		switch (estado) {
			case 2:
				return 'border-0 bg-emerald-500/10 text-emerald-400';
			case 3:
				return 'border-0 bg-red-500/10 text-red-400';
			case 4:
				return 'border-0 bg-neutral-500/10 text-neutral-400';
			default:
				return 'border-0 bg-amber-500/10 text-amber-400';
		}
	}

	function soles(val: number, moneda: string) {
		return `${moneda === 'USD' ? '$' : 'S/'} ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}
</script>

<Card class="border-brand-border bg-brand-bg-primary">
	<CardHeader class="pb-3">
		<CardTitle class="text-sm font-semibold text-brand-text-primary"
			>Estado CPE SUNAT (Mes)</CardTitle
		>
	</CardHeader>
	<CardContent class="pb-4">
		<!-- Resumen en chips -->
		<div class="mb-3 grid grid-cols-4 gap-2">
			<div
				class="flex flex-col items-center rounded-lg border border-emerald-500/20 bg-emerald-500/10 p-2"
			>
				<IconCircleCheck size={16} class="mb-1 text-emerald-400" />
				<span class="font-mono text-lg font-bold text-emerald-400">{resumen.aceptado}</span>
				<span class="text-[9px] text-emerald-400/70">Aceptados</span>
			</div>
			<div
				class="flex flex-col items-center rounded-lg border border-amber-500/20 bg-amber-500/10 p-2"
			>
				<IconClock size={16} class="mb-1 text-amber-400" />
				<span class="font-mono text-lg font-bold text-amber-400">{resumen.pendiente}</span>
				<span class="text-[9px] text-amber-400/70">Pendientes</span>
			</div>
			<div class="flex flex-col items-center rounded-lg border border-red-500/20 bg-red-500/10 p-2">
				<IconShieldX size={16} class="mb-1 text-red-400" />
				<span class="font-mono text-lg font-bold text-red-400">{resumen.rechazado}</span>
				<span class="text-[9px] text-red-400/70">Rechazados</span>
			</div>
			<div
				class="flex flex-col items-center rounded-lg border border-brand-border bg-brand-bg-secondary p-2"
			>
				<IconShieldCheck size={16} class="mb-1 text-brand-text-secondary" />
				<span class="font-mono text-lg font-bold text-brand-text-secondary">{resumen.anulado}</span>
				<span class="text-[9px] text-brand-text-secondary/70">Anulados</span>
			</div>
		</div>

		<!-- Últimos comprobantes -->
		{#if data.length === 0}
			<div class="flex h-20 items-center justify-center">
				<p class="text-xs text-brand-text-secondary">Sin comprobantes en el período</p>
			</div>
		{:else}
			<Scroll
				orientation="vertical"
				class="max-h-44 min-h-0"
				contentClass="space-y-1.5 pr-1"
				ariaLabel="Últimos comprobantes"
			>
				{#each data.slice(0, 8) as cpe (cpe.id)}
					<div
						class="flex items-center gap-2 rounded-md border border-brand-border bg-brand-bg-secondary px-2.5 py-1.5"
					>
						<div class="min-w-0 flex-1">
							<p class="truncate text-xs font-medium text-brand-text-primary">
								{cpe.numero_comprobante}
							</p>
							<p class="truncate text-[10px] text-brand-text-secondary">{cpe.cliente}</p>
						</div>
						<div class="shrink-0 text-right">
							<p class="font-mono text-[10px] font-semibold text-brand-text-primary">
								{soles(cpe.total, cpe.moneda)}
							</p>
						</div>
						<span
							class={`shrink-0 rounded-full border px-1.5 py-0.5 text-[9px] font-semibold ${getEstadoClass(estadoVisual(cpe))}`}
						>
							{getEstadoLabel(estadoVisual(cpe))}
						</span>
					</div>
				{/each}
			</Scroll>
		{/if}
	</CardContent>
</Card>
