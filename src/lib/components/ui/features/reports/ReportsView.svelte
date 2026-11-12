<script lang="ts">
	import { onMount } from 'svelte';
	import {
		IconChartBar,
		IconTrophy,
		IconCash,
		IconArrowsExchange,
		IconShieldCheck,
		IconFileX,
		IconShieldExclamation,
		IconFileSpreadsheet
	} from '@tabler/icons-svelte';
	import SalesPeriodTab from './operation/SalesPeriodTab.svelte';
	import TopProductsTab from './operation/TopProductsTab.svelte';
	import PaymentMethodsTab from './operation/PaymentMethodsTab.svelte';
	import KardexRotationTab from './operation/KardexRotationTab.svelte';
	import CpeStatusTab from './sunat-audit/CpeStatusTab.svelte';
	import CancellationsTab from './sunat-audit/CancellationsTab.svelte';
	import StockAuditTab from './sunat-audit/StockAuditTab.svelte';
	import SireRegisterTab from './sire-reports/SireRegisterTab.svelte';
	import {
		ventasPeriodoStore,
		topProductosStore,
		ventasMetodoPagoStore,
		rotacionKardexStore,
		estadoCpeStore,
		anulacionesCpeStore,
		auditoriaStockStore,
		sireStore
	} from '$lib/features/reports';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';

	import { InputDate } from '$lib/components/core/primitives';

	type CategoriaId = 'operativos' | 'auditoria_sunat' | 'contables';

	// La categoría la fija el subitem del sidebar que abre este módulo.
	let { categoria = 'operativos' }: { categoria?: CategoriaId } = $props();

	// Identificadores de pestañas alineados con las tres secciones de tasks.md
	type TabId =
		| 'ventas_periodo'
		| 'top_productos'
		| 'metodos_pago'
		| 'rotacion_kardex'
		| 'estado_cpe'
		| 'anulaciones_cpe'
		| 'auditoria_stock'
		| 'registro_sire';

	interface TabDef {
		id: TabId;
		categoria: CategoriaId;
		label: string;
		icono: typeof IconChartBar;
	}

	const TABS: TabDef[] = [
		// 1. Reportes Operativos e Internos
		{
			id: 'ventas_periodo',
			categoria: 'operativos',
			label: 'Ventas por Período',
			icono: IconChartBar
		},
		{ id: 'top_productos', categoria: 'operativos', label: 'Top Productos', icono: IconTrophy },
		{ id: 'metodos_pago', categoria: 'operativos', label: 'Métodos de Pago', icono: IconCash },
		{
			id: 'rotacion_kardex',
			categoria: 'operativos',
			label: 'Rotación Kardex',
			icono: IconArrowsExchange
		},

		// 2. Reportes de Control y Auditoría SUNAT
		{
			id: 'estado_cpe',
			categoria: 'auditoria_sunat',
			label: 'Estado CPE SUNAT',
			icono: IconShieldCheck
		},
		{
			id: 'anulaciones_cpe',
			categoria: 'auditoria_sunat',
			label: 'Anulaciones y NC',
			icono: IconFileX
		},
		{
			id: 'auditoria_stock',
			categoria: 'auditoria_sunat',
			label: 'Consistencia Stock vs Ventas',
			icono: IconShieldExclamation
		},

		// 3. Reportes Contables
		{
			id: 'registro_sire',
			categoria: 'contables',
			label: 'Registro de Ventas (SIRE)',
			icono: IconFileSpreadsheet
		}
	];

	const REPORT_LOADERS: Record<TabId, (inicio: string, fin: string) => void> = {
		ventas_periodo: (inicio, fin) => ventasPeriodoStore.load(inicio, fin),
		top_productos: (inicio, fin) => topProductosStore.load(inicio, fin),
		metodos_pago: (inicio, fin) => ventasMetodoPagoStore.load(inicio, fin),
		rotacion_kardex: (inicio, fin) => rotacionKardexStore.load(inicio, fin),
		estado_cpe: (inicio, fin) => estadoCpeStore.load(inicio, fin),
		anulaciones_cpe: (inicio, fin) => anulacionesCpeStore.load(inicio, fin),
		auditoria_stock: (inicio, fin) => auditoriaStockStore.load(inicio, fin),
		registro_sire: (inicio, fin) => sireStore.load(inicio, fin)
	};

	const REPORT_COMPONENTS: Record<TabId, any> = {
		ventas_periodo: SalesPeriodTab,
		top_productos: TopProductsTab,
		metodos_pago: PaymentMethodsTab,
		rotacion_kardex: KardexRotationTab,
		estado_cpe: CpeStatusTab,
		anulaciones_cpe: CancellationsTab,
		auditoria_stock: StockAuditTab,
		registro_sire: SireRegisterTab
	};

	// Pestañas del módulo que pertenecen a la categoría abierta desde el sidebar.
	const tabsDeCategoria = $derived(TABS.filter((t) => t.categoria === categoria));
	const shouldShowTabs = $derived(tabsDeCategoria.length > 1);

	let tabActiva = $state<TabId>(
		TABS.find((t) => t.categoria === categoria)?.id ?? 'ventas_periodo'
	);

	function toIsoDate(d: Date): string {
		const day = String(d.getDate()).padStart(2, '0');
		const month = String(d.getMonth() + 1).padStart(2, '0');
		const year = d.getFullYear();
		return `${year}-${month}-${day}`;
	}

	// Fechas globales por defecto en formato ISO 8601 (YYYY-MM-DD)
	const hoy = new Date();
	const primerDiaMes = new Date(hoy.getFullYear(), hoy.getMonth(), 1);
	let fechaInicio = $state(toIsoDate(primerDiaMes));
	let fechaFin = $state(toIsoDate(hoy));

	function cargarTab(tab: TabId) {
		const carga = REPORT_LOADERS[tab];
		if (!carga) return;
		carga(fechaInicio, fechaFin);
	}

	onMount(() => {
		cargarTab(tabActiva);
	});

	function cambiarTab(tab: TabId) {
		tabActiva = tab;
		cargarTab(tab);
	}

	function aplicarFiltroFecha() {
		cargarTab(tabActiva);
	}
  

	// Atajos rápidos de fechas
	function setPreset(tipo: 'mes_actual' | 'mes_anterior' | 'anio_actual') {
presetActivo = tipo;

    const ahora = new Date();
    if (tipo === 'mes_actual') {
      fechaInicio = toIsoDate(new Date(ahora.getFullYear(), ahora.getMonth(), 1));
      fechaFin = toIsoDate(ahora);
    } else if (tipo === 'mes_anterior') {
      fechaInicio = toIsoDate(new Date(ahora.getFullYear(), ahora.getMonth() - 1, 1));
      fechaFin = toIsoDate(new Date(ahora.getFullYear(), ahora.getMonth(), 0));
    } else if (tipo === 'anio_actual') {
      fechaInicio = toIsoDate(new Date(ahora.getFullYear(), 0, 1));
      fechaFin = toIsoDate(ahora);
    }
    aplicarFiltroFecha();
	}

  let presetActivo = $state<'mes_actual' | 'mes_anterior' | 'anio_actual' | null>('mes_actual');
