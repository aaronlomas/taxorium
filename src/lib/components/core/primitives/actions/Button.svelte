<script module lang="ts">
	type HotkeyHandler = () => void;

	/**
	 * Pila de atajos por tecla: solo el último botón registrado (el más reciente)
	 * responde. Así, si hay dos vistas con `hotkey="Enter"` montadas a la vez,
	 * se dispara únicamente la que se abrió al final (la visible).
	 */
	const hotkeyHandlers = new Map<string, HotkeyHandler[]>();

	function normalizeHotkey(hotkey: string): string {
		const key = hotkey.trim().toLowerCase();
		if (key === 'esc') return 'escape';
		return key;
	}

	function registerHotkey(hotkey: string, handler: HotkeyHandler): () => void {
		const key = normalizeHotkey(hotkey);
		const handlers = hotkeyHandlers.get(key) ?? [];
		handlers.push(handler);
		hotkeyHandlers.set(key, handlers);

		return () => {
			const current = hotkeyHandlers.get(key);
			if (!current) return;

			const index = current.indexOf(handler);
			if (index !== -1) current.splice(index, 1);
			if (current.length === 0) hotkeyHandlers.delete(key);
		};
	}

	function isTopHotkey(hotkey: string, handler: HotkeyHandler): boolean {
		const handlers = hotkeyHandlers.get(normalizeHotkey(hotkey));
		return handlers ? handlers[handlers.length - 1] === handler : false;
	}

	/**
	 * Elementos que ya gestionan Enter de forma nativa (click, submit, salto de
	 * línea, apertura de listas...). Evita disparar el atajo dos veces o robar
	 * la interacción esperada.
	 */
	function hasNativeEnterHandler(target: EventTarget | null): boolean {
		if (!(target instanceof HTMLElement)) return false;
		if (target.isContentEditable) return true;
		if (target.closest('[role="button"], [role="menuitem"]')) return true;

		switch (target.tagName) {
			case 'BUTTON':
			case 'A':
			case 'SELECT':
			case 'TEXTAREA':
			case 'SUMMARY':
				return true;
			case 'INPUT': {
				const type = (target as HTMLInputElement).type;
				return ['button', 'submit', 'reset', 'checkbox', 'radio', 'file'].includes(type);
			}
			default:
				return false;
		}
	}
</script>

<script lang="ts">
	/**
	 * @component Button
	 * @description Botón reutilizable para la interfaz de usuario.
	 */
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends HTMLButtonAttributes {
		variant?: 'primary' | 'secondary' | 'danger' | 'outline';
		size?: 'sm' | 'md' | 'lg';
		double?: boolean; // ó hasIcon?: boolean
		/**
		 * Tecla que dispara el botón sin necesidad de hacer foco (ej. `"Enter"`).
		 * Pensado para el botón `primary` de cada vista.
		 * Respeta `disabled`, ignora combinaciones con Ctrl/Alt/Meta y no roba
		 * Enter a elementos que ya lo gestionan (otros botones, textareas, etc.).
		 * Si hay varios botones con la misma tecla montados, responde el último.
		 */
		hotkey?: string;
		children?: Snippet;
	}

	let {
		variant = 'primary',
		size = 'md',
		double = false,
		hotkey,
		children,
		class: className = '',
		disabled = false,
		onclick,
		...rest
	}: Props = $props();

	let buttonEl: HTMLButtonElement | undefined = $state();

	export const SIZING = {
		button: {
			sm: 'p-1 text-xs',
			md: 'p-1 text-sm',
			lg: 'p-1 text-lg'
		}
	} as const;

	// Definición de estilos
	const variants = {
		primary:
			'bg-blue-600 [&>span]:border-blue-400 hover:[&>span]:bg-blue-500 hover:[&>span]:border-solid rounded text-white font-bold transition whitespace-nowrap',
		secondary:
			'bg-emerald-600 [&>span]:border-emerald-400 hover:[&>span]:bg-emerald-500 hover:[&>span]:border-solid rounded text-white font-bold transition whitespace-nowrap',
		danger:
			'bg-red-600 [&>span]:border-red-400 hover:[&>span]:bg-red-500 hover:[&>span]:border-solid rounded text-white font-bold transition whitespace-nowrap',
		outline:
			'bg-brand-bg-secondary [&>span]:border-brand-border hover:[&>span]:bg-brand-bg-primary hover:[&>span]:border-solid rounded text-brand-text-secondary font-bold transition whitespace-nowrap'
	};

	const sizes = {
		sm: SIZING.button.sm,
		md: SIZING.button.md,
		lg: SIZING.button.lg
	};

	function trigger() {
		if (disabled) return;
		buttonEl?.click();
	}

	function handleGlobalKeydown(event: KeyboardEvent) {
		if (!hotkey || disabled) return;
		if (event.defaultPrevented || event.isComposing || event.repeat) return;
		if (event.ctrlKey || event.altKey || event.metaKey) return;
		if (event.key.toLowerCase() !== normalizeHotkey(hotkey)) return;
		if (!isTopHotkey(hotkey, trigger)) return;

		// El propio botón ya recibe Enter de forma nativa al tener el foco.
		if (event.target === buttonEl) return;
		// No interferir con otros controles que ya usan Enter.
		if (normalizeHotkey(hotkey) === 'enter' && hasNativeEnterHandler(event.target)) return;

		event.preventDefault();
		trigger();
	}

	$effect(() => {
		const key = hotkey;
		if (!key || typeof window === 'undefined') return;

		const unregister = registerHotkey(key, trigger);
		const listener = (event: KeyboardEvent) => handleGlobalKeydown(event);
		window.addEventListener('keydown', listener);

		return () => {
			window.removeEventListener('keydown', listener);
			unregister();
		};
	});
</script>

<button
	bind:this={buttonEl}
	class={[
		'h-8 cursor-pointer leading-none',
		// Usar double para botones que requieran un icono a la izquierda
		double ? 'grid grid-cols-[auto_1fr] items-center' : 'inline-flex items-center justify-center',
		variants[variant],
		sizes[size],
		className
	]}
	{disabled}
	{onclick}
	{...rest}
>
	{#if children}
		<span
			class="z-2 flex size-full items-center justify-center rounded border border-dashed px-2 py-1"
		>
			{@render children()}
		</span>
	{/if}
</button>
