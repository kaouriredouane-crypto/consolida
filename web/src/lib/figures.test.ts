import i18n from 'i18next';
import { describe, expect, it } from 'vitest';
import { figureCounter } from './figures';

describe('figureCounter', () => {
  it('numbers visuals in order, from 1', async () => {
    const t = await i18n.createInstance().init({
      lng: 'fr',
      resources: { fr: { translation: { common: { figure: 'Fig. {{n}}' } } } },
    });
    const fig = figureCounter(t);
    expect([fig(), fig(), fig()]).toEqual(['Fig. 1', 'Fig. 2', 'Fig. 3']);
  });
});
