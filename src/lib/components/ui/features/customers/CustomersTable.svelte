<script lang="ts">
	import { onMount } from 'svelte';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { IconTrash, IconEdit } from '@tabler/icons-svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import CustomersControls from './CustomersControls.svelte';
	import CustomersModal from './CustomersModal.svelte';
	import {
		customersStore,
		editingCustomer,
		customerClient,
		esClienteVarios,
		exportCustomerImportTemplate,
		importCustomersFromFile,
		type Customer,
		type CustomerImportResult
	} from '$lib/features/customers';
	import { taxoLog } from '$lib/features/taxoLog';
	import { exportData } from '$lib/utilities/formats/export';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';

	interface ColumnConfig extends CheckItem {
		key: keyof Customer;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'tipo_documento', key: 'tipo_documento', label: 'Tipo doc. identidad', checked: true },
		{ id: 'numero_documento', key: 'numero_documento', label: 'Número', checked: true },
		{ id: 'nombre', key: 'nombre', label: 'Nombre', checked: true },
		{ id: 'nombre_comercial', key: 'nombre_comercial', label: 'Nombre Comercial', checked: false },
		{ id: 'pais', key: 'pais', label: 'Pais', checked: false },
		{ id: 'departamento', key: 'departamento', label: 'Departamente', checked: false },
		{ id: 'provincia', key: 'provincia', label: 'Provincia', checked: false },
		{ id: 'distrito', key: 'distrito', label: 'Distrito', checked: false },
		{ id: 'direccion', key: 'direccion', label: 'Direccion', checked: false },
		{ id: 'telefono', key: 'telefono', label: 'Teléfono', checked: false },
		{ id: 'correo', key: 'correo', label: 'Correo electrónico', checked: false }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let isModalOpen = $state(false);
	let isImportResultOpen = $state(false);
	let importResult = $state<CustomerImportResult | null>(null);
	let importing = $state(false);
	let searchTerm = $state('');
	let searchBy = $state('');
	let order = $state<'asc' | 'desc'>('asc');

	onMount(() => {
		customersStore.load();
	});

	let clientesFiltrados = $derived.by(() => {
		const filtrados = $customersStore.filter((c) => {
			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			if (searchBy === 'nombre') {
				return c.nombre.toLowerCase().includes(term);
			} else if (searchBy === 'dni') {
				return c.numero_documento.toLowerCase().includes(term) && c.tipo_documento === 'DNI';
			} else if (searchBy === 'ruc') {
				return c.numero_documento.toLowerCase().includes(term) && c.tipo_documento === 'RUC';
			}

			return (
				c.nombre.toLowerCase().includes(term) ||
				c.numero_documento.toLowerCase().includes(term) ||
				(c.nombre_comercial && c.nombre_comercial.toLowerCase().includes(term))
			);
		});

		return [...filtrados].sort((a, b) => {
			const comparison = a.nombre.localeCompare(b.nombre, 'es', { sensitivity: 'base' });
			return order === 'asc' ? comparison : comparison * -1;
		});
	});

	function handleAdd() {
		$editingCustomer = null;
		isModalOpen = true;
	}

	function handleEdit(customer: Customer) {
		$editingCustomer = customer;
		isModalOpen = true;
	}

	async function handleExportFile() {
		const savedPath = await exportData(clientesFiltrados, columnasVisibles, 'clientes');
		if (savedPath) {
			taxoLog.info(`Exportado exitosamente en: ${savedPath}`, 'clientes');
		}
	}

	async function handleDownloadTemplate() {
		try {
			const savedPath = await exportCustomerImportTemplate();
			if (savedPath) {
				taxoLog.info(`Formato de importación guardado en: ${savedPath}`, 'clientes');
			}
		} catch (e: any) {
			taxoLog.error(e?.message ?? 'Error al generar el formato de importación', 'clientes');
		}
	}

	async function handleImport() {
		if (importing) return;
		importing = true;
		try {
			const result = await importCustomersFromFile();
			if (!result) return;

			await customersStore.load();
			importResult = result;
			isImportResultOpen = true;

			if (result.imported > 0) {
				taxoLog.info(
					`Importación completada: ${result.imported} de ${result.total} clientes`,
					'clientes'
				);
			}
			if (result.failed > 0) {
				taxoLog.warn(`Importación finalizada con ${result.failed} fila(s) con error.`, 'clientes');
				for (const issue of result.issues) {
					taxoLog.error(`Fila ${issue.row}: ${issue.message}`, 'clientes');
				}
			}
		} catch (e: any) {
			taxoLog.error(e?.message ?? 'Error al importar clientes', 'clientes');
		} finally {
			importing = false;
		}
	}

	async function handleDelete(id: number, nombre: string) {
		const confirmed = await tauriConfirm(`¿Estás seguro de eliminar el cliente "${nombre}"?`, {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (!confirmed) return;

		try {
			await customerClient.deleteCustomer(id);
			taxoLog.info(`Cliente '${nombre}' eliminado`, 'clientes');
			await customersStore.load();
		} catch (e: any) {
			const msg = typeof e === 'string' ? e : (e?.message ?? 'Error al eliminar el cliente');
			taxoLog.error(msg, 'clientes');
		}
	}

	function formatCellValue(customer: Customer, key: keyof Customer): string {
		const val = customer[key];
		if (val === null || val === undefined || val === '') return '-';
		if (typeof val === 'boolean') return val ? 'Sí' : 'No';
		return String(val);
	}
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-1 text-sm">
	<CustomersControls
		bind:columnas
		bind:searchTerm
		bind:searchBy
		bind:order
		onAdd={handleAdd}
		onExport={handleExportFile}
		onDownloadTemplate={handleDownloadTemplate}
		onImport={handleImport}
	/>

	<CustomersModal bind:isOpen={isModalOpen} onClose={() => (isModalOpen = false)} />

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
				<p class="text-xs text-emerald-400">Todos los clientes se importaron correctamente.</p>
			{:else}
				<p class="text-xs text-brand-text-secondary">El archivo no contiene filas para importar.</p>
			{/if}

			<div class="flex justify-end">
				<Button variant="outline" onclick={() => (isImportResultOpen = false)}>Cerrar</Button>
			</div>
		</div>
	</Modal>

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
			{#if clientesFiltrados.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay clientes registrados.
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-neutral-500',
						children: emptyState
					})}
				</tr>
			{:else}
				{#each clientesFiltrados as customer, index (customer.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}
							{index + 1}
						{/snippet}
						{@render cell({ class: 'px-3 py-2 text-neutral-500', children: cellIndex })}
						{#each columnasVisibles as col (col.id)}
							{#snippet cellVal()}
								{formatCellValue(customer, col.key)}
							{/snippet}
							{@render cell({ children: cellVal })}
						{/each}
						{#snippet cellActions()}
							{#if esClienteVarios(customer)}
								<span class="text-xs text-brand-text-secondary">Del sistema</span>
							{:else}
								<div class="flex items-center justify-center gap-2">
									<button
										class="cursor-pointer text-neutral-400 transition-colors hover:text-blue-400"
										onclick={() => handleEdit(customer)}
										title="Editar"
									>
										<IconEdit size={16} />
									</button>
									<button
										class="cursor-pointer text-neutral-400 transition-colors hover:text-red-400"
										onclick={() => handleDelete(customer.id, customer.nombre)}
										title="Eliminar"
									>
										<IconTrash size={16} />
									</button>
								</div>
							{/if}
						{/snippet}
						{@render cell({ children: cellActions })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>
