var gk=["bytes","percent","number","duration","plain"];function Gy(e){return typeof e==="string"&&gk.includes(e)}var Cc=["uptime.days","storage.bytes","mesh.compute","apps.list","rebuilds.recent","box.settings","box.status"];function $A(e){return typeof e==="string"&&Cc.includes(e)}class nr extends Error{constructor(e){super(e);this.name="WidgetError"}}
export{gk,Gy,Cc,$A,nr};
