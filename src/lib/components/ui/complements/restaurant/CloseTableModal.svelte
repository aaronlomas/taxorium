<script lang="ts">
	import type { Comanda, Mesa } from '$lib/features/complements/restaurant/types';
	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { Button, Modal, Notifier } from '$lib/components/core/primitives';
	import { voucherClient } from '$lib/features/vouchers';
	import { tenantStore } from '$lib/features/tenant';
	import { get } from 'svelte/store';

	interface Props {
		isOpen: boolean;
		mesa: Mesa;
		comanda: Comanda | null;
		onClose: () => void;
		onSuccess?: () => void;
	}

	let { isOpen = $bindable(), mesa, comanda, onClose, onSuccess }: Props = $props();

	let tipoComprobante = $state<'ticket' | 'boleta' | 'factura'>('ticket');
	let formaPago = $state<'Contado' | 'Credito'>('Contado');
	let metodoPago = $state<'Efectivo' | 'Yape' | 'Plin' | 'Tarjeta' | 'Transferencia'>('Efectivo');
	let limpiarMesa = $state(false);
	let montoRecibido = $state<number>(0);
	let isSubmitting = $state(false);
	// Mensajes solo de JavaScript (validaciones de UI) -> Notifier
	let aviso = $state<{ tone: 'info' | 'warning' | 'success' | 'danger'; title: string; texto: string } | null>(
		null
	);

	// Total a cobrar
	let total = $derived.by(() => {
		if (!comanda?.detalles) return 0;
		return comanda.detalles
			.filter((d) => d.estado !== 'anulado')
			.reduce((acc, d) => acc + (d.importe || d.cantidad * d.precio_unitario), 0);
	});

	// Actualizar montoRecibido cuando cambie el total
	$effect(() => {
		if (isOpen) {
			montoRecibido = total;
			aviso = null;
		}
	});

	let vuelto = $derived(
		metodoPago === 'Efectivo' && montoRecibido >= total ? montoRecibido - total : 0
	);

	async function handleConfirmarCobro() {
		if (!comanda) return;

		if (metodoPago === 'Efectivo' && montoRecibido < total) {
			aviso = {
				tone: 'warning',
				title: 'Monto insuficiente',
				texto: `El monto recibido (S/ ${montoRecibido.toFixed(2)}) es menor al total a pagar (S/ ${total.toFixed(2)}).`
			};
			return;
		}

		isSubmitting = true;

		try {
			let comprobanteId: number | null = null;

			if (tipoComprobante === 'ticket') {
				// Generar Nota de Venta interna (mostrada en restaurante como Nota de Consumo)
				const correlativo = await voucherClient.getNextCorrelativo('NV01');
				const numeroComprobante = `NV01-${String(correlativo).padStart(8, '0')}`;
				const tenant = get(tenantStore).tenant;

				const itemsValidos = (comanda.detalles ?? [])
					.filter((d) => d.estado !== 'anulado')
					.map((d) => ({
						unidad: 'NIU',
						cantidad: d.cantidad,
						precio_unitario: d.precio_unitario,
						total: d.importe || d.cantidad * d.precio_unitario,
						afectacion: '10',
						descripcion: d.producto_nombre
					}));

				const ahora = new Date();
				const y = ahora.getFullYear();
				const m = String(ahora.getMonth() + 1).padStart(2, '0');
				const d = String(ahora.getDate()).padStart(2, '0');
				const hh = String(ahora.getHours()).padStart(2, '0');
				const mm = String(ahora.getMinutes()).padStart(2, '0');
				const fechaEmision = `${y}-${m}-${d} ${hh}:${mm}`;

				const nuevoVoucher = await voucherClient.createVoucher({
					fecha_de_emision: fechaEmision,
					cliente: `Mesa #${mesa.numero} - Clientes Varios`,
					numero_comprobante: numeroComprobante,
					serie: 'NV01',
					correlativo,
					tipo_comprobante: 'NV',
					moneda: 'PEN',
					forma_pago: formaPago,
					metodo_pago: metodoPago,
					pago_inicial: total,
					emisor_ruc: tenant?.ruc ?? '00000000000',
					emisor_razon_social: tenant?.razon_social ?? 'Empresa',
					emisor_ubigeo: tenant?.ubigeo ?? '000000',
					emisor_direccion: tenant?.direccion ?? '',
					receptor_tipo_doc: '0',
					receptor_num_doc: '00000000',
					tipo_operacion: '0101',
					items: itemsValidos,
					tasa_icbper: 0.5,
					p12_bytes: [],
					p12_password: ''
				});

				comprobanteId = nuevoVoucher.id;
			}

			// El backend descontará los insumos o productos del inventario kardex
			// y marcará la comanda como facturada.
			await restaurantStore.finalizarComanda(comprobanteId, limpiarMesa);
			isOpen = false;
			onSuccess?.();
			onClose();
		} catch (e) {
			const msg = e instanceof Error ? e.message : String(e);
			aviso = {
				tone: 'danger',
				title: 'Error al finalizar',
				texto: msg || 'Ocurrió un error al procesar el cierre y emisión de la nota de venta.'
			};
		} finally {
			isSubmitting = false;
		}
	}
