<script lang="ts">
	import { onMount } from 'svelte';
	import { IconDatabaseImport, IconDatabaseExport, IconDownload } from '@tabler/icons-svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import InputDate from '$lib/components/core/primitives/forms/InputDate.svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';

	import { exportData } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import { toIsoFecha } from '$lib/components/ui/features/vouchers/state/voucherContext';
	import {
		clasificarCodigoCdr,
		ESTADO_SUNAT,
		estadoSunatInfo,
		voucherClient,
		type Voucher
	} from '$lib/features/vouchers';
	import { invoke } from '@tauri-apps/api/core';
	import { save } from '@tauri-apps/plugin-dialog';
	import { writeFile } from '@tauri-apps/plugin-fs';

	interface ColumnConfig extends CheckItem {
		key: string;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'fecha_de_emision', key: 'fecha_de_emision', label: 'Fecha Emisión', checked: true },
		{ id: 'numero_comprobante', key: 'numero_comprobante', label: 'Comprobante', checked: true },
		{ id: 'cliente', key: 'cliente', label: 'Cliente', checked: true },
		{ id: 'estado_sunat', key: 'estado_sunat', label: 'Estado SUNAT', checked: true },
		{ id: 'codigo_cdr', key: 'codigo_cdr', label: 'Código CDR', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));

	let vouchers = $state<Voucher[]>([]);
	let isLoading = $state(true);

	let searchTerm = $state('');
	let searchBy = $state('');
	let fechaDesde = $state('');
	let order = $state<'asc' | 'desc'>('desc');

	const SEARCH_OPTIONS = [
		{ value: '', label: 'Todos' },
		{ value: 'comprobante', label: 'Comprobante' },
		{ value: 'cliente', label: 'Cliente' },
		{ value: 'estado', label: 'Estado' }
	];

	onMount(async () => {
		try {
			// En el futuro, aquí se consultaría una tabla o vista unificada "envios_sunat"
			// que devuelva tanto comprobantes individuales como resúmenes diarios (RC/RA).
			// Por ahora mostramos los comprobantes.
			vouchers = await voucherClient.getVouchers();
		} catch (e) {
			taxoLog.error(`Error al cargar documentos SUNAT: ${e}`, 'sunat');
		} finally {
			isLoading = false;
		}
	});

	let enviosFiltrados = $derived.by(() => {
		const filtrados = vouchers.filter((v) => {
			if (fechaDesde) {
				const desdeStr = toIsoFecha(fechaDesde);
				const emisionStr = toIsoFecha(v.fecha_de_emision);
				if (desdeStr && emisionStr && emisionStr < desdeStr) return false;
			}

			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			if (searchBy === 'comprobante') {
				return v.numero_comprobante.toLowerCase().includes(term);
			} else if (searchBy === 'cliente') {
				return v.cliente.toLowerCase().includes(term);
			} else if (searchBy === 'estado') {
				return (
					v.estado_validez.toLowerCase().includes(term) ||
					estadoSunatInfo(v.estado_sunat).label.toLowerCase().includes(term)
				);
			}

			return (
				v.numero_comprobante.toLowerCase().includes(term) ||
				v.cliente.toLowerCase().includes(term) ||
				v.estado_validez.toLowerCase().includes(term) ||
				estadoSunatInfo(v.estado_sunat).label.toLowerCase().includes(term)
			);
		});

		return [...filtrados].sort((a, b) => {
			const fechaA = new Date(a.fecha_de_emision).getTime();
			const fechaB = new Date(b.fecha_de_emision).getTime();
			return order === 'asc' ? fechaA - fechaB : fechaB - fechaA;
		});
	});

	async function handleExportFile() {
		const savedPath = await exportData(enviosFiltrados, columnasVisibles, 'envios_sunat');
		if (savedPath) {
			taxoLog.info(`Exportado exitosamente en: ${savedPath}`, 'sunat');
		}
	}

	async function handleDescargar(doc: Voucher, tipo: 'XML' | 'CDR') {
		try {
			const contenido = await invoke<number[]>('descargar_documento_sunat', {
				voucherId: doc.id,
				tipo
			});
			const nombreArchivo = `${doc.numero_comprobante.replace(/[^a-zA-Z0-9-]/g, '_')}_${tipo}.xml`;
			const filePath = await save({
				defaultPath: nombreArchivo,
				filters: [{ name: 'XML', extensions: ['xml', 'zip'] }]
			});
			if (filePath) {
				await writeFile(filePath, new Uint8Array(contenido));
				taxoLog.info(`Archivo ${tipo} guardado en: ${filePath}`, 'sunat');
			}
		} catch (e) {
			taxoLog.error(`Error al descargar ${tipo}: ${e}`, 'sunat');
		}
	}

	function formatCellValue(doc: Voucher, key: string): string {
		const val = (doc as any)[key];
		if (val === null || val === undefined) return '-';
		if (key === 'fecha_de_emision') {
			return toIsoFecha(String(val)) || String(val);
		}
		if (key === 'estado_sunat') {
			return estadoSunatInfo(doc.estado_sunat).label;
		}
		if (key === 'codigo_cdr') {
			const code = String(val).trim();
			if (!code) return '-';
			const estado = clasificarCodigoCdr(code);
			if (estado === ESTADO_SUNAT.ACEPTADO) return 'Aceptado';
			if (estado === ESTADO_SUNAT.OBSERVADO) return `Observado (${code})`;
			if (estado === ESTADO_SUNAT.EN_PROCESO) return 'En proceso';
			if (estado === ESTADO_SUNAT.RECHAZADO) return `Rechazado (${code})`;
			return code;
		}
		return String(val);
	}

	function cdrClass(codigo: string | null): string {
		if (!codigo) return 'text-neutral-500';
		const estado = clasificarCodigoCdr(codigo);
		if (estado === ESTADO_SUNAT.ACEPTADO) return 'text-emerald-400';
		if (estado === ESTADO_SUNAT.OBSERVADO) return 'text-orange-400';
		if (estado === ESTADO_SUNAT.EN_PROCESO) return 'text-sky-400';
		return 'text-red-400';
	}
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-1 text-sm">
	<!-- PRIMITIVA TOOLBAR -->
	<TableToolbar>
		{#snippet actions()}
			<button
				class="flex cursor-pointer gap-2 rounded-xl bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
			>
				<IconDatabaseImport size={20} />Importar
			</button>
			<button
				class="flex cursor-pointer items-center gap-2 rounded-xl bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
				onclick={handleExportFile}
			>
				<IconDatabaseExport size={20} />Exportar
			</button>
			<TableFilter bind:items={columnas} storageKey="envios_sunat" />
			<TableFilter
				label={order === 'asc' ? 'Creciente' : 'Decreciente'}
				{order}
				onOrderChange={(next) => {
					order = next;
				}}
			/>
		{/snippet}

		{#snippet filters()}
			<div class="flex items-end gap-2">
				<div class="w-40">
					<InputDate label="Desde la fecha:" bind:value={fechaDesde} />
				</div>
			</div>
			<div class="flex items-end gap-2">
				<div class="w-30">
					<Select placeholder="Buscar por:" options={SEARCH_OPTIONS} bind:value={searchBy} />
				</div>
				<Search
					bind:value={searchTerm}
					placeholder={searchBy === 'comprobante'
						? 'Buscar comprobante...'
						: searchBy === 'cliente'
							? 'Buscar cliente...'
							: searchBy === 'estado'
								? 'Buscar estado...'
								: 'Buscar en todos...'}
				/>
			</div>
		{/snippet}
	</TableToolbar>

	<!-- TABLA DE RESÚMENES -->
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
				{#snippet headDownload()}
					Descargar
				{/snippet}
				{@render headCell({ children: headDownload })}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if isLoading}
				<tr>
					{#snippet loadingState()}
						Cargando documentos SUNAT...
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-neutral-500',
						children: loadingState
					})}
				</tr>
			{:else if enviosFiltrados.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay documentos enviados a SUNAT.
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-neutral-500',
						children: emptyState
					})}
				</tr>
			{:else}
				{#each enviosFiltrados as doc, index (doc.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}
							{index + 1}
						{/snippet}
						{@render cell({ class: 'px-3 py-2 text-neutral-500', children: cellIndex })}
						{#each columnasVisibles as col (col.id)}
							{#snippet cellVal()}
								{formatCellValue(doc, col.key)}
							{/snippet}
							{@render cell({ children: cellVal })}
						{/each}
						{#snippet cellDownload()}
							<div class="flex items-center justify-center gap-2">
								<Hint text="Descargar XML">
									<button
										class="flex cursor-pointer items-center gap-1 rounded-sm border border-blue-500/40 px-2 py-0.5 text-blue-400 transition-colors hover:bg-blue-500/10"
										onclick={() => handleDescargar(doc, 'XML')}
									>
										<IconDownload size={14} />
										XML
									</button>
								</Hint>
								<Hint text="Descargar CDR">
									<button
										class="flex cursor-pointer items-center gap-1 rounded-sm border border-blue-500/40 px-2 py-0.5 text-blue-400 transition-colors hover:bg-blue-500/10 disabled:opacity-50"
										onclick={() => handleDescargar(doc, 'CDR')}
										disabled={!doc.codigo_cdr}
									>
										<IconDownload size={14} />
										CDR
									</button>
								</Hint>
							</div>
						{/snippet}
						{@render cell({ children: cellDownload })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>
