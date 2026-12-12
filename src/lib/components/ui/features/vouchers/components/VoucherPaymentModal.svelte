<script lang="ts">
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import InputTextarea from '$lib/components/core/primitives/forms/InputTextarea.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { IconPlus, IconTrash } from '@tabler/icons-svelte';
	import {
		voucherClient,
		type CobranzaResumen,
		type Cuota,
		type Pago,
		type Voucher
	} from '$lib/features/vouchers';
	import { formatFecha } from '../state/voucherContext';

	interface Props {
		isOpen: boolean;
		voucher: Voucher | null;
		onClose: () => void;
		onSuccess?: () => void;
	}

	let { isOpen = $bindable(false), voucher, onClose, onSuccess }: Props = $props();

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$',
		EUR: '€'
	};

	const METODOS_PAGO = [
		{ value: 'Efectivo', label: 'Efectivo' },
		{ value: 'Yape', label: 'Yape' },
		{ value: 'Plin', label: 'Plin' },
		{ value: 'Transferencia', label: 'Transferencia bancaria' },
		{ value: 'Tarjeta', label: 'Tarjeta' },
		{ value: 'Depósito', label: 'Depósito' }
	];

	function fechaHoy(): string {
		const hoy = new Date();
		const mm = String(hoy.getMonth() + 1).padStart(2, '0');
		const dd = String(hoy.getDate()).padStart(2, '0');
		return `${hoy.getFullYear()}-${mm}-${dd}`;
	}

	let resumen = $state<CobranzaResumen | null>(null);
	let cargando = $state(false);
	let guardando = $state(false);
	let creandoCuota = $state(false);
	let error = $state('');
	let exito = $state('');

	// Formulario de pago
	let monto = $state(0);
	let fechaPago = $state(fechaHoy());
	let metodoPago = $state('Efectivo');
	let cuotaId = $state<string | number>('');
	let referencia = $state('');
	let nota = $state('');

	// Formulario de cuota
	let cuotaMonto = $state(0);
	let cuotaFecha = $state(fechaHoy());

	const simbolo = $derived(CURRENCY_SYMBOL[voucher?.moneda ?? 'PEN'] ?? 'S/.');

	const cuotasPendientes = $derived(
		(resumen?.cuotas ?? []).filter((c) => c.estado === 'pendiente')
	);

	const opcionesCuota = $derived([
		{ value: '', label: 'Sin cuota (pago directo al saldo)' },
		...cuotasPendientes.map((c) => ({
			value: c.id,
			label: `Cuota ${c.numero} · ${simbolo} ${c.monto.toFixed(2)}`
		}))
	]);

	const saldo = $derived(resumen?.saldo ?? 0);
	const yaPagado = $derived(saldo <= 0 && resumen !== null);
	const excedeSaldo = $derived(monto > saldo + 0.005);

	$effect(() => {
		if (!isOpen) return;

		resumen = null;
		error = '';
		exito = '';
		monto = 0;
		fechaPago = fechaHoy();
		metodoPago = 'Efectivo';
		cuotaId = '';
		referencia = '';
		nota = '';
		cuotaMonto = 0;
		cuotaFecha = fechaHoy();

		if (voucher) {
			void cargar();
		}
	});

	async function cargar() {
		if (!voucher) return;
		cargando = true;
		try {
			resumen = await voucherClient.getCobranza(voucher.id);
			monto = resumen.saldo;
			cuotaId = '';
			cuotaMonto = resumen.saldo;
		} catch (e) {
			error = mensajeDeError(e);
		} finally {
			cargando = false;
		}
	}

	function mensajeDeError(e: unknown): string {
		return e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e);
	}

	function pagarCuota(cuota: Cuota) {
		if (!resumen) return;
		cuotaId = cuota.id;
		monto = Math.min(cuota.monto - cuota.monto_pagado, resumen.saldo);
	}

	function validarPago(): string | null {
		if (!resumen) return 'No se pudo cargar la cobranza del comprobante.';
		if (resumen.saldo <= 0) return 'El comprobante ya no tiene saldo pendiente.';
		if (!Number.isFinite(Number(monto)) || Number(monto) <= 0) {
			return 'Ingresa un monto mayor a cero.';
		}
		if (excedeSaldo) return `El monto supera el saldo pendiente (${simbolo} ${saldo.toFixed(2)}).`;
		if (!metodoPago.trim()) return 'Selecciona un método de pago.';
		if (!fechaPago) return 'Selecciona la fecha del pago.';
		return null;
	}

	async function registrarPago() {
		if (!voucher) return;
		const validacion = validarPago();
		if (validacion) {
			error = validacion;
			exito = '';
			return;
		}

		error = '';
		exito = '';
		guardando = true;

		try {
			await voucherClient.createPago(voucher.id, {
				cuota_id: cuotaId === '' ? null : Number(cuotaId),
				monto: Number(monto),
				fecha_pago: fechaPago,
				metodo_pago: metodoPago,
				referencia: referencia.trim() || undefined,
				nota: nota.trim() || undefined
			});

			exito = `Pago de ${simbolo} ${Number(monto).toFixed(2)} registrado correctamente.`;
			referencia = '';
			nota = '';
			resumen = await voucherClient.getCobranza(voucher.id);
			monto = resumen.saldo;
			cuotaId = '';
			onSuccess?.();
		} catch (e) {
			error = mensajeDeError(e);
		} finally {
			guardando = false;
		}
	}

	async function agregarCuota() {
		if (!voucher || !resumen) return;
		error = '';
		exito = '';

		if (!Number.isFinite(Number(cuotaMonto)) || Number(cuotaMonto) <= 0) {
			error = 'El monto de la cuota debe ser mayor a cero.';
			return;
		}
		if (!cuotaFecha) {
			error = 'Selecciona la fecha de vencimiento de la cuota.';
			return;
		}

		creandoCuota = true;
		try {
			await voucherClient.createCuota(voucher.id, {
				monto: Number(cuotaMonto),
				fecha_vencimiento: cuotaFecha
			});
			resumen = await voucherClient.getCobranza(voucher.id);
			cuotaMonto = 0;
			onSuccess?.();
		} catch (e) {
			error = mensajeDeError(e);
		} finally {
			creandoCuota = false;
		}
	}

	async function eliminarCuota(cuota: Cuota) {
		if (!voucher) return;
		const confirmed = await tauriConfirm(`¿Eliminar la cuota ${cuota.numero}?`, {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (!confirmed) return;

		error = '';
		exito = '';
		try {
			await voucherClient.deleteCuota(cuota.id);
			resumen = await voucherClient.getCobranza(voucher.id);
			if (cuotaId === cuota.id) cuotaId = '';
			onSuccess?.();
		} catch (e) {
			error = mensajeDeError(e);
		}
	}

	async function eliminarPago(pago: Pago) {
		if (!voucher) return;
		const confirmed = await tauriConfirm(
			`¿Eliminar el pago de ${simbolo} ${pago.monto.toFixed(2)}?`,
			{
				title: 'Taxorium',
				kind: 'warning'
			}
		);
		if (!confirmed) return;

		error = '';
		exito = '';
		try {
			await voucherClient.deletePago(pago.id);
			resumen = await voucherClient.getCobranza(voucher.id);
			monto = resumen.saldo;
			onSuccess?.();
		} catch (e) {
			error = mensajeDeError(e);
		}
	}

	function estadoPagoClass(estado: string): string {
		switch (estado) {
			case 'pagado':
				return 'border-emerald-500/30 bg-emerald-500/10 text-emerald-400';
			case 'parcial':
				return 'border-sky-500/30 bg-sky-500/10 text-sky-400';
			default:
				return 'border-amber-500/30 bg-amber-500/10 text-amber-400';
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Registrar pago" closable={!guardando}>
	<div class="grid w-160 max-w-[95vw] gap-2 bg-brand-bg-secondary p-4 text-sm">
		{#if voucher}
			<div class="flex items-center justify-between">
				<p class="text-brand-text-secondary">
					Comprobante:
					<span class="font-semibold text-brand-text-primary">{voucher.numero_comprobante}</span>
				</p>
				<span
					class="rounded-full border px-2 py-0.5 text-xs capitalize {estadoPagoClass(
						resumen?.estado_pago ?? voucher.estado_pago
					)}"
				>
					{resumen?.estado_pago ?? voucher.estado_pago}
				</span>
			</div>
		{/if}

		{#if cargando && !resumen}
			<p class="py-6 text-center">Cargando cobranza...</p>
		{:else if resumen}
			<!-- Resumen -->
			<div class="grid grid-cols-3 gap-2">
				<div class="rounded-sm border border-brand-border bg-brand-bg-primary px-3 py-2">
					<p class="text-xs text-brand-text-secondary">Total</p>
					<p class="font-semibold text-brand-text-primary">{simbolo} {resumen.total.toFixed(2)}</p>
				</div>
				<div class="rounded-sm border border-brand-border bg-brand-bg-primary px-3 py-2">
					<p class="text-xs text-brand-text-secondary">Pagado</p>
					<p class="font-semibold text-emerald-400">{simbolo} {resumen.pagado.toFixed(2)}</p>
				</div>
				<div class="rounded-sm border border-brand-border bg-brand-bg-primary px-3 py-2">
					<p class="text-xs text-brand-text-secondary">Saldo</p>
					<p class="font-semibold {resumen.saldo > 0 ? 'text-amber-400' : 'text-emerald-400'}">
						{simbolo}
						{resumen.saldo.toFixed(2)}
					</p>
				</div>
			</div>

			{#if error}
				<div
					class="rounded-sm border border-red-500/30 bg-red-950/30 px-3 py-2 text-xs text-red-300"
				>
					{error}
				</div>
			{/if}
			{#if exito}
				<div
					class="rounded-sm border border-emerald-500/30 bg-emerald-950/30 px-3 py-2 text-xs text-emerald-300"
				>
					{exito}
				</div>
			{/if}

			<!-- Formulario de pago -->
			<section class="grid gap-3 rounded-sm border border-brand-border bg-brand-bg-primary p-3">
				<p class="text-xs font-semibold tracking-wide text-brand-text-secondary uppercase">
					Nuevo abono
				</p>

				{#if yaPagado}
					<p class="text-xs text-emerald-400">Este comprobante ya está pagado por completo.</p>
				{:else}
					<div class="grid grid-cols-2 gap-3">
						<NumberInput
							label="Monto"
							bind:value={monto}
							step={0.01}
							decimals={2}
							min={0}
							max={resumen.saldo}
							disabled={guardando}
						/>
						<Input label="Fecha del pago" type="date" bind:value={fechaPago} disabled={guardando} />
					</div>

					<div class="grid grid-cols-2 gap-3">
						<Select label="Método de pago" options={METODOS_PAGO} bind:value={metodoPago} />
						<Select
							label="Imputar a cuota"
							options={opcionesCuota}
							bind:value={cuotaId}
							disabled={guardando || cuotasPendientes.length === 0}
						/>
					</div>

					<div class="grid grid-cols-2 gap-3">
						<Input
							label="Referencia"
							bind:value={referencia}
							placeholder="Nro. de operación (opcional)"
							disabled={guardando}
						/>
						<InputTextarea
							label="Nota"
							bind:value={nota}
							rows={1}
							placeholder="Observación (opcional)"
							disabled={guardando}
						/>
					</div>

					<div class="flex justify-end">
						<Button
							variant="primary"
							type="button"
							class="gap-2"
							onclick={registrarPago}
							disabled={guardando}
						>
							{#if guardando}
								<span
									class="inline-block size-3.5 animate-spin rounded-full border-2 border-white border-t-transparent"
								></span>
								Registrando...
							{:else}
								Registrar pago
							{/if}
						</Button>
					</div>
				{/if}
			</section>

			<!-- Cronograma de cuotas -->
			<section class="grid gap-2">
				<p class="text-xs font-semibold tracking-wide text-brand-text-secondary uppercase">
					Cronograma de cuotas
				</p>

				{#if resumen.cuotas.length === 0}
					<p class="text-xs text-brand-text-secondary">
						Sin cuotas programadas. Los abonos se imputan directamente al saldo.
					</p>
				{:else}
					<Table>
						{#snippet head()}
							<tr>
								{#snippet hNum()}#{/snippet}
								{@render headCell({ children: hNum })}
								{#snippet hVence()}
									Vencimiento
								{/snippet}
								{@render headCell({ children: hVence })}
								{#snippet hMonto()}
									Monto
								{/snippet}
								{@render headCell({ children: hMonto })}
								{#snippet hPagado()}
									Pagado
								{/snippet}
								{@render headCell({ children: hPagado })}
								{#snippet hEstado()}
									Estado
								{/snippet}
								{@render headCell({ children: hEstado })}
								{#snippet hAcciones()}
									Acciones
								{/snippet}
								{@render headCell({ children: hAcciones })}
							</tr>
						{/snippet}

						{#snippet body()}
							{#each resumen?.cuotas ?? [] as cuota (cuota.id)}
								{#snippet rowData()}
									{#snippet cNum()}
										{cuota.numero}
									{/snippet}
									{@render cell({ children: cNum })}
									{#snippet cVence()}
										{formatFecha(cuota.fecha_vencimiento)}
									{/snippet}
									{@render cell({ children: cVence })}
									{#snippet cMonto()}
										{simbolo}
										{cuota.monto.toFixed(2)}
									{/snippet}
									{@render cell({ children: cMonto })}
									{#snippet cPagado()}
										{simbolo}
										{cuota.monto_pagado.toFixed(2)}
									{/snippet}
									{@render cell({ children: cPagado })}
									{#snippet cEstado()}
										<span
											class="capitalize {cuota.estado === 'pagado'
												? 'text-emerald-400'
												: 'text-amber-400'}">{cuota.estado}</span
										>
									{/snippet}
									{@render cell({ children: cEstado })}
									{#snippet cAcciones()}
										<div class="flex items-center justify-center gap-1">
											{#if cuota.estado === 'pendiente'}
												<button
													type="button"
													onclick={() => pagarCuota(cuota)}
													class="cursor-pointer rounded-sm px-2 text-sky-400 hover:bg-sky-500/10"
												>
													Pagar
												</button>
											{/if}
											<button
												type="button"
												onclick={() => eliminarCuota(cuota)}
												title="Eliminar cuota"
												class="cursor-pointer rounded-sm text-rose-400 hover:bg-rose-500/10"
											>
												<IconTrash size={16} />
											</button>
										</div>
									{/snippet}
									{@render cell({ children: cAcciones })}
								{/snippet}
								{@render row({ children: rowData })}
							{/each}
						{/snippet}
					</Table>
				{/if}

				<div
					class="grid grid-cols-[1fr_1fr_auto] items-end gap-2 rounded border border-brand-border bg-brand-bg-primary p-2"
				>
					<NumberInput
						label="Monto de la cuota"
						bind:value={cuotaMonto}
						step={0.01}
						decimals={2}
						min={0}
						disabled={creandoCuota}
					/>
					<Input label="Vence" type="date" bind:value={cuotaFecha} disabled={creandoCuota} />
					<Button
						variant="secondary"
						type="button"
						class="gap-1"
						onclick={agregarCuota}
						disabled={creandoCuota}
					>
						<IconPlus size={14} />
						Agregar
					</Button>
				</div>
			</section>

			<!-- Historial de pagos -->
			<section class="grid gap-2">
				<p class="text-xs font-semibold tracking-wide text-brand-text-secondary uppercase">
					Pagos registrados
				</p>

				{#if resumen.pagos.length === 0}
					<p class="text-xs text-neutral-500">Aún no hay pagos registrados.</p>
				{:else}
					<Table>
						{#snippet head()}
							<tr>
								{#snippet hFecha()}
									Fecha
								{/snippet}
								{@render headCell({ children: hFecha })}
								{#snippet hMonto()}
									Monto
								{/snippet}
								{@render headCell({ children: hMonto })}
								{#snippet hMetodo()}
									Método
								{/snippet}
								{@render headCell({ children: hMetodo })}
								{#snippet hReferencia()}
									Referencia
								{/snippet}
								{@render headCell({ children: hReferencia })}
								{#snippet hCuota()}
									Cuota
								{/snippet}
								{@render headCell({ children: hCuota })}
								{#snippet hAcciones()}
									Acciones
								{/snippet}
								{@render headCell({ children: hAcciones })}
							</tr>
						{/snippet}

						{#snippet body()}
							{#each resumen?.pagos ?? [] as pago (pago.id)}
								{#snippet rowData()}
									{#snippet cFecha()}
										{formatFecha(pago.fecha_pago)}
									{/snippet}
									{@render cell({ children: cFecha })}
									{#snippet cMonto()}
										{simbolo}
										{pago.monto.toFixed(2)}
									{/snippet}
									{@render cell({ children: cMonto })}
									{#snippet cMetodo()}
										{pago.metodo_pago}
									{/snippet}
									{@render cell({ children: cMetodo })}
									{#snippet cReferencia()}
										{pago.referencia ?? '-'}
									{/snippet}
									{@render cell({ children: cReferencia })}
									{#snippet cCuota()}
										{pago.cuota_id
											? `Cuota ${resumen?.cuotas.find((c) => c.id === pago.cuota_id)?.numero ?? pago.cuota_id}`
											: 'Saldo'}
									{/snippet}
									{@render cell({ children: cCuota })}
									{#snippet cAcciones()}
										<button
											type="button"
											onclick={() => eliminarPago(pago)}
											title="Eliminar pago"
											class="rounded-sm border border-rose-500/40 p-1 text-rose-400 transition-colors hover:bg-rose-500/10"
										>
											<IconTrash size={12} />
										</button>
									{/snippet}
									{@render cell({ children: cAcciones })}
								{/snippet}
								{@render row({ children: rowData })}
							{/each}
						{/snippet}
					</Table>
				{/if}
			</section>
		{:else if error}
			<div class="rounded-sm border border-red-500/30 bg-red-950/30 px-3 py-2 text-xs text-red-300">
				{error}
			</div>
		{/if}

		<div class="flex justify-end">
			<Button variant="outline" type="button" onclick={onClose} disabled={guardando}>Cerrar</Button>
		</div>
	</div>
</Modal>
