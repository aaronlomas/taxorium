<script lang="ts">
	import { onMount } from 'svelte';

	interface Props {
		label?: string;
		value?: string;
		id?: string;
		containerClass?: string;
		class?: string;
		/**
		 * Resalta la fecha con una animación parpadeante en color de advertencia.
		 * Se usa para pedir al usuario que revise/cambie la fecha (por ejemplo,
		 * el vencimiento de una venta al crédito). Al quitarse, la animación cesa.
		 */
		warn?: boolean;
		/** Se dispara solo cuando el usuario elige un día en el calendario. */
		onchange?: (value: string) => void;
		/** Impide abrir el calendario y modificar la fecha. */
		disabled?: boolean;
	}

	let {
		label,
		value = $bindable(),
		id = crypto.randomUUID(),
		containerClass = '',
		class: className = '',
		warn = false,
		onchange,
		disabled = false
	}: Props = $props();

	onMount(() => {
		if (!value) value = today();
		else value = toIso(value);
	});

	let isOpen = $state(false);
	let wrapperEl: HTMLDivElement | undefined = $state();

	// Navegación del calendario
	let viewYear = $state(new Date().getFullYear());
	let viewMonth = $state(new Date().getMonth()); // 0-indexed

	const MONTHS = [
		'Enero',
		'Febrero',
		'Marzo',
		'Abril',
		'Mayo',
		'Junio',
		'Julio',
		'Agosto',
		'Septiembre',
		'Octubre',
		'Noviembre',
		'Diciembre'
	];
	const DAYS = ['Do', 'Lu', 'Ma', 'Mi', 'Ju', 'Vi', 'Sá'];

	function today(): string {
		const d = new Date();
		return formatIso(d);
	}

	/** Devuelve la fecha local en ISO 8601 (`YYYY-MM-DD`), sin desfase UTC. */
	function formatIso(date: Date): string {
		const yyyy = date.getFullYear();
		const mm = String(date.getMonth() + 1).padStart(2, '0');
		const dd = String(date.getDate()).padStart(2, '0');
		return `${yyyy}-${mm}-${dd}`;
	}

	/**
	 * Normaliza a ISO 8601. Acepta valores heredados `DD/MM/YYYY` para no
	 * romper datos antiguos, pero el valor enlazado siempre queda ISO.
	 */
	function toIso(val: string): string {
		const raw = val.trim().split(' ')[0];
		if (/^\d{4}-\d{2}-\d{2}$/.test(raw)) return raw;
		const slash = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(raw);
		if (slash) {
			const [, d, m, y] = slash;
			return `${y}-${m.padStart(2, '0')}-${d.padStart(2, '0')}`;
		}
		return raw;
	}

	function toggle() {
		if (disabled) return;
		if (!isOpen && value) {
			let m = -1;
			let y = -1;
			if (value.includes('/')) {
				const parts = value.split('/');
				if (parts.length === 3) {
					m = Number(parts[1]) - 1;
					y = Number(parts[2]);
				}
			} else if (value.includes('-')) {
				const parts = value.split('-');
				if (parts.length === 3) {
					y = Number(parts[0]);
					m = Number(parts[1]) - 1;
				}
			}
			if (y > 1900 && m >= 0 && m <= 11) {
				viewYear = y;
				viewMonth = m;
			}
		}
		isOpen = !isOpen;
	}

	function handleWindowClick(e: MouseEvent) {
		if (isOpen && wrapperEl && !wrapperEl.contains(e.target as Node)) {
			isOpen = false;
		}
	}

	function prevMonth() {
		if (viewMonth === 0) {
			viewMonth = 11;
			viewYear -= 1;
		} else viewMonth -= 1;
	}

	function nextMonth() {
		if (viewMonth === 11) {
			viewMonth = 0;
			viewYear += 1;
		} else viewMonth += 1;
	}

	// Genera las celdas del mes (con huecos iniciales)
	let cells = $derived(
		(() => {
			const firstDay = new Date(viewYear, viewMonth, 1).getDay(); // 0=Dom
			const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
			const result: (number | null)[] = Array(firstDay).fill(null);
			for (let d = 1; d <= daysInMonth; d++) result.push(d);
			return result;
		})()
	);

	function selectDay(day: number | null) {
		if (disabled || !day) return;
		const dd = String(day).padStart(2, '0');
		const mm = String(viewMonth + 1).padStart(2, '0');
		value = `${viewYear}-${mm}-${dd}`;
		isOpen = false;
		onchange?.(value);
	}

	// Día actualmente seleccionado para resaltarlo
	let selectedDay = $derived(
		(() => {
			if (!value) return null;
			let dStr = '';
			let mStr = '';
			let yStr = '';
			if (value.includes('/')) {
				const parts = value.split('/');
				if (parts.length === 3) [dStr, mStr, yStr] = parts;
			} else if (value.includes('-')) {
				const parts = value.split('-');
				if (parts.length === 3) [yStr, mStr, dStr] = parts;
			}
			if (dStr && mStr && yStr) {
				if (Number(mStr) - 1 === viewMonth && Number(yStr) === viewYear) return Number(dStr);
			}
			return null;
		})()
	);
