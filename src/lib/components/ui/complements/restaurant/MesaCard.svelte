<script lang="ts">
	import type { Mesa, MesaEstado } from '$lib/features/complements/restaurant/types';
	import { Badge } from '$lib/components/shadcn/badge';

	interface Props {
		mesa: Mesa;
		selected?: boolean;
		onclick?: () => void;
	}

	let { mesa, selected = false, onclick }: Props = $props();

	const estadoConfig: Record<
		MesaEstado,
		{ label: string; badgeVariant: 'default' | 'secondary' | 'destructive' | 'outline'; borderClass: string; bgClass: string; textClass: string }
	> = {
		libre: {
			label: 'Libre',
			badgeVariant: 'outline',
			borderClass: 'border-emerald-500/40 hover:border-emerald-400',
			bgClass: 'bg-emerald-950/20 hover:bg-emerald-900/30',
			textClass: 'text-emerald-400'
		},
		ocupada: {
			label: 'Ocupada',
			badgeVariant: 'default',
			borderClass: 'border-sky-500/50 hover:border-sky-400',
			bgClass: 'bg-sky-950/30 hover:bg-sky-900/40',
			textClass: 'text-sky-300'
		},
		cuenta_solicitada: {
			label: 'Por Cobrar',
			badgeVariant: 'default',
			borderClass: 'border-amber-500/60 hover:border-amber-400 animate-pulse',
			bgClass: 'bg-amber-950/30 hover:bg-amber-900/40',
			textClass: 'text-amber-300'
		},
		reservada: {
			label: 'Reservada',
			badgeVariant: 'secondary',
			borderClass: 'border-purple-500/40 hover:border-purple-400',
			bgClass: 'bg-purple-950/20 hover:bg-purple-900/30',
			textClass: 'text-purple-300'
		},
		sucia: {
			label: 'Sucia / Limpieza',
			badgeVariant: 'destructive',
			borderClass: 'border-rose-500/40 hover:border-rose-400',
			bgClass: 'bg-rose-950/20 hover:bg-rose-900/30',
			textClass: 'text-rose-400'
		}
	};

	let cfg = $derived(estadoConfig[mesa.estado] ?? estadoConfig.libre);
</script>

<button
	type="button"
	class={[
		'group relative flex flex-col justify-between rounded-lg border p-4 text-left transition-all duration-150 cursor-pointer select-none',
		cfg.borderClass,
		cfg.bgClass,
		selected ? 'ring-2 ring-sky-400 shadow-lg shadow-sky-500/10 -translate-y-0.5' : 'hover:-translate-y-0.5 shadow-sm'
	]}
	{onclick}
>
	<!-- Encabezado de la mesa -->
	<div class="flex items-start justify-between gap-2">
		<div>
			<span class="text-xs font-semibold tracking-wider uppercase text-slate-400">Mesa</span>
			<h3 class="text-2xl font-bold text-white tracking-tight">{mesa.numero}</h3>
		</div>
		<Badge variant={cfg.badgeVariant} class="text-[10px] px-2 py-0.5 uppercase tracking-wide">
			{cfg.label}
		</Badge>
	</div>

	<!-- Info adicional inferior -->
	<div class="mt-4 flex items-center justify-between border-t border-white/5 pt-2 text-xs text-slate-400">
		<span class="flex items-center gap-1.5">
			<svg class="size-3.5 opacity-70" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
				<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
				<circle cx="9" cy="7" r="4" />
				<path d="M22 21v-2a4 4 0 0 0-3-3.87" />
				<path d="M16 3.13a4 4 0 0 1 0 7.75" />
			</svg>
			{mesa.capacidad} personas
		</span>

		<span class={['font-medium', cfg.textClass]}>
			{cfg.label}
		</span>
	</div>
</button>

