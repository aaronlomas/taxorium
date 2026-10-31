<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { salesStore } from '$lib/features/sales';
	import { icbperStore } from '$lib/features/settings';
	import { catalogoStore } from '$lib/features/catalogos';
	import VoucherModal from '$lib/components/ui/features/vouchers/components/VoucherModal.svelte';
	import SalesDetailsModal from './SalesDetailsModal.svelte';
	import {
		parseFecha,
		voucherConfigStore,
		type VoucherConfig
	} from '$lib/components/ui/features/vouchers/state/voucherContext';
	import { calculateSalesTaxes, type SalesTaxesSummary } from './salesTaxes';
	import { IconArrowUpRight } from '@tabler/icons-svelte';

	const medioDePagoContado = [
		{ value: '008', label: 'Efectivo' },
		{ value: '006', label: 'Trj. Visa (Crédito)' },
		{ value: '005', label: 'Trj. Visa (Débito)' },
		{ value: '003', label: 'Transferencia de Fondos (Yape/Plin)' }
	];

	const frecuenciaCuotasOptions = [
		{ value: 'diaria', label: 'Diaria' },
		{ value: 'semanal', label: 'Semanal' },
		{ value: 'quincenal', label: 'Quincenal' },
		{ value: 'mensual', label: 'Mensual' }
	];

	let medioSeleccionado = $state('008');
	let montoRecibido = $state('0');
	let numeroCuotas = $state<number | string>(1);
	let frecuenciaCuotas = $state<'diaria' | 'semanal' | 'quincenal' | 'mensual'>('mensual');
	let pagoInicialCredito = $state<number | string>('0');
	let isVoucherModalOpen = $state(false);
	let isDetailsModalOpen = $state(false);

	const esCredito = $derived($voucherConfigStore.tipoPago === 'Credito');

	onMount(() => {
		catalogoStore.load();
	});

	const opcionMedio = $derived(medioDePagoContado.find((m) => m.value === medioSeleccionado));
	const medioPagoLabel = $derived(opcionMedio?.label ?? medioSeleccionado);

	function addDays(date: Date, days: number): Date {
		const result = new Date(date);
		result.setDate(result.getDate() + days);
		return result;
	}

	function addMonths(date: Date, months: number): Date {
		const result = new Date(date);
		result.setMonth(result.getMonth() + months);
		return result;
	}

	function formatFechaDate(date: Date): string {
		const dd = String(date.getDate()).padStart(2, '0');
		const mm = String(date.getMonth() + 1).padStart(2, '0');
		const yyyy = date.getFullYear();
		return `${dd}/${mm}/${yyyy}`;
	}

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$'
	};

	const moneda = $derived($salesStore[0]?.moneda ?? 'PEN');
	const symbol = $derived(CURRENCY_SYMBOL[moneda] ?? 'S/.');

	// Cálculo unificado y dinámico de afectaciones según la tabla afectaciones_venta
	// IMPORTANTE: taxes debe declararse ANTES de voucherPayload para que el $derived.by
	// lo encuentre definido en su primera evaluación.
	const taxes = $derived<SalesTaxesSummary>(
		calculateSalesTaxes($salesStore, $catalogoStore.afectacionesVenta, $icbperStore)
	);

	const opGravadas = $derived(taxes.opGravadas);
	const igv = $derived(taxes.igv);
	const opExoneradas = $derived(taxes.opExoneradas);
	const opInafectas = $derived(taxes.opInafectas);
	const opGratuitas = $derived(taxes.opGratuitas);
	const opExportacion = $derived(taxes.opExportacion);
	const icbper = $derived(taxes.icbper);
	const vuelto = $derived(
		!esCredito && +montoRecibido > taxes.totalPagable
			? Math.round((+montoRecibido - taxes.totalPagable) * 100) / 100
			: 0
	);

	// Calcula el payload completo de forma pura (sin side-effects).
	// Al ser $derived, no escribe en ningún store: solo computa valores.
	const voucherPayload = $derived.by(() => {
		const cred = esCredito;
		const medio = medioSeleccionado;
		const label = medioPagoLabel;
		const recibido = montoRecibido;
		const nCuotas = Math.max(1, Math.floor(Number(numeroCuotas) || 1));
		const frec = frecuenciaCuotas;
		const pInicial = Math.max(0, Number(pagoInicialCredito) || 0);
		const total = Number(taxes.totalPagable) || 0;
		const fechaEmisionStr = untrack(() => $voucherConfigStore.fechaEmision);

		const updates: Partial<VoucherConfig> = {
			medioPago: medio,
			medioPagoLabel: label,
			montoRecibido: String(recibido),
			numeroCuotas: nCuotas,
			frecuenciaCuotas: frec,
			pagoInicialCredito: String(pInicial)
		};

		if (!cred) {
			updates.cuotasCredito = [];
			return updates;
		}

		const saldo = Math.max(total - pInicial, 0);
		if (saldo <= 0) {
			updates.cuotasCredito = [];
			return updates;
		}

		const fechaBase = parseFecha(fechaEmisionStr) ?? new Date();
		const montoCuota = Math.round((saldo / nCuotas) * 100) / 100;
		let restante = saldo;

		const cronograma: Array<{ numero: number; monto: number; fecha_vencimiento: string }> = [];
		for (let i = 1; i <= nCuotas; i++) {
			let fecha = new Date(fechaBase.getTime());
			if (frec === 'diaria') fecha = addDays(fecha, i);
			else if (frec === 'semanal') fecha = addDays(fecha, i * 7);
			else if (frec === 'quincenal') fecha = addDays(fecha, i * 15);
			else fecha = addMonths(fecha, i);

			let monto = montoCuota;
			if (i === nCuotas) {
				monto = Math.round(restante * 100) / 100;
			} else {
				restante = Math.round((restante - montoCuota) * 100) / 100;
			}

			cronograma.push({
				numero: i,
				monto,
				fecha_vencimiento: formatFechaDate(fecha)
			});
		}

		updates.cuotasCredito = cronograma;
		if (cronograma.length > 0) {
			updates.fechaVencimiento = cronograma[cronograma.length - 1].fecha_vencimiento;
		}

		return updates;
	});

	// Único efecto: escribe el payload en el store. Todo dentro de untrack
	// para que la escritura no retroalimente el ciclo reactivo.
	$effect(() => {
		const payload = voucherPayload;
		untrack(() => {
			voucherConfigStore.update((curr) => ({ ...curr, ...payload }));
		});
	});
