<script lang="ts">
	import { onMount } from 'svelte';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { IconTrash } from '@tabler/icons-svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';
	import type { CheckItem } from '$lib/components/core/primitives/data/TableFilter.svelte';
	import CashSessionsControls from './CashSessionsControls.svelte';
	import { sesionesCajaStore, type CajaSesion } from '$lib/features/cash';
	import { taxoLog } from '$lib/features/taxoLog';
	import { exportData } from '$lib/utilities/formats/export';

	interface ColumnConfig extends CheckItem {
		key: keyof CajaSesion;
	}

	let columnas = $state<ColumnConfig[]>([
		{ id: 'id', key: 'id', label: 'Sesión', checked: true },
		{ id: 'nombre', key: 'nombre', label: 'Caja', checked: true },
		{ id: 'vendedor_nombre', key: 'vendedor_nombre', label: 'Vendedor', checked: true },
		{ id: 'fecha_apertura', key: 'fecha_apertura', label: 'Apertura', checked: true },
		{ id: 'fecha_cierre', key: 'fecha_cierre', label: 'Cierre', checked: true },
		{ id: 'estado', key: 'estado', label: 'Estado', checked: true },
		{ id: 'monto_apertura', key: 'monto_apertura', label: 'Monto Apertura', checked: true },
		{ id: 'total_ventas', key: 'total_ventas', label: 'Ventas', checked: true },
		{
			id: 'total_ingresos',
			key: 'total_ingresos',
			label: 'Ingresos',
			checked: false
		},
		{ id: 'total_egresos', key: 'total_egresos', label: 'Egresos', checked: false },
		{
			id: 'saldo_actual_efectivo',
			key: 'saldo_actual_efectivo',
			label: 'Saldo Efectivo',
			checked: true
		},
		{
			id: 'diferencia_efectivo',
			key: 'diferencia_efectivo',
			label: 'Diferencia',
			checked: true
		},
		{
			id: 'monto_cierre_efectivo',
			key: 'monto_cierre_efectivo',
			label: 'Cierre Efectivo',
			checked: false
		},
		{
			id: 'monto_esperado_efectivo',
			key: 'monto_esperado_efectivo',
			label: 'Esperado Efectivo',
			checked: false
		},
		{
			id: 'total_ventas_efectivo',
			key: 'total_ventas_efectivo',
			label: 'Ventas Efectivo',
			checked: false
		},
		{
			id: 'total_ventas_tarjeta',
			key: 'total_ventas_tarjeta',
			label: 'Ventas Tarjeta',
			checked: false
		},
		{
			id: 'total_ventas_billetera',
			key: 'total_ventas_billetera',
			label: 'Ventas Billetera',
			checked: false
		},
		{
			id: 'total_ventas_transferencia',
			key: 'total_ventas_transferencia',
			label: 'Ventas Transferencia',
			checked: false
		},
		{
			id: 'total_ingresos_manuales',
			key: 'total_ingresos_manuales',
			label: 'Ingresos Manuales',
			checked: false
		},
		{
			id: 'total_egresos_manuales',
			key: 'total_egresos_manuales',
			label: 'Egresos Manuales',
			checked: false
		},
		{ id: 'nota_apertura', key: 'nota_apertura', label: 'Nota Apertura', checked: false },
		{ id: 'nota_cierre', key: 'nota_cierre', label: 'Nota Cierre', checked: false }
	]);

	let columnasVisibles = $derived(columnas.filter((c) => c.checked));
	let searchTerm = $state('');
	let fechaInicio = $state('');
	let fechaFin = $state('');
	let order = $state<'asc' | 'desc'>('desc');

	onMount(() => {
		cargar();
	});

	function cargar(inicio?: string, fin?: string) {
		const desde = inicio ?? fechaInicio;
		const hasta = fin ?? fechaFin;
		sesionesCajaStore.load(desde || undefined, hasta || undefined).catch((e) => {
			taxoLog.error(e instanceof Error ? e.message : String(e), 'cajas');
		});
	}

	let sesionesFiltradas = $derived.by(() => {
		const filtradas = $sesionesCajaStore.filter((s) => {
			const term = searchTerm.trim().toLowerCase();
			if (!term) return true;
			return (
				s.nombre.toLowerCase().includes(term) ||
				s.vendedor_nombre.toLowerCase().includes(term) ||
				s.estado.toLowerCase().includes(term) ||
				s.fecha_apertura.toLowerCase().includes(term) ||
				(s.fecha_cierre ?? '').toLowerCase().includes(term)
			);
		});

		return [...filtradas].sort((a, b) => {
			const fechaA = new Date(a.fecha_apertura).getTime();
			const fechaB = new Date(b.fecha_apertura).getTime();
			return order === 'asc' ? fechaA - fechaB : fechaB - fechaA;
		});
	});

	const CAMPOS_MONEDA = new Set<keyof CajaSesion>([
		'monto_apertura',
		'monto_cierre_efectivo',
		'monto_esperado_efectivo',
		'diferencia_efectivo',
		'total_ventas_efectivo',
		'total_ventas_tarjeta',
		'total_ventas_billetera',
		'total_ventas_transferencia',
		'total_ingresos_manuales',
		'total_egresos_manuales',
		'total_ventas',
		'total_ingresos',
		'total_egresos',
		'saldo_actual_efectivo'
	]);

	function soles(val: number | null | undefined): string {
		if (val === null || val === undefined) return '-';
		return `S/ ${val.toLocaleString('es-PE', {
			minimumFractionDigits: 2,
			maximumFractionDigits: 2
		})}`;
	}

	function formatFecha(val: string | null | undefined): string {
		if (!val) return '-';
		const [fecha, hora] = val.split(' ');
		const [anio, mes, dia] = fecha.split('-');
		if (!anio || !mes || !dia) return val;
		const base = `${dia}/${mes}/${anio}`;
		return hora ? `${base} ${hora.slice(0, 5)}` : base;
	}

	function formatCellValue(sesion: CajaSesion, key: keyof CajaSesion): string {
		const val = sesion[key];
		if (val === null || val === undefined) return '-';
		if (key === 'estado') return val === 'abierta' ? 'Abierta' : 'Cerrada';
		if (key === 'fecha_apertura' || key === 'fecha_cierre') return formatFecha(String(val));
		if (CAMPOS_MONEDA.has(key)) return soles(Number(val));
		return String(val);
	}

	async function handleExport() {
		const datos = sesionesFiltradas.map((sesion) => {
			const fila: Record<string, unknown> = {};
			for (const col of columnasVisibles) {
				fila[col.key] = formatCellValue(sesion, col.key);
			}
			return fila;
		});
		const path = await exportData(
			datos,
			columnasVisibles.map((c) => ({ key: c.key, label: c.label })),
			'sesiones_caja'
		);
		if (path) taxoLog.info(`Sesiones de caja exportadas: ${path}`, 'cajas');
	}

	async function handleDelete(sesion: CajaSesion) {
		if (sesion.estado === 'abierta') {
			taxoLog.error('No se puede eliminar una sesión de caja abierta.', 'cajas');
			return;
		}
		const confirmed = await tauriConfirm(
			`¿Eliminar la sesión #${sesion.id} de "${sesion.nombre}"? También se eliminarán sus movimientos.`,
			{ title: 'Taxorium', kind: 'warning' }
		);
		if (!confirmed) return;
		try {
			await sesionesCajaStore.remove(sesion.id);
			taxoLog.info(`Sesión de caja #${sesion.id} eliminada`, 'cajas');
		} catch (e) {
			taxoLog.error(e instanceof Error ? e.message : String(e), 'cajas');
		}
	}
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-1 text-sm">
	<CashSessionsControls
		bind:columnas
		bind:searchTerm
		bind:fechaInicio
		bind:fechaFin
		bind:order
		onReload={cargar}
		onExport={handleExport}
	/>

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
			{#if sesionesFiltradas.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay sesiones de caja registradas.
					{/snippet}
					{@render cell({
						colspan: columnasVisibles.length + 2,
						class: 'py-8 text-neutral-500',
						children: emptyState
					})}
				</tr>
			{:else}
				{#each sesionesFiltradas as sesion, index (sesion.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}
							{index + 1}
						{/snippet}
						{@render cell({ class: 'px-3 py-2 text-neutral-500', children: cellIndex })}
						{#each columnasVisibles as col (col.id)}
							{#snippet cellVal()}
								{#if col.key === 'estado'}
									<Badge variant={sesion.estado === 'abierta' ? 'success' : 'basic'}>
										{formatCellValue(sesion, col.key)}
									</Badge>
								{:else}
									{formatCellValue(sesion, col.key)}
								{/if}
							{/snippet}
							{@render cell({ children: cellVal })}
						{/each}
						{#snippet cellActions()}
							<div class="flex items-center justify-center gap-2">
								<button
									class="cursor-pointer transition-colors hover:text-red-400 disabled:cursor-not-allowed disabled:opacity-30 disabled:hover:text-neutral-400"
									onclick={() => handleDelete(sesion)}
									disabled={sesion.estado === 'abierta'}
									title={sesion.estado === 'abierta'
										? 'Cierre la sesión antes de eliminarla'
										: 'Eliminar sesión'}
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
