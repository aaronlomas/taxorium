<script lang="ts">
	import { onMount } from 'svelte';
	import {
		IconLayoutDashboard,
		IconCurrencyDollar,
		IconTrendingUp,
		IconFileInvoice,
		IconRefresh,
		IconAlertTriangle
	} from '@tabler/icons-svelte';

	import { Scroll } from '$lib/components/core/primitives';
	import { dashboardStore } from '$lib/features/dashboard';

	import KpiCard from './KpiCard.svelte';
	import SalesChart from './SalesChart.svelte';
	import TopProductsCard from './TopProductsCard.svelte';
	import PaymentMethodsCard from './PaymentMethodsCard.svelte';
	import CpeStatusCard from './CpeStatusCard.svelte';

	function soles(val: number) {
		return `S/ ${val.toLocaleString('es-PE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
	}

	function formatHora(d: Date | null): string {
		if (!d) return '';
		return d.toLocaleTimeString('es-PE', { hour: '2-digit', minute: '2-digit' });
	}

	onMount(() => {
		dashboardStore.load();
	});

	const state = $derived($dashboardStore);
	const kpis = $derived(state.data?.kpis);
	const ventasSemana = $derived(state.data?.ventas_semana ?? []);
	const topProductos = $derived(state.data?.top_productos ?? []);
	const metodosPago = $derived(state.data?.metodos_pago ?? []);
	const estadoCpe = $derived(state.data?.estado_cpe_resumen ?? []);

	const fechaHoy = $derived(
		new Date().toLocaleDateString('es-PE', {
			weekday: 'long',
			year: 'numeric',
			month: 'long',
			day: 'numeric'
		})
	);
</script>

<div class="flex h-full flex-col gap-y-1 overflow-hidden bg-brand-bg-secondary">
	<!-- Header -->
	<header
		class="flex items-center justify-between border-b border-brand-border bg-brand-bg-primary p-2"
	>
		<div class="flex items-center gap-2">
			<p class="text-[11px] text-brand-text-secondary capitalize">{fechaHoy}</p>
		</div>

		<div class="flex items-center gap-2">
			{#if state.lastLoaded}
				<span class="text-[11px] text-brand-text-secondary">
					Actualizado {formatHora(state.lastLoaded)}
				</span>
			{/if}
			<button
				type="button"
				onclick={() => dashboardStore.load()}
				disabled={state.loading}
				class="flex h-8 cursor-pointer items-center gap-1.5 rounded-md border border-brand-border bg-brand-bg-secondary px-3 text-xs text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary disabled:opacity-50"
			>
				<IconRefresh size={13} class={state.loading ? 'animate-spin' : ''} />
				<span>Actualizar</span>
			</button>
		</div>
	</header>

	<!-- Main content -->
	<Scroll orientation="vertical" class="min-h-0 flex-1" ariaLabel="Contenido del dashboard">
		{#if state.error}
			<div
				class="m-4 flex items-center gap-3 rounded-lg border border-red-500/30 bg-red-500/10 p-4"
			>
				<IconAlertTriangle size={18} class="shrink-0 text-red-400" />
				<div>
					<p class="text-sm font-semibold text-red-400">Error al cargar el dashboard</p>
					<p class="text-xs text-red-400/70">{state.error}</p>
				</div>
				<button
					type="button"
					onclick={() => dashboardStore.load()}
					class="ml-auto cursor-pointer rounded border border-red-500/30 px-3 py-1 text-xs text-red-400 hover:bg-red-500/20"
				>
					Reintentar
				</button>
			</div>
		{/if}

		<div class="space-y-1">
			<!-- Alerta CPE si hay rechazados o pendientes -->

			<!-- KPIs row -->
			<div class="grid grid-cols-2 gap-1 lg:grid-cols-4">
				<KpiCard
					title="Ventas Hoy"
					value={state.loading ? '...' : soles(kpis?.ventas_hoy ?? 0)}
					description="Comprobantes del día"
					icon={IconCurrencyDollar}
					iconClass="text-emerald-400"
				/>
				<KpiCard
					title="Ventas del Mes"
					value={state.loading ? '...' : soles(kpis?.ventas_mes ?? 0)}
					description="Período mensual actual"
					icon={IconTrendingUp}
					iconClass="text-sky-400"
				/>
				<KpiCard
					title="Documentos"
					value={state.loading ? '...' : (kpis?.documentos_mes ?? 0).toLocaleString('es-PE')}
					description="Comprobantes mes actual"
					icon={IconFileInvoice}
					iconClass="text-blue-400"
				/>
				<KpiCard
					title="IGV del Mes"
					value={state.loading ? '...' : soles(kpis?.igv_mes ?? 0)}
					description="Impuesto al valor agregado"
					icon={IconCurrencyDollar}
					iconClass="text-purple-400"
				/>
			</div>

			<!-- Gráficos fila 1 -->
			<div class="grid grid-cols-1 gap-1 lg:grid-cols-3">
				<div class="lg:col-span-2">
					<SalesChart data={ventasSemana} />
				</div>
				<TopProductsCard data={topProductos} />
			</div>

			<!-- Gráficos fila 2 -->
			<div class="grid grid-cols-1 gap-1 lg:grid-cols-2">
				<PaymentMethodsCard data={metodosPago} />
				<CpeStatusCard data={estadoCpe} />
			</div>
		</div>
	</Scroll>
</div>
