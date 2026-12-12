<script lang="ts">
	/** @component DropdownDivider — Separador visual entre grupos de `DropdownItem`. */
	let { class: className = '' }: { class?: string } = $props();
</script>

<div role="separator" class="h-px w-full bg-brand-border {className}"></div>
