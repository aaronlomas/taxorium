export type HintSide = 'auto' | 'top' | 'bottom' | 'left' | 'right';
export type HintResolvedSide = Exclude<HintSide, 'auto'>;
export type HintAlign = 'auto' | 'start' | 'center' | 'end';
export type HintResolvedAlign = Exclude<HintAlign, 'auto'>;

export interface HintRect {
	top: number;
	left: number;
	right: number;
	bottom: number;
	width: number;
	height: number;
}

export interface HintSize {
	width: number;
	height: number;
}

export interface HintViewport {
	width: number;
	height: number;
}

export interface ComputeHintPositionOptions {
	trigger: HintRect;
	tooltip: HintSize;
	viewport: HintViewport;
	side?: HintSide;
	align?: HintAlign;
	avoidCollisions?: boolean;
	gap?: number;
	padding?: number;
}

export interface ComputedHintPosition {
	x: number;
	y: number;
	side: HintResolvedSide;
	align: HintResolvedAlign;
}

const DEFAULT_SIDE_ORDER: readonly HintResolvedSide[] = ['top', 'bottom', 'right', 'left'];

const OPPOSITE_SIDE: Record<HintResolvedSide, HintResolvedSide> = {
	top: 'bottom',
	bottom: 'top',
	left: 'right',
	right: 'left'
};

function clamp(value: number, min: number, max: number): number {
	if (max < min) return min;
	return Math.min(Math.max(value, min), max);
}

function getAvailableSpace(
	side: HintResolvedSide,
	trigger: HintRect,
	viewport: HintViewport,
	padding: number
): number {
	switch (side) {
		case 'top':
			return trigger.top - padding;
		case 'bottom':
			return viewport.height - trigger.bottom - padding;
		case 'left':
			return trigger.left - padding;
		case 'right':
			return viewport.width - trigger.right - padding;
	}
}

function getRequiredSpace(side: HintResolvedSide, tooltip: HintSize, gap: number): number {
	return (side === 'top' || side === 'bottom' ? tooltip.height : tooltip.width) + gap;
}

function getSideOrder(side: HintSide, avoidCollisions: boolean): HintResolvedSide[] {
	if (side === 'auto') {
		return [...DEFAULT_SIDE_ORDER];
	}
	if (!avoidCollisions) {
		return [side];
	}
	const opposite = OPPOSITE_SIDE[side];
	return [
		side,
		opposite,
		...DEFAULT_SIDE_ORDER.filter((candidate) => candidate !== side && candidate !== opposite)
	];
}

function chooseSide(
	candidates: readonly HintResolvedSide[],
	trigger: HintRect,
	tooltip: HintSize,
	viewport: HintViewport,
	gap: number,
	padding: number,
	avoidCollisions: boolean
): HintResolvedSide {
	if (!avoidCollisions || candidates.length === 1) {
		return candidates[0];
	}

	// Primera pasada: el primer candidato (siguiendo prioridad manual o auto) que quepa completo.
	for (const candidate of candidates) {
		const available = getAvailableSpace(candidate, trigger, viewport, padding);
		const required = getRequiredSpace(candidate, tooltip, gap);
		if (available >= required) {
			return candidate;
		}
	}

	// Si ninguno cabe completo, elegir el que deje más margen proporcional disponible.
	let best = candidates[0];
	let bestMargin = -Infinity;
	for (const candidate of candidates) {
		const available = getAvailableSpace(candidate, trigger, viewport, padding);
		const required = getRequiredSpace(candidate, tooltip, gap);
		const margin = available - required;
		if (margin > bestMargin) {
			bestMargin = margin;
			best = candidate;
		}
	}
	return best;
}

function computePrimaryCoordinate(
	side: HintResolvedSide,
	trigger: HintRect,
	tooltip: HintSize,
	gap: number
): { x?: number; y?: number } {
	switch (side) {
		case 'top':
			return { y: trigger.top - gap - tooltip.height };
		case 'bottom':
			return { y: trigger.bottom + gap };
		case 'left':
			return { x: trigger.left - gap - tooltip.width };
		case 'right':
			return { x: trigger.right + gap };
	}
}

function computeCrossCoordinate(
	side: HintResolvedSide,
	align: HintResolvedAlign,
	trigger: HintRect,
	tooltip: HintSize
): { x?: number; y?: number } {
	const horizontalAxis = side === 'top' || side === 'bottom';
	if (horizontalAxis) {
		if (align === 'start') return { x: trigger.left };
		if (align === 'end') return { x: trigger.right - tooltip.width };
		return { x: trigger.left + (trigger.width - tooltip.width) / 2 };
	}

	if (align === 'start') return { y: trigger.top };
	if (align === 'end') return { y: trigger.bottom - tooltip.height };
	return { y: trigger.top + (trigger.height - tooltip.height) / 2 };
}

/**
 * Calcula la posición fija óptima para un `Hint`, evitando colisiones con los bordes
 * del viewport en modo automático o adaptando la preferencia manual cuando hace falta.
 */
export function computeHintPosition(options: ComputeHintPositionOptions): ComputedHintPosition {
	const {
		trigger,
		tooltip,
		viewport,
		side = 'auto',
		align = 'auto',
		avoidCollisions = true,
		gap = 8,
		padding = 8
	} = options;

	const candidates = getSideOrder(side, avoidCollisions);
	const resolvedSide = chooseSide(
		candidates,
		trigger,
		tooltip,
		viewport,
		gap,
		padding,
		avoidCollisions
	);
	const resolvedAlign: HintResolvedAlign = align === 'auto' ? 'center' : align;

	const primary = computePrimaryCoordinate(resolvedSide, trigger, tooltip, gap);
	const cross = computeCrossCoordinate(resolvedSide, resolvedAlign, trigger, tooltip);

	let x = primary.x ?? cross.x ?? padding;
	let y = primary.y ?? cross.y ?? padding;

	if (avoidCollisions) {
		x = clamp(x, padding, Math.max(padding, viewport.width - tooltip.width - padding));
		y = clamp(y, padding, Math.max(padding, viewport.height - tooltip.height - padding));
	}

	return {
		x: Math.round(x),
		y: Math.round(y),
		side: resolvedSide,
		align: resolvedAlign
	};
}

