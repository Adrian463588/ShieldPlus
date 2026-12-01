import { describe, expect, it } from 'vitest';
import { PRIMARY_NAV, resolveRouteFromHash, routeToHash } from './screens';

describe('Clean Crayon v2 navigation architecture', () => {
  it('defines exactly 8 primary sidebar entries matching design specification', () => {
    expect(PRIMARY_NAV).toHaveLength(8);
    expect(PRIMARY_NAV.map((n) => n.id)).toEqual([
      'dashboard',
      'protection',
      'scan',
      'firewall',
      'privacy',
      'utilities',
      'activity',
      'settings',
    ]);
  });

  it('resolves unknown routes back to dashboard and preserves sub-tab deep links', () => {
    expect(resolveRouteFromHash('#/not-a-screen')).toEqual({ nav: 'dashboard' });
    expect(resolveRouteFromHash('#/quarantine')).toEqual({ nav: 'scan', tab: 'quarantine' });
    expect(resolveRouteFromHash('#/utilities?tab=shredder')).toEqual({
      nav: 'utilities',
      tab: 'shredder',
    });
    expect(resolveRouteFromHash('#/protection?tab=advanced')).toEqual({
      nav: 'protection',
      tab: 'advanced',
    });
    expect(resolveRouteFromHash('#/utilities?tab=hardware')).toEqual({
      nav: 'utilities',
      tab: 'hardware',
    });
    expect(routeToHash('scan', 'updates')).toBe('#/scan?tab=updates');
  });
});
