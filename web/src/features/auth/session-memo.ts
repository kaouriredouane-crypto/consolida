import { create } from 'zustand';

/** Remembers the last login (not the password) to prefill the lock screen. */
export const useSessionMemo = create<{
  lastLogin: string | null;
  idleLocked: boolean;
  setLastLogin: (login: string) => void;
  setIdleLocked: (idle: boolean) => void;
}>((set) => ({
  lastLogin: null,
  idleLocked: false,
  setLastLogin: (lastLogin) => set({ lastLogin, idleLocked: false }),
  setIdleLocked: (idleLocked) => set({ idleLocked }),
}));
