function mc(t,r={}){return`/cloud/notes?${new URLSearchParams({vault:t,...r}).toString()}`}
export{mc};
