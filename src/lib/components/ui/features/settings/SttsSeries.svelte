<script lang="ts">
	import { onMount } from 'svelte';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { IconEdit, IconPlus, IconRefresh, IconTrash } from '@tabler/icons-svelte';

	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { Hint } from '$lib/components/core/primitives/data';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';

	import {
		catalogoClient,
		catalogoStore,
		tiposComprobanteOptions,
		type CreateSeriePayload,
		type Serie
	} from '$lib/features/catalogos';
	import { taxoLog } from '$lib/features/taxoLog';

	let isModalOpen = $state(false);
	let editing = $state<Serie | null>(null);
	let guardando = $state(false);
	let error = $state('');

	// Formulario
	let tipoDocumento = $state('01');
	let codigo = $state('');
	let descripcion = $state('');
	let numeroActual = $state(1);
	let activo = $state(true);

	let series = $derived($catalogoStore.series);

	onMount(() => {
		catalogoStore.load();
	});

	$effect(() => {
		if (!isModalOpen) return;

		if (editing) {
			tipoDocumento = editing.tipo_documento;
			codigo = editing.codigo;
			descripcion = editing.descripcion ?? '';
			numeroActual = editing.numero_actual;
			activo = editing.activo;
		} else {
			tipoDocumento = '01';
			codigo = '';
			descripcion = '';
			numeroActual = 1;
			activo = true;
		}
		error = '';
	});

	function tipoLabel(codigoTipo: string): string {
		return $tiposComprobanteOptions.find((t) => t.value === codigoTipo)?.label ?? codigoTipo;
	}

	function formatearCorrelativo(numero: number): string {
		return String(numero).padStart(8, '0');
	}

	/** Mismas reglas de prefijo que valida el backend (SUNAT). */
	function prefijoValido(codigoSerie: string, tipo: string): boolean {
		const c = codigoSerie.trim().toUpperCase();
		if (c.length !== 4) return false;

		switch (tipo) {
			case '01':
				return c.startsWith('F') || c === 'E001';
			case '03':
				return c.startsWith('B') || c === 'EB01';
			case '07':
			case '08':
				return c.startsWith('F') || c.startsWith('B');
			default:
				return false;
		}
	}

	function handleAdd() {
		editing = null;
		isModalOpen = true;
	}

	function handleEdit(serie: Serie) {
		editing = serie;
		isModalOpen = true;
	}

	function handleClose() {
		isModalOpen = false;
		editing = null;
		error = '';
	}

	function onCodigoInput(event: Event) {
		const target = event.target as HTMLInputElement;
		codigo = target.value
			.replace(/[^a-zA-Z0-9]/g, '')
			.toUpperCase()
			.slice(0, 4);
		target.value = codigo;
	}

	async function handleSubmit() {
		const codigoLimpio = codigo.trim().toUpperCase();

		if (!prefijoValido(codigoLimpio, tipoDocumento)) {
			error =
				'El código de serie no es válido para el tipo de comprobante. Usa 4 caracteres con el prefijo correcto (F/B/E).';
			return;
		}

		if (Number(numeroActual) < 1) {
			error = 'El próximo correlativo debe ser mayor o igual a 1.';
			return;
		}

		// Bajar el correlativo puede duplicar números ya emitidos con esa serie.
		if (editing && Number(numeroActual) < editing.numero_actual) {
			const continuar = await tauriConfirm(
				`El próximo correlativo (${Number(numeroActual)}) es menor que el actual (${editing.numero_actual}).\n\nEsto puede duplicar comprobantes ya emitidos con la serie ${editing.codigo}. ¿Deseas continuar?`,
				{ title: 'Taxorium', kind: 'warning' }
			);
			if (!continuar) return;
		}

		const payload: CreateSeriePayload = {
			codigo: codigoLimpio,
			tipo_documento: tipoDocumento,
			descripcion: descripcion.trim(),
			numero_actual: Number(numeroActual),
			activo
		};

		guardando = true;
		error = '';

		try {
			if (editing) {
				await catalogoClient.updateSerie(editing.id, payload);
				taxoLog.info(`Serie '${payload.codigo}' actualizada`, 'catalogos');
			} else {
				await catalogoClient.createSerie(payload);
				taxoLog.info(`Serie '${payload.codigo}' creada`, 'catalogos');
			}

			await catalogoStore.refreshSeries();
			handleClose();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'Error al guardar la serie');
			error = msg;
			taxoLog.error(msg, 'catalogos');
		} finally {
			guardando = false;
		}
	}

	async function handleDelete(serie: Serie) {
		const confirmed = await tauriConfirm(
			`¿Desactivar la serie "${serie.codigo}"?\n\nDejará de aparecer en los selectores de comprobantes, pero su historial se conserva.`,
			{ title: 'Taxorium', kind: 'warning' }
		);
		if (!confirmed) return;

		try {
			await catalogoClient.deleteSerie(serie.id);
			taxoLog.info(`Serie '${serie.codigo}' desactivada`, 'catalogos');
			await catalogoStore.refreshSeries();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'Error al desactivar la serie');
			taxoLog.error(msg, 'catalogos');
		}
	}

	async function handleReactivate(serie: Serie) {
		try {
			await catalogoClient.updateSerie(serie.id, {
				codigo: serie.codigo,
				tipo_documento: serie.tipo_documento,
				descripcion: serie.descripcion ?? '',
				numero_actual: serie.numero_actual,
				activo: true
			});
			taxoLog.info(`Serie '${serie.codigo}' reactivada`, 'catalogos');
			await catalogoStore.refreshSeries();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'Error al reactivar la serie');
			taxoLog.error(msg, 'catalogos');
		}
	}
</script>

