<script lang="ts">
	interface Props {
		size?: number | string;
		class?: string;
	}

	let { size = 16, class: className = '' }: Props = $props();
</script>

<svg
	xmlns="http://www.w3.org/2000/svg"
	xml:space="preserve"
	viewBox="0 0 135.47 135.47"
	width={size}
	height={size}
	class={className}
	aria-hidden="true"
	focusable="false"
>
	<g>
		<g transform="translate(-26.172 -26.173)scale(1.38638)">
			<g style="display:inline">
				<path
					d="M92.057 19.09 67.735 43.414 43.413 67.735l-18.04 18.04a8.884 8.884 90 0 0 0 12.564l18.04 18.04 24.322-24.322 18.929 18.929a7.627 7.627 180 0 0 10.786 0l18.93-18.929-24.323-24.322 19.077-19.077a7.42 7.42 90 0 0 0-10.49z"
					style="fill:#2a7fff;fill-rule:evenodd;stroke-width:2.18932;stroke-linecap:round;stroke-linejoin:bevel;stroke-miterlimit:5;paint-order:fill markers stroke"
				/>
				<path
					d="M116.36 92.06 92.03 67.727l19.02-19.02s1.885-1.208 2.173-5.183c.203-2.804-2.172-5.426-2.172-5.426L81.013 68.136l29.626 29.626Z"
					style="opacity:.150028;fill:#1c1c24;fill-rule:evenodd;stroke-width:1.94077;stroke-linecap:round;stroke-linejoin:bevel;stroke-miterlimit:5;paint-order:fill markers stroke"
				/>
			</g>
			<g>
				<path
					d="m43.413 67.735 24.322-24.322-19.077-19.077a7.42 7.42 180 0 0-10.49 0L19.09 43.413Z"
					style="fill: var(--color-brand-bg-icon);fill-rule:evenodd;stroke-width:2.18932;stroke-linecap:round;stroke-linejoin:bevel;stroke-miterlimit:5;paint-order:fill markers stroke"
				/>
				<path
					d="M67.729 43.411 48.58 24.264s-1.314-1.889-4.945-2.06c-3.418-.16-5.37 2.06-5.37 2.06L62.563 48.56z"
					style="opacity:.150028;fill:#000;fill-rule:evenodd;stroke-width:1.94077;stroke-linecap:round;stroke-linejoin:bevel;stroke-miterlimit:5;paint-order:fill markers stroke"
				/>
			</g>
		</g>
	</g>
</svg>
