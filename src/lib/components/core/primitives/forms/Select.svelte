<script lang="ts">
	import { IconCheck, IconChevronDown, IconSquare } from '@tabler/icons-svelte';

	export interface OptionItem {
		value: string | number;
		label: string;
	}

	interface Props {
		label?: string;
		error?: string;
		value?: string | number | (string | number)[];
		options?: (OptionItem | string | number)[];
		id?: string;
		containerClass?: string;
		class?: string;
		placeholder?: string;
		required?: boolean;
		disabled?: boolean;
		/** Si es true, cada opción del desplegable se renderiza con un check visual al lado. */
		check?: boolean;
		/** Si es false (default), se comporta como Select fijo. Si es true, permite escribir libremente. */
		editable?: boolean;
		/** Si es true, permite buscar/filtrar opciones sin escribir un valor libre. */
		search?: boolean;
		/** Si es true y la búsqueda o edición está activa, filtra las opciones según lo que escribe el usuario */
		filterOptions?: boolean;
		/** Si es true, agrega una opción vacía con label 'Ninguno' al inicio del desplegable. */
		allowEmpty?: boolean;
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
		check = false,
		editable = false,
		search = false,
		filterOptions = true,
		allowEmpty = false
	}: Props = $props();

	let isOpen = $state(false);
	let dropUp = $state(false);
	let triggerEl: HTMLElement | undefined = $state();

	const DROPDOWN_MAX_H = 240; // max-h-60 = 15rem ≈ 240px
	let wrapperElement: HTMLDivElement | undefined = $state();
	let searchInput = $state(''); // Captura lo que el usuario digita de forma independiente

	const EMPTY_OPTION: OptionItem = { value: '', label: 'Ninguno' };

	function matchesValue(optionValue: string | number, currentValue: string | number | undefined) {
		return String(optionValue) === String(currentValue ?? '');
	}

	let normalizedOptions = $derived(
		options.map((opt) => {
			if (typeof opt === 'object' && opt !== null && 'value' in opt) {
				return opt as OptionItem;
			}
			const strOpt = String(opt).toUpperCase();
			return { value: strOpt, label: strOpt } as OptionItem;
		})
	);

	let mergedOptions = $derived.by(() => {
		const base = allowEmpty ? [EMPTY_OPTION, ...normalizedOptions] : normalizedOptions;
		const unique = new Map<string, OptionItem>();

		for (const option of base) {
			const key = String(option.value);
			if (!unique.has(key)) unique.set(key, option);
		}

		return [...unique.values()];
	});

	const isSearchMode = $derived(search && !editable);

	function selectedValues(): Array<string | number> {
		if (Array.isArray(value)) return value;
		if (value === undefined || value === null || value === '') return [];
		return [value];
	}

	function isOptionSelected(optionValue: string | number) {
		if (!check) return matchesValue(optionValue, value as string | number | undefined);
		return selectedValues().some((selectedValue) => matchesValue(optionValue, selectedValue));
	}

	// Calcula dinámicamente qué mostrar en el input sin provocar bucles de efectos
	let displayValue = $derived.by(() => {
		if ((editable || isSearchMode) && isOpen) return searchInput;
		if (check) {
			const selected = selectedValues();
			if (!selected.length) return '';
			if (selected.length === 1) {
				const matchedOption = normalizedOptions.find((opt) => matchesValue(opt.value, selected[0]));
				return matchedOption ? matchedOption.label : String(selected[0]);
			}
			return `${selected.length} seleccionados`;
		}
		const matchedOption = normalizedOptions.find((opt) =>
			matchesValue(opt.value, value as string | number | undefined)
		);
		return matchedOption ? matchedOption.label : String(value ?? '');
	});

	// Filtrar la lista si está en modo de búsqueda o edición y el usuario está escribiendo.
	let filteredOptions = $derived(
		filterOptions && (editable || isSearchMode) && searchInput && isOpen
			? mergedOptions.filter((opt) => opt.label.toLowerCase().includes(searchInput.toLowerCase()))
			: mergedOptions
	);

	let selectedLabel = $derived.by(() => {
		if (check) {
			const selected = selectedValues();
			if (!selected.length) return placeholder;
			if (selected.length === 1) {
				return (
					normalizedOptions.find((opt) => matchesValue(opt.value, selected[0]))?.label ||
					String(selected[0])
				);
			}
			return `${selected.length} seleccionados`;
		}
		return (
			normalizedOptions.find((opt) => matchesValue(opt.value, value as string | number | undefined))
				?.label || placeholder
		);
	});

	function computeDropDirection() {
		if (!triggerEl) return;
		const rect = triggerEl.getBoundingClientRect();
		const spaceBelow = window.innerHeight - rect.bottom;
		dropUp = spaceBelow < DROPDOWN_MAX_H && rect.top > DROPDOWN_MAX_H;
	}

	function toggle() {
		if (disabled) return;
		if (!isOpen && (editable || isSearchMode)) {
			if (!check) {
				const matched = normalizedOptions.find((opt) =>
					matchesValue(opt.value, value as string | number | undefined)
				);
				searchInput = matched ? matched.label : String(value ?? '');
			} else {
				const selected = selectedValues();
				searchInput = selected.length
					? selected.map((selectedValue) => String(selectedValue)).join(', ')
					: '';
			}
		}
		if (!isOpen) computeDropDirection();
		isOpen = !isOpen;
	}

	function selectOption(option: OptionItem) {
		if (check) {
			const selected = selectedValues();
			const alreadySelected = selected.some((selectedValue) =>
				matchesValue(option.value, selectedValue)
			);
			value = alreadySelected
				? selected.filter((selectedValue) => !matchesValue(option.value, selectedValue))
				: [...selected, option.value];
			searchInput = option.label;
			return;
		}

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
						if (!check) {
							const matched = normalizedOptions.find((opt) =>
								matchesValue(opt.value, value as string | number | undefined)
							);
							searchInput = matched ? matched.label : String(value ?? '');
						} else {
							const selected = selectedValues();
							searchInput = selected.length
								? selected.map((selectedValue) => String(selectedValue)).join(', ')
								: '';
						}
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
						class="cursor-pointer px-2 py-1.5 text-brand-text-secondary hover:bg-brand-bg-secondary {option.value ===
						''
							? 'italic'
							: 'not-italic'}"
						onclick={() => selectOption(option)}
					>
						{#if check}
							<div class="flex items-center justify-between gap-2">
								<span class="truncate pr-2 text-brand-text-primary">{option.label}</span>
								<div class="flex items-center justify-center text-blue-400">
									{#if isOptionSelected(option.value)}
										<div
											class="flex size-4 items-center justify-center rounded bg-blue-600/20 text-blue-400"
										>
											<IconCheck size={14} stroke={2.5} />
										</div>
									{:else}
										<IconSquare
											size={16}
											class="text-brand-text-secondary hover:text-brand-text-primary"
										/>
									{/if}
								</div>
							</div>
						{:else}
							{option.label}
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</div>

	{#if error}
		<span class="mt-1 text-xs text-red-500">{error}</span>
	{/if}
</div>
