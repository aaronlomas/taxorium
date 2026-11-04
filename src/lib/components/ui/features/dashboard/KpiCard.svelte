<script lang="ts">
	import type { Snippet } from 'svelte';
	import { cn } from '$lib/utils';
	import { Card, CardContent, CardHeader, CardTitle } from '$lib/components/shadcn/card';

	interface Props {
		title: string;
		value: string;
		description?: string;
		trend?: number; // positivo = sube, negativo = baja
		icon: any; // Tabler icon component
		iconClass?: string;
		class?: string;
		children?: Snippet;
	}

	let {
		title,
		value,
		description,
		trend,
		icon: Icon,
		iconClass = 'text-sky-400',
		class: className = '',
		children
	}: Props = $props();

	const trendPositive = $derived(trend !== undefined && trend >= 0);
	const trendLabel = $derived(
		trend !== undefined
			? `${trendPositive ? '+' : ''}${trend.toFixed(1)}% vs mes anterior`
			: undefined
	);
</script>

<Card class={cn('border-brand-border bg-brand-bg-primary', className)}>
	<CardHeader class="flex flex-row items-center justify-between space-y-0 pb-2">
		<CardTitle class="text-brand-text-secondary text-sm font-medium">{title}</CardTitle>
		<div
			class={cn(
				'flex h-9 w-9 items-center justify-center rounded-lg border border-brand-border bg-brand-bg-secondary',
				iconClass
			)}
		>
			<Icon size={18} />
		</div>
	</CardHeader>
	<CardContent class="pb-4">
		<div class="text-brand-text-primary text-2xl font-bold">{value}</div>
		{#if description}
			<p class="text-brand-text-secondary mt-1 text-xs">{description}</p>
		{/if}
		{#if trendLabel}
			<p
				class={cn(
					'mt-1.5 flex items-center gap-1 text-xs font-medium',
					trendPositive ? 'text-emerald-400' : 'text-red-400'
				)}
			>
				<span>{trendPositive ? '↑' : '↓'}</span>
				<span>{trendLabel}</span>
			</p>
		{/if}
		{@render children?.()}
	</CardContent>
</Card>

