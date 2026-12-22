function Rd(){let n=performance.getEntriesByType("navigation")[0],t=n!==void 0?n.name:window.location.href;return new URL(t,window.location.href).pathname.startsWith("/chat/")}
export{Rd};
