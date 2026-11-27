<script lang="ts">
	import {
		cargarAssetLocalUrl,
		renderizarDetailsMarkdown,
		resolverRutaAssetLocal
	} from '$lib/core/plugins/details';

	interface Props {
		content: string;
		rutaLocal: string;
	}

	let { content, rutaLocal }: Props = $props();

	let containerEl = $state<HTMLDivElement | null>(null);

	let parsed = $derived(renderizarDetailsMarkdown(content));

	let accentStyle = $derived(
		parsed.frontmatter.accent ? `--plugin-accent: ${parsed.frontmatter.accent};` : ''
	);

	// Resuelve imágenes/stickers locales relativos dentro de la carpeta del plugin
	$effect(() => {
		const el = containerEl;
		const html = parsed.html;
		const baseRuta = rutaLocal;

		if (!el || !html) return;

		let cancelado = false;
		const urlsParaRevocar: string[] = [];

		const imagenes = Array.from(el.querySelectorAll('img'));
		for (const img of imagenes) {
			const srcOriginal = img.getAttribute('src');
			if (!srcOriginal) continue;
			if (!resolverRutaAssetLocal(baseRuta, srcOriginal)) continue;

			cargarAssetLocalUrl(baseRuta, srcOriginal).then((resultado) => {
				if (!resultado) return;
				if (cancelado) {
					if (resultado.revocable) URL.revokeObjectURL(resultado.url);
					return;
				}
				if (resultado.revocable) urlsParaRevocar.push(resultado.url);
				img.setAttribute('src', resultado.url);
			});
		}

		return () => {
			cancelado = true;
			for (const url of urlsParaRevocar) {
				URL.revokeObjectURL(url);
			}
		};
	});
</script>

<div
	bind:this={containerEl}
	style={accentStyle}
	class="plugin-details-md text-sm leading-relaxed text-brand-text-primary"
>
	{@html parsed.html}
</div>

<style>
	/* Tipografía base con :where() para no pisar estilos/colores personalizados del autor */
	.plugin-details-md :global(:where(h1)) {
		margin-top: 0.25rem;
		margin-bottom: 0.75rem;
		padding-bottom: 0.45rem;
		border-bottom: 1px solid var(--color-brand-border);
		font-size: 1.35rem;
		font-weight: 700;
		color: var(--color-brand-text-primary);
	}

	.plugin-details-md :global(:where(h2)) {
		margin-top: 1.5rem;
		margin-bottom: 0.6rem;
		padding-bottom: 0.35rem;
		border-bottom: 1px solid var(--color-brand-border);
		font-size: 1.1rem;
		font-weight: 600;
		color: var(--color-brand-text-primary);
	}

	.plugin-details-md :global(:where(h3)) {
		margin-top: 1.15rem;
		margin-bottom: 0.45rem;
		font-size: 0.95rem;
		font-weight: 600;
		color: var(--color-brand-text-primary);
	}

	.plugin-details-md :global(:where(p)) {
		margin-top: 0.5rem;
		margin-bottom: 0.75rem;
		color: var(--color-brand-text-secondary);
	}

	.plugin-details-md :global(:where(a)) {
		color: var(--plugin-accent, var(--color-brand-text-sky));
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.plugin-details-md :global(:where(strong)) {
		color: var(--color-brand-text-primary);
		font-weight: 600;
	}

	.plugin-details-md :global(:where(ul)) {
		margin: 0.5rem 0 0.85rem;
		padding-left: 1.35rem;
		list-style-type: disc;
		color: var(--color-brand-text-secondary);
	}

	.plugin-details-md :global(:where(ol)) {
		margin: 0.5rem 0 0.85rem;
		padding-left: 1.35rem;
		list-style-type: decimal;
		color: var(--color-brand-text-secondary);
	}

	.plugin-details-md :global(:where(li)) {
		margin-bottom: 0.25rem;
	}

	.plugin-details-md :global(:where(blockquote)) {
		margin: 0.85rem 0;
		padding: 0.55rem 0.9rem;
		border-left: 3px solid var(--plugin-accent, var(--color-brand-border-sky));
		background: var(--color-brand-bg-secondary);
		border-radius: 0 0.5rem 0.5rem 0;
		color: var(--color-brand-text-secondary);
	}

	.plugin-details-md :global(:where(code)) {
		padding: 0.12rem 0.35rem;
		border-radius: 0.3rem;
		background: var(--color-brand-bg-secondary);
		border: 1px solid var(--color-brand-border);
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: 0.82em;
		color: var(--color-brand-text-primary);
	}

	.plugin-details-md :global(:where(pre)) {
		margin: 0.85rem 0;
		padding: 0.85rem 1rem;
		overflow-x: auto;
		border-radius: 0.6rem;
		border: 1px solid var(--color-brand-border);
		background: var(--color-brand-bg-secondary);
	}

	.plugin-details-md :global(:where(pre code)) {
		padding: 0;
		border: 0;
		background: transparent;
		font-size: 0.8rem;
	}

	.plugin-details-md :global(:where(hr)) {
		margin: 1.25rem 0;
		border: 0;
		border-top: 1px solid var(--color-brand-border);
	}

	.plugin-details-md :global(:where(table)) {
		width: 100%;
		margin: 0.85rem 0;
		border-collapse: collapse;
		font-size: 0.82rem;
	}

	.plugin-details-md :global(:where(th, td)) {
		padding: 0.5rem 0.7rem;
		border: 1px solid var(--color-brand-border);
		text-align: left;
	}

	.plugin-details-md :global(:where(th)) {
		background: var(--color-brand-bg-secondary);
		font-weight: 600;
		color: var(--color-brand-text-primary);
	}

	.plugin-details-md :global(:where(td)) {
		color: var(--color-brand-text-secondary);
	}

	.plugin-details-md :global(:where(img)) {
		max-width: 100%;
		height: auto;
		border-radius: 0.5rem;
	}

	.plugin-details-md :global(:where(details)) {
		margin: 0.75rem 0;
		padding: 0.6rem 0.9rem;
		border: 1px solid var(--color-brand-border);
		border-radius: 0.5rem;
		background: var(--color-brand-bg-secondary);
	}

	.plugin-details-md :global(:where(summary)) {
		cursor: pointer;
		font-weight: 600;
		color: var(--color-brand-text-primary);
	}
</style>