</script>

<svelte:window onclick={handleWindowClick} />

<div class="relative flex w-full flex-col {containerClass}" bind:this={wrapperEl}>
	{#if label}
		<label for={id} class="block text-sm font-medium text-brand-text-secondary">
			{label}
		</label>
	{/if}

	<!-- Input Fecha -->
	<div
		class="relative flex h-8 w-full rounded-sm border border-brand-border bg-brand-bg-secondary text-sm {isOpen
			? 'border-brand-border-sky'
			: ''} {disabled ? 'cursor-not-allowed opacity-60' : ''} {className}"
	>
		<span
			{id}
			class={[
				'flex h-full items-center px-2 text-sm leading-none text-brand-text-primary select-none',
				{ 'fecha-advertencia': warn }
			]}
		>
			{value}
		</span>

		<button
			type="button"
			onclick={toggle}
			{disabled}
			aria-label="Abrir calendario"
			class="absolute top-0 right-0 bottom-0 flex h-full items-center border-l border-brand-border bg-none px-2 text-brand-text-secondary hover:bg-brand-bg-hover hover:text-brand-text-primary disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent disabled:hover:text-brand-text-secondary"
		>
			<svg fill="none" stroke="currentColor" class="size-4" viewBox="0 0 24 24" aria-hidden="true"
				><path
					stroke-linecap="round"
					stroke-linejoin="round"
					stroke-width="2"
					d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2"
				/></svg
			>
		</button>
	</div>

	<!-- Calendario desplegable personalizado -->
	{#if isOpen && !disabled}
		<div
			class="absolute top-full right-0 z-50 w-64 border border-brand-border bg-brand-bg-primary p-3 shadow-xl"
		>
			<!-- Encabezado: mes/año y navegación -->
			<div class="mb-2 flex items-center justify-between">
				<button
					type="button"
					onclick={prevMonth}
					aria-label="Mes anterior"
					class="flex size-6 items-center justify-center text-brand-text-secondary hover:text-brand-text-primary"
				>
					<svg
						fill="none"
						stroke="currentColor"
						aria-hidden="true"
						class="size-4"
						viewBox="0 0 24 24"
						><path
							stroke-linecap="round"
							stroke-linejoin="round"
							stroke-width="2"
							d="m15 19-7-7 7-7"
						/></svg
					>
				</button>
				<span class="text-xs font-semibold text-brand-text-primary">
					{MONTHS[viewMonth]}
					{viewYear}
				</span>
				<button
					type="button"
					onclick={nextMonth}
					aria-label="Mes siguiente"
					class="flex size-6 items-center justify-center text-brand-text-secondary hover:text-brand-text-primary"
				>
					<svg
						fill="none"
						stroke="currentColor"
						aria-hidden="true"
						class="size-4"
						viewBox="0 0 24 24"
						><path
							stroke-linecap="round"
							stroke-linejoin="round"
							stroke-width="2"
							d="m9 5 7 7-7 7"
						/></svg
					>
				</button>
			</div>

			<!-- Días de la semana -->
			<div class="mb-1 grid grid-cols-7 gap-0.5">
				{#each DAYS as d (d)}
					<div class="text-center text-[10px] font-medium text-brand-text-secondary">{d}</div>
				{/each}
			</div>

			<!-- Celdas del mes -->
			<div class="grid grid-cols-7 gap-0.5">
				{#each cells as cell, index (index)}
					{#if cell === null}
						<div></div>
					{:else}
						<button
							type="button"
							onclick={() => selectDay(cell)}
							class="flex h-7 w-full items-center justify-center rounded text-xs
								{cell === selectedDay
								? 'bg-brand-bg-blue text-brand-text-primary'
								: 'text-brand-text-primary hover:bg-brand-bg-hover'}"
						>
							{cell}
						</button>
					{/if}
				{/each}
			</div>
		</div>
	{/if}
</div>

<style>
	/*
	 * Advertencia parpadeante: alterna el color del texto entre el color base y
	 * el de advertencia del tema. No usa `animation-fill-mode` para que al quitar
	 * la clase el texto vuelva de inmediato a su color normal.
	 */
	@keyframes fecha-advertencia-parpadeo {
		0%,
		100% {
			color: var(--txt-p);
		}
		50% {
			color: var(--txt-warning);
		}
	}

	.fecha-advertencia {
		animation: fecha-advertencia-parpadeo 1.1s ease-in-out infinite;
	}

	@media (prefers-reduced-motion: reduce) {
		.fecha-advertencia {
			animation: none;
			color: var(--txt-warning);
		}
	}
</style>
