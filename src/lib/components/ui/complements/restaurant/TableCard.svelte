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
		{
			label: string;
			badgeVariant: 'default' | 'secondary' | 'destructive' | 'outline';
			borderClass: string;
			bgClass: string;
			textClass: string;
		}
	> = {
		libre: {
			label: 'Libre',
			badgeVariant: 'outline',
			borderClass: 'border-emerald-500/40 hover:border-emerald-400',
			bgClass: 'bg-emerald-950 hover:bg-emerald-900',
			textClass: 'text-emerald-400'
		},
		ocupada: {
			label: 'Ocupada',
			badgeVariant: 'default',
			borderClass: 'border-sky-500/50 hover:border-sky-400',
			bgClass: 'bg-sky-950 hover:bg-sky-900',
			textClass: 'text-sky-300'
		},
		cuenta_solicitada: {
			label: 'Por Cobrar',
			badgeVariant: 'default',
			borderClass: 'border-amber-500/60 hover:border-amber-400 animate-pulse',
			bgClass: 'bg-amber-950 hover:bg-amber-900',
			textClass: 'text-amber-300'
		},
		reservada: {
			label: 'Reservada',
			badgeVariant: 'secondary',
			borderClass: 'border-purple-500/40 hover:border-purple-400',
			bgClass: 'bg-purple-950 hover:bg-purple-900',
			textClass: 'text-purple-300'
		},
		sucia: {
			label: 'Sucia / Limpieza',
			badgeVariant: 'destructive',
			borderClass: 'border-rose-500/40 hover:border-rose-400',
			bgClass: 'bg-rose-950 hover:bg-rose-900',
			textClass: 'text-rose-400'
		}
	};

	let cfg = $derived(estadoConfig[mesa.estado] ?? estadoConfig.libre);
</script>

<button
	type="button"
	class={[
		'group relative flex min-h-27.5 cursor-pointer flex-col justify-between rounded-lg border p-2.5 text-left transition-all duration-150 select-none',
		cfg.borderClass,
		cfg.bgClass,
		selected
			? '-translate-y-0.5 shadow-lg ring-2 shadow-sky-500/10 ring-sky-400'
			: 'shadow-sm hover:-translate-y-0.5'
	]}
	{onclick}
>
	<!-- Encabezado de la mesa -->
	<div class="flex flex-col items-center justify-center pt-1">
		<span class="text-[11px] font-semibold tracking-wider uppercase opacity-75">Mesa</span>
		<h3 class="text-2xl font-bold tracking-tight text-white">{mesa.numero}</h3>
	</div>

	<!-- Info adicional inferior -->
	<div
		class="mt-3 flex items-center justify-between border-t border-white/10 pt-2 text-xs"
	>
		<span class="flex items-center gap-1.5 opacity-80">
			<svg
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				class="size-3.5"
				viewBox="0 0 24 24"
				><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" /><circle cx="9" cy="7" r="4" /><path
					d="M22 21v-2a4 4 0 0 0-3-3.87m-3-12a4 4 0 0 1 0 7.75"
				/></svg
			>
			<span>{mesa.capacidad}</span>
		</span>

		<span class={['font-semibold', cfg.textClass]}>
			{cfg.label}
		</span>
	</div>
</button>
