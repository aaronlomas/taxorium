<script lang="ts">
	import { IconChevronDown, IconChevronRight } from '@tabler/icons-svelte';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { activeOption } from '$lib/features/navigation';
	import type { ElementoNavegacion, SeccionNavegacion } from '../navigation';

	let {
		secciones,
		onSeleccionarOpcion
	}: {
		secciones: SeccionNavegacion[];
		onSeleccionarOpcion?: (opcion: ElementoNavegacion) => void;
	} = $props();

	// Menús desplegables abiertos. Solo aplica a elementos con `subitems`.
	let menusAbiertos = $state<Record<string, boolean>>({});

	function toggleMenu(nombre: string) {
		menusAbiertos[nombre] = !menusAbiertos[nombre];
	}

	// Filtra las opciones por permisos del seller.
	// Sin sellerAuth (dueño/admin) se ve todo; sin `accesoRequerido` la opción es pública.
	// `accesos` es un string CSV (ej. "sales,products"), por eso se parte y se busca el valor.
	function filtrar(elementos: ElementoNavegacion[]) {
		return elementos.filter((el) => {
			if (!$sellerAuth) return true;
			if (!el.accesoRequerido) return true;
			const lista = ($sellerAuth.accesos ?? '')
				.split(',')
				.map((a) => a.trim())
				.filter(Boolean);
			return lista.includes(el.accesoRequerido);
		});
	}

	// Estilos compartidos por todos los items; el grupo solo cambia el layout
	// para dejar espacio a la flecha de expandir/colapsar.
	function getButtonClass(isActive: boolean, isGroup: boolean) {
		return [
			'group flex w-full items-center p-2 transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-hover',
			isGroup ? 'justify-between' : 'gap-2',
			isActive ? 'text-brand-text-primary' : 'text-brand-text-secondary'
		].join(' ');
	}

	function getIconClass(isActive: boolean) {
		return isActive
			? 'text-brand-text-sky group-hover:text-brand-text-sky'
			: 'text-brand-text-secondary group-hover:text-brand-text-sky';
	}
</script>

{#snippet itemNavegacion(elemento: ElementoNavegacion)}
	{@const subitems = elemento.subitems ?? []}
	{@const isGroup = subitems.length > 0}
	{@const isExpanded = Boolean(menusAbiertos[elemento.nombre])}
	{@const isActive =
		$activeOption?.nombre === elemento.nombre ||
		subitems.some((subitem) => subitem.nombre === $activeOption?.nombre)}

	<div class="w-full">
		<button
			type="button"
			aria-expanded={isGroup ? isExpanded : undefined}
			onclick={() => {
				if (isGroup) {
					toggleMenu(elemento.nombre);
					return;
				}
				activeOption.set(elemento);
				onSeleccionarOpcion?.(elemento);
			}}
			class={getButtonClass(isActive, isGroup)}
		>
			<div class="flex items-center gap-2">
				{#if elemento.icono}
					<elemento.icono size={20} stroke={1.5} class={getIconClass(isActive)} />
				{/if}
				<span class="text-sm font-medium">{elemento.titulo ?? elemento.nombre}</span>
			</div>

			{#if isGroup}
				{#if isExpanded}
					<IconChevronDown size={16} class="text-brand-text-secondary" />
				{:else}
					<IconChevronRight size={16} class="text-brand-text-secondary" />
				{/if}
			{/if}
		</button>

		{#if isGroup && isExpanded}
			<div class="ml-4 flex flex-col border-l border-brand-border">
				{#each subitems as subitem (subitem.nombre)}
					{@const isSubActive = $activeOption?.nombre === subitem.nombre}
					<button
						type="button"
						onclick={() => {
							activeOption.set(subitem);
							onSeleccionarOpcion?.(subitem);
						}}
						class={[
							'block w-full truncate px-2 py-1 text-left text-sm font-medium hover:bg-brand-bg-secondary hover:text-brand-text-hover',
							isSubActive ? 'text-brand-text-primary' : 'text-brand-text-secondary'
						].join(' ')}
					>
						{subitem.nombre}
					</button>
				{/each}
			</div>
		{/if}
	</div>
{/snippet}

<nav class="flex flex-1 flex-col overflow-y-auto">
	{#each secciones as seccion (seccion.titulo)}
		<p class="p-2 text-sm text-brand-text-secondary italic">{seccion.titulo}</p>
		{#each filtrar(seccion.elementos) as elemento (elemento.nombre)}
			{@render itemNavegacion(elemento)}
		{/each}
	{/each}
</nav>
