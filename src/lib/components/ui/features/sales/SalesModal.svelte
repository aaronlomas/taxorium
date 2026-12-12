<script lang="ts">
	import { onMount } from 'svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Number from '$lib/components/core/primitives/forms/Number.svelte';
	import ProductsModal from '$lib/components/ui/features/products/ProductsModal.svelte';
	import { productsStore, editingProduct } from '$lib/features/products';
	import { salesStore } from '$lib/features/sales';
	import { catalogoStore, afectacionesVentaOptions } from '$lib/features/catalogos';

	let { isOpen = $bindable(false), onClose }: { isOpen: boolean; onClose: () => void } = $props();

	let isProductModalOpen = $state(false);

	let productoSeleccionado = $state<string | number>('');
	let cantidad = $state(1);
	let precioUnitario = $state('0');
	let afectacionIgv = $state('');
	const exoneradoDefault = $derived(
		$afectacionesVentaOptions.find((o) => o.label.toLowerCase().includes('exonerado'))?.value
	);
	$effect(() => {
		if (!afectacionIgv && exoneradoDefault) afectacionIgv = exoneradoDefault;
	});

	let prevProducto = '';
	/**
	 * Cuando el usuario cambia de producto:
	 *  1. Se actualizan precio y afectación con los valores del producto.
	 *  2. Si el usuario cambia la afectación DESPUÉS de seleccionar el producto,
	 *     ese cambio se conserva al guardar (ya que solo se usa `afectacionIgv`
	 *     en handleSave).
	 *
	 * El effect solo sobreescribe `afectacionIgv` cuando el PRODUCTO cambia,
	 * no al detectar cambios en `afectacionIgv` independientes.
	 */
	$effect(() => {
		const productoActual = String(productoSeleccionado);
		if (productoActual !== prevProducto) {
			prevProducto = productoActual;
			if (productoSeleccionado) {
				const producto = $productsStore.find((p) => String(p.id) === productoActual);
				if (producto) {
					precioUnitario = String(producto.precio_unitario_venta);
					// Al cambiar de producto, se asigna la afectación del catálogo
					// del producto como valor por defecto. El usuario puede luego
					// cambiarlo libremente sin que este effect lo sobreescriba.
					afectacionIgv = producto.afectacion_venta || afectacionIgv;
				}
			} else {
				precioUnitario = '0';
			}
		}
	});

	let productosOptions = $derived(
		$productsStore
			.filter((p) => p.activo)
			.map((p) => ({
				value: String(p.id),
				label: `${p.codigo_interno ?? ''} - ${p.nombre}`.trim()
			}))
	);

	onMount(() => {
		productsStore.load();
		catalogoStore.load();
	});

	function handleSave() {
		const producto = $productsStore.find((p) => String(p.id) === String(productoSeleccionado));
		if (!producto) return;

		const precio = +precioUnitario;
		const subtotal = cantidad * precio;

		salesStore.add({
			productoId: producto.id,
			descripcion: producto.nombre,
			// El código del catálogo 03 viaja tal cual al `cbc:InvoicedQuantity/@unitCode`;
			// el nombre con símbolo se arma al mostrarlo con `getUnitDisplay`.
			unidad: producto.codigo_unidad || 'NIU',
			cantidad,
			precioUnitario: precio,
			subtotal,
			total: subtotal,
			afectacion: afectacionIgv || producto.afectacion_venta || '20',
			tieneIcbper: producto.tiene_icbper ?? false,
			moneda: producto.moneda
		});

		productoSeleccionado = '';
		cantidad = 1;
		precioUnitario = '0';
	}

	function handleNuevoProducto() {
		$editingProduct = null;
		isProductModalOpen = true;
	}
</script>

<Modal bind:isOpen {onClose} title="Registrar">
	<div class="grid h-full w-2xl grid-cols-[1fr_140px] gap-4 p-2">
		<!-- Contenido -->
		<div class="flex items-end gap-x-2">
			<Select
				label="Producto/Servicio"
				options={productosOptions}
				search
				bind:value={productoSeleccionado}
			/>
			<Button variant="outline" size="md" onclick={handleNuevoProducto}>Nuevo</Button>
		</div>
		<div>
			<Number label="Cantidad" bind:value={cantidad} />
		</div>
		<div>
			<Select
				label="Afectación IGV"
				options={$afectacionesVentaOptions}
				bind:value={afectacionIgv}
			/>
		</div>
		<div>
			<Number label="Precio Unitario" bind:value={precioUnitario} />
		</div>
	</div>

	<!-- Footer -->
	<div class="col-span-2 flex items-center justify-end gap-3 p-2">
		<Button type="button" variant="outline" onclick={onClose}>Cerrar</Button>
		<Button type="button" variant="primary" onclick={handleSave}>Aceptar</Button>
	</div>
</Modal>

<ProductsModal bind:isOpen={isProductModalOpen} onClose={() => (isProductModalOpen = false)} />
