<script lang="ts">
	import { onMount } from 'svelte';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { IconEdit, IconTrash } from '@tabler/icons-svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';

	import PurchaseRecordsControls from './PurchaseRecordsControls.svelte';
	import PurchaseRecordsModal from './PurchaseRecordsModal.svelte';
	import {
		purchaseClient,
		purchasesStore,
		editingPurchase,
		type Purchase
	} from '$lib/features/purchase';
	import { catalogoStore, tiposComprobanteOptions } from '$lib/features/catalogos';
	import { taxoLog } from '$lib/features/taxoLog';
	import { exportData } from '$lib/utilities/formats/export';

	interface ColumnConfig extends CheckItem {
		key: keyof Purchase;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'fecha_emision', key: 'fecha_emision', label: 'Fecha Emisión', checked: true },
		{ id: 'tipo_comprobante', key: 'tipo_comprobante', label: 'Comprobante', checked: true },
		{ id: 'serie', key: 'serie', label: 'Serie', checked: true },
		{ id: 'numero', key: 'numero', label: 'Número', checked: true },
		{ id: 'proveedor', key: 'proveedor', label: 'Proveedor', checked: true },
		{ id: 'moneda', key: 'moneda', label: 'Moneda', checked: true },
		{ id: 'gravado', key: 'gravado', label: 'Gravado', checked: false },
		{ id: 'igv', key: 'igv', label: 'I.G.V.', checked: false },
		{ id: 'total', key: 'total', label: 'Total', checked: true },
		{ id: 'items', key: 'items', label: 'Ítems', checked: false }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));

	let isModalOpen = $state(false);
	let searchTerm = $state('');
	let searchBy = $state('');
	let order = $state<'asc' | 'desc'>('desc');

	onMount(() => {
		catalogoStore.load();
		purchasesStore.load();
	});

	function comprobanteLabel(purchase: Purchase): string {
		return `${purchase.serie}-${purchase.numero}`;
	}

	let comprasFiltradas = $derived.by(() => {
		const filtradas = $purchasesStore.filter((c) => {
			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			if (searchBy === 'proveedor') {
				return c.proveedor.toLowerCase().includes(term);
			}
			if (searchBy === 'comprobante') {
				return comprobanteLabel(c).toLowerCase().includes(term);
			}
			if (searchBy === 'fecha') {
				return c.fecha_emision.toLowerCase().includes(term);
			}

			return (
				c.proveedor.toLowerCase().includes(term) ||
				comprobanteLabel(c).toLowerCase().includes(term) ||
				c.fecha_emision.toLowerCase().includes(term)
			);
		});

		return [...filtradas].sort((a, b) => {
			const fechaA = new Date(a.fecha_emision).getTime();
			const fechaB = new Date(b.fecha_emision).getTime();
			return order === 'asc' ? fechaA - fechaB : fechaB - fechaA;
		});
	});

	function handleAdd() {
		$editingPurchase = null;
		isModalOpen = true;
	}

	function handleEdit(purchase: Purchase) {
		$editingPurchase = purchase;
		isModalOpen = true;
	}

	async function handleExportFile() {
		const savedPath = await exportData(comprasFiltradas, columnasVisibles, 'compras');
		if (savedPath) {
			taxoLog.info(`Exportado exitosamente en: ${savedPath}`, 'compras');
		}
	}

	async function handleDelete(id: number, comprobante: string) {
		const confirmed = await tauriConfirm(`¿Estás seguro de eliminar la compra "${comprobante}"?`, {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (!confirmed) return;

		try {
			await purchaseClient.deletePurchase(id);
			taxoLog.info(`Compra '${comprobante}' eliminada`, 'compras');
			await purchasesStore.load();
		} catch (e: any) {
			const msg = e?.message ?? 'Error al eliminar la compra';
			taxoLog.error(msg, 'compras');
		}
	}

	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$',
		EUR: '€'
	};

	const MONEDA_LABELS: Record<string, string> = {
		PEN: 'Soles (S/.)',
		USD: 'Dólares ($)',
		EUR: 'Euros (€)'
	};

	function formatMoney(purchase: Purchase, value: number): string {
		const symbol = CURRENCY_SYMBOL[purchase.moneda ?? 'PEN'] ?? 'S/.';
		return `${symbol} ${(value ?? 0).toFixed(2)}`;
	}

	function formatCellValue(purchase: Purchase, key: keyof Purchase): string {
		const val = purchase[key];
		if (val === null || val === undefined) return '-';
		if (key === 'gravado' || key === 'igv' || key === 'total') {
			return formatMoney(purchase, val as number);
		}
		if (key === 'moneda') {
			return MONEDA_LABELS[String(val)] ?? String(val);
		}
		if (key === 'tipo_comprobante') {
			const label = $tiposComprobanteOptions.find((o) => o.value === val)?.label;
			return label ?? String(val);
		}
		if (key === 'items') {
			return String(val);
		}
		return String(val);
	}
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-1 text-sm">
	<PurchaseRecordsControls
		bind:columnas
		bind:searchTerm
		bind:searchBy
		bind:order
		onAdd={handleAdd}
		onExport={handleExportFile}
	/>

	<PurchaseRecordsModal bind:isOpen={isModalOpen} onClose={() => (isModalOpen = false)} />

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
			{#if comprasFiltradas.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay compras registradas.
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-neutral-500',
						children: emptyState
					})}
				</tr>
			{:else}
				{#each comprasFiltradas as purchase, index (purchase.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}
							{index + 1}
						{/snippet}
						{@render cell({ class: 'px-3 py-2 text-neutral-500', children: cellIndex })}
						{#each columnasVisibles as col (col.id)}
							{#snippet cellVal()}
								{formatCellValue(purchase, col.key)}
							{/snippet}
							{@render cell({ children: cellVal })}
						{/each}
						{#snippet cellActions()}
							<div class="flex items-center justify-center gap-2">
								<button
									class="cursor-pointer text-neutral-400 transition-colors hover:text-blue-400"
									onclick={() => handleEdit(purchase)}
									title="Editar"
								>
									<IconEdit size={16} />
								</button>
								<button
									class="cursor-pointer text-neutral-400 transition-colors hover:text-red-400"
									onclick={() => handleDelete(purchase.id, comprobanteLabel(purchase))}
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
