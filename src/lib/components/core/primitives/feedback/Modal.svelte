<script lang="ts">
	import type { Snippet } from 'svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		title?: string;
		/**
		 * `default` — modal centrado sobre un backdrop oscuro semitransparente.
		 * `fullscreen` — backdrop opaco con blur, para pantallas de acceso
		 *   (login/activación) que ocupan toda la ventana.
		 */
		variant?: 'default' | 'fullscreen';
		/**
		 * Permite cerrar con el ✕ del header y con la tecla Escape.
		 * Poner en false para modales obligatorios (ej. login de caja).
		 */
		closable?: boolean;
		children?: Snippet;
	}

	let {
		isOpen = $bindable(),
		onClose,
		title = 'Modal',
		variant = 'default',
		closable = true,
		children
	}: Props = $props();

	// Estado para las coordenadas de arrastre
	let position = $state({ x: 0, y: 0 });
	let isDragging = $state(false);
	let startCoords = { x: 0, y: 0 };

	function handleKeydown(event: KeyboardEvent) {
		if (closable && event.key === 'Escape') {
			onClose();
		}
	}

	// Inicio del arrastre (al hacer clic/toque en la barra superior)
	function handlePointerDown(event: PointerEvent) {
		// Solo permitir arrastre con el botón principal (clic izquierdo / toque)
		if (event.button !== 0) return;

		isDragging = true;
		startCoords = {
			x: event.clientX - position.x,
			y: event.clientY - position.y
		};

		// Capturar el puntero para mantener el rastreo aunque el ratón salga de la barra
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
	}

	// Movimiento
	function handlePointerMove(event: PointerEvent) {
		if (!isDragging) return;

		position = {
			x: Math.round(event.clientX - startCoords.x),
			y: Math.round(event.clientY - startCoords.y)
		};
	}

	// Fin del arrastre
	function handlePointerUp(event: PointerEvent) {
		if (!isDragging) return;
		isDragging = false;
		(event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
	}

	// Reiniciar la posición cuando se abre el modal
	$effect(() => {
		if (isOpen) {
			position = { x: 0, y: 0 };
		}
	});
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isOpen}
	<!-- Backdrop -->
	<div
		class="modal fixed inset-0 z-50 flex items-center justify-center transition-opacity"
		role="dialog"
		aria-modal="true"
	>
		<!-- Contenedor principal del Modal -->
		<div
			class="relative flex size-auto max-h-[90vh] flex-col rounded-md border border-brand-border bg-brand-bg-primary text-slate-100 shadow-2xl transition-shadow {variant ===
			'fullscreen'
				? 'max-w-2xl'
				: 'max-w-4xl'}"
			style="transform: translate3d({position.x}px, {position.y}px, 0);"
		>
			<!-- Barra Superior / Header para arrastrar -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="flex shrink-0 cursor-grab items-center justify-between border-b border-brand-border bg-brand-bg-secondary px-2 py-1 select-none active:cursor-grabbing"
				onpointerdown={handlePointerDown}
				onpointermove={handlePointerMove}
				onpointerup={handlePointerUp}
			>
				<span class="text-sm font-medium text-brand-text-sky">{title}</span>
				{#if closable}
					<button
						type="button"
						onclick={onClose}
						onpointerdown={(e) => e.stopPropagation()}
						class="rounded text-brand-text-primary hover:text-red-700"
						aria-label="Cerrar modal"
					>
						✕
					</button>
				{/if}
			</div>

			<!-- Contenido principal -->
			<Scroll orientation="vertical" class="min-h-0 flex-1">
				{@render children?.()}
			</Scroll>
		</div>
	</div>
{/if}

<style>
	.modal {
		will-change: transform;
		transform: translateZ(0);
		backface-visibility: hidden;
		-webkit-backface-visibility: hidden;
		-moz-backface-visibility: hidden;
		-o-backface-visibility: hidden;
		-ms-backface-visibility: hidden;
	}
</style>
