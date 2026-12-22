<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { confirm as tauriConfirm, message as tauriMessage } from '@tauri-apps/plugin-dialog';
	import { IconEye, IconEyeOff, IconTrash, IconEdit } from '@tabler/icons-svelte';
	import Option from '$lib/components/core/primitives/forms/Select.svelte';
	import Search from '$lib/components/core/primitives/data/Search.svelte';
	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { sellersStore, editingSeller, sellerPasswordCache } from '$lib/features/sellers';
	import { sellerClient, etiquetaModulo, parseAccesos, type Seller } from '$lib/features/sellers';
	import { pluginsInstalados } from '$lib/core/plugins';
	import { taxoLog } from '$lib/features/taxoLog';
	import { extractErrorMessage } from '$lib/utilities/errors';

	const VENDEDORES = [
		{ value: 'apellido', label: 'Apellido' },
		{ value: 'nombre', label: 'Nombre' },
		{ value: 'puesto', label: 'Puesto' }
	];

	let searchQuery = $state('');

	onMount(() => {
		sellersStore.load();
	});

	async function deleteSeller(id: number) {
		const confirmed = await tauriConfirm('¿Estás seguro de eliminar este vendedor?', {
			title: 'Taxorium',
			kind: 'warning'
		});
		if (!confirmed) return;
		try {
			await sellerClient.deleteSeller(id);
			await sellersStore.load();
		} catch (e: unknown) {
			await tauriMessage(extractErrorMessage(e, 'Error al eliminar el vendedor'), {
				title: 'Taxorium',
				kind: 'error'
			});
		}
	}

	function editSeller(seller: Seller) {
		editingSeller.set(seller);
	}

	function accessLabel(
		accesos: string | undefined,
		extensiones: readonly { id: string; nombre: string }[] = []
	): string {
		const lista = parseAccesos(accesos);
		if (lista.length === 0) return 'Todos';
		return lista.map((acceso) => etiquetaModulo(acceso, extensiones)).join(', ');
	}

	let visibleKeys = $state<Record<number, boolean>>({});
	let loadingKeys = $state<Record<number, boolean>>({});

	async function toggleVisibility(id: number) {
		if (visibleKeys[id]) {
			visibleKeys[id] = false;
			return;
		}

		if ($sellerPasswordCache[id] !== undefined) {
			visibleKeys[id] = true;
			return;
		}

		if (loadingKeys[id]) {
			return;
		}

		loadingKeys[id] = true;
		await tick();
		await new Promise((resolve) => setTimeout(resolve, 0));
		try {
			const password = await sellerClient.getSellerPassword(id);
			sellerPasswordCache.update((cache) => ({ ...cache, [id]: password }));
			visibleKeys[id] = true;
		} catch (e: any) {
			console.error('Error al obtener contraseña del vendedor:', e);
			const msg =
				typeof e === 'string' ? e : (e?.message ?? 'No se pudo obtener la contraseña del vendedor');
			await tauriMessage(msg, { title: 'Taxorium', kind: 'error' });
			taxoLog.error(msg, 'vendedores');
		} finally {
			loadingKeys[id] = false;
		}
	}

	let filteredSellers = $derived(
		$sellersStore.filter((s) => {
			const searchLower = searchQuery.toLowerCase();
			const fullName = `${s.nombres || ''} ${s.apellidos || ''}`.toLowerCase();
			return (
				s.usuario.toLowerCase().includes(searchLower) ||
				fullName.includes(searchLower) ||
				(s.dominio || '').toLowerCase().includes(searchLower)
			);
		})
	);
</script>

