<script lang="ts">
	/**
	 * @component Scroll
	 * @description Contenedor desplazable de Taxorium: envoltorio de `DalaScroll`
	 * con la configuración visual del sistema.
	 */
	import type { Snippet } from 'svelte';
	import { DalaScroll } from 'dala-scroll';

	interface Props {
		children?: Snippet;
		/** Clases del contenedor externo (layout: flex-1, padding, etc.). */
		class?: string;
		/** Clases del área desplazable interior (por ejemplo, padding del scroll). */
		viewportClass?: string;
		/** Clases del contenido renderizado dentro del área desplazable. */
		contentClass?: string;
		orientation?: 'vertical' | 'horizontal' | 'both';
		maxHeight?: string;
		maxWidth?: string;
		sm?: boolean;
		/** Etiqueta accesible de la región desplazable. */
		ariaLabel?: string;
		onscroll?: (e: Event) => void;
	}

	let {
		children,
		class: className = '',
		viewportClass = '',
		contentClass = '',
		orientation = 'vertical',
		maxHeight,
		maxWidth,
		sm = false,
		ariaLabel = 'Área desplazable',
		onscroll
	}: Props = $props();

	const claseRaiz = $derived(`relative flex h-full min-h-0 w-full flex-col ${className}`.trim());

	const claseViewport = $derived(
		`min-h-0 min-w-0 flex-1 overscroll-contain ${viewportClass}`.trim()
	);

	const estilo = $derived(
		[
			maxHeight ? `max-height: ${maxHeight};` : '',
			maxWidth ? `max-width: ${maxWidth};` : '',
			'--dala-scroll-thumb-color: var(--bkg-scroll);',
			`--dala-scroll-scrollbar-size: ${sm ? '0.25rem' : '0.375rem'};`,
			'--dala-scroll-thumb-radius: 0;',
			'--dala-scroll-scrollbar-inset: 0;'
		]
			.filter(Boolean)
			.join(' ')
	);

	const scrollbarLabels = {
		vertical: 'Desplazamiento vertical',
		horizontal: 'Desplazamiento horizontal'
	};
</script>

<DalaScroll
	{orientation}
	scrollbars="custom"
	visibility="auto"
	focusable={false}
	wheelAxis="auto"
	{scrollbarLabels}
	viewportProps={{ 'aria-label': ariaLabel }}
	{onscroll}
	style={estilo}
	class={claseRaiz}
	viewportClass={claseViewport}
>
	<div class="min-w-0 {orientation === 'horizontal' ? 'w-max min-w-full' : ''} {contentClass}">
		{@render children?.()}
	</div>
</DalaScroll>
