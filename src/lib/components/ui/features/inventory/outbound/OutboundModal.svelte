<script lang="ts">
	import { onMount } from 'svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { productsStore } from '$lib/features/products';
	import { inventoryClient, stockStore, movementsStore } from '$lib/features/inventory';
	import { taxoLog } from '$lib/features/taxoLog';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		productoIdInicial?: number | null;
	}

	let { isOpen = $bindable(), onClose, productoIdInicial = null }: Props = $props();

	let productoId = $state<string | number>('');
	let cantidad = $state<number>(1);
	let codigoTipoOperacion = $state<string>('11');
	let tipoComprobante = $state<string>('00');
	let serieComprobante = $state<string>('');
	let numeroComprobante = $state<string>('');
	let descripcion = $state<string>('');
	let guardando = $state(false);
	let error = $state<string | null>(null);

	// Catálogo 12 SUNAT para movimientos de salida
	const OPERACIONES_SUNAT_SALIDA = [
		{ value: '11', label: '11 - Mermas (pérdidas físicas sustentadas)' },
		{ value: '12', label: '12 - Desmedros (pérdida de calidad/vencimiento)' },
		{ value: '10', label: '10 - Salida a producción / Consumo interno / Cocina' },
		{ value: '01', label: '01 - Venta nacional' },
		{ value: '06', label: '06 - Devolución entregada a proveedor' },
		{ value: '13', label: '13 - Destrucción de mercadería' },
		{ value: '14', label: '14 - Retiro de bienes' },
		{ value: '22', label: '22 - Salida por traslado entre almacenes' },
		{ value: '99', label: '99 - Otras salidas' }
	];

	// Tipos de comprobante de sustento según SUNAT
	const TIPOS_COMPROBANTE_SUSTENTO = [
		{ value: '00', label: '00 - Acta interna / Sin comprobante' },
		{ value: '09', label: '09 - Guía de Remisión Remitente (GRE)' },
		{ value: '01', label: '01 - Factura' },
		{ value: '03', label: '03 - Boleta de venta' },
		{ value: '07', label: '07 - Nota de Crédito' }
	];

	let opcionesProductos = $derived(
		$productsStore.map((p) => ({
			value: p.id,
			label: `${p.nombre}${p.codigo_interno ? ` (${p.codigo_interno})` : ''} - [${p.codigo_unidad}]`
		}))
	);

	let stockActualProducto = $derived.by(() => {
		if (!productoId) return null;
		const numId = Number(productoId);
		const item = $stockStore.find((s) => s.producto_id === numId);
		return item ? item.stock_actual : 0;
	});

	onMount(() => {
		if ($productsStore.length === 0) productsStore.load();
		if ($stockStore.length === 0) stockStore.load();
	});

	$effect(() => {
		if (isOpen) {
			error = null;
			guardando = false;
			if (productoIdInicial) {
				productoId = productoIdInicial;
			}
		}
	});

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (!productoId) {
			error = 'Por favor selecciona un producto.';
			return;
		}

		if (Number(cantidad) <= 0) {
			error = 'La cantidad a retirar debe ser mayor a 0.';
			return;
		}

		try {
			guardando = true;
			error = null;

			const numProdId = Number(productoId);
			const prod = $productsStore.find((p) => p.id === numProdId);
			const opSelect = OPERACIONES_SUNAT_SALIDA.find((o) => o.value === codigoTipoOperacion);

			await inventoryClient.createMovement({
				producto_id: numProdId,
				tipo: 'salida',
				cantidad: Number(cantidad),
				codigo_tipo_operacion: codigoTipoOperacion,
				tipo_comprobante: tipoComprobante !== '00' ? tipoComprobante : undefined,
				serie_comprobante: serieComprobante.trim().toUpperCase() || undefined,
				numero_comprobante: numeroComprobante.trim() || undefined,
				referencia_tipo: opSelect?.label ?? 'Salida',
				descripcion: descripcion.trim() || undefined
			});

			taxoLog.info(
				`Salida de ${cantidad} unid. registrada (${opSelect?.label}) para '${prod?.nombre ?? 'Producto'}'.`,
				'inventario'
			);

			await Promise.all([stockStore.load(), movementsStore.load()]);
			onClose();
		} catch (err: any) {
			error = err?.message || 'Error al registrar la salida de inventario.';
		} finally {
			guardando = false;
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Registrar Salida de Mercadería (Kardex SUNAT)">
	<form onsubmit={handleSubmit} class="flex flex-col gap-4 p-4 text-brand-text-primary">
		<p class="text-xs text-brand-text-secondary">
			Registra mermas, desmedros, consumos de cocina o traslados alineados con la <strong
				class="text-brand-text-primary">Tabla 12 SUNAT</strong
			>.
		</p>

		{#if error}
			<div
				class="rounded-md border border-rose-500/30 bg-rose-950/20 px-3 py-2 text-xs text-rose-300"
			>
				{error}
			</div>
		{/if}

		<div class="flex flex-col gap-3">
			<!-- Producto -->
			<div>
				<label
					for="select-prod-outbound"
					class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
				>
					Producto *
				</label>
				<Select
					id="select-prod-outbound"
					bind:value={productoId}
					options={opcionesProductos}
					search={true}
					placeholder="Buscar producto por nombre o código..."
					required
				/>
			</div>

			<!-- Visualización de stock actual -->
			{#if stockActualProducto !== null}
				<div
					class="flex items-center justify-between rounded-lg border border-brand-border bg-brand-bg-secondary px-3 py-2 text-xs"
				>
					<span class="text-brand-text-secondary">Stock actual en sistema:</span>
					<span
						class="font-mono font-semibold {stockActualProducto <= 0
							? 'text-rose-400'
							: 'text-emerald-400'}"
					>
						{stockActualProducto.toFixed(2)}
					</span>
				</div>
			{/if}

			<!-- Cantidad a dar de baja -->
			<div class="grid grid-cols-2 gap-3">
				<div>
					<label
						for="num-cant-outbound"
						class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
					>
						Cantidad a retirar *
					</label>
					<NumberInput
						id="num-cant-outbound"
						bind:value={cantidad}
						min={0.01}
						step={1}
						decimals={2}
						disabled={guardando}
					/>
				</div>
				<div>
					<label
						for="select-operacion-outbound"
						class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
					>
						Tipo Operación SUNAT *
					</label>
					<Select
						id="select-operacion-outbound"
						bind:value={codigoTipoOperacion}
						options={OPERACIONES_SUNAT_SALIDA}
					/>
				</div>
			</div>

			<!-- Sustento: Comprobante o GRE si aplica -->
			<div class="rounded-lg border border-brand-border bg-brand-bg-secondary/50 p-3">
				<p class="mb-2 text-xs font-semibold text-brand-text-sky uppercase">
					Documento de Sustento (Opcional - CPE / GRE / Acta)
				</p>
				<div class="grid grid-cols-3 gap-2">
					<div>
						<label
							for="select-cpe-outbound"
							class="mb-1 block text-[11px] text-brand-text-secondary">Tipo Doc.</label
						>
						<Select
							id="select-cpe-outbound"
							bind:value={tipoComprobante}
							options={TIPOS_COMPROBANTE_SUSTENTO}
						/>
					</div>
					<div>
						<Input
							label="Serie"
							bind:value={serieComprobante}
							placeholder="Ej. T001 / F001"
							disabled={guardando}
						/>
					</div>
					<div>
						<Input
							label="Número"
							bind:value={numeroComprobante}
							placeholder="Ej. 00000123"
							disabled={guardando}
						/>
					</div>
				</div>
			</div>

			<!-- Descripción opcional -->
			<div>
				<Input
					label="Observación / Detalle de la salida"
					bind:value={descripcion}
					placeholder="Ej. Merma por cocción, producto vencido según acta..."
					disabled={guardando}
				/>
			</div>
		</div>

		<div class="mt-2 flex justify-end gap-2 border-t border-brand-border pt-3">
			<Button variant="outline" type="button" onclick={onClose} disabled={guardando}>
				Cancelar
			</Button>
			<Button variant="danger" type="submit" disabled={guardando}>
				{guardando ? 'Guardando...' : 'Registrar Salida'}
			</Button>
		</div>
	</form>
</Modal>