<div class="grid h-full grid-rows-[auto_1fr] gap-2 text-sm">
	<div class="rounded-md border border-brand-border bg-brand-bg-primary p-2 text-sm">
		<div class="flex items-center gap-2">
			<h1 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
				Filtrar
			</h1>
			<div class="grid w-full grid-cols-[auto_1fr] items-center gap-2 p-1">
				<Option options={VENDEDORES} />
				<Search bind:value={searchQuery} placeholder="Buscar por usuario o dominio..." />
			</div>
		</div>
	</div>

	{#if $sellersStore.length === 0}
		<div class="p-8 text-center text-brand-text-secondary">
			No hay vendedores registrados todavía.
		</div>
	{:else}
		<Table>
			{#snippet head()}
				<tr>
					{#snippet headIndex()}#{/snippet}
					{@render headCell({ children: headIndex })}
					{#snippet headName()}Nombres y Apellidos{/snippet}
					{@render headCell({ children: headName })}
					{#snippet headUser()}Usuario{/snippet}
					{@render headCell({ children: headUser })}
					{#snippet headPass()}Contraseña{/snippet}
					{@render headCell({ children: headPass })}
					{#snippet headDomain()}Dominio{/snippet}
					{@render headCell({ children: headDomain })}
					{#snippet headAccess()}Accesos{/snippet}
					{@render headCell({ children: headAccess })}
					{#snippet headStatus()}Estado{/snippet}
					{@render headCell({ children: headStatus })}
					{#snippet headActions()}Acciones{/snippet}
					{@render headCell({ children: headActions })}
				</tr>
			{/snippet}

			{#snippet body()}
				{#each filteredSellers as seller, i (seller.id)}
					{#snippet rowData()}
						{#snippet cellIndex()}{i + 1}{/snippet}
						{@render cell({ class: 'px-2 py-2 text-neutral-500', children: cellIndex })}
						{#snippet cellName()}{seller.nombres || ''} {seller.apellidos || ''}{/snippet}
						{@render cell({ class: 'px-2 py-2', children: cellName })}
						{#snippet cellUser()}{seller.usuario}{/snippet}
						{@render cell({ class: 'px-2 py-2', children: cellUser })}
						{#snippet cellPass()}
							<div class="inline-flex items-center gap-2">
								{#if $sellerPasswordCache[seller.id] !== undefined}
									<span class="font-mono text-brand-text-secondary">
										{visibleKeys[seller.id] ? $sellerPasswordCache[seller.id] : '••••••••'}
									</span>
									<button
										type="button"
										class="mb-0.5 text-brand-text-secondary transition-colors hover:text-brand-text-primary"
										onclick={() => toggleVisibility(seller.id)}
										title={visibleKeys[seller.id] ? 'Ocultar' : 'Mostrar'}
										disabled={loadingKeys[seller.id]}
									>
										{#if loadingKeys[seller.id]}
											<span
												class="inline-block h-3 w-3 animate-spin rounded-full border border-neutral-500 border-t-transparent"
											></span>
										{:else if visibleKeys[seller.id]}
											<IconEyeOff size={16} />
										{:else}
											<IconEye size={16} />
										{/if}
									</button>
								{:else}
									<button
										type="button"
										class="inline-flex items-center gap-1.5 text-xs text-neutral-400 transition-colors hover:text-neutral-200"
										onclick={() => toggleVisibility(seller.id)}
										disabled={loadingKeys[seller.id]}
										title="Ver contraseña"
									>
										{#if loadingKeys[seller.id]}
											<span
												class="inline-block h-3 w-3 animate-spin rounded-full border border-neutral-400 border-t-transparent"
											></span>
											<span>Cargando...</span>
										{:else}
											<IconEye size={16} />
										{/if}
									</button>
								{/if}
							</div>
						{/snippet}
						{@render cell({ class: 'px-2 py-2', children: cellPass })}
						{#snippet cellDomain()}{seller.dominio ?? '—'}{/snippet}
						{@render cell({ class: 'px-2 py-2', children: cellDomain })}
						{#snippet cellAccess()}<span class="text-xs"
								>{accessLabel(seller.accesos, $pluginsInstalados)}</span
							>{/snippet}
						{@render cell({ class: 'px-2 py-2', children: cellAccess })}
						{#snippet cellStatus()}
							<span class={seller.activo ? 'text-emerald-400' : 'text-neutral-500'}>
								{seller.activo ? 'Activo' : 'Inactivo'}
							</span>
						{/snippet}
						{@render cell({ class: 'px-2 py-2 text-center', children: cellStatus })}
						{#snippet cellActions()}
							<div class="flex items-center justify-center gap-3">
								<button
									onclick={() => editSeller(seller)}
									class="text-neutral-500 transition-colors hover:text-blue-400"
									title="Editar"
								>
									<IconEdit size={16} />
								</button>
								<button
									onclick={() => deleteSeller(seller.id)}
									class="text-neutral-500 transition-colors hover:text-red-400"
									title="Eliminar"
								>
									<IconTrash size={16} />
								</button>
							</div>
						{/snippet}
						{@render cell({ class: 'px-2 py-2 text-center', children: cellActions })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}

				{#if filteredSellers.length === 0}
					<tr>
						{#snippet emptyState()}
							No se encontraron resultados para "{searchQuery}"
						{/snippet}
						{@render cell({
							colspan: 9,
							class: 'p-4 text-center text-brand-text-secondary',
							children: emptyState
						})}
					</tr>
				{/if}
			{/snippet}
		</Table>
	{/if}
</div>