</script>

<div
	class="relative grid h-full grid-cols-[420px_1fr] rounded-md bg-brand-bg-primary p-2"
>
	<!-- Controles -->

	<div class="grid grid-cols-3 grid-rows-2 items-end gap-2">
		<Select
			id="medioDePago"
			label="Medio de Pago"
			options={medioDePagoContado}
			bind:value={medioSeleccionado}
		/>
		{#if esCredito}
			<NumberInput label="N° de Cuotas" bind:value={numeroCuotas} min={1} />
			<Select
				id="frecuenciaCuotas"
				label="Frecuencia"
				options={frecuenciaCuotasOptions}
				bind:value={frecuenciaCuotas}
			/>
			<NumberInput label="Pago Inicial" bind:value={pagoInicialCredito} />
			<Button onclick={() => (isVoucherModalOpen = true)}>Generar Venta</Button>
		{:else}
			<NumberInput label="Monto Recibido" bind:value={montoRecibido} />
			<Button onclick={() => (isVoucherModalOpen = true)}>Generar Venta</Button>
		{/if}

	</div>

	<!-- Cálculos Dinámicos -->
	<div class="flex justify-end text-sm text-brand-text-secondary">
		<table class="mr-6">
			<tbody>
				<!-- OP. GRAVADAS E IGV -->
				{#if opGravadas > 0 || igv > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.GRAVADAS:</td>
						<td class="pr-2 text-right">{symbol} {opGravadas.toFixed(2)}</td>
					</tr>
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">IGV (18%):</td>
						<td class="pr-2 text-right">{symbol} {igv.toFixed(2)}</td>
					</tr>
				{/if}

				<!-- OP. EXONERADAS -->
				{#if opExoneradas > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.EXONERADAS:</td>
						<td class="pr-2 text-right">{symbol} {opExoneradas.toFixed(2)}</td>
					</tr>
				{/if}

				<!-- OP. INAFECTAS (Dinámico según afectaciones_venta) -->
				{#if opInafectas > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.INAFECTAS:</td>
						<td class="pr-2 text-right">{symbol} {opInafectas.toFixed(2)}</td>
					</tr>
				{/if}

				<!-- OP. GRATUITAS (Transferencias gratuitas / retiros) -->
				{#if opGratuitas > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.GRATUITAS (REF):</td>
						<td class="pr-2 text-right">{symbol} {opGratuitas.toFixed(2)}</td>
					</tr>
				{/if}

				<!-- OP. EXPORTACIÓN -->
				{#if opExportacion > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.EXPORTACIÓN:</td>
						<td class="pr-2 text-right">{symbol} {opExportacion.toFixed(2)}</td>
					</tr>
				{/if}

				<!-- I.C.B.P.E.R -->
				{#if icbper > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">I.C.B.P.E.R:</td>
						<td class="pr-2 text-right">{symbol} {icbper.toFixed(2)}</td>
					</tr>
				{/if}

				<!-- TOTALES -->
				<tr class="border-b border-brand-border">
					<th class="px-2 text-right">TOTAL A PAGAR:</th>
					<td class="pr-2 text-right">{symbol} {taxes.totalPagable.toFixed(2)}</td>
				</tr>
				<tr class="border-b border-brand-border">
					<th class="px-2 text-right">TOTAL PAGADO:</th>
					<td class="pr-2 text-right"
						>{symbol}
						{montoRecibido && +montoRecibido > 0 ? (+montoRecibido).toFixed(2) : '0.00'}</td
					>
				</tr>
				<tr class="border-b border-brand-border">
					<th class="px-2 text-right">VUELTO:</th>
					<td class="pr-2 text-right">{symbol} {vuelto.toFixed(2)}</td>
				</tr>
			</tbody>
		</table>
	</div>

	<!-- Botón para ver desglose detallado de afectaciones e impuestos -->
	<button
		type="button"
		class="absolute top-0 right-0 flex cursor-pointer items-center justify-center rounded text-brand-text-secondary hover:text-brand-text-primary"
		onclick={() => (isDetailsModalOpen = true)}
	>
		<IconArrowUpRight size={18} />
	</button>
</div>

<VoucherModal bind:isOpen={isVoucherModalOpen} onClose={() => (isVoucherModalOpen = false)} />

<SalesDetailsModal
	bind:isOpen={isDetailsModalOpen}
	onClose={() => (isDetailsModalOpen = false)}
	{montoRecibido}
	{medioPagoLabel}
/>
