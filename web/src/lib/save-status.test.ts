import { describe, expect, it } from 'vitest';
import { saveLabel } from './save-status';

const NOW = 1_798_761_600;
const ok = { folderAvailable: true, pending: false };

describe('saveLabel', () => {
  it('rounds the age of the last copy down', () => {
    expect(saveLabel({ ...ok, lastAt: NOW - 20 }, NOW)).toEqual({
      key: 'justNow',
      count: 0,
      tone: 'positive',
    });
    expect(saveLabel({ ...ok, lastAt: NOW - 60 }, NOW).key).toBe('minutes');
    expect(saveLabel({ ...ok, lastAt: NOW - 179 }, NOW)).toEqual({
      key: 'minutes',
      count: 2,
      tone: 'positive',
    });
    expect(saveLabel({ ...ok, lastAt: NOW - 7_300 }, NOW)).toEqual({
      key: 'hours',
      count: 2,
      tone: 'positive',
    });
    expect(saveLabel({ ...ok, lastAt: NOW - 3 * 86_400 }, NOW)).toEqual({
      key: 'days',
      count: 3,
      tone: 'positive',
    });
  });

  it('never shows a negative age (clock moved back)', () => {
    expect(saveLabel({ ...ok, lastAt: NOW + 90 }, NOW).key).toBe('justNow');
  });

  it('marks pending changes and the absence of any copy', () => {
    expect(saveLabel({ ...ok, pending: true, lastAt: NOW - 120 }, NOW).tone).toBe('accent');
    expect(saveLabel({ ...ok, lastAt: null }, NOW)).toEqual({ key: 'none', count: 0, tone: 'neutral' });
    expect(saveLabel({ ...ok, pending: true, lastAt: null }, NOW).tone).toBe('accent');
  });

  it('warns first when the backup folder is unavailable', () => {
    expect(saveLabel({ folderAvailable: false, pending: true, lastAt: NOW }, NOW)).toEqual({
      key: 'folderMissing',
      count: 0,
      tone: 'warning',
    });
  });
});
