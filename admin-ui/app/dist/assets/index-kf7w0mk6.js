var Y7=["bytes","percent","number","duration","plain"];function _y(e){return typeof e==="string"&&Y7.includes(e)}var fc=["uptime.days","storage.bytes","mesh.compute","apps.list","rebuilds.recent","box.settings","box.status"];function SA(e){return typeof e==="string"&&fc.includes(e)}class Yt extends Error{constructor(e){super(e);this.name="WidgetError"}}
export{Y7,_y,fc,SA,Yt};
