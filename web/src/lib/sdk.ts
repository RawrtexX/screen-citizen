// Stand der offiziellen Schnittstelle (crates/sc-server/src/sdk.rs) in Worten und Farbe.
import { t, type Key } from './i18n.svelte';
import type { SdkStatus } from './types';

const TEXT: Record<SdkStatus['status'], Key> = {
  off: 'sdkOff',
  connecting: 'connecting',
  offline: 'sdkOffline',
  notReady: 'sdkNotReady',
  rejected: 'sdkRejected',
  incompatible: 'sdkIncompatible',
  connected: 'connected',
  stale: 'sdkStale',
};

export function sdkText(status: SdkStatus['status']): string {
  return t(TEXT[status]);
}

export function sdkTone(status: SdkStatus['status']): 'good' | 'warn' | 'bad' | 'none' {
  if (status === 'connected') return 'good';
  if (status === 'rejected' || status === 'incompatible') return 'bad';
  if (status === 'offline' || status === 'notReady' || status === 'stale') return 'warn';
  return 'none';
}
