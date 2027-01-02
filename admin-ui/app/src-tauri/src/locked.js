// Holds Object.prototype still on every page of the window, so nothing a page
// runs can change what the app's own script finds there. Object.freeze alone
// (Tauri's freezePrototype) also refuses `own.toString = ...` on any other
// object, which libraries do while they load: Chat did not open for it. Each
// value is therefore behind a getter, and setting it on another object gives
// that object one of its own, as it would without the lock.
((lock, define, read) => {
  for (const [name, given] of Object.entries(read(lock))) {
    if (!("value" in given)) continue;
    define(lock, name, {
      get: () => given.value,
      set(value) {
        define(this, name, { value, writable: true, enumerable: true, configurable: true });
      },
      enumerable: false,
      configurable: false,
    });
  }
  Object.freeze(lock);
})(Object.prototype, Object.defineProperty, Object.getOwnPropertyDescriptors);
