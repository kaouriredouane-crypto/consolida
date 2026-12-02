/**
 * Same hardening as the desktop shell (`freezePrototype` in tauri.conf.json):
 * Object.prototype is frozen before any other module runs, so prototype
 * pollution is impossible and the browser demo, the tests and the desktop
 * application behave identically. Must stay the first import of main.tsx.
 */
Object.freeze(Object.prototype);