</script>

<div class="flex h-full flex-col bg-brand-bg-secondary text-brand-text-primary">
	<!-- Encabezado con sub-pestañas de la categoría y filtros -->
	<header class="flex flex-col gap-1 bg-brand-bg-secondary">
		<!-- Fila 1: Sub-pestañas de la categoría activa y rango de fechas -->
		{#if shouldShowTabs}
			<div class="flex flex-wrap justify-center items-center gap-2 bg-brand-bg-primary p-2">
				<div
					class="flex flex-wrap gap-1 rounded-lg border border-brand-border/60 bg-brand-bg-primary/60 p-1 text-xs"
				>
					{#each tabsDeCategoria as tab (tab.id)}
						<button
							type="button"
							onclick={() => cambiarTab(tab.id)}
							class="flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-1.5 font-medium {tabActiva ===
							tab.id
								? 'bg-brand-bg-secondary font-semibold text-brand-text-primary'
								: 'text-brand-text-secondary hover:text-brand-text-primary'}"
						>
							<tab.icono size={14} class={tabActiva === tab.id ? 'text-sky-400' : ''} />
							<span>{tab.label}</span>
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<!-- FILTROS -->

		<div class="flex w-full items-center justify-between gap-2 text-xs bg-brand-bg-primary p-2">
			<div
				class="hidden items-center gap-1 rounded-lg border border-brand-border p-1 sm:flex"
			>
				<button
          type="button"
          onclick={() => setPreset('mes_actual')}
          class="cursor-pointer rounded px-2 py-1 transition-colors {presetActivo === 'mes_actual'
            ? 'bg-brand-bg-secondary font-semibold text-brand-text-primary'
            : 'text-brand-text-secondary hover:bg-brand-bg-secondary hover:text-brand-text-primary'}"
        >
          Mes actual
        </button>
        <button
          type="button"
          onclick={() => setPreset('mes_anterior')}
          class="cursor-pointer rounded px-2 py-1 transition-colors {presetActivo === 'mes_anterior'
            ? 'bg-brand-bg-secondary font-semibold text-brand-text-primary'
            : 'text-brand-text-secondary hover:bg-brand-bg-secondary hover:text-brand-text-primary'}"
        >
          Mes anterior
        </button>
        <button
          type="button"
          onclick={() => setPreset('anio_actual')}
          class="cursor-pointer rounded px-2 py-1 transition-colors {presetActivo === 'anio_actual'
            ? 'bg-brand-bg-secondary font-semibold text-brand-text-primary'
            : 'text-brand-text-secondary hover:bg-brand-bg-secondary hover:text-brand-text-primary'}"
        >
          Año actual
        </button>
			</div>

			<div class="flex items-center gap-1.5">
				<div class="w-32">
					<InputDate bind:value={fechaInicio} />
				</div>
				<span class="text-brand-text-secondary">—</span>
				<div class="w-32">
					<InputDate bind:value={fechaFin} />
				</div>
				<Button onclick={aplicarFiltroFecha} variant="outline">Filtrar</Button>
			</div>
		</div>
	</header>

	<!-- Vista del reporte activo -->
	<main class="flex min-h-0 flex-1 flex-col overflow-hidden">
		{#if tabActiva}
			{@const TabComponent = REPORT_COMPONENTS[tabActiva]}
			<TabComponent {fechaInicio} {fechaFin} />
		{/if}
	</main>
</div>
