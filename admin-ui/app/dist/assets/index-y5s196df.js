var o="/assets/losos-6c87sm0t.png";var t="/assets/losos-halloween-qxbw05wf.png";function a(n=new Date){return n.getMonth()===9&&n.getDate()===31}function ln(n=new Date){return a(n)?{url:t,tip:"shell.logoTipHalloween"}:{url:o,tip:"shell.logoTip"}}function Bi(n=new Date){let i=document.querySelector('link[rel="icon"]');if(i!==null)i.href=ln(n).url}
export{ln,Bi};
