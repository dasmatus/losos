var G7=["bytes","percent","number","duration","plain"];function gy(e){return typeof e==="string"&&G7.includes(e)}var fc=["uptime.days","storage.bytes","mesh.compute","apps.list","rebuilds.recent","box.settings","box.status"];function EA(e){return typeof e==="string"&&fc.includes(e)}class Yt extends Error{constructor(e){super(e);this.name="WidgetError"}}
export{G7,gy,fc,EA,Yt};
