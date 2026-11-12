export type NotificationType = 'warning' | 'error' | 'info' | 'success';

export interface AppNotification {
	id: string;
	title: string;
	message: string;
	type: NotificationType;
	timestamp: Date;
	read: boolean;
	source?: string;
}

