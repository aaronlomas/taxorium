<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { salesStore } from '$lib/features/sales';
	import { customersStore } from '$lib/features/customers';
	import { icbperStore } from '$lib/features/settings';
	import { catalogoStore } from '$lib/features/catalogos';
	import { validateField, type ValidationName } from '$lib/components/core/validation';
	import VoucherModal from '$lib/components/ui/features/vouchers/components/VoucherModal.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import SalesDetailsModal from './SalesDetailsModal.svelte';
	import {
		parseFecha,
		voucherConfigStore,
		vencimientoCreditoConfirmado,
		type VoucherConfig
	} from '$lib/components/ui/features/vouchers/state/voucherContext';
	import { calculateSalesTaxes, type SalesTaxesSummary } from './salesTaxes';
	import { IconArrowUpRight, IconAlertTriangle } from '@tabler/icons-svelte';
	import { cashStore } from '$lib/features/cash';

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
	let showErrorNotifier = $state(false);

	const esCredito = $derived($voucherConfigStore.tipoPago === 'Credito');

	let error = $state('');

	const DOCUMENT_VALIDATION: Record<string, ValidationName> = {
		RUC: 'ruc',
		DNI: 'dni'
	};

	const clienteSeleccionado = $derived(
		$customersStore.find((c) => String(c.id) === String($voucherConfigStore.clienteId))
	);

	onMount(() => {
		catalogoStore.load();
		cashStore.load();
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
		return `${yyyy}-${mm}-${dd}`;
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

	// Ley N.° 28194: Medios de pago bancarizados obligatorios para operaciones >= S/ 2,000 o US$ 500
	const limiteBancarizacion = $derived(moneda === 'PEN' ? 2000 : 500);
	const requiereBancarizacion = $derived(
		taxes.totalPagable >= limiteBancarizacion && medioSeleccionado === '008'
	);

	let prevTotalForMonto = $state<number | null>(null);
	let prevEsCreditoForMonto = $state(false);
	$effect(() => {
		const total = taxes.totalPagable;
		const credito = esCredito;
		if (credito) {
			prevTotalForMonto = total;
			prevEsCreditoForMonto = true;
			return;
		}
		if (prevTotalForMonto === null || total !== prevTotalForMonto || prevEsCreditoForMonto) {
			montoRecibido = total > 0 ? total.toFixed(2) : '0';
			prevTotalForMonto = total;
			prevEsCreditoForMonto = false;
		}
	});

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

	/** Devuelve el primer error que impide generar la venta, o cadena vacía. */
	function validarVenta(): string {
		if ($salesStore.length === 0) {
			return 'No hay productos agregados.';
		}

		if ($voucherConfigStore.tipoComprobante === '01') {
			if (!$voucherConfigStore.clienteId || !clienteSeleccionado) {
				return 'Seleccione un cliente con RUC para emitir una factura.';
			}
			if (clienteSeleccionado.tipo_documento !== 'RUC') {
				return 'Para emitir una factura, seleccione un cliente con RUC.';
			}
		}

		if (clienteSeleccionado) {
			const rule = DOCUMENT_VALIDATION[clienteSeleccionado.tipo_documento];
			const numero = clienteSeleccionado.numero_documento ?? '';
			if (rule) {
				if (!numero.trim()) {
					return 'El cliente seleccionado no tiene un documento válido.';
				}

				const result = validateField(rule, numero);
				if (!result.valid) return result.message;
			}
		}

		const fechaEmisionVenta = parseFecha($voucherConfigStore.fechaEmision);
		const fechaVencimientoVenta = parseFecha($voucherConfigStore.fechaVencimiento);
		if (
			fechaEmisionVenta &&
			fechaVencimientoVenta &&
			fechaVencimientoVenta.getTime() < fechaEmisionVenta.getTime()
		) {
			return 'La fecha de vencimiento no puede ser anterior a la fecha de emisión.';
		}

		if (esCredito) {
			const cuotas = Math.floor(Number(numeroCuotas) || 0);
			if (cuotas < 1) {
				return 'El número de cuotas debe ser al menos 1.';
			}

			const inicial = Number(pagoInicialCredito) || 0;
			if (inicial > taxes.totalPagable) {
				return 'El pago inicial no puede superar el total de la venta.';
			}

			if (!parseFecha($voucherConfigStore.fechaVencimiento)) {
				return 'Indique la fecha de vencimiento del crédito.';
			}

			if (!$vencimientoCreditoConfirmado) {
				return 'Revise y confirme la fecha de vencimiento del crédito antes de generar la venta.';
			}
		} else {
			const recibido = Number(montoRecibido) || 0;
			if (taxes.totalPagable > 0 && recibido < taxes.totalPagable) {
				return `El monto recibido (${symbol} ${recibido.toFixed(2)}) no cubre el total (${symbol} ${taxes.totalPagable.toFixed(2)}).`;
			}
		}

		if ($cashStore.moduloActivo && !$cashStore.sesionActiva) {
			return 'Debe abrir un turno de caja antes de realizar ventas (o desactive el control de caja en Configuración).';
		}

		if (requiereBancarizacion) {
			return `Ley N.° 28194 (Bancarización): Operaciones a partir de ${symbol} ${limiteBancarizacion.toLocaleString()} no pueden pagarse en efectivo. Seleccione un medio de pago bancarizado (Tarjeta, Transferencia o Yape/Plin).`;
		}

		return '';
	}

	function handleGenerarVenta() {
		const message = validarVenta();
		if (message) {
			error = message;
			return;
		}

		error = '';
		isVoucherModalOpen = true;
	}

	$effect(() => {
		showErrorNotifier = !!error;
	});

	// Al corregir cualquier dato se limpia el mensaje anterior.
	$effect(() => {
		void $salesStore.length;
		void $voucherConfigStore.clienteId;
		void $voucherConfigStore.tipoComprobante;
		void $voucherConfigStore.tipoPago;
		void montoRecibido;
		void numeroCuotas;
		void pagoInicialCredito;
		error = '';
	});
</script>

<div class="relative grid h-full grid-cols-[420px_1fr] rounded-md bg-brand-bg-primary p-2 shadow">
	<!-- Controles -->

	<div class="flex flex-col gap-1">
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
				<NumberInput label="Pago Inicial" bind:value={pagoInicialCredito} min={0} />
				<Button onclick={handleGenerarVenta}>Generar Venta</Button>
			{:else}
				<NumberInput label="Monto Recibido" bind:value={montoRecibido} min={0} />
				<Button onclick={handleGenerarVenta}>Generar Venta</Button>
			{/if}
		</div>
		{#if requiereBancarizacion}
			<Notifier title="Ley N.° 28194" tone="warning">
				Operaciones desde {symbol}
				{limiteBancarizacion.toLocaleString()} requieren pago bancarizado.
			</Notifier>
		{/if}
		{#if $cashStore.moduloActivo && !$cashStore.sesionActiva}
			<Notifier title="Control de caja activo" tone="warning">
				La venta libre está desactivada, debe Aperturar caja para iniciar.
			</Notifier>
		{/if}
	</div>

	{#if error}
		<Notifier bind:isOpen={showErrorNotifier} title="Error:" tone="danger">
			{error}
		</Notifier>
	{/if}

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
