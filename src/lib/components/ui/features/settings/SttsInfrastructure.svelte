<script lang="ts">
	import { onMount } from 'svelte';
	import { IconEdit, IconMapPin } from '@tabler/icons-svelte';

	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { Hint } from '$lib/components/core/primitives/data';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Check from '$lib/components/core/primitives/actions/Check.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';

	import { catalogoClient, catalogoStore, type Sede } from '$lib/features/catalogos';
	import { taxoLog } from '$lib/features/taxoLog';

	let isModalOpen = $state(false);
	let editing = $state<Sede | null>(null);
	let label = $state('');
	let activo = $state(true);
	let guardando = $state(false);
	let error = $state('');

	let sedes = $derived($catalogoStore.sedes);

	onMount(() => {
		catalogoStore.load();
	});

	// Sincroniza el formulario con la sede seleccionada al abrir el modal.
	$effect(() => {
		if (!isModalOpen || !editing) return;

		label = editing.label;
		activo = editing.activo;
		error = '';
	});

	function handleEdit(sede: Sede) {
		editing = sede;
		isModalOpen = true;
	}

	function handleClose() {
		isModalOpen = false;
		editing = null;
		error = '';
	}

	async function handleSubmit() {
		if (!editing) return;

		const nombre = label.trim();
		if (!nombre) {
			error = 'El nombre de la sede no puede estar vacío.';
			return;
		}

		guardando = true;
		error = '';

		try {
			await catalogoClient.updateSede(editing.id, { label: nombre, activo });
			taxoLog.info(`Sede '${editing.codigo}' actualizada`, 'catalogos');
			await catalogoStore.refreshSedes();
			handleClose();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'Error al guardar la sede');
			error = msg;
			taxoLog.error(msg, 'catalogos');
		} finally {
			guardando = false;
		}
	}
</script>

<div class="flex flex-col gap-2 bg-brand-bg-secondary p-2 text-sm text-brand-text-primary">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div>
			<h1 class="font-bold text-brand-text-secondary">- INFRAESTRUCTURA</h1>
			<p class="text-xs text-brand-text-secondary">
				Sedes y ubicaciones disponibles.
			</p>
		</div>
	</div>

	<Table>
		{#snippet head()}
			<tr>
				{#snippet headCodigo()}Código{/snippet}
				{@render headCell({ children: headCodigo })}
				{#snippet headNombre()}Nombre{/snippet}
				{@render headCell({ children: headNombre })}
				{#snippet headEstado()}Estado{/snippet}
				{@render headCell({ children: headEstado })}
				{#snippet headAcciones()}Acciones{/snippet}
				{@render headCell({ children: headAcciones })}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if sedes.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay sedes configuradas.
					{/snippet}
					{@render cell({ colspan: 4, class: 'py-8 text-neutral-500', children: emptyState })}
				</tr>
			{:else}
				{#each sedes as sede (sede.id)}
					{#snippet rowData()}
						{#snippet cellCodigo()}
							<span class="font-mono font-semibold {sede.activo ? '' : 'text-neutral-500'}">
								{sede.codigo}
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellCodigo })}

						{#snippet cellNombre()}
							<span class="flex items-center justify-center gap-1.5">
								<IconMapPin size={14} class="text-brand-text-secondary" />
								<span class={sede.activo ? '' : 'text-neutral-500'}>{sede.label}</span>
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellNombre })}

						{#snippet cellEstado()}
							<span
								class="rounded-sm px-2 py-0.5 text-xs {sede.activo
									? 'bg-emerald-500/15 text-emerald-400'
									: 'bg-neutral-500/15 text-neutral-400'}"
							>
								{sede.activo ? 'Activa' : 'Inactiva'}
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellEstado })}

						{#snippet cellAcciones()}
							<div class="flex items-center justify-center gap-2">
								<Hint text="Cambiar nombre de la sede">
									{#snippet children()}
										<button
											type="button"
											class="cursor-pointer text-neutral-400 transition-colors hover:text-blue-400"
											aria-label="Cambiar nombre de la sede"
											onclick={() => handleEdit(sede)}
										>
											<IconEdit size={16} />
										</button>
									{/snippet}
								</Hint>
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

<Modal bind:isOpen={isModalOpen} onClose={handleClose} title="Editar sede">
	<div class="grid w-100 gap-3 p-3">
		<div class="flex flex-col gap-1">
			<span class="text-sm text-brand-text-secondary">Código de establecimiento</span>
			<div
				class="rounded-sm border border-brand-border bg-brand-bg-secondary px-2 py-1.5 font-mono text-sm text-brand-text-primary"
			>
				{editing?.codigo ?? ''}
			</div>
			<span class="text-xs text-brand-text-secondary">
				El código identifica al establecimiento ante SUNAT y no se puede modificar.
			</span>
		</div>

		<Input
			id="sedeLabel"
			label="Nombre de la sede"
			bind:value={label}
			placeholder="Ej. Tienda principal"
			maxlength={80}
			required
		/>

		<Check
			bind:checked={activo}
			label="Sede activa"
			description="Solo las sedes activas aparecen en los selectores de ventas, compras e inventario."
			variant="blue"
			size="sm"
			containerClass="text-sm text-brand-text-secondary"
		/>
	</div>

	{#if error}
		<div class="px-3 pb-1 text-xs text-red-400">
			{error}
		</div>
	{/if}

	<div class="flex items-center justify-end gap-3 p-3">
		<Button type="button" variant="outline" onclick={handleClose}>Cancelar</Button>
		<Button type="button" variant="primary" onclick={handleSubmit} disabled={guardando}>
			{guardando ? 'Guardando...' : 'Guardar'}
		</Button>
	</div>
</Modal>
