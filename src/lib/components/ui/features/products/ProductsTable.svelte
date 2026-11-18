<script lang="ts">
	import { onMount } from 'svelte';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { IconTrash, IconEdit } from '@tabler/icons-svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';

	import ProductControls from './ProductControls.svelte';
	import ProductsModal from './ProductsModal.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import {
		productsStore,
		editingProduct,
		productClient,
		exportProductImportTemplate,
		importProductsFromFile,
		type Product,
		type ProductImportResult
	} from '$lib/features/products';
	import { taxoLog } from '$lib/features/taxoLog';
	import { catalogoStore, getUnitDisplay } from '$lib/features/catalogos';
	import { exportData } from '$lib/utilities/formats/export';

	interface ColumnConfig extends CheckItem {
		key: keyof Product;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'codigo_interno', key: 'codigo_interno', label: 'Cód. Interno', checked: true },
		{ id: 'codigo_unidad', key: 'codigo_unidad', label: 'Unidad', checked: true },
		{ id: 'nombre', key: 'nombre', label: 'Descripción', checked: true },
		{
			id: 'precio_unitario_venta',
			key: 'precio_unitario_venta',
			label: 'P. Unitario Venta',
			checked: true
		},
		{
			id: 'precio_unitario_compra',
			key: 'precio_unitario_compra',
			label: 'P. Unitario Compra',
			checked: false
		},
		{ id: 'moneda', key: 'moneda', label: 'Moneda', checked: true },
		{ id: 'codigo_sunat', key: 'codigo_sunat', label: 'Código SUNAT', checked: false },
		{ id: 'marca', key: 'marca', label: 'Marca', checked: false },
		{ id: 'categoria', key: 'categoria', label: 'Categoría', checked: false },
		{ id: 'codigo_sede', key: 'codigo_sede', label: 'Sede', checked: false }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));

	let isModalOpen = $state(false);
	let isImportResultOpen = $state(false);
	let importResult = $state<ProductImportResult | null>(null);
	let importing = $state(false);
	let searchTerm = $state('');
	let searchBy = $state('');
	let order = $state<'asc' | 'desc'>('asc');

	onMount(() => {
		productsStore.load();
		catalogoStore.load();
	});

	let productosFiltrados = $derived.by(() => {
		const filtrados = $productsStore.filter((p) => {
			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			if (searchBy === 'nombre') {
				return p.nombre.toLowerCase().includes(term);
			} else if (searchBy === 'marca') {
				return p.marca?.toLowerCase().includes(term);
			} else if (searchBy === 'categoria') {
				return p.categoria?.toLowerCase().includes(term);
			}

			return (
				p.nombre.toLowerCase().includes(term) ||
				(p.codigo_interno && p.codigo_interno.toLowerCase().includes(term)) ||
				(p.codigo_sunat && p.codigo_sunat.toLowerCase().includes(term)) ||
				(p.marca && p.marca.toLowerCase().includes(term)) ||
				(p.categoria && p.categoria.toLowerCase().includes(term))
			);
		});

		return [...filtrados].sort((a, b) => {
			const comparison = a.nombre.localeCompare(b.nombre, 'es', { sensitivity: 'base' });
			return order === 'asc' ? comparison : comparison * -1;
		});
	});

	function handleAdd() {
		$editingProduct = null;
		isModalOpen = true;
	}

	function handleEdit(product: Product) {
		$editingProduct = product;
		isModalOpen = true;
	}

	async function handleExportFile() {
		const savedPath = await exportData(productosFiltrados, columnasVisibles, 'productos');
		if (savedPath) {
			taxoLog.info(`Exportado exitosamente en: ${savedPath}`, 'productos');
		}
	}

	async function handleDownloadTemplate() {
		try {
			const savedPath = await exportProductImportTemplate();
			if (savedPath) {
				taxoLog.info(`Formato de importación guardado en: ${savedPath}`, 'productos');
			}
		} catch (e: any) {
			taxoLog.error(e?.message ?? 'Error al generar el formato de importación', 'productos');
		}
	}

	async function handleImport() {
		if (importing) return;
		importing = true;
		try {
			const result = await importProductsFromFile();
			if (!result) return;

			await productsStore.load();
			importResult = result;
			isImportResultOpen = true;

			if (result.imported > 0) {
				taxoLog.info(
					`Importación completada: ${result.imported} de ${result.total} productos`,
					'productos'
				);
			}
			if (result.failed > 0) {
				taxoLog.warn(`Importación finalizada con ${result.failed} fila(s) con error.`, 'productos');
				for (const issue of result.issues) {
					taxoLog.error(`Fila ${issue.row}: ${issue.message}`, 'productos');
				}
			}
		} catch (e: any) {
			taxoLog.error(e?.message ?? 'Error al importar productos', 'productos');
		} finally {
			importing = false;
		}
	}

	async function handleDelete(id: number, nombre: string) {
		const confirmed = await tauriConfirm(`¿Estás seguro de eliminar el producto "${nombre}"?`, {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (!confirmed) return;

		try {
			await productClient.deleteProduct(id);
			taxoLog.info(`Producto '${nombre}' eliminado`, 'productos');
			await productsStore.load();
		} catch (e: any) {
			const msg = e?.message ?? 'Error al eliminar el producto';
			taxoLog.error(msg, 'productos');
		}
	}

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$',
		EUR: '€'
	};

	function formatCellValue(product: Product, key: keyof Product): string {
		const val = product[key];
		if (val === null || val === undefined) return '-';
		if (key === 'precio_unitario_venta' || key === 'precio_unitario_compra') {
			const num = typeof val === 'number' ? val : parseFloat(String(val));
			const symbol = CURRENCY_SYMBOL[product.moneda ?? 'PEN'] ?? 'S/.';
			return `${symbol} ${num.toFixed(2)}`;
		}
		if (key === 'moneda') {
			const labels: Record<string, string> = {
				PEN: 'Soles (S/.)',
				USD: 'Dólares ($)',
				EUR: 'Euros (€)'
			};
			return labels[String(val)] ?? String(val);
		}
		if (key === 'codigo_unidad') {
			return getUnitDisplay(String(val));
		}
		if (typeof val === 'boolean') {
			return val ? 'Sí' : 'No';
		}
		return String(val);
	}
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-1 text-sm">
	<ProductControls
		bind:columnas
		bind:searchTerm
		bind:searchBy
		bind:order
		onAdd={handleAdd}
		onExport={handleExportFile}
		onDownloadTemplate={handleDownloadTemplate}
		onImport={handleImport}
	/>

	<ProductsModal bind:isOpen={isModalOpen} onClose={() => (isModalOpen = false)} />

	<Modal
		bind:isOpen={isImportResultOpen}
		title="Resultado de la Importación"
		onClose={() => (isImportResultOpen = false)}
	>
		<div class="flex w-160 flex-col gap-3 p-3 text-sm">
			<div class="grid grid-cols-3 gap-2">
				<div class="rounded border border-brand-border bg-brand-bg-secondary p-3 text-center">
					<p class="text-xs text-brand-text-secondary">Filas leídas</p>
					<p class="text-xl font-semibold text-brand-text-primary">{importResult?.total ?? 0}</p>
				</div>
				<div class="rounded border border-emerald-500/20 bg-emerald-500/5 p-3 text-center">
					<p class="text-xs text-emerald-400">Importados</p>
					<p class="text-xl font-semibold text-emerald-400">{importResult?.imported ?? 0}</p>
				</div>
				<div class="rounded border border-red-500/20 bg-red-500/5 p-3 text-center">
					<p class="text-xs text-red-400">Con error</p>
					<p class="text-xl font-semibold text-red-400">{importResult?.failed ?? 0}</p>
				</div>
			</div>

			{#if importResult && importResult.issues.length > 0}
				<div class="flex min-h-0 flex-col gap-1">
					<p class="text-xs font-medium text-brand-text-secondary">Detalle de errores</p>
					<div class="max-h-72 overflow-auto rounded border border-brand-border">
						{#each importResult.issues as issue (issue.row + issue.message)}
							<div class="border-b border-brand-border px-3 py-2 text-xs last:border-b-0">
								<span class="mr-2 font-medium text-red-400">Fila {issue.row}:</span>
								<span class="text-brand-text-secondary">{issue.message}</span>
							</div>
						{/each}
					</div>
				</div>
			{:else if importResult && importResult.total > 0}
				<p class="text-xs text-emerald-400">Todos los productos se importaron correctamente.</p>
			{:else}
				<p class="text-xs text-brand-text-secondary">El archivo no contiene filas para importar.</p>
			{/if}

			<div class="flex justify-end">
				<Button variant="outline" onclick={() => (isImportResultOpen = false)}>Cerrar</Button>
			</div>
		</div>
	</Modal>

	<!-- TABLA DE PRODUCTOS -->
	<Table>
		{#snippet head()}
			<tr class="text-blue-400">
				{#snippet headIndex()}
					#
				{/snippet}
				{@render headCell({ children: headIndex })}
				{#each columnasVisibles as col (col.id)}
					{#snippet headCol()}
						{col.label}
					{/snippet}
					{@render headCell({ children: headCol })}
				{/each}
				{#snippet headActions()}
					Acciones
				{/snippet}
				{@render headCell({ children: headActions })}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if productosFiltrados.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay productos registrados.
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-neutral-500',
						children: emptyState
					})}
				</tr>
			{:else}
				{#each productosFiltrados as product, index (product.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}
							{index + 1}
						{/snippet}
						{@render cell({ class: 'px-3 py-2 text-neutral-500', children: cellIndex })}
						{#each columnasVisibles as col (col.id)}
							{#snippet cellVal()}
								{formatCellValue(product, col.key)}
							{/snippet}
							{@render cell({ children: cellVal })}
						{/each}
						{#snippet cellActions()}
							<div class="flex items-center justify-center gap-2">
								<button
									class="cursor-pointer text-neutral-400 transition-colors hover:text-blue-400"
									onclick={() => handleEdit(product)}
									title="Editar"
								>
									<IconEdit size={16} />
								</button>
								<button
									class="cursor-pointer text-neutral-400 transition-colors hover:text-red-400"
									onclick={() => handleDelete(product.id, product.nombre)}
									title="Eliminar"
								>
									<IconTrash size={16} />
								</button>
							</div>
						{/snippet}
						{@render cell({ children: cellActions })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>