</script>

{#if isOpen}
	<Modal {isOpen} {onClose} title="Cobro y Cierre de Mesa #{mesa.numero}">
		<div class="w-full max-w-lg space-y-4 p-2 text-xs text-brand-text-secondary">
			<!-- Resumen de Consumo -->
			<div class="space-y-2 rounded-lg border border-brand-border bg-brand-bg-secondary p-3">
				<div class="flex items-center justify-between">
					<span>Comanda: <strong class="text-brand-text-primary">{comanda?.numero_comanda}</strong></span>
					<span>Mozo: <strong class="text-brand-text-primary">{comanda?.mozo ?? 'No asignado'}</strong></span>
				</div>

				<div class="max-h-36 space-y-1 divide-y divide-white/5 overflow-y-auto pt-1">
					{#each (comanda?.detalles ?? []).filter((d) => d.estado !== 'anulado') as detalle}
						<div class="flex items-center justify-between pt-1">
							<span class="text-slate-300">
								<span class="font-bold text-sky-400">{detalle.cantidad}x</span>
								{detalle.producto_nombre}
							</span>
							<span class="font-mono font-medium text-white">S/ {detalle.importe.toFixed(2)}</span>
						</div>
					{/each}
				</div>

				<div class="flex items-center justify-between border-t border-brand-border pt-2 text-sm">
					<span class="font-semibold text-slate-300">Total a pagar:</span>
					<span class="font-mono text-xl font-bold text-emerald-400">S/ {total.toFixed(2)}</span>
				</div>
			</div>

			<!-- Opciones de Comprobante -->
			<div class="space-y-1.5">
				<span class="block font-medium text-slate-300">Tipo de Comprobante:</span>
				<div class="grid grid-cols-3 gap-2">
					<button
						type="button"
						class={[
							'cursor-pointer rounded border p-2 text-center font-medium transition-colors',
							tipoComprobante === 'ticket'
								? 'border-sky-400 bg-sky-950/40 text-sky-300'
								: 'border-brand-border bg-brand-bg-secondary text-slate-400 hover:text-white'
						]}
						onclick={() => (tipoComprobante = 'ticket')}
					>
						Nota de Consumo
					</button>
					<button
						type="button"
						class={[
							'cursor-pointer rounded border p-2 text-center font-medium transition-colors',
							tipoComprobante === 'boleta'
								? 'border-sky-400 bg-sky-950/40 text-sky-300'
								: 'border-brand-border bg-brand-bg-secondary text-slate-400 hover:text-white'
						]}
						onclick={() => (tipoComprobante = 'boleta')}
					>
						Boleta de Venta
					</button>
					<button
						type="button"
						class={[
							'cursor-pointer rounded border p-2 text-center font-medium transition-colors',
							tipoComprobante === 'factura'
								? 'border-sky-400 bg-sky-950/40 text-sky-300'
								: 'border-brand-border bg-brand-bg-secondary text-slate-400 hover:text-white'
						]}
						onclick={() => (tipoComprobante = 'factura')}
					>
						Factura
					</button>
				</div>
			</div>

			<!-- Forma y Método de Pago -->
			<div class="grid grid-cols-2 gap-3">
				<div>
					<label for="forma-pago-select" class="mb-1 block font-medium text-slate-300"
						>Forma de pago:</label
					>
					<select
						id="forma-pago-select"
						bind:value={formaPago}
						class="w-full rounded border border-brand-border bg-brand-bg-primary px-2.5 py-1.5 text-white focus:border-sky-400 focus:outline-none"
					>
						<option value="Contado">Contado</option>
						<option value="Credito">Crédito</option>
					</select>
				</div>

				<div>
					<label for="metodo-pago-select" class="mb-1 block font-medium text-slate-300"
						>Medio de pago:</label
					>
					<select
						id="metodo-pago-select"
						bind:value={metodoPago}
						class="w-full rounded border border-brand-border bg-brand-bg-primary px-2.5 py-1.5 text-white focus:border-sky-400 focus:outline-none"
					>
						<option value="Efectivo">Efectivo</option>
						<option value="Yape">Yape</option>
						<option value="Plin">Plin</option>
						<option value="Tarjeta">Tarjeta Débito/Crédito</option>
						<option value="Transferencia">Transferencia Bancaria</option>
					</select>
				</div>
			</div>

			<!-- Si es efectivo, cálculo de vuelto -->
			{#if metodoPago === 'Efectivo'}
				<div
					class="grid grid-cols-2 gap-3 rounded border border-brand-border bg-brand-bg-secondary/40 p-2.5"
				>
					<div>
						<label for="monto-recibido" class="mb-1 block text-slate-400"
							>Monto recibido (S/):</label
						>
						<input
							id="monto-recibido"
							type="number"
							step="0.10"
							min={total}
							bind:value={montoRecibido}
							class="w-full rounded border border-brand-border bg-brand-bg-primary px-2.5 py-1 font-mono text-white focus:border-sky-400 focus:outline-none"
						/>
					</div>
					<div>
						<span class="mb-1 block text-slate-400">Vuelto a entregar:</span>
						<div
							class="rounded bg-brand-bg-primary px-2 py-1 font-mono text-base font-bold text-amber-300"
						>
							S/ {vuelto.toFixed(2)}
						</div>
					</div>
				</div>
			{/if}

			<!-- Estado posterior de la mesa -->
			<div
				class="flex items-center justify-between rounded border border-brand-border bg-brand-bg-secondary/40 p-2.5"
			>
				<div>
					<span class="block font-medium text-white">Liberar mesa inmediatamente</span>
					<span class="text-[11px] text-slate-400">
						{limpiarMesa
							? 'La mesa pasará a estado LIBRE'
							: 'La mesa pasará a estado SUCIA para limpieza'}
					</span>
				</div>
				<label class="relative inline-flex cursor-pointer items-center">
					<input type="checkbox" bind:checked={limpiarMesa} class="peer sr-only" />
					<div
						class="peer h-5 w-9 rounded-full bg-slate-700 peer-checked:bg-emerald-600 peer-focus:outline-none after:absolute after:top-0.5 after:left-0.5 after:h-4 after:w-4 after:rounded-full after:border after:border-slate-300 after:bg-white after:transition-all after:content-[''] peer-checked:after:translate-x-full peer-checked:after:border-white"
					></div>
				</label>
			</div>

			<!-- Botones de Acción -->
			<div class="flex items-center justify-end gap-2 border-t border-brand-border pt-2">
				<Button variant="outline" size="md" onclick={onClose} disabled={isSubmitting}>
					Cancelar
				</Button>
				<Button
					variant="secondary"
					size="md"
					onclick={handleConfirmarCobro}
					disabled={isSubmitting || total <= 0}
				>
					{isSubmitting ? 'Procesando Cierre...' : `Confirmar Cobro (S/ ${total.toFixed(2)})`}
				</Button>
			</div>
		</div>
	</Modal>

	{#if aviso}
		<Notifier
			isOpen={true}
			tone={aviso.tone}
			title={aviso.title}
			onClose={() => (aviso = null)}
		>
			{aviso.texto}
		</Notifier>
	{/if}
{/if}
