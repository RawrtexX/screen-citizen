import { describe, expect, it } from 'vitest';
import { translate } from './labels';

describe('translate', () => {
  it('übersetzt mitgelieferte Beschriftungen in beide Richtungen', () => {
    expect(translate('Fahrwerk', 'en')).not.toBe('Fahrwerk');
    expect(translate(translate('Fahrwerk', 'en'), 'de')).toBe('Fahrwerk');
    expect(translate('Zu Fuß', 'en')).toBe('On foot');
  });
  it('lässt eigene Beschriftungen unverändert', () => {
    expect(translate('Mein eigener Knopf', 'en')).toBe('Mein eigener Knopf');
    expect(translate('Mein eigener Knopf', 'de')).toBe('Mein eigener Knopf');
  });
});
