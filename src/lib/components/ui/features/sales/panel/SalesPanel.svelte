<script lang="ts">
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Fecha from '$lib/components/core/primitives/forms/InputDate.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import InputTextarea from '$lib/components/core/primitives/forms/InputTextarea.svelte';
	import SalesModal from '$lib/components/ui/features/sales/SalesModal.svelte';
	import CashCloseModal from '$lib/components/ui/features/cash/CashCloseModal.svelte';
	import { onMount } from 'svelte';
	import {
		catalogoStore,
		seriesOptionsPorTipo,
		sedesOptions,
		tiposOperacionOptions,
		monedasOptions,
		tiposPagoOptions,
		tiposComprobanteOperacionOptions
	} from '$lib/features/catalogos';
	import { customersStore, esClienteVarios } from '$lib/features/customers';
	import type { Customer } from '$lib/features/customers';
	import CustomersModal from '$lib/components/ui/features/customers/CustomersModal.svelte';
	import {
		voucherConfigStore,
		parseFecha,
		vencimientoCreditoConfirmado
	} from '$lib/components/ui/features/vouchers/state/voucherContext';
	import { isValidField, type ValidationName } from '$lib/components/core/validation';
	import { cashStore, cajasStore } from '$lib/features/cash';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { auth } from '$lib/features/auth';

	onMount(() => {
		catalogoStore.load();
		customersStore.load();
		cashStore.load();
		cajasStore.load();
	});

	/** Solo factura ('01') o boleta ('03') son válidas para una venta. */
	const TIPOS_COMPROBANTE_VALIDOS = new Set(['01', '03']);

	$effect(() => {
		if (!TIPOS_COMPROBANTE_VALIDOS.has($voucherConfigStore.tipoComprobante)) {
			voucherConfigStore.updateField('tipoComprobante', '01');
		}
	});

	/**
	 * Determina si el tipo de comprobante es una factura (requiere RUC).
	 * '01' = Factura, '03' = Boleta (y otros).
	 */
	const esFactura = $derived($voucherConfigStore.tipoComprobante === '01');

	/**
	 * Filtra los clientes según el tipo de comprobante seleccionado:
	 * - Factura → solo clientes con RUC
	 * - Boleta u otro → clientes sin RUC (DNI, CE, PASAPORTE, etc.)
	 */
	let clientesOptions = $derived(
		$customersStore
			.filter((c: Customer) =>
				esFactura ? c.tipo_documento === 'RUC' : c.tipo_documento !== 'RUC'
			)
			.map((c: Customer) => ({
				value: c.id,
				label: esClienteVarios(c)
					? c.nombre
					: `${c.tipo_documento} ${c.numero_documento} - ${c.nombre}`
			}))
	);

	let isModalOpen = $state(false);
	let isCustomersModalOpen = $state(false);

	// Acceso rápido a caja desde el panel de ventas
	let isAperturaOpen = $state(false);
	let isCierreOpen = $state(false);
	let montoApertura = $state<number | string>(0);
	let notaApertura = $state('');
	let abriendoCaja = $state(false);
	let errorApertura = $state('');

	const sesionCaja = $derived($cashStore.sesionActiva);

	const esCredito = $derived($voucherConfigStore.tipoPago === 'Credito');

	/**
	 * En crédito, la fecha de vencimiento no puede ser anterior a la de emisión
	 * ni quedar sin confirmar. En contado el campo está deshabilitado y se
	 * sincroniza con la fecha de emisión, así que no requiere advertencia.
	 */
	const fechaVencimientoInvalida = $derived.by(() => {
		if (!esCredito) return false;
		const emision = parseFecha($voucherConfigStore.fechaEmision);
		const vencimiento = parseFecha($voucherConfigStore.fechaVencimiento);
		if (!emision || !vencimiento) return true;
		return vencimiento.getTime() < emision.getTime();
	});

	const advertirVencimiento = $derived(
		esCredito && (!vencimientoCreditoConfirmado || fechaVencimientoInvalida)
	);

	let tipoPagoPrevio = $voucherConfigStore.tipoPago;
	$effect(() => {
		const actual = $voucherConfigStore.tipoPago;
		const emision = $voucherConfigStore.fechaEmision;

		if (actual !== tipoPagoPrevio) {
			tipoPagoPrevio = actual;
			// Cada vez que se entra a crédito se exige revisar el vencimiento.
			if (actual === 'Credito') vencimientoCreditoConfirmado.set(false);
		}

		// En contado el vencimiento no se edita: debe coincidir con la emisión.
		if (actual === 'Contado' && emision && $voucherConfigStore.fechaVencimiento !== emision) {
			voucherConfigStore.updateField('fechaVencimiento', emision);
		}
	});

	function confirmarVencimiento(valor: string) {
		const emision = parseFecha($voucherConfigStore.fechaEmision);
		const vencimiento = parseFecha(valor);
		vencimientoCreditoConfirmado.set(
			!!emision && !!vencimiento && vencimiento.getTime() >= emision.getTime()
		);
	}

	const nombreCaja = $derived(
		$sellerAuth?.dominio ||
			$cajasStore.find(
				(c) => c.nombre.toLowerCase() === 'admin' || c.nombre.toLowerCase() === 'administrador'
			)?.nombre ||
			$cajasStore[0]?.nombre ||
			'Caja Principal'
	);

	const nombreCajero = $derived(
		$sellerAuth?.nombres || $sellerAuth?.usuario || $auth?.user?.email || 'Administrador'
	);

	function abrirApertura() {
		montoApertura = 0;
		notaApertura = '';
		errorApertura = '';
		isAperturaOpen = true;
	}

	async function confirmarApertura() {
		const monto = Number(montoApertura);
		if (!Number.isFinite(monto) || monto < 0) {
			errorApertura = 'El fondo inicial debe ser 0 o superior.';
			return;
		}

		abriendoCaja = true;
		errorApertura = '';
		try {
			await cashStore.abrirCaja({
				nombre: nombreCaja,
				vendedor_id: $sellerAuth?.id ?? null,
				vendedor_nombre: nombreCajero,
				monto_apertura: monto,
				nota_apertura: notaApertura.trim() || undefined
			});
			isAperturaOpen = false;
		} catch (e) {
			errorApertura = e instanceof Error ? e.message : String(e);
		} finally {
			abriendoCaja = false;
		}
	}

	const DOCUMENT_VALIDATION: Record<string, ValidationName> = {
		RUC: 'ruc',
		DNI: 'dni'
	};

	const clienteSeleccionado = $derived(
		$customersStore.find((c: Customer) => String(c.id) === String($voucherConfigStore.clienteId))
	);

	/** Valida el documento del cliente elegido directamente en el panel. */
	const errorCliente = $derived.by(() => {
		const cliente = clienteSeleccionado;
		if (!cliente) return '';

		if (esFactura && cliente.tipo_documento !== 'RUC') {
			return 'Para emitir una factura, seleccione un cliente con RUC.';
		}

		const rule = DOCUMENT_VALIDATION[cliente.tipo_documento];
		const numero = cliente.numero_documento ?? '';
		if (!rule) return '';
		if (!numero.trim()) {
			return `El ${cliente.tipo_documento} del cliente no es válido.`;
		}
		if (!isValidField(rule, numero)) {
			return `El ${cliente.tipo_documento} del cliente no es válido.`;
		}

		return '';
	});

	/** El tipo de cambio solo aplica cuando la moneda es dólares. */
	const esDolar = $derived($voucherConfigStore.moneda === 'USD');

	const seriesDisponibles = $derived($seriesOptionsPorTipo($voucherConfigStore.tipoComprobante));

	$effect(() => {
		if (
			seriesDisponibles.length > 0 &&
			!seriesDisponibles.some((s) => s.value === $voucherConfigStore.serie)
		) {
			voucherConfigStore.updateField('serie', String(seriesDisponibles[0].value));
		}
	});

	/**
	 * Resetea el cliente seleccionado al cambiar el tipo de comprobante.
	 * `prevTipoComprobante` es una variable plain (no $state) para evitar
	 * que Svelte programe renders extra al escribirla dentro del $effect.
	 */
	let prevTipoComprobante = $voucherConfigStore.tipoComprobante;
	$effect(() => {
		const current = $voucherConfigStore.tipoComprobante;
		if (current !== prevTipoComprobante) {
			prevTipoComprobante = current;
			voucherConfigStore.updateField('clienteId', '');
		}
	});
