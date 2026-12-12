<script lang="ts">
	/**
	 * @component QrCode
	 * @description Renderiza un código QR como SVG (sin canvas), apto para
	 * impresión y PDF. La cadena se codifica con corrección de errores `M`,
	 * suficiente para los datos de un comprobante SUNAT.
	 */
	import qrcode from 'qrcode-generator';

	interface Props {
		/** Cadena de texto que se codificará. */
		value: string;
		/** Lado del QR en píxeles. */
		size?: number;
		/** Módulos de margen (zona de silencio) alrededor del código. */
		margin?: number;
		class?: string;
	}

	let { value, size = 112, margin = 2, class: className = '' }: Props = $props();

	const svg = $derived.by(() => {
		if (!value.trim()) return '';
		try {
			const qr = qrcode(0, 'M');
			qr.addData(value);
			qr.make();
			return qr.createSvgTag({ cellSize: 1, margin, scalable: true });
		} catch {
			return '';
		}
	});
</script>

{#if svg}
	<div
		class="shrink-0 [&_svg]:block [&_svg]:h-full [&_svg]:w-full {className}"
		style="width: {size}px; height: {size}px;"
		role="img"
		aria-label="Código QR de verificación SUNAT"
	>
		{@html svg}
	</div>
{/if}
