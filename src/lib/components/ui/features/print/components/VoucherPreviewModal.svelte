<script lang="ts">
	import VoucherPreviewModal from '$lib/components/core/primitives/feedback/VoucherPreviewModal.svelte';
	import type { ComponentProps } from 'svelte';

	let props: ComponentProps<typeof VoucherPreviewModal> = $props();
</script>

<VoucherPreviewModal {...props} />