</script>

<div class="grid grid-cols-2 rounded-b bg-brand-bg-primary text-sm shadow">
	<!-- COLUMNA 1 -->
	<!-- configuraciones rápidas para venta -->

	<div class="flex flex-col justify-between border-r border-r-brand-border p-2">
		<div>
			<div class="flex gap-x-2">
				<Select
					id="tipoComprobante"
					options={$tiposComprobanteOperacionOptions}
					label="Tipo de Comprobante"
					bind:value={$voucherConfigStore.tipoComprobante}
				/>
				<Select
					id="tipoPago"
					label="Forma de Pago"
					options={$tiposPagoOptions}
					bind:value={$voucherConfigStore.tipoPago}
				/>
			</div>
			<div class="flex items-end gap-x-2">
				<Select
					id="seleccionarCliente"
					label="Seleccionar Cliente"
					placeholder="Seleccionar cliente..."
					required
					search
					error={errorCliente}
					options={clientesOptions}
					bind:value={$voucherConfigStore.clienteId}
				/>
				<Button variant="outline" size="md" onclick={() => (isCustomersModalOpen = true)}
					>Nuevo</Button
				>
			</div>

			<InputTextarea
				id="infoAdicional"
				label="Información Adicional"
				bind:value={$voucherConfigStore.infoAdicional}
			/>
		</div>
		<!-- BOTONES DEL PANEL -->
		<div class="flex items-center gap-2">
			<Button variant="secondary" size="md" onclick={() => (isModalOpen = true)}
				>Agregar Producto</Button
			>
			{#if sesionCaja}
				<Button variant="danger" size="md" onclick={() => (isCierreOpen = true)}>Cerrar Caja</Button
				>
			{:else}
				<Button variant="outline" size="md" onclick={abrirApertura}>Aperturar Caja</Button>
			{/if}
		</div>
	</div>

	<!-- COLUMNA 2 -->
	<!-- Otras configuraciones -->

	<div class="grid grid-cols-2 gap-2 p-2">
		<div class="flex flex-col">
			<Input id="serie" label="Serie" disabled={true} bind:value={$voucherConfigStore.serie} />

			<Select
				id="tipoOperacion"
				label="Tipo de Operación"
				options={$tiposOperacionOptions}
				bind:value={$voucherConfigStore.tipoOperacion}
			/>

			<Select
				id="moneda"
				label="Moneda"
				options={$monedasOptions}
				bind:value={$voucherConfigStore.moneda}
			/>
			<NumberInput
				id="tipoCambio"
				label="Tipo de Cambio"
				step={0.01}
				decimals={2}
				min={0}
				disabled={!esDolar}
				bind:value={$voucherConfigStore.tipoCambio}
			/>
		</div>

		<div class="grid grid-rows-[auto_auto_auto_auto]">
			<Fecha
				id="fechaEmision"
				label="Fecha de Emisión"
				bind:value={$voucherConfigStore.fechaEmision}
			/>

			<Fecha
				id="fechaVencimiento"
				label="Fecha de Vencimiento"
				disabled={!esCredito}
				warn={advertirVencimiento}
				onchange={confirmarVencimiento}
				bind:value={$voucherConfigStore.fechaVencimiento}
			/>

			<Select
				id="establecimiento"
				label="Establecimiento"
				options={$sedesOptions}
				bind:value={$voucherConfigStore.establecimiento}
			/>
			<Input
				id="OrdenDeCompra"
				label="Orden de Compra"
				bind:value={$voucherConfigStore.ordenCompra}
			/>
		</div>
	</div>
	<SalesModal bind:isOpen={isModalOpen} onClose={() => (isModalOpen = false)} />
	<CustomersModal
		bind:isOpen={isCustomersModalOpen}
		onClose={() => (isCustomersModalOpen = false)}
	/>

	<Modal
		bind:isOpen={isAperturaOpen}
		onClose={() => (isAperturaOpen = false)}
		title="Aperturar Caja"
	>
		<div class="grid w-100 gap-3 p-3">
			<div
				class="rounded-md border border-brand-border bg-brand-bg-secondary p-2 text-xs text-brand-text-secondary"
			>
				<div>
					Caja:
					<span class="font-mono font-semibold text-brand-text-primary">{nombreCaja}</span>
				</div>
				<div>
					Cajero:
					<span class="font-semibold text-brand-text-primary">{nombreCajero}</span>
				</div>
			</div>

			<NumberInput
				id="montoApertura"
				label="Fondo inicial en efectivo (S/)"
				bind:value={montoApertura}
				min={0}
				step={0.5}
			/>

			<Input
				id="notaApertura"
				label="Nota de apertura (opcional)"
				bind:value={notaApertura}
				placeholder="Ej. Turno mañana"
			/>
		</div>

		{#if errorApertura}
			<div class="px-3 pb-1 text-xs text-red-400">
				{errorApertura}
			</div>
		{/if}

		<div class="flex items-center justify-end gap-3 p-3">
			<Button variant="outline" onclick={() => (isAperturaOpen = false)} disabled={abriendoCaja}>
				Cancelar
			</Button>
			<Button variant="primary" onclick={confirmarApertura} disabled={abriendoCaja}>
				{abriendoCaja ? 'Aperturando...' : 'Aperturar'}
			</Button>
		</div>
	</Modal>

	{#if sesionCaja}
		<CashCloseModal
			bind:isOpen={isCierreOpen}
			onClose={() => (isCierreOpen = false)}
			sesion={sesionCaja}
		/>
	{/if}
</div>
