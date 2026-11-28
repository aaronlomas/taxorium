<script lang="ts">
	import { onMount } from 'svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { productsStore } from '$lib/features/products';
	import {
		inventoryClient,
		stockStore,
		movementsStore,
		type StockStatus
	} from '$lib/features/inventory';
	import { taxoLog } from '$lib/features/taxoLog';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		productoInicial?: StockStatus | null;
	}

	let { isOpen = $bindable(), onClose, productoInicial = null }: Props = $props();

	let productoId = $state<string | number>('');
	let modoAjuste = $state<'conteo' | 'diferencia'>('conteo');
	let stockFisico = $state<number>(0);
	let diferenciaDirecta = $state<number>(0);
	let codigoTipoOperacion = $state<string>('99');
	let numeroActa = $state<string>('');
	let descripcion = $state<string>('');
	let guardando = $state(false);
	let error = $state<string | null>(null);

	// Catálogo 12 SUNAT para ajustes y regularizaciones
	const OPERACIONES_SUNAT_AJUSTE = [
		{ value: '99', label: '99 - Otros / Conteo físico / Regularización' },
		{ value: '16', label: '16 - Corrección de inventario inicial' },
		{ value: '11', label: '11 - Merma detectada en auditoría' },
		{ value: '12', label: '12 - Desmedro detectado en auditoría' }
	];

	let opcionesProductos = $derived(
		$productsStore.map((p) => ({
			value: p.id,
			label: `${p.nombre}${p.codigo_interno ? ` (${p.codigo_interno})` : ''} - [${p.codigo_unidad}]`
		}))
	);

	let stockActualProducto = $derived.by(() => {
		if (!productoId) return 0;
		const numId = Number(productoId);
		const item = $stockStore.find((s) => s.producto_id === numId);
		return item ? item.stock_actual : 0;
	});

	// Delta calculado que se registrará como cantidad_base en el movimiento de ajuste
	let deltaCalculado = $derived.by(() => {
		if (modoAjuste === 'conteo') {
			return Number((Number(stockFisico) - stockActualProducto).toFixed(4));
		}
		return Number(Number(diferenciaDirecta).toFixed(4));
	});

	// Stock resultante tras aplicar el ajuste
	let stockResultante = $derived.by(() => {
		return Number((stockActualProducto + deltaCalculado).toFixed(4));
	});

	onMount(() => {
		if ($productsStore.length === 0) productsStore.load();
		if ($stockStore.length === 0) stockStore.load();
	});

	$effect(() => {
		if (isOpen) {
			error = null;
			guardando = false;
			if (productoInicial) {
				productoId = productoInicial.producto_id;
				stockFisico = productoInicial.stock_actual;
				diferenciaDirecta = 0;
			} else {
				stockFisico = stockActualProducto;
				diferenciaDirecta = 0;
			}
		}
	});

	$effect(() => {
		if (productoId && modoAjuste === 'conteo') {
			stockFisico = stockActualProducto;
		}
	});

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (!productoId) {
			error = 'Por favor selecciona un producto.';
			return;
		}

		if (deltaCalculado === 0) {
			error = 'El ajuste no genera ningún cambio en el stock actual (la diferencia es 0).';
			return;
		}

		try {
			guardando = true;
			error = null;

			const numProdId = Number(productoId);
			const prod = $productsStore.find((p) => p.id === numProdId);
			const opSelect = OPERACIONES_SUNAT_AJUSTE.find((o) => o.value === codigoTipoOperacion);

			await inventoryClient.createMovement({
				producto_id: numProdId,
				tipo: 'ajuste',
				cantidad: deltaCalculado,
				codigo_tipo_operacion: codigoTipoOperacion,
				tipo_comprobante: numeroActa.trim() ? '00' : undefined,
				numero_comprobante: numeroActa.trim() || undefined,
				referencia_tipo: opSelect?.label ?? 'Ajuste',
				descripcion: descripcion.trim() || undefined
			});

			taxoLog.info(
				`Ajuste de inventario de ${deltaCalculado > 0 ? `+${deltaCalculado}` : deltaCalculado} unid. para '${prod?.nombre ?? 'Producto'}'. Nuevo stock: ${stockResultante}.`,
				'inventario'
			);

			await Promise.all([stockStore.load(), movementsStore.load()]);
			onClose();
		} catch (err: any) {
			error = err?.message || 'Error al registrar el ajuste de inventario.';
		} finally {
			guardando = false;
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Ajuste de Inventario / Conteo Físico">
	<form onsubmit={handleSubmit} class="flex flex-col gap-4 p-4 text-brand-text-primary">
		<p class="text-xs text-brand-text-secondary">
			Concilia el stock registrado en el sistema con el conteo físico real en estante o almacén
			(Kardex SUNAT Tabla 12).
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
					for="select-prod-adjustment"
					class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
				>
					Producto *
				</label>
				<Select
					id="select-prod-adjustment"
					bind:value={productoId}
					options={opcionesProductos}
					search={true}
					placeholder="Buscar producto por nombre o código..."
					required
				/>
			</div>

			<!-- Selector de modalidad de ajuste -->
			<div class="flex rounded-lg border border-brand-border bg-brand-bg-primary p-0.5 text-xs">
				<button
					type="button"
					onclick={() => (modoAjuste = 'conteo')}
					class="flex-1 cursor-pointer rounded-md py-1.5 font-medium {modoAjuste === 'conteo'
						? 'bg-brand-bg-secondary text-brand-text-primary shadow-sm'
						: 'text-brand-text-secondary hover:text-brand-text-hover'}"
				>
					Conteo Físico Real
				</button>
				<button
					type="button"
					onclick={() => (modoAjuste = 'diferencia')}
					class="flex-1 cursor-pointer rounded-md py-1.5 font-medium {modoAjuste === 'diferencia'
						? 'bg-brand-bg-secondary text-brand-text-primary shadow-sm'
						: 'text-brand-text-secondary hover:text-brand-text-hover'}"
				>
					Diferencia Directa (±)
				</button>
			</div>

			<!-- Resumen comparativo de stock -->
			<div
				class="grid grid-cols-3 gap-2 rounded-lg border border-brand-border bg-brand-bg-secondary p-3 text-center text-xs"
			>
				<div>
					<span class="block text-brand-text-secondary">Stock Actual</span>
					<span class="font-mono text-sm font-semibold text-brand-text-primary">
						{stockActualProducto.toFixed(2)}
					</span>
				</div>
				<div>
					<span class="block text-brand-text-secondary">Variación</span>
					<span
						class="font-mono text-sm font-semibold {deltaCalculado > 0
							? 'text-emerald-400'
							: deltaCalculado < 0
								? 'text-rose-400'
								: 'text-neutral-400'}"
					>
						{deltaCalculado > 0 ? `+${deltaCalculado.toFixed(2)}` : deltaCalculado.toFixed(2)}
					</span>
				</div>
				<div>
					<span class="block text-brand-text-secondary">Nuevo Stock</span>
					<span class="font-mono text-sm font-semibold text-sky-400">
						{stockResultante.toFixed(2)}
					</span>
				</div>
			</div>

			{#if modoAjuste === 'conteo'}
				<div>
					<label
						for="num-stock-fisico"
						class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
					>
						Stock Real Contado en Almacén *
					</label>
					<NumberInput
						id="num-stock-fisico"
						bind:value={stockFisico}
						min={0}
						step={1}
						decimals={2}
						disabled={guardando}
					/>
				</div>
			{:else}
				<div>
					<label
						for="num-diferencia"
						class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
					>
						Diferencia a aplicar (+ para aumentar, - para reducir) *
					</label>
					<NumberInput
						id="num-diferencia"
						bind:value={diferenciaDirecta}
						step={1}
						decimals={2}
						disabled={guardando}
					/>
				</div>
			{/if}

			<!-- Motivo SUNAT -->
			<div>
				<label
					for="select-motivo-adjustment"
					class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase"
				>
					Tipo Operación SUNAT (Tabla 12)
				</label>
				<Select
					id="select-motivo-adjustment"
					bind:value={codigoTipoOperacion}
					options={OPERACIONES_SUNAT_AJUSTE}
				/>
			</div>

			<!-- Nro Acta / Sustento -->
			<div>
				<Input
					label="Nro. Acta de Conteo / Documento Interno (Opcional)"
					bind:value={numeroActa}
					placeholder="Ej. ACTA-2026-001"
					disabled={guardando}
				/>
			</div>

			<!-- Observación -->
			<div>
				<Input
					label="Observación / Justificación"
					bind:value={descripcion}
					placeholder="Ej. Conteo semanal de insumos, ajuste post-auditoría..."
					disabled={guardando}
				/>
			</div>
		</div>

		<div class="mt-2 flex justify-end gap-2 border-t border-brand-border pt-3">
			<Button variant="outline" type="button" onclick={onClose} disabled={guardando}>
				Cancelar
			</Button>
			<Button variant="primary" type="submit" disabled={guardando}>
				{guardando ? 'Guardando...' : 'Aplicar Ajuste'}
			</Button>
		</div>
	</form>
</Modal>
