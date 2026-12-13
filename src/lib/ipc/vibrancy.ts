import { call } from './invoke';

/** Whether this Windows version gets native acrylic (Windows 11). */
export function vibrancySupported(): Promise<boolean> {
  return call<boolean>('vibrancy_supported');
}
