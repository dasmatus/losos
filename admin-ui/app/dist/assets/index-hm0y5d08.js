import{or,rt}from"/assets/index-0decxtbj.js";import{Cu,zc}from"/assets/index-q0e3zj82.js";import{s,A,e}from"/assets/index-f0a03zzr.js";var t=s(A(),1);function gj(o){let r=rt(),[a,f]=t.useState(!1);return t.useEffect(()=>{Cu(),or().catch(()=>{return}).finally(()=>f(!0))},[]),e(zc,{signedOut:a&&r===null,...o})}
export{gj};
