var gk=["bytes","percent","number","duration","plain"];function Ny(e){return typeof e==="string"&&gk.includes(e)}var Bc=["uptime.days","storage.bytes","mesh.compute","apps.list","rebuilds.recent","box.settings","box.status"];function FA(e){return typeof e==="string"&&Bc.includes(e)}class nr extends Error{constructor(e){super(e);this.name="WidgetError"}}
export{gk,Ny,Bc,FA,nr};