<div class="flex flex-col gap-2 bg-brand-bg-secondary p-2 text-sm text-brand-text-primary">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div>
			<h1 class="font-bold text-brand-text-secondary">- SERIES</h1>
			<p class="text-xs text-brand-text-secondary">Series disponibles.</p>
		</div>
		<Button variant="primary" onclick={handleAdd}>
			{#snippet children()}
				<IconPlus size={16} />
				Nueva serie
			{/snippet}
		</Button>
	</div>

	<Table>
		{#snippet head()}
			<tr>
				{#snippet headCodigo()}Código{/snippet}
				{@render headCell({ children: headCodigo })}
				{#snippet headTipo()}Tipo de comprobante{/snippet}
				{@render headCell({ children: headTipo })}
				{#snippet headDescripcion()}Descripción{/snippet}
				{@render headCell({ children: headDescripcion })}
				{#snippet headCorrelativo()}Próximo correlativo{/snippet}
				{@render headCell({ children: headCorrelativo })}
				{#snippet headEstado()}Estado{/snippet}
				{@render headCell({ children: headEstado })}
				{#snippet headAcciones()}Acciones{/snippet}
				{@render headCell({ children: headAcciones })}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if series.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay series configuradas.
					{/snippet}
					{@render cell({ colspan: 6, class: 'py-8 text-neutral-500', children: emptyState })}
				</tr>
			{:else}
				{#each series as serie (serie.id)}
					{#snippet rowData()}
						{#snippet cellCodigo()}
							<span class="font-mono font-semibold {serie.activo ? '' : 'text-neutral-500'}">
								{serie.codigo}
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellCodigo })}

						{#snippet cellTipo()}
							{tipoLabel(serie.tipo_documento)}
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellTipo })}

						{#snippet cellDescripcion()}
							<span class="text-brand-text-secondary">
								{serie.descripcion?.trim() || '—'}
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellDescripcion })}

						{#snippet cellCorrelativo()}
							<span class="font-mono">{formatearCorrelativo(serie.numero_actual)}</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellCorrelativo })}

						{#snippet cellEstado()}
							<span
								class="rounded-sm px-2 py-0.5 text-xs {serie.activo
									? 'bg-emerald-500/15 text-emerald-400'
									: 'bg-neutral-500/15 text-neutral-400'}"
							>
								{serie.activo ? 'Activa' : 'Inactiva'}
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellEstado })}

						{#snippet cellAcciones()}
							<div class="flex items-center justify-center gap-2">
								<Hint text="Editar serie">
									{#snippet children()}
										<button
											type="button"
											class="cursor-pointer text-neutral-400 transition-colors hover:text-blue-400"
											onclick={() => handleEdit(serie)}
										>
											<IconEdit size={16} />
										</button>
									{/snippet}
								</Hint>

								{#if serie.activo}
									<Hint text="Desactivar serie" side="top" align="end">
										{#snippet children()}
											<button
												type="button"
												class="cursor-pointer text-neutral-400 transition-colors hover:text-red-400"
												onclick={() => handleDelete(serie)}
											>
												<IconTrash size={16} />
											</button>
										{/snippet}
									</Hint>
								{:else}
									<Hint text="Reactivar serie" side="top" align="end">
										{#snippet children()}
											<button
												type="button"
												class="cursor-pointer text-neutral-400 transition-colors hover:text-emerald-400"
												onclick={() => handleReactivate(serie)}
											>
												<IconRefresh size={16} />
											</button>
										{/snippet}
									</Hint>
								{/if}
							</div>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellAcciones })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>

<Modal
	bind:isOpen={isModalOpen}
	onClose={handleClose}
	title={editing ? 'Editar serie' : 'Nueva serie'}
>
	<div class="grid w-150 grid-cols-2 gap-3 p-3">
		<Select
			id="serieTipoDocumento"
			label="Tipo de comprobante"
			bind:value={tipoDocumento}
			options={$tiposComprobanteOptions}
		/>

		<Input
			id="serieCodigo"
			label="Código de serie"
			bind:value={codigo}
			oninput={onCodigoInput}
			maxlength={4}
			placeholder="F001"
			required
		/>

		<div class="col-span-2">
			<Input
				id="serieDescripcion"
				label="Descripción (opcional)"
				bind:value={descripcion}
				placeholder="Ej. Facturas - Sede principal"
			/>
		</div>

		<NumberInput
			id="serieNumeroActual"
			label="Próximo correlativo"
			bind:value={numeroActual}
			min={1}
			step={1}
		/>

		<div class="flex items-end pb-1">
			<Check
				bind:checked={activo}
				label="Serie activa"
				description="Solo las series activas aparecen al emitir comprobantes."
				variant="blue"
				size="sm"
				containerClass="text-sm text-brand-text-secondary"
			/>
		</div>

		<div class="col-span-2 text-xs text-brand-text-secondary">
			<p>
				El próximo correlativo se usa al emitir el siguiente comprobante. Si vienes de otro sistema,
				colócalo en el número que sigue para no repetir comprobantes ya emitidos.
			</p>
			<p class="mt-1">
				Prefijos SUNAT: facturas <span class="font-mono">F</span> (o E001), boletas
				<span class="font-mono">B</span> (o EB01), notas de crédito/débito
				<span class="font-mono">F</span> o <span class="font-mono">B</span>.
			</p>
		</div>
	</div>

	{#if error}
		<div class="px-3 pb-1 text-xs text-red-400">
			{error}
		</div>
	{/if}

	<div class="flex items-center justify-end gap-3 p-3">
		<Button type="button" variant="outline" onclick={handleClose}>Cancelar</Button>
		<Button type="button" variant="primary" onclick={handleSubmit} disabled={guardando}>
			{guardando ? 'Guardando...' : editing ? 'Actualizar' : 'Guardar'}
		</Button>
	</div>
</Modal>
