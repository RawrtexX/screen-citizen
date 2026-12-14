import { describe, expect, it } from 'vitest';
import { formatRemaining, newlyDone, parseMinutes, startTimer } from './timers';

describe('timers', () => {
  it('formats', () => {
    expect(formatRemaining(65_000)).toBe('1:05');
    expect(formatRemaining(3_723_000)).toBe('1:02:03');
    expect(formatRemaining(-5)).toBe('0:00');
  });
  it('parses durations', () => {
    expect(parseMinutes('90')).toBe(90);
    expect(parseMinutes('1:30')).toBe(90);
    expect(parseMinutes('2h')).toBe(120);
    expect(parseMinutes('1,5 h')).toBe(90);
    expect(parseMinutes('45 min')).toBe(45);
    expect(parseMinutes('bla')).toBeNull();
  });
  it('sorts and detects finished', () => {
    let l = startTimer([], 'lang', 10, 0);
    l = startTimer(l, 'kurz', 1, 0);
    expect(l.map((t) => t.label)).toEqual(['kurz', 'lang']);
    expect(newlyDone(l, 60_000).map((t) => t.label)).toEqual(['kurz']);
  });
});
