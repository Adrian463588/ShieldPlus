import { describe, expect, it } from 'vitest';
import { routeFromHash, screens } from './screens';

describe('foundation screen inventory', () => {
  it('covers all 29 planned Sprint 0 screens', () => {
    expect(screens).toHaveLength(29);
    expect(new Set(screens.map(({ id }) => id)).size).toBe(29);
  });

  it('falls back to the overview for an unknown route', () => {
    expect(routeFromHash('#/not-a-screen')).toBe('dashboard');
  });

  it('marks Quick Scan as conditional and other unavailable capabilities explicitly', () => {
    expect(screens.find(({ id }) => id === 'quick-scan')?.state).toBe('Conditional');
    const unavailable = screens.filter(({ id }) => ['quick-scan', 'firewall', 'real-time-protection'].includes(id));
    expect(unavailable.every(({ state }) => ['Conditional', 'Not implemented', 'Unsupported'].includes(state))).toBe(true);
  });

  it('describes Activity History as local Quick Scan history only', () => {
    const activity = screens.find(({ id }) => id === 'activity');
    expect(activity?.state).toBe('Conditional');
    expect(activity?.detail).toContain('service activity and other security events are unavailable');
  });
});

