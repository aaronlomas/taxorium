<script lang="ts">
	import type { Comanda, Mesa } from '$lib/features/complements/restaurant/types';
	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { Button, Modal } from '$lib/components/core/primitives';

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
	let errorMessage = $state<string | null>(null);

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
			errorMessage = null;
		}
	});

	let vuelto = $derived(
		metodoPago === 'Efectivo' && montoRecibido >= total ? montoRecibido - total : 0
	);

	async function handleConfirmarCobro() {
		if (!comanda) return;
		isSubmitting = true;
		errorMessage = null;

		try {
			// El backend descontará los insumos o productos del inventario kardex
			// y marcará la comanda como facturada.
			await restaurantStore.finalizarComanda(null, limpiarMesa);
			isOpen = false;
			onSuccess?.();
			onClose();
		} catch (e) {
			errorMessage = e instanceof Error ? e.message : 'Error al cerrar la mesa';
		} finally {
			isSubmitting = false;
		}
	}
</script>

{#if isOpen}
	<Modal {isOpen} {onClose} title="Cobro y Cierre de Mesa #{mesa.numero}">
		<div class="p-4 space-y-4 max-w-lg w-full text-slate-200 text-xs">
			{#if errorMessage}
				<div class="p-2.5 rounded bg-rose-950/60 border border-rose-500/50 text-rose-300">
					{errorMessage}
				</div>
			{/if}

			<!-- Resumen de Consumo -->
			<div class="rounded-lg border border-brand-border bg-brand-bg-secondary p-3 space-y-2">
				<div class="flex items-center justify-between text-slate-400">
					<span>Comanda: <strong class="text-white">{comanda?.numero_comanda}</strong></span>
					<span>Mozo: <strong class="text-white">{comanda?.mozo ?? 'No asignado'}</strong></span>
				</div>

				<div class="max-h-36 overflow-y-auto space-y-1 divide-y divide-white/5 pt-1">
					{#each (comanda?.detalles ?? []).filter((d) => d.estado !== 'anulado') as detalle}
						<div class="flex items-center justify-between pt-1">
							<span class="text-slate-300">
								<span class="font-bold text-sky-400">{detalle.cantidad}x</span> {detalle.producto_nombre}
							</span>
							<span class="font-mono font-medium text-white">S/ {detalle.importe.toFixed(2)}</span>
						</div>
					{/each}
				</div>

				<div class="flex items-center justify-between border-t border-brand-border pt-2 text-sm">
					<span class="font-semibold text-slate-300">Total a pagar:</span>
					<span class="text-xl font-bold font-mono text-emerald-400">S/ {total.toFixed(2)}</span>
				</div>
			</div>

			<!-- Opciones de Comprobante -->
			<div class="space-y-1.5">
				<span class="font-medium text-slate-300 block">Tipo de Comprobante:</span>
				<div class="grid grid-cols-3 gap-2">
					<button
						type="button"
						class={[
							'p-2 rounded border text-center font-medium cursor-pointer transition-colors',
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
							'p-2 rounded border text-center font-medium cursor-pointer transition-colors',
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
							'p-2 rounded border text-center font-medium cursor-pointer transition-colors',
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
					<label for="forma-pago-select" class="font-medium text-slate-300 block mb-1">Forma de pago:</label>
					<select
						id="forma-pago-select"
						bind:value={formaPago}
						class="w-full bg-brand-bg-primary border border-brand-border rounded px-2.5 py-1.5 text-white focus:outline-none focus:border-sky-400"
					>
						<option value="Contado">Contado</option>
						<option value="Credito">Crédito</option>
					</select>
				</div>

				<div>
					<label for="metodo-pago-select" class="font-medium text-slate-300 block mb-1">Medio de pago:</label>
					<select
						id="metodo-pago-select"
						bind:value={metodoPago}
						class="w-full bg-brand-bg-primary border border-brand-border rounded px-2.5 py-1.5 text-white focus:outline-none focus:border-sky-400"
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
				<div class="grid grid-cols-2 gap-3 p-2.5 rounded bg-brand-bg-secondary/40 border border-brand-border">
					<div>
						<label for="monto-recibido" class="text-slate-400 block mb-1">Monto recibido (S/):</label>
						<input
							id="monto-recibido"
							type="number"
							step="0.10"
							min={total}
							bind:value={montoRecibido}
							class="w-full bg-brand-bg-primary border border-brand-border rounded px-2.5 py-1 font-mono text-white focus:outline-none focus:border-sky-400"
						/>
					</div>
					<div>
						<span class="text-slate-400 block mb-1">Vuelto a entregar:</span>
						<div class="py-1 px-2 rounded bg-brand-bg-primary font-mono text-base font-bold text-amber-300">
							S/ {vuelto.toFixed(2)}
						</div>
					</div>
				</div>
			{/if}

			<!-- Estado posterior de la mesa -->
			<div class="rounded p-2.5 bg-brand-bg-secondary/40 border border-brand-border flex items-center justify-between">
				<div>
					<span class="font-medium text-white block">Liberar mesa inmediatamente</span>
					<span class="text-[11px] text-slate-400">
						{limpiarMesa ? 'La mesa pasará a estado LIBRE' : 'La mesa pasará a estado SUCIA para limpieza'}
					</span>
				</div>
				<label class="relative inline-flex items-center cursor-pointer">
					<input
						type="checkbox"
						bind:checked={limpiarMesa}
						class="sr-only peer"
					/>
					<div class="w-9 h-5 bg-slate-700 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-4 after:w-4 after:transition-all peer-checked:bg-emerald-600"></div>
				</label>
			</div>

			<!-- Botones de Acción -->
			<div class="flex items-center justify-end gap-2 pt-2 border-t border-brand-border">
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
{/if}
