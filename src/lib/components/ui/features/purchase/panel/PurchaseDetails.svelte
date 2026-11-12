<script lang="ts">
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Number from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import {
		purchaseClient,
		purchaseStore,
		purchasesStore,
		type CreatePurchasePayload
	} from '$lib/features/purchase';
	import { stockStore, movementsStore } from '$lib/features/inventory';
	import { tiposPagoOptions } from '$lib/features/catalogos';
	import { taxoLog } from '$lib/features/taxoLog';
	import { purchaseConfigStore } from '$lib/components/ui/features/purchase/purchaseContext';

	let formaPago = $state('Contado');
	let montoPagado = $state('0');
	let registrando = $state(false);

	$effect(() => purchaseConfigStore.updateField('formaPago', formaPago));
	$effect(() => purchaseConfigStore.updateField('montoPagado', montoPagado));

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$'
	};

	const moneda = $derived($purchaseStore[0]?.moneda ?? 'PEN');
	const symbol = $derived(CURRENCY_SYMBOL[moneda] ?? 'S/.');

	/** IGV de referencia para compras gravadas (18% del valor neto). */
	const IGV_TASA = 0.18;

	/** Las afectaciones de compra gravadas no empiezan con "NO_GRAVADO". */
	function esGravado(afectacion: string): boolean {
		return afectacion.includes('GRAVADO') && !afectacion.startsWith('NO_GRAVADO');
	}

	const subtotalProductos = $derived($purchaseStore.reduce((sum, i) => sum + i.subtotal, 0));
	const opGravadas = $derived(
		$purchaseStore.filter((i) => esGravado(i.afectacion)).reduce((sum, i) => sum + i.subtotal, 0)
	);
	const opExoneradas = $derived(subtotalProductos - opGravadas);
	const igv = $derived(opGravadas * IGV_TASA);
	const totalPagable = $derived(subtotalProductos + igv);
	const saldo = $derived(+montoPagado - totalPagable);

	function todayIso(): string {
		const d = new Date();
		const yyyy = d.getFullYear();
		const mm = String(d.getMonth() + 1).padStart(2, '0');
		const dd = String(d.getDate()).padStart(2, '0');
		return `${yyyy}-${mm}-${dd}`;
	}

	async function handleRegistrar() {
		if ($purchaseStore.length === 0) {
			taxoLog.error('Agregue al menos un producto antes de registrar la compra', 'compras');
			return;
		}

		if ($purchaseConfigStore.proveedorId === '') {
			taxoLog.error('Seleccione un proveedor para registrar la compra', 'compras');
			return;
		}

		if (!$purchaseConfigStore.serie.trim() || !$purchaseConfigStore.numero.trim()) {
			taxoLog.error('Ingrese la serie y el número del comprobante', 'compras');
			return;
		}

		registrando = true;

		try {
			const payload: CreatePurchasePayload = {
				fecha_emision: $purchaseConfigStore.fechaEmision || todayIso(),
				proveedor_id: window.Number($purchaseConfigStore.proveedorId),
				tipo_comprobante: $purchaseConfigStore.tipoDocumento,
				serie: $purchaseConfigStore.serie.trim(),
				numero: $purchaseConfigStore.numero.trim(),
				moneda: $purchaseConfigStore.moneda || moneda,
				tipo_cambio: window.Number($purchaseConfigStore.tipoCambio) || 1,
				gravado: opGravadas,
				igv,
				total: totalPagable,
				codigo_sede: $purchaseConfigStore.establecimiento || '0000',
				items: $purchaseStore.map((item) => ({
					producto_id: window.Number(item.productoId),
					cantidad_compra: item.cantidadCompra,
					cantidad_base: item.cantidadBase,
					codigo_unidad_compra: item.unidadCompra,
					costo_unitario_compra: item.costoUnitarioCompra,
					costo_unitario_base: item.costoUnitarioBase,
					total: item.subtotal
				}))
			};

			const compra = await purchaseClient.createPurchase(payload);

			taxoLog.info(
				`Compra ${compra.serie}-${compra.numero} registrada: ${compra.items} ítem(s), total ${symbol} ${compra.total.toFixed(2)}`,
				'compras'
			);

			purchaseStore.clear();
			purchaseConfigStore.reset();
			purchaseConfigStore.updateField('fechaEmision', todayIso());
			montoPagado = '0';

			// Refrescar las vistas que dependen de esta compra.
			await Promise.all([purchasesStore.load(), stockStore.load(), movementsStore.load()]);
		} catch (e: any) {
			const msg = e?.message ?? 'Error al registrar la compra';
			taxoLog.error(msg, 'compras');
		} finally {
			registrando = false;
		}
	}
</script>

<div
	class="grid h-full grid-cols-[290px_1fr] rounded-md border border-t border-brand-border bg-brand-bg-primary p-2"
>
	<!-- Controles -->
	<div class="grid grid-cols-2 grid-rows-[auto_auto] gap-2">
		<Select
			id="formaPago"
			label="Forma de Pago"
			options={$tiposPagoOptions}
			bind:value={formaPago}
		/>
		<Number label="Monto Pagado" bind:value={montoPagado} />
		<Button onclick={handleRegistrar} disabled={registrando}>
			{registrando ? 'Registrando...' : 'Registrar Compra'}
		</Button>
	</div>
	<!-- Cálculos -->
	<div class="flex justify-end text-sm text-brand-text-secondary">
		<table>
			<tbody>
				{#if opGravadas > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.GRAVADAS:</td>
						<td class="pr-2 text-right">{symbol} {opGravadas.toFixed(2)}</td>
					</tr>
				{/if}
				{#if opExoneradas > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">OP.EXONERADAS:</td>
						<td class="pr-2 text-right">{symbol} {opExoneradas.toFixed(2)}</td>
					</tr>
				{/if}
				{#if igv > 0}
					<tr class="border-b border-brand-border">
						<td class="px-2 text-right">I.G.V. (18%):</td>
						<td class="pr-2 text-right">{symbol} {igv.toFixed(2)}</td>
					</tr>
				{/if}
				<tr class="border-b border-brand-border">
					<th class="px-2 text-right">TOTAL A PAGAR:</th>
					<td class="pr-2 text-right">{symbol} {totalPagable.toFixed(2)}</td>
				</tr>
				<tr class="border-b border-brand-border">
					<th class="px-2 text-right">TOTAL PAGADO:</th>
					<td class="pr-2 text-right"
						>{symbol} {montoPagado && +montoPagado > 0 ? montoPagado : '0.00'}</td
					>
				</tr>
				<tr class="border-b border-brand-border">
					<th class="px-2 text-right">SALDO:</th>
					<td class="pr-2 text-right">{symbol} {saldo.toFixed(2)}</td>
				</tr>
			</tbody>
		</table>
	</div>
</div>
