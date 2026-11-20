<script lang="ts">
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { IconDots, IconPrinter, IconTrash } from '@tabler/icons-svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Table, { cell, headCell, row } from '$lib/components/core/primitives/data/Table.svelte';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Dropdown from '$lib/components/core/primitives/navigation/dropdown/Dropdown.svelte';
	import DropdownDivider from '$lib/components/core/primitives/navigation/dropdown/DropdownDivider.svelte';
	import DropdownItem from '$lib/components/core/primitives/navigation/dropdown/DropdownItem.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import { draftsStore } from '$lib/core/drafts';
	import type { Borrador } from '$lib/core/drafts/types';
	import { fechaCorta, formatearMonto, varianteEstado, varianteTipo } from './opciones';

	interface Props {
		isOpen: boolean;
		borrador: Borrador | null;
		onClose: () => void;
		onImprimir?: (borrador: Borrador) => void;
	}

	let { isOpen = $bindable(), borrador: borradorInicial, onClose, onImprimir }: Props = $props();

	const borrador = $derived(
		borradorInicial && $draftsStore.selected?.id === borradorInicial.id
			? $draftsStore.selected
			: borradorInicial
	);

	async function cambiarEstado(nuevoEstado: 'aprobado' | 'rechazado' | 'anulado') {
		if (!borrador) return;
		await draftsStore.actualizar(borrador.id, { estado: nuevoEstado });
	}

	async function eliminar() {
		if (!borrador) return;
		const confirmado = await tauriConfirm(`¿Desea eliminar el borrador ${borrador.numero}?`, {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (!confirmado) return;

		const eliminado = await draftsStore.eliminar(borrador.id);
		if (eliminado) onClose();
	}
</script>

<Modal {isOpen} {onClose} title={`Detalle: ${borrador?.numero ?? ''}`} variant="default">
	<div class="flex min-h-0 flex-1 flex-col">
		<Scroll
			orientation="vertical"
			class="min-h-0 flex-1"
			contentClass="flex flex-col gap-3 px-2 py-2"
		>
			<div class="grid grid-cols-2 gap-3 rounded border border-brand-border p-3 sm:grid-cols-4">
				<div class="flex flex-col gap-1">
					<span class="text-xs text-brand-text-secondary">Tipo</span>
					{#if borrador}
						<Badge variant={varianteTipo(borrador.tipo)}>{borrador.tipo.toUpperCase()}</Badge>
					{/if}
				</div>
				<div class="flex flex-col gap-1">
					<span class="text-xs text-brand-text-secondary">Estado</span>
					{#if borrador}
						<Badge variant={varianteEstado(borrador.estado)}>{borrador.estado.toUpperCase()}</Badge>
					{/if}
				</div>
				<div class="flex flex-col gap-1">
					<span class="text-xs text-brand-text-secondary">Emisión</span>
					<span class="text-xs text-brand-text-primary">{fechaCorta(borrador?.fecha_emision)}</span>
				</div>
				<div class="flex flex-col gap-1">
					<span class="text-xs text-brand-text-secondary">Vencimiento</span>
					<span class="text-xs text-brand-text-primary">
						{fechaCorta(borrador?.fecha_vencimiento)}
					</span>
				</div>
			</div>

			<section class="rounded border border-brand-border p-3">
				<h4 class="pb-2 text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
					Información del cliente
				</h4>
				<div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
					<div>
						<span class="text-xs text-brand-text-secondary">Nombre:</span>
						<span class="ml-1 font-medium text-brand-text-primary">
							{borrador?.cliente_nombre ?? '-'}
						</span>
					</div>
					<div>
						<span class="text-xs text-brand-text-secondary">Documento:</span>
						<span class="ml-1 text-brand-text-primary">
							{borrador?.cliente_num_doc || 'Sin documento'}
						</span>
					</div>
					{#if borrador?.cliente_direccion}
						<div class="sm:col-span-2">
							<span class="text-xs text-brand-text-secondary">Dirección:</span>
							<span class="ml-1 text-brand-text-primary">{borrador.cliente_direccion}</span>
						</div>
					{/if}
				</div>
			</section>

			<section class="rounded border border-brand-border p-3">
				<h4 class="pb-2 text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
					Líneas del documento
				</h4>
				<Table>
					{#snippet head()}
						<tr>
							{#snippet hDescripcion()}Descripción{/snippet}
							{@render headCell({ children: hDescripcion })}
							{#snippet hUnidad()}Unidad{/snippet}
							{@render headCell({ children: hUnidad })}
							{#snippet hCantidad()}Cantidad{/snippet}
							{@render headCell({ children: hCantidad })}
							{#snippet hPrecio()}P. unitario{/snippet}
							{@render headCell({ children: hPrecio })}
							{#snippet hTotal()}Total{/snippet}
							{@render headCell({ children: hTotal })}
						</tr>
					{/snippet}
					{#snippet body()}
						{#if borrador?.detalles?.length}
							{#each borrador.detalles as detalle (detalle.id)}
								{#snippet fila()}
									{#snippet cDescripcion()}{detalle.descripcion}{/snippet}
									{@render cell({ children: cDescripcion, class: 'text-left' })}
									{#snippet cUnidad()}
										<span class="text-brand-text-secondary">{detalle.codigo_unidad}</span>
									{/snippet}
									{@render cell({ children: cUnidad })}
									{#snippet cCantidad()}<span class="font-mono">{detalle.cantidad}</span>{/snippet}
									{@render cell({ children: cCantidad, class: 'text-right' })}
									{#snippet cPrecio()}
										<span class="font-mono">{formatearMonto(detalle.precio_unitario)}</span>
									{/snippet}
									{@render cell({ children: cPrecio, class: 'text-right' })}
									{#snippet cTotal()}<span class="font-mono font-semibold"
											>{formatearMonto(detalle.total)}</span
										>{/snippet}
									{@render cell({ children: cTotal, class: 'text-right' })}
								{/snippet}
								{@render row({ children: fila })}
							{/each}
						{:else}
							<tr>
								{#snippet mensaje()}
									Cargando líneas del documento...
								{/snippet}
								{@render cell({ children: mensaje, colspan: 5, class: 'py-4' })}
							</tr>
						{/if}
					{/snippet}
				</Table>

				<div class="grid grid-cols-1 gap-2 border-t border-brand-border pt-3 sm:grid-cols-3">
					<div class="flex items-center justify-between gap-2 text-xs text-brand-text-secondary">
						<span>Gravado</span>
						<Badge variant="info">{formatearMonto(borrador?.gravado ?? 0)}</Badge>
					</div>
					<div class="flex items-center justify-between gap-2 text-xs text-brand-text-secondary">
						<span>IGV</span>
						<Badge variant="warning">{formatearMonto(borrador?.igv ?? 0)}</Badge>
					</div>
					<div
						class="flex items-center justify-between gap-2 text-sm font-bold text-brand-text-primary"
					>
						<span>Total</span>
						<Badge variant="success">{formatearMonto(borrador?.total ?? 0)}</Badge>
					</div>
				</div>
			</section>

			{#if borrador?.observaciones}
				<section class="rounded border border-brand-border p-2 text-xs text-brand-text-secondary">
					<span class="font-semibold text-brand-text-primary">Observaciones:</span>
					{borrador.observaciones}
				</section>
			{/if}
		</Scroll>

		<div
			class="flex shrink-0 flex-wrap items-center justify-between gap-2 border-t border-brand-border p-2"
		>
			<div class="flex items-center gap-2">
				{#if borrador && borrador.estado !== 'convertido'}
					<Dropdown
						side="top"
						align="start"
						aria-label="Acciones del borrador"
						class="flex cursor-pointer items-center gap-2 rounded border border-brand-border bg-brand-bg-secondary px-3 py-1 text-xs hover:bg-brand-bg-hover"
						menuClass="w-48 rounded-md"
					>
						{#snippet trigger()}
							<IconDots size={16} />
							Acciones
						{/snippet}
						{#snippet menu()}
							<DropdownItem
								disabled={borrador.estado !== 'pendiente'}
								onclick={() => cambiarEstado('aprobado')}
							>
								Aprobar
							</DropdownItem>
							<DropdownItem
								disabled={borrador.estado !== 'pendiente'}
								onclick={() => cambiarEstado('rechazado')}
							>
								Rechazar
							</DropdownItem>
							<DropdownItem
								disabled={borrador.estado === 'anulado'}
								onclick={() => cambiarEstado('anulado')}
							>
								Anular
							</DropdownItem>
							<DropdownDivider />
							<DropdownItem variant="danger" onclick={eliminar}>
								<IconTrash size={14} />
								Eliminar
							</DropdownItem>
						{/snippet}
					</Dropdown>
				{/if}
			</div>

			<div class="flex items-center gap-2">
				{#if borrador && onImprimir}
					<Button
						variant="secondary"
						size="sm"
						onclick={() => onImprimir(borrador)}
					>
						<IconPrinter size={14} class="mr-1.5" />
						Imprimir / Comprobante
					</Button>
				{/if}
				<Button variant="outline" size="sm" onclick={onClose}>Cerrar</Button>
			</div>
		</div>
	</div>
</Modal>
