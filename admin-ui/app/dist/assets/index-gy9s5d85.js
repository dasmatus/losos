var uk=["bytes","percent","number","duration","plain"];function Gw(e){return typeof e==="string"&&uk.includes(e)}var _c=["uptime.days","storage.bytes","mesh.compute","apps.list","rebuilds.recent","box.settings","box.status"];function qA(e){return typeof e==="string"&&_c.includes(e)}class ur extends Error{constructor(e){super(e);this.name="WidgetError"}}
export{uk,Gw,_c,qA,ur};
