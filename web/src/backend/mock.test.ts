import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { beforeAll, describe, expect, it } from 'vitest';
import { initSync } from '@/wasm/pkg/consolida_core';
import { MockBackend } from './mock';
import { BackendError } from './types';

beforeAll(() => {
  const wasm = readFileSync(fileURLToPath(new URL('../wasm/pkg/consolida_core_bg.wasm', import.meta.url)));
  initSync({ module: wasm });
});

describe('MockBackend (consolida-core in WASM)', () => {
  const backend = new MockBackend();

  it('returns the core identity', async () => {
    const info = await backend.appInfo();
    expect(info.name).toBe('Consolida');
    expect(info.coreVersion).toMatch(/^\d+\.\d+\.\d+$/);
  });

  it('allocates with the largest remainder method, to the cent', async () => {
    const parts = await backend.allocate(100_000_000, ['12.5', '7', '3.5']);
    expect(parts).toEqual([54_347_826, 30_434_783, 15_217_391]);
    expect(parts.reduce((a, b) => a + b, 0)).toBe(100_000_000);
  });

  it('returns the demo snapshot computed by the core', async () => {
    const snapshot = await backend.demoSnapshot();
    expect(snapshot.structure.entities.map((e) => e.code)).toEqual(['UA', 'UB', 'CC', 'HO']);
    expect(snapshot.summary.kpis).toHaveLength(6);
    expect(snapshot.pnl.consolidated.some((r) => r.code === 'IC_DIFF')).toBe(true);
  });

  it('turns core errors into typed BackendErrors', async () => {
    await expect(backend.allocate(100, ['abc'])).rejects.toMatchObject({
      code: 'INVALID_INPUT',
      messageKey: 'errors.invalidInput',
    });
    await expect(backend.allocate(0.5, ['1'])).rejects.toBeInstanceOf(BackendError);
  });

  it('opens the demo project and enforces permissions through the core', async () => {
    const status = await backend.rpc<{ state: string; session: { role: string } }>({ cmd: 'openDemo' });
    expect(status.state).toBe('OPEN');
    expect(status.session.role).toBe('GROUP_ADMIN');
    await backend.rpc({ cmd: 'lock' });
    await expect(backend.rpc({ cmd: 'structure' })).rejects.toMatchObject({ code: 'LOCKED' });
    await backend.rpc({ cmd: 'login', args: { login: 'direction', password: 'Atlas-Demo-2026!' } });
    await expect(backend.rpc({ cmd: 'listUsers' })).rejects.toMatchObject({ code: 'FORBIDDEN' });
    const verify = await backend.rpc<{ ok: boolean }>({ cmd: 'auditVerify' }).catch((e: BackendError) => e);
    expect(verify).toMatchObject({ code: 'FORBIDDEN' });
  });
});
