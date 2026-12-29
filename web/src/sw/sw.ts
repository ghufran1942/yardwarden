// The service worker. The build writes it to /sw.js. web/src/sw/tsconfig.json
// gives it the types of a worker in place of the types of a page.
// The export makes this file a module, so that it can declare self.
export {};

declare const self: ServiceWorkerGlobalScope;

self.addEventListener("install", () => undefined);
