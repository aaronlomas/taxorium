<script lang="ts">
	import { IconChevronDown } from '@tabler/icons-svelte';

	export interface OptionItem {
		value: string | number;
		label: string;
	}

	interface Props {
		label?: string;
		error?: string;
		value?: string | number;
		options?: (OptionItem | string | number)[];
		id?: string;
		containerClass?: string;
		class?: string;
		placeholder?: string;
		required?: boolean;
		disabled?: boolean;
		/** Si es false (default), se comporta como Select fijo. Si es true, permite escribir libremente. */
		editable?: boolean;
		/** Si es true, permite buscar/filtrar opciones sin escribir un valor libre. */
		search?: boolean;
		/** Si es true y la búsqueda o edición está activa, filtra las opciones según lo que escribe el usuario */
		filterOptions?: boolean;
	}

	let {
		label,
		error,
		value = $bindable(''),
		options = [],
		class: className = '',
		containerClass = '',
		id = crypto.randomUUID(),
		placeholder = 'Seleccionar...',
		required = false,
		disabled = false,
		editable = false,
		search = false,
		filterOptions = true
	}: Props = $props();

	let isOpen = $state(false);
	let dropUp = $state(false);
	let triggerEl: HTMLElement | undefined = $state();

	const DROPDOWN_MAX_H = 240; // max-h-60 = 15rem ≈ 240px
	let wrapperElement: HTMLDivElement | undefined = $state();
	let searchInput = $state(''); // Captura lo que el usuario digita de forma independiente

	let normalizedOptions = $derived(
		options.map((opt) => {
			if (typeof opt === 'object' && opt !== null && 'value' in opt) {
				return opt as OptionItem;
			}
			const strOpt = String(opt).toUpperCase();
			return { value: strOpt, label: strOpt } as OptionItem;
		})
	);

	const isSearchMode = $derived(search && !editable);

	// Calcula dinámicamente qué mostrar en el input sin provocar bucles de efectos
	let displayValue = $derived.by(() => {
		if ((editable || isSearchMode) && isOpen) return searchInput;
		const matchedOption = normalizedOptions.find((opt) => opt.value === value);
		return matchedOption ? matchedOption.label : String(value ?? '');
	});

	// Filtrar la lista si está en modo de búsqueda o edición y el usuario está escribiendo.
	let filteredOptions = $derived(
		filterOptions && (editable || isSearchMode) && searchInput && isOpen
			? normalizedOptions.filter((opt) =>
					opt.label.toLowerCase().includes(searchInput.toLowerCase())
				)
			: normalizedOptions
	);

	let selectedLabel = $derived(
		normalizedOptions.find((opt) => opt.value === value)?.label || placeholder
	);

	function computeDropDirection() {
		if (!triggerEl) return;
		const rect = triggerEl.getBoundingClientRect();
		const spaceBelow = window.innerHeight - rect.bottom;
		dropUp = spaceBelow < DROPDOWN_MAX_H && rect.top > DROPDOWN_MAX_H;
	}

	function toggle() {
		if (disabled) return;
		if (!isOpen && (editable || isSearchMode)) {
			const matched = normalizedOptions.find((opt) => opt.value === value);
			searchInput = matched ? matched.label : String(value ?? '');
		}
		if (!isOpen) computeDropDirection();
		isOpen = !isOpen;
	}

	function selectOption(option: OptionItem) {
		value = option.value;
		searchInput = option.label;
		isOpen = false;
	}

	function handleInput(event: Event) {
		if (!editable && !isSearchMode) return;
		const target = event.target as HTMLInputElement;
		const nextValue = target.value;

		searchInput = editable ? nextValue.toUpperCase() : nextValue;
		if (editable) {
			value = searchInput;
		}
		isOpen = true;
	}

	function handleWindowClick(event: MouseEvent) {
		if (isOpen && wrapperElement && !wrapperElement.contains(event.target as Node)) {
			isOpen = false;
		}
	}
</script>

<svelte:window onclick={handleWindowClick} />

<div
	class="flex w-full flex-col text-brand-text-secondary {containerClass}"
	bind:this={wrapperElement}
>
	{#if label}
		<label for={id} class="block text-sm font-medium">
			{label}{#if required}<span class="text-red-500"> *</span>{/if}
		</label>
	{/if}

	<div class="relative w-full rounded-sm" bind:this={triggerEl}>
		{#if editable || isSearchMode}
			<!-- MODO EDITABLE O DE BÚSQUEDA (Input + Botón desplegable) -->
			<div
				class="flex h-8 w-full items-center justify-between overflow-hidden rounded-sm border border-brand-border text-sm focus-within:border-brand-border-sky {error
					? 'border-red-500 focus-within:border-red-500'
					: ''} {className}"
			>
				<input
					{id}
					type="text"
					value={displayValue}
					{disabled}
					oninput={handleInput}
					onfocus={() => {
						if (disabled) return;
						computeDropDirection();
						isOpen = true;
						const matched = normalizedOptions.find((opt) => opt.value === value);
						searchInput = matched ? matched.label : String(value ?? '');
					}}
					{placeholder}
					class="h-8 w-full border-0 bg-brand-bg-secondary text-sm text-brand-text-primary placeholder:text-brand-text-secondary focus:ring-0 {disabled
						? 'cursor-not-allowed opacity-50'
						: ''}"
				/>
				<button
					type="button"
					tabindex="-1"
					onclick={toggle}
					aria-label="Abrir opciones"
					class="h-full bg-brand-bg-secondary px-2 text-brand-text-secondary hover:text-brand-text-primary focus:outline-none {disabled
						? 'cursor-not-allowed opacity-50'
						: ''}"
				>
					<IconChevronDown class="size-4 transition-transform {isOpen ? 'rotate-180' : ''}" />
				</button>
			</div>
		{:else}
			<!-- MODO FIJO / SELECT (Solo selección de lista) -->
			<button
				type="button"
				{id}
				{disabled}
				onclick={toggle}
				class="flex h-8 w-full items-center justify-between rounded-sm border border-brand-border bg-brand-bg-secondary px-2 py-2 text-sm focus:border-brand-border-sky focus:outline-none {disabled
					? 'cursor-not-allowed opacity-50'
					: ''} {error ? 'border-red-500 focus:border-red-500' : ''} {className}"
			>
				<span class="truncate {value ? 'text-brand-text-primary' : 'text-brand-text-secondary'}">
					{selectedLabel}
				</span>
				<IconChevronDown
					class="size-4 text-brand-text-secondary transition-transform {isOpen ? 'rotate-180' : ''}"
				/>
			</button>
		{/if}

		<!-- LISTA DESPLEGABLE (Compartida por ambas variantes) -->
		{#if isOpen && filteredOptions.length > 0}
			<ul
				class="absolute z-50 max-h-60 w-full overflow-auto rounded-sm border border-brand-border bg-brand-bg-primary text-sm shadow-lg focus:outline-none
					{dropUp ? 'bottom-full mb-1' : 'top-full mt-1'}"
			>
				{#each filteredOptions as option}
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
					<li
						class="cursor-pointer px-2 py-1.5 text-brand-text-secondary hover:bg-brand-bg-secondary"
						onclick={() => selectOption(option)}
					>
						{option.label}
					</li>
				{/each}
			</ul>
		{/if}
	</div>

	{#if error}
		<span class="mt-1 text-xs text-red-500">{error}</span>
	{/if}
</div>
