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
	let costoUnitario = $state<number>(0);
	let codigoTipoOperacion = $state<string>('02');
	let tipoComprobante = $state<string>('01');
	let serieComprobante = $state<string>('');
	let numeroComprobante = $state<string>('');
	let descripcion = $state<string>('');
	let guardando = $state(false);
	let error = $state<string | null>(null);

	// Catálogo 12 SUNAT para movimientos de entrada
	const OPERACIONES_SUNAT_ENTRADA = [
		{ value: '02', label: '02 - Compra nacional / importación' },
		{ value: '16', label: '16 - Saldo inicial de inventario' },
		{ value: '05', label: '05 - Devolución recibida de cliente' },
		{ value: '21', label: '21 - Entrada por traslado entre almacenes' },
		{ value: '09', label: '09 - Donación recibida' },
		{ value: '03', label: '03 - Consignación recibida' },
		{ value: '99', label: '99 - Otros ingresos a almacén' }
	];

	// Tipos de comprobante de sustento según SUNAT
	const TIPOS_COMPROBANTE_SUSTENTO = [
		{ value: '01', label: '01 - Factura de compra' },
		{ value: '03', label: '03 - Boleta de venta' },
		{ value: '09', label: '09 - Guía de Remisión Remitente (GRE)' },
		{ value: '07', label: '07 - Nota de Crédito' },
		{ value: '00', label: '00 - Sin comprobante / Nota interna' }
	];

	let opcionesProductos = $derived(
		$productsStore.map((p) => ({
			value: p.id,
			label: `${p.nombre}${p.codigo_interno ? ` (${p.codigo_interno})` : ''} - [${p.codigo_unidad}]`
		}))
	);

	onMount(() => {
		if ($productsStore.length === 0) {
			productsStore.load();
		}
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

	// Al seleccionar producto, sincronizar costo unitario de compra por defecto
	$effect(() => {
		if (productoId) {
			const idNum = Number(productoId);
			const prod = $productsStore.find((p) => p.id === idNum);
			if (prod && costoUnitario === 0) {
				costoUnitario = prod.precio_unitario_compra;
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
			error = 'La cantidad a ingresar debe ser mayor a 0.';
			return;
		}

		try {
			guardando = true;
			error = null;

			const numProdId = Number(productoId);
			const prod = $productsStore.find((p) => p.id === numProdId);
			const opSelect = OPERACIONES_SUNAT_ENTRADA.find((o) => o.value === codigoTipoOperacion);

			await inventoryClient.createMovement({
				producto_id: numProdId,
				tipo: 'entrada',
				cantidad: Number(cantidad),
				costo_unitario: Number(costoUnitario) || 0,
				codigo_tipo_operacion: codigoTipoOperacion,
				tipo_comprobante: tipoComprobante !== '00' ? tipoComprobante : undefined,
				serie_comprobante: serieComprobante.trim().toUpperCase() || undefined,
				numero_comprobante: numeroComprobante.trim() || undefined,
				referencia_tipo: opSelect?.label ?? 'Compra',
				descripcion: descripcion.trim() || undefined
			});

			taxoLog.info(
				`Entrada de ${cantidad} unid. registrada para '${prod?.nombre ?? 'Producto'}'.`,
				'inventario'
			);

			await Promise.all([stockStore.load(), movementsStore.load()]);
			onClose();
		} catch (err: any) {
			error = err?.message || 'Error al registrar la entrada de inventario.';
		} finally {
			guardando = false;
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Registrar Entrada de Mercadería (Kardex SUNAT)">
	<form onsubmit={handleSubmit} class="flex flex-col gap-4 p-4 text-brand-text-primary">
		<p class="text-xs text-brand-text-secondary">
			Registra el ingreso de existencias alineado con la <strong class="text-brand-text-primary"
				>Tabla 12 SUNAT</strong
			> y sustentado en comprobante de pago o Guía de Remisión (GRE).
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
					for="select-prod-inbound"
					class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
				>
					Producto *
				</label>
				<Select
					id="select-prod-inbound"
					bind:value={productoId}
					options={opcionesProductos}
					search={true}
					placeholder="Buscar producto por nombre o código..."
					required
				/>
			</div>

			<!-- Cantidad y Costo -->
			<div class="grid grid-cols-2 gap-3">
				<div>
					<label
						for="num-cant-inbound"
						class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
					>
						Cantidad *
					</label>
					<NumberInput
						id="num-cant-inbound"
						bind:value={cantidad}
						min={0.01}
						step={1}
						decimals={2}
						disabled={guardando}
					/>
				</div>
				<div>
					<label
						for="num-cost-inbound"
						class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
					>
						Costo Unit. Base (S/)
					</label>
					<NumberInput
						id="num-cost-inbound"
						bind:value={costoUnitario}
						min={0}
						step={0.1}
						decimals={2}
						disabled={guardando}
					/>
				</div>
			</div>

			<!-- Tipo de Operación SUNAT (Tabla 12) -->
			<div>
				<label
					for="select-operacion-inbound"
					class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
				>
					Tipo de Operación (Tabla 12 SUNAT) *
				</label>
				<Select
					id="select-operacion-inbound"
					bind:value={codigoTipoOperacion}
					options={OPERACIONES_SUNAT_ENTRADA}
				/>
			</div>

			<!-- Sustento: Comprobante de Pago o GRE -->
			<div class="rounded-lg border border-brand-border bg-brand-bg-secondary/50 p-3">
				<p class="mb-2 text-xs font-semibold text-brand-text-sky uppercase">
					Documento de Sustento (CPE / Guía de Remisión)
				</p>
				<div class="grid grid-cols-3 gap-2">
					<div>
						<label for="select-cpe-inbound" class="mb-1 block text-[11px] text-brand-text-secondary"
							>Tipo Doc.</label
						>
						<Select
							id="select-cpe-inbound"
							bind:value={tipoComprobante}
							options={TIPOS_COMPROBANTE_SUSTENTO}
						/>
					</div>
					<div>
						<Input
							label="Serie"
							bind:value={serieComprobante}
							placeholder="Ej. F001 / T001"
							disabled={guardando}
						/>
					</div>
					<div>
						<Input
							label="Número"
							bind:value={numeroComprobante}
							placeholder="Ej. 00004512"
							disabled={guardando}
						/>
					</div>
				</div>
			</div>

			<!-- Descripción opcional -->
			<div>
				<Input
					label="Observación / Descripción"
					bind:value={descripcion}
					placeholder="Ej. Ingreso por compra a proveedor, lote #..."
					disabled={guardando}
				/>
			</div>
		</div>

		<div class="mt-2 flex justify-end gap-2 border-t border-brand-border pt-3">
			<Button variant="outline" type="button" onclick={onClose} disabled={guardando}>
				Cancelar
			</Button>
			<Button variant="secondary" type="submit" disabled={guardando}>
				{guardando ? 'Guardando...' : 'Registrar Entrada'}
			</Button>
		</div>
	</form>
</Modal>
