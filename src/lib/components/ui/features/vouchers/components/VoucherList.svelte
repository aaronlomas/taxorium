<script lang="ts">
	import { onMount } from 'svelte';
	// ICONOS
	import {
		IconDatabaseImport,
		IconDatabaseExport,
		IconEye,
		IconSend,
		IconDownload,
		IconCash,
		IconBan,
		IconNote
	} from '@tabler/icons-svelte';
	// PRIMITIVAS
	import Hint from '$lib/components/core/primitives/feedback/Hint.svelte';
	import TableFilter, {
		type CheckItem
	} from '$lib/components/core/primitives/data/TableFilter.svelte';
	import TableToolbar from '$lib/components/core/primitives/data/TableToolbar.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { VoucherPreviewModal } from '$lib/components/core/primitives';
	// MODALES MODULARIZADOS
	import VoucherDownloadModal from './VoucherDownloadModal.svelte';
	import VoucherCancelModal from './VoucherCancelModal.svelte';
	import VoucherPaymentModal from './VoucherPaymentModal.svelte';
	import NotaCreditoModal from '../notes/CreditNoteModal.svelte';
	import NotaDebitoModal from '../notes/DebitNoteModal.svelte';
	// SERVICIOS
	import { invoke } from '@tauri-apps/api/core';
	import { exportData } from '$lib/utilities/formats/export';
	import { taxoLog } from '$lib/features/taxoLog';
	import {
		voucherClient,
		clasificarCodigoCdr,
		esEstadoSunatValido,
		estadoSunatInfo,
		ESTADO_SUNAT,
		puedeEnviarASunat,
		type Voucher
	} from '$lib/features/vouchers';
	import { toIsoFecha } from '$lib/components/ui/features/vouchers/state/voucherContext';

	interface ColumnConfig extends CheckItem {
		key: keyof Voucher;
	}

	let {
		tipoComprobante = 'todos'
	}: {
		tipoComprobante?:
			'todos' | 'boleta' | 'factura' | 'nota_venta' | 'nota_credito' | 'nota_debito';
	} = $props();

	// Estado de la grilla y columnas visibles
	let columnas = $state<ColumnConfig[]>([
		{ id: 'fecha_de_emision', key: 'fecha_de_emision', label: 'Fecha de Emisión', checked: true },
		{ id: 'cliente', key: 'cliente', label: 'Cliente', checked: true },
		{ id: 'numero_comprobante', key: 'numero_comprobante', label: 'Número', checked: true },
		{ id: 'estado_validez', key: 'estado_validez', label: 'Estado', checked: true },
		{ id: 'estado_sunat', key: 'estado_sunat', label: 'Estado SUNAT', checked: true },
		{ id: 'estado_pago', key: 'estado_pago', label: 'Estado de Pago', checked: true },
		{ id: 'moneda', key: 'moneda', label: 'Moneda', checked: true },
		{ id: 'gravado', key: 'gravado', label: 'Gravado', checked: true },
		{ id: 'igv', key: 'igv', label: 'IGV', checked: true },
		{ id: 'total', key: 'total', label: 'Total', checked: true },
		{ id: 'monto_neto_pendiente', key: 'monto_neto_pendiente', label: 'Saldo', checked: true }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));

	// Dataset y filtros de la tabla
	let vouchers = $state<Voucher[]>([]);
	let isLoading = $state(true);
	let searchTerm = $state('');
	let searchBy = $state('');
	let order = $state<'asc' | 'desc'>('desc');

	// Modales por acción del comprobante
	let isPreviewOpen = $state(false);
	let previewVoucher = $state<Voucher | null>(null);

	let isDownloadOpen = $state(false);
	let downloadVoucher = $state<Voucher | null>(null);

	let isAnularOpen = $state(false);
	let anularVoucher = $state<Voucher | null>(null);

	let isNotaCreditoOpen = $state(false);
	let notaCreditoVoucher = $state<Voucher | null>(null);

	let isNotaDebitoOpen = $state(false);
	let notaDebitoVoucher = $state<Voucher | null>(null);

	let isPagoOpen = $state(false);
	let pagoVoucher = $state<Voucher | null>(null);

	let isEmitting = $state<number | null>(null);

	// Búsqueda por campo disponible
	const SEARCH_OPTIONS = [
		{ value: '', label: 'Todos' },
		{ value: 'cliente', label: 'Cliente' },
		{ value: 'numero_comprobante', label: 'Número' },
		{ value: 'estado', label: 'Estado' }
	];

	// Carga y refresco del listado
	async function reloadVouchers() {
		try {
			vouchers = await voucherClient.getVouchers();
		} catch (e) {
			const msg = e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e);
			taxoLog.error(`Error al cargar los comprobantes: ${msg}`, 'comprobantes');
		}
	}

	onMount(async () => {
		try {
			await reloadVouchers();
		} finally {
			isLoading = false;
		}
	});

	// Regla de clasificación por tipo de comprobante
	let vouchersFiltrados = $derived.by(() => {
		const filtrados = vouchers.filter((v) => {
			if (tipoComprobante !== 'todos') {
				const num = v.numero_comprobante?.toUpperCase() ?? '';
				const esNotaCredito = num.startsWith('FC') || num.startsWith('BC');
				const esNotaDebito = num.startsWith('FD') || num.startsWith('BD');
				const esNotaVenta =
					num.startsWith('NV') || (num.startsWith('N') && !esNotaCredito && !esNotaDebito);
				const esFactura = num.startsWith('F') && !esNotaCredito && !esNotaDebito;
				const esBoleta = num.startsWith('B') && !esNotaCredito && !esNotaDebito && !esNotaVenta;

				if (tipoComprobante === 'factura' && !esFactura) return false;
				if (tipoComprobante === 'boleta' && !esBoleta) return false;
				if (tipoComprobante === 'nota_venta' && !esNotaVenta) return false;
				if (tipoComprobante === 'nota_credito' && !esNotaCredito) return false;
				if (tipoComprobante === 'nota_debito' && !esNotaDebito) return false;
			}

			if (!searchTerm.trim()) return true;
			const term = searchTerm.toLowerCase();

			if (searchBy === 'cliente') {
				return v.cliente.toLowerCase().includes(term);
			} else if (searchBy === 'numero_comprobante') {
				return v.numero_comprobante.toLowerCase().includes(term);
			} else if (searchBy === 'estado') {
				return (
					v.estado_validez.toLowerCase().includes(term) ||
					v.estado_pago.toLowerCase().includes(term) ||
					estadoSunatInfo(v.estado_sunat).label.toLowerCase().includes(term)
				);
			}

			return (
				v.cliente.toLowerCase().includes(term) ||
				v.numero_comprobante.toLowerCase().includes(term) ||
				v.estado_validez.toLowerCase().includes(term) ||
				v.estado_pago.toLowerCase().includes(term) ||
				estadoSunatInfo(v.estado_sunat).label.toLowerCase().includes(term)
			);
		});

		return [...filtrados].sort((a, b) => {
			const fechaA = new Date(a.fecha_de_emision).getTime();
			const fechaB = new Date(b.fecha_de_emision).getTime();
			return order === 'asc' ? fechaA - fechaB : fechaB - fechaA;
		});
	});

	// Exportación y acciones del grid
	async function handleExportFile() {
		const savedPath = await exportData(vouchersFiltrados, columnasVisibles, 'comprobantes');
		if (savedPath) {
			taxoLog.info(`Exportado exitosamente en: ${savedPath}`, 'comprobantes');
		}
	}

	function handleConsultar(voucher: Voucher) {
		previewVoucher = voucher;
		isPreviewOpen = true;
	}

	function handleAbrirDescargas(voucher: Voucher) {
		downloadVoucher = voucher;
		isDownloadOpen = true;
	}

	/** Notas de crédito o débito: no se cobran ni se anulan con otra nota. */
	function esNotaCreditoODebito(voucher: Voucher): boolean {
		const num = voucher.numero_comprobante?.toUpperCase() ?? '';
		return (
			num.startsWith('FC') || num.startsWith('BC') || num.startsWith('FD') || num.startsWith('BD')
		);
	}

	function handleAbrirAnular(voucher: Voucher) {
		const num = voucher.numero_comprobante?.toUpperCase() ?? '';
		if (num.startsWith('NV') || num.startsWith('N')) {
			anularVoucher = voucher;
			isAnularOpen = true;
		} else if (num.startsWith('B') && !esNotaCreditoODebito(voucher)) {
			// Las boletas de venta ante SUNAT se anulan mediante Nota de Crédito
			notaCreditoVoucher = voucher;
			isNotaCreditoOpen = true;
		} else {
			// Facturas y notas de crédito/débito: Comunicación de Baja.
			// Las notas nunca se anulan emitiendo otra nota.
			anularVoucher = voucher;
			isAnularOpen = true;
		}
	}

	function handleAbrirPago(voucher: Voucher) {
		pagoVoucher = voucher;
		isPagoOpen = true;
	}

	async function handleEmitir(voucher: Voucher) {
		if (!puedeEnviarASunat(voucher.estado_sunat)) {
			taxoLog.warn('Este comprobante ya fue procesado por SUNAT.', 'comprobantes');
			return;
		}

		isEmitting = voucher.id;
		taxoLog.info(`Enviando comprobante ${voucher.numero_comprobante} a SUNAT...`, 'comprobantes');

		try {
			const res = (await invoke('enviar_a_sunat', {
				payload: {
					voucher_id: voucher.id
				}
			})) as { codigo?: string; descripcion?: string; observado?: boolean } | null;

			const estado = res?.observado ? ESTADO_SUNAT.OBSERVADO : clasificarCodigoCdr(res?.codigo);
			const descripcion = res?.descripcion ?? 'sin descripción';
			if (estado === ESTADO_SUNAT.RECHAZADO) {
				taxoLog.warn(
					`SUNAT rechazó el comprobante ${voucher.numero_comprobante}. CDR: ${descripcion}`,
					'comprobantes'
				);
			} else {
				taxoLog.info(
					`Comprobante ${estadoSunatInfo(estado).label.toLowerCase()} por SUNAT. CDR: ${descripcion}`,
					'comprobantes'
				);
			}

			await reloadVouchers();
		} catch (e) {
			taxoLog.error(`Error de SUNAT: ${e}`, 'comprobantes');
		} finally {
			isEmitting = null;
		}
	}

	// Formato visual de valores monetarios y fechas
	const CURRENCY_SYMBOL: Record<string, string> = {
		PEN: 'S/.',
		USD: '$',
		EUR: '€'
	};

	function formatCellValue(voucher: Voucher, key: keyof Voucher): string {
		const val = voucher[key];
		if (val === null || val === undefined) return '-';
		if (key === 'gravado' || key === 'igv' || key === 'total' || key === 'monto_neto_pendiente') {
			const num = typeof val === 'number' ? val : parseFloat(String(val));
			const symbol = CURRENCY_SYMBOL[voucher.moneda ?? 'PEN'] ?? 'S/.';
			return `${symbol} ${num.toFixed(2)}`;
		}
		if (key === 'fecha_de_emision') {
			return toIsoFecha(String(val)) || String(val);
		}
		if (key === 'moneda') {
			const labels: Record<string, string> = {
				PEN: 'Soles (S/.)',
				USD: 'Dólares ($)'
			};
			return labels[String(val)] ?? String(val);
		}
		return String(val);
	}

	// Estado visual para validación y pagos
	function estadoValidezClass(estado: Voucher['estado_validez']): string {
		switch (estado) {
			case 'aceptado':
				return 'text-emerald-400';
			case 'rechazado':
				return 'text-red-400';
			case 'anulado':
				return 'text-rose-400 line-through';
			default:
				return 'text-amber-400';
		}
	}

	function estadoPagoClass(estado: Voucher['estado_pago']): string {
		switch (estado) {
			case 'pagado':
				return 'text-emerald-400';
			case 'parcial':
				return 'text-sky-400';
			default:
				return 'text-amber-400';
		}
	}

	function estadoSunatClass(estado: number): string {
		switch (estadoSunatInfo(estado).codigo) {
			case ESTADO_SUNAT.ACEPTADO:
				return 'text-emerald-400';
			case ESTADO_SUNAT.OBSERVADO:
				return 'text-orange-400';
			case ESTADO_SUNAT.RECHAZADO:
				return 'text-red-400';
			case ESTADO_SUNAT.ANULADO:
				return 'text-neutral-400';
			case ESTADO_SUNAT.EN_PROCESO:
				return 'text-sky-400';
			default:
				return 'text-amber-400';
		}
	}
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-1 text-sm">
	<!-- PRIMITIVA TOOLBAR -->
	<TableToolbar>
		{#snippet actions()}
			<button
				class="flex cursor-pointer gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
			>
				<IconDatabaseImport size={20} />Importar
			</button>
			<button
				class="flex cursor-pointer gap-2 rounded-xl border border-brand-border bg-brand-bg-secondary px-3 py-1 hover:bg-brand-bg-hover"
				onclick={handleExportFile}
			>
				<IconDatabaseExport size={20} />Exportar
			</button>
			<TableFilter bind:items={columnas} storageKey="comprobantes" />
			<TableFilter
				label={order === 'asc' ? 'Creciente' : 'Decreciente'}
				{order}
				onOrderChange={(next) => {
					order = next;
				}}
			/>
		{/snippet}

		{#snippet filters()}
			<div class="w-30">
				<Select placeholder="Buscar por:" options={SEARCH_OPTIONS} bind:value={searchBy} />
			</div>
			<Search
				bind:value={searchTerm}
				placeholder={searchBy === 'cliente'
					? 'Buscar cliente...'
					: searchBy === 'numero_comprobante'
						? 'Buscar número...'
						: searchBy === 'estado'
							? 'Buscar estado...'
							: 'Buscar comprobante...'}
			/>
		{/snippet}
	</TableToolbar>

	<!-- TABLA DE COMPROBANTES -->
	<Table>
		{#snippet head()}
			<tr>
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
			{#if isLoading}
				<tr>
					{#snippet loadingState()}
						Cargando comprobantes...
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8',
						children: loadingState
					})}
				</tr>
			{:else if vouchersFiltrados.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay {tipoComprobante === 'boleta'
							? 'boletas de venta'
							: tipoComprobante === 'factura'
								? 'facturas'
								: tipoComprobante === 'nota_venta'
									? 'notas de venta'
									: tipoComprobante === 'nota_credito'
										? 'notas de crédito'
										: tipoComprobante === 'nota_debito'
											? 'notas de débito'
											: 'comprobantes'} registrados.
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-brand-text-secondary',
						children: emptyState
					})}
				</tr>
			{:else}
				{#each vouchersFiltrados as voucher, index (voucher.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}
							{index + 1}
						{/snippet}
						{@render cell({ class: 'px-3 py-2 text-neutral-500', children: cellIndex })}
						{#each columnasVisibles as col (col.id)}
							{#snippet cellVal()}
								{#if col.key === 'estado_validez'}
									<span class={estadoValidezClass(voucher.estado_validez)}>
										{voucher.estado_validez}
									</span>
								{:else if col.key === 'estado_sunat'}
									<span class={estadoSunatClass(voucher.estado_sunat)}>
										{estadoSunatInfo(voucher.estado_sunat).label}
									</span>
								{:else if col.key === 'estado_pago'}
									<span class={estadoPagoClass(voucher.estado_pago)}>
										{voucher.estado_pago}
									</span>
								{:else}
									{formatCellValue(voucher, col.key)}
								{/if}
							{/snippet}
							{@render cell({ children: cellVal })}
						{/each}
						{#snippet cellActions()}
							<div class="flex items-center justify-center gap-1.5">
								{#if puedeEnviarASunat(voucher.estado_sunat) && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('NV') && !voucher.numero_comprobante?.toUpperCase().startsWith('N')}
									<!-- Emisión a SUNAT: comprobantes pendientes o en proceso -->
									<Hint
										text={voucher.estado_sunat === ESTADO_SUNAT.EN_PROCESO
											? 'Reintentar envío a SUNAT'
											: 'Emitir a SUNAT'}
										side="left"
									>
										<button
											class="flex cursor-pointer items-center justify-center rounded-sm border border-emerald-500/40 p-1.5 text-emerald-400 transition-colors hover:bg-emerald-500/10 disabled:opacity-50"
											onclick={() => handleEmitir(voucher)}
											disabled={isEmitting === voucher.id ||
												(isAnularOpen && anularVoucher?.id === voucher.id)}
										>
											{#if isEmitting === voucher.id}
												<span
													class="inline-block size-3.5 animate-spin rounded-full border-2 border-emerald-400 border-t-transparent"
												></span>
											{:else}
												<IconSend size={15} />
											{/if}
										</button>
									</Hint>
								{:else if voucher.estado_validez !== 'anulado' && (esEstadoSunatValido(voucher.estado_sunat) || voucher.numero_comprobante
											?.toUpperCase()
											.startsWith('NV') || voucher.numero_comprobante
											?.toUpperCase()
											.startsWith('N'))}
									<!-- Anulación: comprobantes ya emitidos o notas de venta -->
									<Hint text="Anular" align="end" side="top">
										<button
											class="flex cursor-pointer items-center justify-center rounded-sm border border-rose-500/40 p-1.5 text-rose-400 transition-colors hover:bg-rose-500/10 disabled:opacity-50"
											onclick={() => handleAbrirAnular(voucher)}
											disabled={isEmitting === voucher.id}
										>
											<IconBan size={15} />
										</button>
									</Hint>
								{/if}
								{#if esEstadoSunatValido(voucher.estado_sunat) && voucher.estado_validez !== 'anulado' && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('NV') && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('N') && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('FC') && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('BC') && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('FD') && !voucher.numero_comprobante
										?.toUpperCase()
										.startsWith('BD')}
									<!-- Nota de débito: solo para comprobantes emitidos y no anulados -->
									<Hint text="Nota de Débito" align="end" side="top">
										<button
											class="flex cursor-pointer items-center justify-center rounded-sm border border-amber-500/40 p-1.5 text-amber-400 transition-colors hover:bg-amber-500/10 disabled:opacity-50"
											onclick={() => {
												notaDebitoVoucher = voucher;
												isNotaDebitoOpen = true;
											}}
											disabled={isEmitting === voucher.id}
										>
											<IconNote size={15} />
										</button>
									</Hint>
								{/if}
								{#if voucher.estado_validez !== 'anulado' && !esNotaCreditoODebito(voucher)}
									<!-- Cobranza: registrar pagos o cuotas del comprobante -->
									<Hint text="Pagos / Cobranzas" align="end" side="top">
										<button
											class="flex cursor-pointer items-center justify-center rounded-sm border p-1.5 transition-colors disabled:opacity-50 {voucher.estado_pago ===
											'pagado'
												? 'border-emerald-500/40 text-emerald-400 hover:bg-emerald-500/10'
												: 'border-amber-500/40 text-amber-400 hover:bg-amber-500/10'}"
											onclick={() => handleAbrirPago(voucher)}
											disabled={isEmitting === voucher.id}
										>
											<IconCash size={15} />
										</button>
									</Hint>
								{/if}
								<!-- Consulta rápida del comprobante -->
								<Hint text="Ver comprobante" align="end" side="top">
									<button
										class="flex cursor-pointer items-center justify-center rounded-sm border border-blue-500/40 p-1.5 text-blue-400 transition-colors hover:bg-blue-500/10 disabled:opacity-50"
										onclick={() => handleConsultar(voucher)}
										disabled={isEmitting === voucher.id}
									>
										<IconEye size={15} />
									</button>
								</Hint>
								<!-- Descarga de documentos relacionados -->
								<Hint text="Descargar" align="end" side="top">
									<button
										class="flex cursor-pointer items-center justify-center rounded-sm border border-purple-500/40 p-1.5 text-purple-400 transition-colors hover:bg-purple-500/10 disabled:opacity-50"
										onclick={() => handleAbrirDescargas(voucher)}
										disabled={isEmitting === voucher.id}
									>
										<IconDownload size={15} />
									</button>
								</Hint>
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

<!-- Modal de Anulación -->
<VoucherCancelModal
	bind:isOpen={isAnularOpen}
	voucher={anularVoucher}
	onClose={() => (isAnularOpen = false)}
	onSuccess={reloadVouchers}
	onSwitchToNotaCredito={() => {
		notaCreditoVoucher = anularVoucher;
		isNotaCreditoOpen = true;
	}}
/>

<!-- Modal de Nota de Crédito Electrónica (Anulación oficial SUNAT para Boletas) -->
<NotaCreditoModal
	bind:isOpen={isNotaCreditoOpen}
	voucher={notaCreditoVoucher}
	onClose={() => (isNotaCreditoOpen = false)}
	onSuccess={reloadVouchers}
/>

<!-- Modal de Nota de Débito Electrónica -->
<NotaDebitoModal
	bind:isOpen={isNotaDebitoOpen}
	voucher={notaDebitoVoucher}
	onClose={() => (isNotaDebitoOpen = false)}
	onSuccess={reloadVouchers}
/>

<!-- Modal de Cobranza (registrar abonos y cuotas) -->
<VoucherPaymentModal
	bind:isOpen={isPagoOpen}
	voucher={pagoVoucher}
	onClose={() => (isPagoOpen = false)}
	onSuccess={reloadVouchers}
/>

<!-- Modal de Descargas (Tarea 2 de tasks.md: PDF A4/Ticket, XML, CDR) -->
<VoucherDownloadModal
	bind:isOpen={isDownloadOpen}
	voucher={downloadVoucher}
	onClose={() => (isDownloadOpen = false)}
/>

<!-- Modal de Vista Previa / Consulta de Comprobante -->
<VoucherPreviewModal
	bind:isOpen={isPreviewOpen}
	voucher={previewVoucher}
	onClose={() => {
		isPreviewOpen = false;
	}}
/>
