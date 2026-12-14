export interface RealtimeEvent {
	topic: string;
	payload: unknown;
}

export type RealtimeStatus = 'disconnected' | 'connecting' | 'connected';

export type RealtimeHandler = (event: RealtimeEvent) => void;
