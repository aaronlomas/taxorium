<script lang="ts">
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import Notifier from '$lib/components/core/primitives/feedback/Notifier.svelte';
	import { VoucherPreviewModal } from '$lib/components/core/primitives';
	import { draftsStore } from '$lib/core/drafts';
	import type { Borrador, BorradorEstado, BorradorTipo } from '$lib/core/drafts/types';
	import type { PrintableInvoiceData } from '$lib/components/ui/features/print/invoice/invoiceTypes';
	import DraftsControls from './DraftsControls.svelte';
	import DraftsTable from './DraftsTable.svelte';
	import DraftModal from './DraftModal.svelte';
	import DraftDetailModal from './DraftDetailModal.svelte';
	import { borradorToPrintable } from './borradorToPrintable';

	type BusquedaPor = 'todos' | 'numero' | 'cliente' | 'documento';
	type Orden = 'asc' | 'desc';

	let columnas = $state<CheckItem[]>([
		{ id: 'numero', label: 'Número', checked: true },
		{ id: 'tipo', label: 'Tipo', checked: true },
		{ id: 'cliente', label: 'Cliente', checked: true },
		{ id: 'fecha_emision', label: 'Emisión', checked: true },
		{ id: 'fecha_vencimiento', label: 'Vencimiento', checked: true },
		{ id: 'total', label: 'Total', checked: true },
		{ id: 'estado', label: 'Estado', checked: true }
	]);
	let busqueda = $state('');
	let busquedaPor = $state<BusquedaPor>('todos');
	let filtroTipo = $state<BorradorTipo | 'todos'>('todos');
	let filtroEstado = $state<BorradorEstado | 'todos'>('todos');
	let orden = $state<Orden>('asc');
	let modalCrearAbierto = $state(false);
	let modalDetalleAbierto = $state(false);
	let modalImpresionAbierto = $state(false);
	let borradorSeleccionado = $state<Borrador | null>(null);
	let comprobantePrintable = $state<PrintableInvoiceData | null>(null);
	let formatoPapel = $state<'a4' | 'ticket80mm'>('a4');

	const itemsFiltrados = $derived.by(() => {
		const termino = busqueda.trim().toLowerCase();
		const filtrados = $draftsStore.items.filter((item) => {
			if (!termino) return true;

			const campos: Record<BusquedaPor, string> = {
				todos: `${item.numero} ${item.cliente_nombre} ${item.cliente_num_doc ?? ''}`,
				numero: item.numero,
				cliente: item.cliente_nombre,
				documento: item.cliente_num_doc ?? ''
			};

			return campos[busquedaPor].toLowerCase().includes(termino);
		});

		return [...filtrados].sort((a, b) => {
			const comparacion = `${a.fecha_emision} ${a.numero}`.localeCompare(
				`${b.fecha_emision} ${b.numero}`,
				'es'
			);
			return orden === 'asc' ? comparacion : -comparacion;
		});
	});

	function refrescar() {
		const tipo = filtroTipo === 'todos' ? undefined : filtroTipo;
		const estado = filtroEstado === 'todos' ? undefined : filtroEstado;
		return draftsStore.cargar(tipo, estado);
	}

	$effect(() => {
		void refrescar();
	});

	async function abrirDetalle(item: Borrador) {
		borradorSeleccionado = item;
		modalDetalleAbierto = true;
		await draftsStore.seleccionar(item.id);
	}

	async function abrirImpresion(item: Borrador) {
		try {
			comprobantePrintable = await borradorToPrintable(item, formatoPapel);
			modalImpresionAbierto = true;
		} catch (err) {
			console.error('Error al generar comprobante de borrador:', err);
		}
	}

	async function aprobar(item: Borrador) {
		await draftsStore.actualizar(item.id, { estado: 'aprobado' });
	}

	async function eliminar(item: Borrador) {
		const confirmado = await tauriConfirm(`¿Desea eliminar el documento ${item.numero}?`, {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (confirmado) {
			await draftsStore.eliminar(item.id);
		}
	}
</script>

<div class="grid h-full min-h-0 grid-rows-[auto_1fr] gap-1 bg-brand-bg-secondary">
	<DraftsControls
		bind:columnas
		bind:busqueda
		bind:busquedaPor
		bind:filtroTipo
		bind:filtroEstado
		bind:orden
		loading={$draftsStore.loading}
		onNuevo={() => (modalCrearAbierto = true)}
		onRefrescar={() => void refrescar()}
	/>

	<DraftsTable
		items={itemsFiltrados}
		{columnas}
		loading={$draftsStore.loading}
		onVer={abrirDetalle}
		onAprobar={aprobar}
		onEliminar={eliminar}
		onImprimir={abrirImpresion}
	/>
</div>

<Notifier
	isOpen={Boolean($draftsStore.error)}
	title="No se pudo completar la operación"
	tone="danger"
	onClose={() => draftsStore.limpiarError()}
>
	{$draftsStore.error}
</Notifier>

<DraftModal bind:isOpen={modalCrearAbierto} onClose={() => (modalCrearAbierto = false)} />

<DraftDetailModal
	bind:isOpen={modalDetalleAbierto}
	borrador={borradorSeleccionado}
	onClose={() => (modalDetalleAbierto = false)}
	onImprimir={abrirImpresion}
/>

<VoucherPreviewModal
	bind:isOpen={modalImpresionAbierto}
	printable={comprobantePrintable}
	paperFormat={formatoPapel}
	viewOnly={true}
	onClose={() => {
		modalImpresionAbierto = false;
	}}
/>
